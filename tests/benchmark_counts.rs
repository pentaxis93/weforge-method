//! `weforge-benchmark counts` runs the measured commands once each with
//! `GC_LOAD_COUNT=1` and prints one line per count, `<what> <n>`, read from the
//! load line `gc` writes to standard error as it exits. The test double stands
//! in for `gc` (answers mode) and answers with that line.

mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

const BEAD: &str = "bead-1";

/// The measured commands and the name each count is printed under, in the order
/// the counts are printed.
const MEASURED: [(&str, &[&str]); 4] = [
    ("bd-show", &["bd", "show", BEAD]),
    ("mail-check", &["mail", "check"]),
    ("nudge-drain", &["nudge", "drain"]),
    ("events", &["events", "--seq"]),
];

struct Fixture {
    h: Harness,
    city: String,
    answers: Map<String, Value>,
}

impl Fixture {
    fn new() -> Fixture {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        let city = city.canonicalize().unwrap().display().to_string();
        Fixture {
            h,
            city,
            answers: Map::new(),
        }
    }

    /// `gc --city <city> <args>` answers with `stderr` and status 0.
    fn gc(&mut self, args: &[&str], stderr: &str) {
        self.gc_exiting(args, stderr, 0);
    }

    /// `gc --city <city> <args>` answers with `stderr` and `code`.
    fn gc_exiting(&mut self, args: &[&str], stderr: &str, code: i32) {
        let mut argv = vec!["--city".to_string(), self.city.clone()];
        argv.extend(args.iter().map(|arg| arg.to_string()));
        let key = serde_json::to_string(&json!(["gc", argv])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": "", "stderr": stderr, "code": code}));
    }

    /// Every measured command answers with its own load line.
    fn load_lines(&mut self, loads: [u32; 4]) {
        for ((_, args), n) in MEASURED.iter().zip(loads) {
            self.gc(args, &format!("gc: config loads: {n}\n"));
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        let fixture = self.h.root.path().join("fixture.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
            .args(args)
            .current_dir(self.h.root.path())
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }

    fn counts(&self) -> Output {
        self.run(&["counts", "--city", &self.city, "--bead", BEAD])
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn help(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
        .args(args)
        .arg("--help")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?} --help: {output:?}");
    stdout(&output)
}

#[test]
fn the_load_count_is_read_from_each_command() {
    let mut f = Fixture::new();
    f.load_lines([1, 2, 3, 4]);

    let output = f.counts();

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        stdout(&output),
        "bd-show 1\nmail-check 2\nnudge-drain 3\nevents 4\n"
    );
    // Each command ran once, and under the switch that makes `gc` print its line.
    let calls = f.h.calls();
    assert_eq!(calls.len(), MEASURED.len(), "{calls:?}");
    for call in &calls {
        assert_eq!(call["gc_env"]["GC_LOAD_COUNT"], "1", "{call}");
    }
}

#[test]
fn a_command_without_a_line_is_reported_unknown() {
    let mut f = Fixture::new();
    // `mail check` answers, but a `gc` without the switch prints no load line.
    f.gc(MEASURED[0].1, "gc: config loads: 1\n");
    f.gc(MEASURED[1].1, "");
    f.gc(MEASURED[2].1, "gc: config loads: 3\n");
    f.gc(MEASURED[3].1, "gc: config loads: 4\n");

    let output = f.counts();

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        stdout(&output),
        "bd-show 1\nmail-check unknown\nnudge-drain 3\nevents 4\n"
    );
}

#[test]
fn a_command_that_exits_non_zero_still_has_its_count() {
    let mut f = Fixture::new();
    f.gc_exiting(MEASURED[0].1, "gc: config loads: 1\n", 1);
    f.gc(MEASURED[1].1, "gc: config loads: 2\n");
    f.gc(MEASURED[2].1, "gc: config loads: 3\n");
    f.gc(MEASURED[3].1, "gc: config loads: 4\n");

    let output = f.counts();

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        stdout(&output),
        "bd-show 1\nmail-check 2\nnudge-drain 3\nevents 4\n"
    );
}

#[test]
fn a_relative_city_is_counted_like_an_absolute_one() {
    let mut f = Fixture::new();
    f.load_lines([1, 2, 3, 4]);

    // The double answers only for the absolute city, and `run` starts in the
    // directory that holds it.
    let output = f.run(&["counts", "--city", "city", "--bead", BEAD]);

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        stdout(&output),
        "bd-show 1\nmail-check 2\nnudge-drain 3\nevents 4\n"
    );
}

#[test]
fn a_refusal_makes_no_call() {
    let f = Fixture::new();
    for extra in [&["--hook"][..], &["--ticks", "0"][..]] {
        let mut args = vec!["counts", "--city", &f.city, "--bead", BEAD];
        args.extend(extra);
        let output = f.run(&args);
        assert_eq!(output.status.code(), Some(2), "{extra:?}: {output:?}");
    }
    let output = f.run(&["counts", "--city", &f.city, "--bead", " "]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(f.h.calls().is_empty(), "{:?}", f.h.calls());
}

#[test]
fn the_help_exists_for_each_form() {
    let program = help(&[]);
    assert!(program.contains("counts"), "{program}");

    let counts = help(&["counts"]);
    for flag in ["--city", "--hook", "--ticks", "--bead"] {
        assert!(counts.contains(flag), "{flag} is not in:\n{counts}");
    }
}

/// The recorded `/proc` tree: a supervisor with three `bd` children of its own,
/// a `gc` of its own with a `bd` under it, and the sessions' processes.
fn recorded_proc() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/benchmark/proc")
        .display()
        .to_string()
}

impl Fixture {
    /// The counts over `ticks` ticks, in a city whose patrol is 100 ms, in the
    /// recorded `/proc`.
    fn ticks(&self, proc_root: &str, ticks: &str) -> Output {
        fs::write(
            Path::new(&self.city).join("city.toml"),
            "[daemon]\npatrol_interval = \"100ms\"\n",
        )
        .unwrap();
        let fixture = self.h.root.path().join("fixture.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        env.insert("WEFORGE_BENCHMARK_PROC".into(), proc_root.into());
        Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
            .args([
                "counts", "--city", &self.city, "--bead", BEAD, "--ticks", ticks,
            ])
            .current_dir(self.h.root.path())
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }
}

#[test]
fn the_ticks_count_reads_the_supervisors_bd_children() {
    let mut f = Fixture::new();
    f.load_lines([1, 2, 3, 4]);

    let output = f.ticks(&recorded_proc(), "2");

    assert!(output.status.success(), "{output:?}");
    // The three `bd` the supervisor started itself, over 2 ticks. The `bd` a
    // `gc` of the supervisor's started, and the sessions', are not its children.
    assert_eq!(
        stdout(&output),
        "bd-show 1\nmail-check 2\nnudge-drain 3\nevents 4\n\
         supervisor-bd 3\nsupervisor-bd-per-tick 1.5\n"
    );
}

#[test]
fn no_supervisor_is_no_count() {
    let mut f = Fixture::new();
    f.load_lines([1, 2, 3, 4]);
    let empty = f.h.root.path().join("empty-proc");
    fs::create_dir(&empty).unwrap();

    let output = f.ticks(&empty.display().to_string(), "1");

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(!stdout(&output).contains("supervisor-bd"), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("no supervisor"),
        "{output:?}"
    );
}

#[test]
fn a_patrol_interval_that_is_no_duration_is_refused_before_any_call() {
    let f = Fixture::new();
    fs::write(
        Path::new(&f.city).join("city.toml"),
        "[daemon]\npatrol_interval = \"soon\"\n",
    )
    .unwrap();

    let output = f.run(&["counts", "--city", &f.city, "--bead", BEAD, "--ticks", "1"]);

    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(f.h.calls().is_empty(), "{:?}", f.h.calls());
}

/// The recorded `/proc` tree copied, with `extra` written into the copy.
fn proc_with(f: &Fixture, extra: impl FnOnce(&Path)) -> String {
    let copy = f.h.root.path().join("proc-copy");
    fn copy_dir(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_dir(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    copy_dir(Path::new(&recorded_proc()), &copy);
    extra(&copy);
    copy.display().to_string()
}

/// A process in a `/proc` tree: its stat, its command line and its environment.
fn add_process(root: &Path, pid: u32, ppid: u32, start: u32, args: &[&str], environ: Option<&str>) {
    let dir = root.join(pid.to_string());
    fs::create_dir_all(&dir).unwrap();
    let comm = Path::new(args[0]).file_name().unwrap().to_string_lossy();
    fs::write(
        dir.join("stat"),
        format!(
            "{pid} ({comm}) S {ppid} {pid} {pid} 0 -1 0 0 0 0 0 1 1 0 0 20 0 1 0 {start} 1 1 0\n"
        ),
    )
    .unwrap();
    let mut cmdline = Vec::new();
    for arg in args {
        cmdline.extend_from_slice(arg.as_bytes());
        cmdline.push(0);
    }
    fs::write(dir.join("cmdline"), cmdline).unwrap();
    if let Some(environ) = environ {
        fs::write(dir.join("environ"), format!("{environ}\0")).unwrap();
    }
}

#[test]
fn another_citys_supervisor_is_not_counted() {
    let mut f = Fixture::new();
    f.load_lines([1, 2, 3, 4]);
    // The live city's supervisor runs in the default home, beside the scratch
    // city's, whose `GC_HOME` the program is given. The live one has four `bd`
    // children of its own.
    let proc = proc_with(&f, |root| {
        add_process(
            root,
            700,
            1,
            800,
            &["gc", "supervisor", "run"],
            Some("GC_HOME=/live/gchome"),
        );
        for pid in 710..714 {
            add_process(root, pid, 700, 1300, &["bd", "list", "--json"], None);
        }
    });

    // The program's own home is the default one: the recorded supervisor's.
    let output = f.ticks(&proc, "2");

    assert!(output.status.success(), "{output:?}");
    assert!(
        stdout(&output).ends_with("supervisor-bd 3\nsupervisor-bd-per-tick 1.5\n"),
        "the live city's four are not the scratch city's: {output:?}"
    );
}

#[test]
fn a_supervisor_that_cannot_be_told_apart_is_refused() {
    let mut f = Fixture::new();
    f.load_lines([1, 2, 3, 4]);
    let proc = proc_with(&f, |root| {
        add_process(root, 700, 1, 800, &["gc", "supervisor", "run"], None);
    });

    let output = f.ticks(&proc, "2");

    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(!stdout(&output).contains("supervisor-bd"), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("cannot be told from another"),
        "{output:?}"
    );
}

impl Fixture {
    fn minutes(&self, proc_root: &str, minutes: &str, extra: &[&str]) -> Output {
        let mut args = vec!["counts", "--city", &self.city, "--minutes", minutes];
        args.extend_from_slice(extra);
        let mut env = self.h.env();
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        env.insert("WEFORGE_BENCHMARK_PROC".into(), proc_root.into());
        Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
            .args(args)
            .current_dir(self.h.root.path())
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }
}

#[test]
fn counts_minutes_needs_no_bead_and_calls_nothing() {
    let f = Fixture::new();
    let output = f.minutes(&recorded_proc(), "0.001", &[]);
    assert!(output.status.success(), "{output:?}");
    assert!(f.h.calls().is_empty(), "{:?}", f.h.calls());
    assert!(
        !stdout(&output)
            .lines()
            .any(|line| line.starts_with("bd-show ")),
        "{output:?}"
    );
}

#[test]
fn counts_minutes_prints_each_rate() {
    let f = Fixture::new();
    let proc = f.h.root.path().join("rates-proc");
    fs::create_dir(&proc).unwrap();
    add_process(&proc, 10, 1, 1, &["gc", "supervisor", "run"], Some(""));
    for (pid, verb) in [
        (11, "list"),
        (12, "show"),
        (13, "update"),
        (14, "close"),
        (15, "sql"),
    ] {
        add_process(&proc, pid, 10, pid, &["bd", verb], None);
    }
    let output = f.minutes(&proc.display().to_string(), "0.005", &[]);
    assert!(output.status.success(), "{output:?}");
    let text = stdout(&output);
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 4, "{text}");
    for (line, (kind, expected)) in lines.iter().zip([
        ("reads", 400.0),
        ("writes", 400.0),
        ("sql", 200.0),
        ("show-query", 200.0),
    ]) {
        let (name, value) = line.split_once(' ').unwrap();
        assert_eq!(name, format!("supervisor-bd-{kind}-per-minute"));
        let rate: f64 = value.parse().unwrap();
        assert!((rate - expected).abs() < expected * 0.15, "{text}");
    }
    assert!(f.h.calls().is_empty());
}

#[test]
fn counts_minutes_refuses_invalid_or_conflicting_options_before_calls() {
    let f = Fixture::new();
    for (minutes, extra) in [
        ("0", vec![]),
        ("NaN", vec![]),
        ("inf", vec![]),
        ("-1", vec![]),
        ("0.001", vec!["--ticks", "1"]),
        ("0.001", vec!["--hook"]),
    ] {
        let output = f.minutes(&recorded_proc(), minutes, &extra);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
    }
    assert!(f.h.calls().is_empty());
}

#[test]
fn counts_minutes_requires_a_readable_matching_supervisor() {
    let f = Fixture::new();
    let proc = f.h.root.path().join("missing-proc");
    fs::create_dir(&proc).unwrap();
    let run = || f.minutes(&proc.display().to_string(), "0.001", &[]);
    assert_eq!(run().status.code(), Some(1));
    add_process(
        &proc,
        10,
        1,
        1,
        &["gc", "supervisor", "run"],
        Some("GC_HOME=/other"),
    );
    assert_eq!(run().status.code(), Some(1));
    fs::remove_file(proc.join("10/environ")).unwrap();
    let output = run();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(!stdout(&output).contains("supervisor-bd"));
    assert!(f.h.calls().is_empty());
}

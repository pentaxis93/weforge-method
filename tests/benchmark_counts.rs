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

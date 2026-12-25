//! `gc weforge-method escalate` sends a proposal from outside a session, for
//! the lifecycle's drill. Each scenario runs through the launcher
//! `commands/escalate/run.sh`, which finds the program by name, with the built
//! binaries' directory on `PATH`; the scenarios that send use a real embedded
//! store, the real `curl` and a stub Healthchecks endpoint.

mod support;

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use support::{RealCity, StubEndpoint};
use tempfile::TempDir;
use weforge_method::channel::store::Store;
use weforge_method::clock::Utc;

const SECRET: &str = "s3cr3t-ping-key";
const PING: &str = "WEFORGE_CHANNEL_ESCALATION_PING";
const NOW: &str = "2026-11-07T18:00:00Z";

fn launcher() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/escalate/run.sh")
}

/// A caller of the launcher: where it runs, with what environment.
struct Caller {
    dir: TempDir,
    env: HashMap<String, String>,
}

impl Caller {
    /// A caller with the built binaries on `PATH` and nothing else of the
    /// command's environment: no city, no ping file, no clock.
    fn bare() -> Caller {
        let dir = TempDir::new().unwrap();
        let built = Path::new(env!("CARGO_BIN_EXE_weforge-channel"))
            .parent()
            .unwrap()
            .display()
            .to_string();
        let rest = std::env::var("PATH").unwrap_or_default();
        let mut env = HashMap::from([
            ("PATH".to_string(), format!("{built}:{rest}")),
            ("HOME".to_string(), dir.path().display().to_string()),
            ("BEADS_ACTOR".to_string(), "channel-command-test".into()),
        ]);
        if let Ok(tmpdir) = std::env::var("TMPDIR") {
            env.insert("TMPDIR".into(), tmpdir);
        }
        Caller { dir, env }
    }

    fn with(mut self, key: &str, value: impl Into<String>) -> Caller {
        self.env.insert(key.into(), value.into());
        self
    }

    fn run(&self, args: &[&str]) -> Output {
        let output = Command::new("sh")
            .arg(launcher())
            .args(args)
            .current_dir(self.dir.path())
            .env_clear()
            .envs(&self.env)
            .output()
            .unwrap();
        // The ping URL is a secret: never on either stream.
        for stream in [&output.stdout, &output.stderr] {
            assert!(
                !String::from_utf8_lossy(stream).contains(SECRET),
                "the secret is shown: {}",
                String::from_utf8_lossy(stream)
            );
        }
        output
    }
}

fn stdout(output: &Output) -> Vec<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The fields of a valid proposal.
fn proposal() -> Vec<&'static str> {
    vec![
        "--slug",
        "mayor-channel",
        "--position",
        "The drill of the lifecycle.",
        "--proposal",
        "Run the drill.\nIt proves the carrier.",
        "--option",
        "Run the drill: proves the carrier end to end",
        "--option",
        "Skip it: proves nothing: and costs nothing",
        "--reason",
        "The drill is the proof.",
    ]
}

fn plus<'a>(base: &[&'a str], more: &[&'a str]) -> Vec<&'a str> {
    base.iter().chain(more).copied().collect()
}

/// The proposal without the field `name` (and its value).
fn without<'a>(args: &[&'a str], name: &str) -> Vec<&'a str> {
    let mut kept = Vec::new();
    let mut skip = false;
    for arg in args {
        if *arg == name {
            skip = true;
        } else if skip {
            skip = false;
        } else {
            kept.push(*arg);
        }
    }
    kept
}

// The launcher and its help.

#[test]
fn the_launcher_runs_the_program_by_name() {
    let path = launcher();
    let mode = fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "#!/bin/sh\nexec weforge-channel escalate \"$@\"\n"
    );
}

/// What the program's help and the command's help.md both say.
const HELP_SAYS: &[&str] = &[
    "lifecycle's drill",
    "a hand sends nothing to the operator",
    "gc weforge-method escalate",
    "escalation_ping",
    "weforge.toml",
    "recorded",
    "--deadline-minutes",
    "24-hour floor",
    "operator's decision",
    "--slug",
    "--position",
    "--proposal",
    "--option",
    "--reason",
    "--deadline-hours",
    "--deadline-reason",
    "--waits",
    "--city",
    "GC_CITY",
    "bead:",
    "deadline:",
    "delivery:",
    "never printed",
    "WEFORGE_NOW",
    "tests",
];

#[test]
fn the_programs_help_says_what_the_command_is_for_and_how_it_ends() {
    let output = Caller::bare().run(&["--help"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let help = String::from_utf8_lossy(&output.stdout).into_owned();
    for phrase in HELP_SAYS {
        assert!(help.contains(phrase), "{phrase:?} is missing from\n{help}");
    }
    for code in ["0 ", "1 ", "2 "] {
        assert!(help.contains(code), "exit code {code:?}");
    }
}

#[test]
fn the_commands_help_md_says_the_same() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/escalate/help.md");
    let help = fs::read_to_string(&path).expect("commands/escalate/help.md");
    assert!(
        help.starts_with("# "),
        "a title line, as hand's help.md has"
    );
    for phrase in HELP_SAYS {
        assert!(help.contains(phrase), "{phrase:?} is missing from help.md");
    }
}

// Refusals that come before the store and the ping file: no city needed.

#[test]
fn arguments_that_break_a_rule_exit_2_naming_the_field() {
    let caller = Caller::bare().with(PING, "/nonexistent/ping");
    // A city that sets the deadline's line, which some rules are held by.
    let city = caller.dir.path().display().to_string();
    fs::write(
        caller.dir.path().join("weforge.toml"),
        "[autonomy]\nproposal_deadline = \"72h\"\n",
    )
    .unwrap();
    let caller = caller.with("GC_CITY", city);
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (
            plus(
                &without(&proposal(), "--option"),
                &["--option", "Only: one"],
            ),
            "options",
        ),
        (without(&proposal(), "--reason"), "reason"),
        (
            plus(&proposal(), &["--deadline-hours", "12"]),
            "deadline_hours",
        ),
        (
            plus(
                &proposal(),
                &["--deadline-hours", "73", "--deadline-reason", "x"],
            ),
            "deadline_hours",
        ),
        (
            plus(&proposal(), &["--deadline-hours", "48"]),
            "deadline_reason",
        ),
        (
            plus(&proposal(), &["--deadline-minutes", "60"]),
            "deadline_reason",
        ),
        (
            plus(
                &proposal(),
                &["--deadline-minutes", "0", "--deadline-reason", "x"],
            ),
            "deadline_minutes",
        ),
        (
            plus(
                &proposal(),
                &["--deadline-minutes", "-5", "--deadline-reason", "x"],
            ),
            "deadline_minutes",
        ),
        (
            plus(
                &proposal(),
                &[
                    "--deadline-minutes",
                    "60",
                    "--deadline-hours",
                    "48",
                    "--deadline-reason",
                    "x",
                ],
            ),
            "deadline_minutes",
        ),
        (
            plus(&proposal(), &["--waits", "--deadline-hours", "48"]),
            "deadline_hours",
        ),
        (
            plus(&without(&proposal(), "--slug"), &["--slug", "a/b"]),
            "slug",
        ),
        (
            plus(
                &without(&proposal(), "--option"),
                &["--option", "no separator here", "--option", "B: ok"],
            ),
            "option",
        ),
    ];
    for (args, field) in cases {
        let output = caller.run(&args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains(field),
            "{field} in {}",
            stderr(&output)
        );
        assert!(stdout(&output).is_empty(), "{args:?}");
    }
}

#[test]
fn a_missing_required_flag_exits_2() {
    let caller = Caller::bare()
        .with("GC_CITY", "/nonexistent/city")
        .with(PING, "/nonexistent/ping");
    for flag in ["--slug", "--position", "--proposal"] {
        let output = caller.run(&without(&proposal(), flag));
        assert_eq!(output.status.code(), Some(2), "{flag}");
        assert!(
            stderr(&output).contains(flag),
            "{flag}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn no_city_exits_2() {
    let caller = Caller::bare().with(PING, "/nonexistent/ping");
    let output = caller.run(&proposal());
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("GC_CITY"), "{}", stderr(&output));
    assert!(stderr(&output).contains("--city"), "{}", stderr(&output));
    // An empty GC_CITY is none.
    let output = caller.with("GC_CITY", "").run(&proposal());
    assert_eq!(output.status.code(), Some(2));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_no_ping_file_a_proposal_is_recorded_and_nothing_pings() {
    let city = RealCity::new();
    let caller = Caller::bare()
        .with("GC_CITY", city.path.display().to_string())
        .with(PING, "")
        .with("WEFORGE_NOW", NOW);
    let output = caller.run(&proposal());
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    assert_eq!(
        lines[1],
        "deadline: none (this city sets no proposal_deadline; the proposal waits for the operator)"
    );
    assert_eq!(lines[2], "delivery: recorded");
}

#[test]
fn an_invalid_proposal_is_refused_before_the_ping_variable_is_asked_for() {
    let caller = Caller::bare().with("GC_CITY", "/nonexistent/city");
    let output = caller.run(&without(&proposal(), "--reason"));
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn a_ping_file_that_is_missing_or_empty_exits_1_naming_the_path() {
    let dir = TempDir::new().unwrap();
    let missing = dir.path().join("absent");
    let caller = Caller::bare()
        .with("GC_CITY", "/nonexistent/city")
        .with(PING, missing.display().to_string());
    let output = caller.run(&proposal());
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains(&missing.display().to_string()));

    let empty = dir.path().join("empty");
    fs::write(&empty, "").unwrap();
    let output = caller
        .with(PING, empty.display().to_string())
        .run(&proposal());
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains(&empty.display().to_string()));
}

#[test]
fn an_unparsable_weforge_now_exits_1() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("ping");
    fs::write(&file, format!("http://127.0.0.1:9/ping/{SECRET}\n")).unwrap();
    let caller = Caller::bare()
        .with("GC_CITY", "/nonexistent/city")
        .with(PING, file.display().to_string())
        .with("WEFORGE_NOW", "yesterday");
    let output = caller.run(&proposal());
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("WEFORGE_NOW"),
        "{}",
        stderr(&output)
    );
}

// Sends: a real store, the real curl and a stub endpoint.

struct Sending {
    caller: Caller,
    city: RealCity,
    stub: StubEndpoint,
    _dir: TempDir,
}

impl Sending {
    fn new() -> Sending {
        let city = RealCity::new();
        fs::write(
            city.path.join("weforge.toml"),
            "[autonomy]\nproposal_deadline = \"72h\"\n",
        )
        .unwrap();
        let stub = StubEndpoint::new();
        let dir = TempDir::new().unwrap();
        let ping_file = stub.ping_file(dir.path(), SECRET);
        let caller = Caller::bare()
            .with("GC_CITY", city.path.display().to_string())
            .with(PING, ping_file.display().to_string())
            .with("WEFORGE_NOW", NOW);
        Sending {
            caller,
            city,
            stub,
            _dir: dir,
        }
    }

    fn store(&self) -> Store {
        let env: HashMap<OsString, OsString> = self
            .caller
            .env
            .iter()
            .map(|(key, value)| (OsString::from(key), OsString::from(value)))
            .collect();
        Store::new(&self.city.path, &env)
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_full_proposal_prints_the_three_lines_and_delivers() {
    let sending = Sending::new();

    let output = sending.caller.run(&proposal());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let beads = sending.store().open_escalations().unwrap();
    assert_eq!(beads.len(), 1);
    assert_eq!(
        stdout(&output),
        [
            format!("bead: {}", beads[0].id),
            "deadline: 2026-11-10T18:00:00Z".to_string(),
            "delivery: delivered".to_string(),
        ]
    );
    assert_eq!(beads[0].title, "Proposal: mayor-channel: Run the drill.");
    assert!(beads[0].labels.contains(&"escalation".to_string()));
    assert!(beads[0].labels.contains(&"mayor-channel".to_string()));
    // The option's trade-off keeps its own ': '; only the first splits.
    assert!(!beads[0].description.contains("Skip it (proposed)"));
    assert!(
        beads[0]
            .description
            .contains("Skip it: proves nothing: and costs nothing")
    );
    assert!(beads[0].description.contains("Run the drill (proposed)"));
    let requests = sending.stub.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].path, format!("/ping/{SECRET}/fail"));
    assert_eq!(requests[1].body, beads[0].description);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_city_flag_stands_in_for_gc_city() {
    let mut sending = Sending::new();
    sending.caller.env.remove("GC_CITY");
    let city = sending.city.path.display().to_string();

    let output = sending.caller.run(&plus(&proposal(), &["--city", &city]));

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(sending.store().open_escalations().unwrap().len(), 1);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn minutes_with_a_reason_give_a_deadline_one_hour_on() {
    let sending = Sending::new();

    let output = sending.caller.run(&plus(
        &proposal(),
        &[
            "--deadline-minutes",
            "60",
            "--deadline-reason",
            "the lifecycle drill",
        ],
    ));

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output)[1], "deadline: 2026-11-07T19:00:00Z");
    let bead = &sending.store().open_escalations().unwrap()[0];
    assert!(bead.description.contains("the lifecycle drill"));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn hours_with_a_reason_give_that_deadline() {
    let sending = Sending::new();
    let output = sending.caller.run(&plus(
        &proposal(),
        &[
            "--deadline-hours",
            "48",
            "--deadline-reason",
            "it blocks 1b",
        ],
    ));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output)[1], "deadline: 2026-11-09T18:00:00Z");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_refused_proposal_creates_nothing_and_pings_nothing() {
    let sending = Sending::new();
    for args in [
        plus(&without(&proposal(), "--reason"), &[]),
        plus(
            &proposal(),
            &["--deadline-hours", "12", "--deadline-reason", "x"],
        ),
        plus(&proposal(), &["--deadline-minutes", "60"]),
    ] {
        let output = sending.caller.run(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
    }
    assert!(sending.store().open_escalations().unwrap().is_empty());
    assert!(sending.stub.requests().is_empty());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_that_waits_prints_no_deadline() {
    let sending = Sending::new();

    let output = sending.caller.run(&[
        "--slug",
        "mayor-channel",
        "--position",
        "The deploy waits.",
        "--proposal",
        "Restart the host after the deploy.",
        "--waits",
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    assert_eq!(lines.len(), 3);
    assert!(lines[0].starts_with("bead: "));
    assert_eq!(lines[1], "deadline: none");
    assert_eq!(lines[2], "delivery: delivered");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_ping_that_fails_is_queued_and_still_exits_0() {
    let sending = Sending::new();
    sending.stub.answer_always(404);

    let output = sending.caller.run(&proposal());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output)[2], "delivery: queued");
    assert_eq!(sending.store().open_escalations().unwrap().len(), 1);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_same_proposal_again_prints_the_same_bead_and_pings_nothing_more() {
    let sending = Sending::new();
    let first = sending.caller.run(&proposal());
    let again = sending.caller.run(&proposal());
    assert_eq!(stdout(&first), stdout(&again));
    assert_eq!(sending.stub.requests().len(), 2);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_city_that_is_not_a_store_exits_1() {
    let sending = Sending::new();
    let empty = TempDir::new().unwrap();
    let caller = Caller::bare()
        .with("GC_CITY", empty.path().display().to_string())
        .with(PING, sending.caller.env[PING].clone());
    let output = caller.run(&proposal());
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stdout(&output).is_empty());
}

#[test]
fn the_settings_file_alone_names_the_ping_file() {
    let city = TempDir::new().unwrap();
    let missing = city.path().join("named-by-the-file");
    fs::write(
        city.path().join("weforge.toml"),
        format!("[channel]\nescalation_ping = \"{}\"\n", missing.display()),
    )
    .unwrap();
    let output = Caller::bare()
        .with("GC_CITY", city.path().display().to_string())
        .run(&proposal());
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains(&missing.display().to_string()),
        "{}",
        stderr(&output)
    );
}

#[test]
fn the_help_names_no_path_of_a_machine() {
    let help =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/escalate/help.md"))
            .unwrap();
    assert!(help.contains("escalation_ping"), "{help}");
    assert!(!help.contains("/run/"), "{help}");
    let output = Caller::bare().run(&["--help"]);
    assert!(!stdout(&output).join("\n").contains("/run/"));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_repeat_asking_more_than_a_line_set_since_exits_2_and_writes_nothing() {
    let sending = Sending::new();
    let line = sending.city.path.join("weforge.toml");
    fs::remove_file(&line).unwrap();
    let args = plus(&proposal(), &["--deadline-hours", "48"]);
    let first = sending.caller.run(&args);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    let before = sending.store().open_escalations().unwrap();
    assert_eq!(before.len(), 1);
    let pings = sending.stub.requests().len();
    fs::write(&line, "[autonomy]\nproposal_deadline = \"24h\"\n").unwrap();

    let again = sending.caller.run(&args);

    assert_eq!(again.status.code(), Some(2), "{}", stderr(&again));
    assert!(
        stderr(&again).contains("deadline_hours"),
        "{}",
        stderr(&again)
    );
    assert_eq!(sending.store().open_escalations().unwrap(), before);
    assert_eq!(sending.stub.requests().len(), pings);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn without_the_line_a_deadline_asked_for_is_dropped_and_refuses_nothing() {
    for asked in [
        &["--deadline-hours", "12"][..],
        &["--deadline-minutes", "0"][..],
        &["--deadline-hours", "48", "--deadline-minutes", "5"][..],
        &["--waits", "--deadline-hours", "72"][..],
    ] {
        let city = RealCity::new();
        let caller = Caller::bare()
            .with("GC_CITY", city.path.display().to_string())
            .with("WEFORGE_NOW", NOW);
        let output = caller.run(&plus(&proposal(), asked));
        assert_eq!(
            output.status.code(),
            Some(0),
            "{asked:?}: {}",
            stderr(&output)
        );
        assert!(
            stdout(&output)[1].contains("no proposal_deadline"),
            "{asked:?}"
        );
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_item_flags_are_recorded_and_the_lapse_is_the_due_date() {
    let sending = Sending::new();

    let output = sending.caller.run(&plus(
        &proposal(),
        &[
            "--needs",
            "word",
            "--takes-minutes",
            "5",
            "--cause",
            "decision",
            "--lapses-at",
            "2026-11-20T09:30:00Z",
            "--send-back",
            "The code: the city cannot read your phone.",
        ],
    ));

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output).len(), 3, "the receipt keeps its shape");
    let bead = &sending.store().open_escalations().unwrap()[0];
    assert_eq!(
        bead.due_at,
        Some(Ok(Utc::parse("2026-11-20T09:30:00Z").unwrap()))
    );
    let record: serde_json::Value =
        serde_json::from_str(&bead.meta_text("weforge.escalation.proposal").unwrap()).unwrap();
    assert_eq!(record["needs"], "word");
    assert_eq!(record["takes_minutes"], 5);
    assert_eq!(record["cause"], "decision");
    assert_eq!(record["lapses_at"], "2026-11-20T09:30:00Z");
    assert_eq!(
        record["send_back"],
        "The code: the city cannot read your phone."
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn an_ask_that_names_a_relative_day_exits_2_and_creates_nothing() {
    let sending = Sending::new();
    let mut args = without(&proposal(), "--proposal");
    args.extend(["--proposal", "Run the drill tonight."]);

    let output = sending.caller.run(&args);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("proposal"), "{}", stderr(&output));
    assert!(stderr(&output).contains("UTC date"), "{}", stderr(&output));
    assert!(sending.store().open_escalations().unwrap().is_empty());
    assert!(sending.stub.requests().is_empty());
}

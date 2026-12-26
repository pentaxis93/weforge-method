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

use support::{RealCity, StubEndpoint, stand_in};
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
        self.run_launcher(&launcher(), args)
    }

    fn run_launcher(&self, launcher: &Path, args: &[&str]) -> Output {
        let output = Command::new("sh")
            .arg(launcher)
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
    "--needs",
    "--takes-minutes",
    "--cause",
    "--lapses-at",
    "--send-back",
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

// The reading of what was asked of the operator. Its cases give the program a
// `bd` that answers the rows they write, since a real store dates a bead at its
// making. The clock is 2026-11-07T18:00:00Z: with seven days, the window starts
// at 10-31T18:00:00Z and the one before it at 10-24T18:00:00Z.

/// A time inside the window, and one inside the window before it.
const IN_WINDOW: &str = "2026-11-05T12:00:00Z";
const BEFORE: &str = "2026-10-28T12:00:00Z";

/// The record of a proposal that asks for a word, with `fields` set over it.
fn record(fields: serde_json::Value) -> serde_json::Value {
    let mut record = serde_json::json!({
        "slug": "mayor-channel",
        "position": "Part 1a is built.",
        "proposal": "Merge part 1a.",
        "options": [],
        "reason": null,
        "window": "None",
        "deadline_reason": null,
        "waits": false,
    });
    for (key, value) in fields.as_object().unwrap() {
        record[key] = value.clone();
    }
    record
}

/// An open escalation as `bd list --json` gives it, made at `created`, with the
/// record `fields` sets.
fn made(created: &str, fields: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": "wf-a",
        "title": "[mayor-channel] Merge part 1a.",
        "status": "open",
        "labels": ["escalation", "mayor-channel"],
        "created_at": created,
        "metadata": { "weforge.escalation.proposal": record(fields).to_string() },
    })
}

/// `row` with each metadata value of `stamps` added.
fn stamped(mut row: serde_json::Value, stamps: &[(&str, &str)]) -> serde_json::Value {
    for (key, value) in stamps {
        row["metadata"][format!("weforge.escalation.{key}")] = (*value).into();
    }
    row
}

/// `row`, closed at `closed`.
fn closed(mut row: serde_json::Value, closed: &str) -> serde_json::Value {
    row["status"] = "closed".into();
    row["closed_at"] = closed.into();
    row
}

fn asked_launcher() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/asked/run.sh")
}

/// A city whose `bd` answers `rows` and logs what it is asked.
struct Reading {
    caller: Caller,
}

impl Reading {
    fn of(rows: Vec<serde_json::Value>) -> Reading {
        let caller = Caller::bare();
        let dir = caller.dir.path().to_path_buf();
        let answer = dir.join("rows.json");
        fs::write(&answer, serde_json::Value::from(rows).to_string()).unwrap();
        fs::create_dir(dir.join("bin")).unwrap();
        stand_in(
            &dir.join("bin/bd"),
            &format!(
                "echo \"$@\" >> '{}'\ncat '{}'\n",
                dir.join("calls").display(),
                answer.display()
            ),
        );
        let path = format!("{}:{}", dir.join("bin").display(), caller.env["PATH"]);
        let caller = caller
            .with("PATH", path)
            .with("GC_CITY", dir.display().to_string())
            .with("WEFORGE_NOW", NOW);
        Reading { caller }
    }

    fn run(&self, args: &[&str]) -> Output {
        self.caller.run_launcher(&asked_launcher(), args)
    }

    /// The report, each line with its runs of spaces made one.
    fn report(&self, args: &[&str]) -> Vec<String> {
        let output = self.run(args);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        stdout(&output)
            .iter()
            .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect()
    }

    /// What `bd` was asked, a call a line.
    fn calls(&self) -> String {
        fs::read_to_string(self.caller.dir.path().join("calls")).unwrap_or_default()
    }
}

/// The line of `report` that starts with `label`.
fn line<'a>(report: &'a [String], label: &str) -> &'a str {
    report
        .iter()
        .find(|line| line.starts_with(label))
        .unwrap_or_else(|| panic!("no {label:?} line in {report:#?}"))
}

#[test]
fn asked_counts_what_was_put_in_each_of_two_adjacent_windows() {
    let hand = serde_json::json!({"needs": "hand", "waits": true});
    let none = serde_json::json!({});
    let reading = Reading::of(vec![
        made("2026-11-07T18:00:00Z", none.clone()),
        made("2026-11-07T17:59:59Z", hand),
        made(IN_WINDOW, serde_json::json!({"waits": true})),
        made(
            "2026-10-31T18:00:00Z",
            serde_json::json!({"needs": "word", "waits": true}),
        ),
        made("2026-10-31T17:59:59Z", none.clone()),
        made("2026-10-24T18:00:00Z", none.clone()),
        made("2026-10-24T17:59:59Z", none),
    ]);

    let report = reading.report(&[]);

    assert_eq!(
        line(&report, "Put "),
        "Put 3 (2) · a word 1 (2) · your hand 2 (0)"
    );
    // It reads the store, every row of it, and writes nothing to it.
    let calls = reading.calls();
    assert_eq!(calls, "list --label escalation --all -n 0 --json\n");
}

#[test]
fn asked_counts_each_record_and_says_what_is_not_stated() {
    let sent = [("sent_at", IN_WINDOW)];
    let mut unreadable = made(IN_WINDOW, serde_json::json!({}));
    unreadable["metadata"]["weforge.escalation.proposal"] = "not a record".into();
    let reading = Reading::of(vec![
        stamped(
            made(
                IN_WINDOW,
                serde_json::json!({
                    "needs": "hand",
                    "waits": true,
                    "takes_minutes": 5,
                    "cause": "workstation-deploy",
                    "lapses_at": "2026-11-06T11:59:59Z",
                    "send_back": "The code.",
                }),
            ),
            &sent,
        ),
        // A lapse a whole day after the send is not inside a day of it.
        stamped(
            made(
                IN_WINDOW,
                serde_json::json!({
                    "takes_minutes": 10,
                    "cause": "sign-in-or-key",
                    "position": "It runs tonight.",
                    "lapses_at": "2026-11-06T12:00:00Z",
                }),
            ),
            &sent,
        ),
        made(
            IN_WINDOW,
            serde_json::json!({
                "cause": "decision",
                "options": [{"label": "Wait", "tradeoff": "Nothing moves until tomorrow."}],
            }),
        ),
        made(IN_WINDOW, serde_json::json!({})),
        unreadable,
        made(
            IN_WINDOW,
            serde_json::json!({"cause": "workstation-deploy"}),
        ),
        made(
            BEFORE,
            serde_json::json!({"takes_minutes": 40, "cause": "workstation-deploy"}),
        ),
    ]);

    let report = reading.report(&[]);

    for expected in [
        "Put 6 (1) · a word 4 (1) · your hand 1 (0) · not stated 1 (0)",
        "Minutes about 15, the city's estimate (40) · not stated 4 (0)",
        "Sent back 1 (0) · not stated 5 (1)",
        "Day words 2 (0) · not stated 1 (0)",
        "Lapsing 1 inside a day (0) · not stated 4 (1)",
        "Causes workstation-deploy 2 (1) · decision 1 (0) · sign-in-or-key 1 (0) · not stated 2 (0)",
    ] {
        let label = &expected[..expected.find(' ').unwrap()];
        assert_eq!(line(&report, label), expected);
    }
}

#[test]
fn asked_counts_the_rings_of_the_carrier_apart_from_the_conversation() {
    let delivered = |by: &str| {
        stamped(
            made(IN_WINDOW, serde_json::json!({})),
            &[("pinged_at", IN_WINDOW), ("delivered_by", by)],
        )
    };
    let reminded = |row| stamped(row, &[("reminded_at", IN_WINDOW)]);
    let reading = Reading::of(vec![
        delivered("escalate"),
        // A stamp from before the deliverer was recorded is the carrier's.
        stamped(
            made(IN_WINDOW, serde_json::json!({})),
            &[("pinged_at", IN_WINDOW)],
        ),
        reminded(delivered("watchdog")),
        delivered("conversation"),
        reminded(delivered("conversation")),
        // Recorded and sent to no one, and mailed to the liaison alone.
        made(IN_WINDOW, serde_json::json!({})),
        stamped(
            made(IN_WINDOW, serde_json::json!({})),
            &[("liaison_mailed_at", IN_WINDOW)],
        ),
        reminded(stamped(
            made(BEFORE, serde_json::json!({})),
            &[("pinged_at", BEFORE), ("delivered_by", "liaison")],
        )),
    ]);

    assert_eq!(
        line(&reading.report(&[]), "Rings "),
        "Rings at least 5 (2) · in conversation 2 (0)"
    );
}

#[test]
fn asked_says_what_is_open_now_and_how_long_the_closed_were_waited_for() {
    let item = |created: &str| made(created, serde_json::json!({}));
    let mut rows: Vec<serde_json::Value> = (1..=10)
        .map(|hours| {
            closed(
                item("2026-11-01T00:00:00Z"),
                &format!("2026-11-01T{hours:02}:00:00Z"),
            )
        })
        .collect();
    rows.push(closed(item(BEFORE), "2026-10-28T15:00:00Z"));
    rows.push(closed(item(BEFORE), "2026-10-28T13:00:00Z"));
    // A close that says no time, or one before the making.
    rows.push(closed(item(IN_WINDOW), "soon"));
    rows.push(closed(item(IN_WINDOW), "2026-11-01T00:00:00Z"));
    // Open now, whenever it was made.
    rows.push(item("2026-10-01T18:00:00Z"));
    let mut started = item(IN_WINDOW);
    started["status"] = "in_progress".into();
    rows.push(started);
    rows.push(item("yesterday"));
    let mut undated = closed(item(IN_WINDOW), IN_WINDOW);
    undated.as_object_mut().unwrap().remove("created_at");
    rows.push(undated);

    let report = Reading::of(rows).report(&[]);

    assert_eq!(
        line(&report, "Open now "),
        "Open now 3 · the oldest 37 days · age not known for 1"
    );
    assert_eq!(
        line(&report, "City waited "),
        "City waited half within 5 h · 9 in 10 within 9 h · of 10 closed (longest 3 h · of 2 closed) · times not readable for 2 (0)"
    );
    assert_eq!(
        line(&report, "Gaps "),
        "Gaps no readable time of making: 2, in neither window"
    );
}

#[test]
fn asked_of_an_empty_store_gives_no_figure_it_does_not_have() {
    let report = Reading::of(Vec::new()).report(&[]);

    assert_eq!(
        report,
        [
            "Asked of the operator · 7 days to Sat 7 Nov, 18:00Z (the 7 before)",
            "Put 0 (0) · a word 0 (0) · your hand 0 (0)",
            "Minutes —, the city's estimate (—)",
            "Rings at least 0 (0) · in conversation 0 (0)",
            "Sent back 0 (0)",
            "Day words 0 (0)",
            "Lapsing 0 inside a day (0)",
            "Open now 0",
            "Causes —",
            "City waited — · of 0 closed (— · of 0 closed)",
        ]
    );
}

#[test]
fn asked_takes_the_windows_length_in_days_and_refuses_one_it_cannot_count() {
    let reading = Reading::of(vec![
        made("2026-11-06T18:00:00Z", serde_json::json!({})),
        made("2026-11-05T18:00:00Z", serde_json::json!({})),
        made("2026-11-05T17:59:59Z", serde_json::json!({})),
    ]);
    let report = reading.report(&["--days", "1"]);
    assert_eq!(
        report[0],
        "Asked of the operator · 1 day to Sat 7 Nov, 18:00Z (the 1 before)"
    );
    assert!(
        line(&report, "Put ").starts_with("Put 1 (1) "),
        "{report:?}"
    );

    let refused = Reading::of(Vec::new());
    // None, less than none, no number, two windows that would start before the
    // clock's first second, and seconds past what a number holds.
    for days in ["0", "-1", "a-week", "100000", "18446744073709551615"] {
        let output = refused.run(&["--days", days]);
        assert_eq!(output.status.code(), Some(2), "{days}: {}", stderr(&output));
        assert!(stderr(&output).contains("days"), "{}", stderr(&output));
    }
    assert_eq!(refused.calls(), "");
}

/// What the program's help and the command's help.md both say.
const ASKED_HELP_SAYS: &[&str] = &[
    "gc weforge-method asked",
    "--days",
    "--city",
    "GC_CITY",
    "writes nothing",
    "workstation-deploy",
    "sign-in-or-key",
    "workstation-act",
    "outside-account",
    "decision",
    "WEFORGE_NOW",
];

#[test]
fn the_asked_command_runs_the_program_and_its_two_helps_say_the_same() {
    let launcher = asked_launcher();
    let mode = fs::metadata(&launcher).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);
    assert_eq!(
        fs::read_to_string(&launcher).unwrap(),
        "#!/bin/sh\nexec weforge-channel asked \"$@\"\n"
    );

    let output = Caller::bare().run_launcher(&launcher, &["--help"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let program = String::from_utf8_lossy(&output.stdout).into_owned();
    let command = fs::read_to_string(launcher.with_file_name("help.md")).unwrap();
    assert!(command.starts_with("# "));
    for help in [&program, &command] {
        for phrase in ASKED_HELP_SAYS {
            assert!(help.contains(phrase), "{phrase:?} is missing from\n{help}");
        }
        assert!(
            !help.contains("/home/") && !help.contains("/run/"),
            "{help}"
        );
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn asked_reads_what_escalate_records_in_a_real_store() {
    let mut sending = Sending::new();
    let mut args = proposal();
    args.extend(["--takes-minutes", "3"]);
    assert_eq!(sending.caller.run(&args).status.code(), Some(0));
    let store = sending.store();
    let id = store.open_escalations().unwrap()[0].id.clone();
    sending.city.bd_as("operator", &["close", &id]);
    // A window holds its first second and not its last.
    let later = Utc::now(&HashMap::new()).unwrap().plus(60).to_string();
    sending.caller.env.insert("WEFORGE_NOW".into(), later);

    let output = sending.caller.run_launcher(&asked_launcher(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let report = String::from_utf8_lossy(&output.stdout).into_owned();
    for expected in ["Put          1 (0)", "about 3,", "of 1 closed"] {
        assert!(report.contains(expected), "{expected:?} in\n{report}");
    }
}

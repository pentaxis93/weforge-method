//! The watchdog's run: its conditions, their lines and the dead-man's ping.
//! `gc` is the test double in answers mode, answering the live shapes of
//! `session list`, `mail inbox`, `bd list`, `order list` and `order history`;
//! the check is a `StubEndpoint`, `WEFORGE_NOW` is fixed, and the city's event
//! log is a file the test writes.

mod support;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use support::{Harness, StubEndpoint, Supervisor};
use weforge_method::clock::Utc;

const NOW: &str = "2026-11-07T12:00:00Z";
/// When the Mayor's session was last active unless a test says otherwise: a
/// minute before `NOW`, so that no mail but a minute old is owed a turn.
const MAYOR_ACTIVE: &str = "2026-11-07T11:59:00Z";
const SECRET: &str = "watchdog-secret-path";

struct Outcome {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Outcome {
    fn lines(&self) -> Vec<&str> {
        self.stdout.lines().collect()
    }
}

struct Watch {
    h: Harness,
    endpoint: StubEndpoint,
    /// The city, canonical.
    city: PathBuf,
    /// The pack's own state directory in the city, where the watchdog keeps
    /// its state whatever `GC_PACK_STATE_DIR` names.
    state: PathBuf,
    /// The dead-man's file.
    ping: PathBuf,
    /// The escalation check, which these tests do not look at.
    /// Held so that the stub keeps answering.
    _carrier: StubEndpoint,
    carrier_ping: PathBuf,
    /// The supervisor's API, whose health route says whether the city is
    /// ready; it answers 200 unless a test says the city is still starting.
    supervisor: Supervisor,
    /// The file gc names for the run's outcome.
    outcome_file: PathBuf,
    answers: Map<String, Value>,
    /// When the Mayor's session was last active, where a test says so.
    mayor_active: Option<String>,
    /// When gc last delivered a nudge to the Mayor, where a test says so.
    nudge_delivered: Option<String>,
    /// Variables the run's environment holds beyond the harness's.
    env: Vec<(String, String)>,
}

impl Watch {
    fn new() -> Watch {
        let h = Harness::new();
        h.link("gc");
        h.link("bd");
        let root = h.root.path().canonicalize().unwrap();
        let city = root.join("city");
        let state = city.join(".gc/runtime/packs/weforge-method");
        fs::create_dir_all(&city).unwrap();
        fs::create_dir_all(&state).unwrap();
        let endpoint = StubEndpoint::new();
        let ping = endpoint.ping_file(&root, SECRET);
        let carrier = StubEndpoint::new();
        let carrier_dir = root.join("carrier");
        fs::create_dir_all(&carrier_dir).unwrap();
        let carrier_ping = carrier.ping_file(&carrier_dir, "escalation-secret-path");
        let supervisor = Supervisor::new(&root);
        let outcome_file = root.join("outcome.json");
        fs::write(
            city.join("weforge.toml"),
            "[autonomy]\nproposal_deadline = \"72h\"\n",
        )
        .unwrap();
        Watch {
            h,
            endpoint,
            city,
            state,
            ping,
            _carrier: carrier,
            carrier_ping,
            supervisor,
            outcome_file,
            answers: Map::new(),
            mayor_active: None,
            nudge_delivered: None,
            env: Vec::new(),
        }
    }

    /// Answer `gc --city <city> <args>` once.
    fn gc(&mut self, args: &[&str], stdout: &str, stderr: &str, code: i64) {
        let mut full = vec!["--city".to_string(), self.city.display().to_string()];
        full.extend(args.iter().map(|arg| arg.to_string()));
        let key = serde_json::to_string(&json!(["gc", full])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": stdout, "stderr": stderr, "code": code}));
    }

    fn sessions(&mut self, mayor: Option<(&str, bool)>) {
        let mut sessions = vec![json!({
            "template": "weforge-method/gc.implementation-worker",
            "alias": "worker",
            "state": "active",
            "closed": false,
        })];
        if let Some((state, closed)) = mayor {
            sessions.push(json!({
                "template": "mayor",
                "alias": "mayor",
                "state": state,
                "closed": closed,
                "last_active": self.mayor_active.as_deref().unwrap_or(MAYOR_ACTIVE),
                "last_nudge_delivered_at": self.nudge_delivered,
            }));
        }
        let listing = json!({"ok": true, "schema_version": "1", "sessions": sessions});
        self.gc(&["session", "list", "--json"], &listing.to_string(), "", 0);
    }

    /// The Mayor's unread mail, as `(from, created_at)`.
    fn inbox(&mut self, messages: &[(&str, &str)]) {
        let messages: Vec<Value> = messages
            .iter()
            .map(|(from, created_at)| {
                json!({"id": format!("mail-{created_at}"), "from": from, "subject": "s",
                    "created_at": created_at, "read": false})
            })
            .collect();
        let listing = json!({
            "ok": true,
            "schema_version": "1",
            "recipient": "mayor",
            "messages": messages,
        });
        self.gc(
            &["mail", "inbox", "mayor", "--json"],
            &listing.to_string(),
            "",
            0,
        );
    }

    fn store(&mut self, stderr: &str, code: i64) {
        self.gc(&["bd", "list", "-n", "1"], "", stderr, code);
    }

    /// The sweep's state says its last run of the core cases completed at
    /// `at`, or holds no such record. The state's other fields are the sweep's,
    /// which the watchdog does not read.
    fn sweep(&mut self, at: Option<&str>) {
        let mut state = json!({"last_seq": 40, "skips": {"next": 5}});
        if let Some(at) = at {
            state["last_complete"] = json!(at);
        }
        // Where a test has made the state's directory unwritable the sweep's
        // file is not there, as a sweep that has not yet run leaves it.
        fs::write(self.state.join("wake-sweep.json"), state.to_string()).ok();
    }

    /// What the sweep's state holds of the activity of the session `name`.
    fn sweep_saw(&mut self, name: &str, activity: Value) {
        let path = self.state.join("wake-sweep.json");
        let mut state: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        state["activity"][name] = activity;
        fs::write(path, state.to_string()).unwrap();
    }

    /// The Mayor's session was last active at `at`.
    fn mayor_active(&mut self, at: &str) {
        self.mayor_active = Some(at.to_owned());
    }

    /// Every condition holds.
    fn all_hold(&mut self) {
        self.sessions(Some(("active", false)));
        self.inbox(&[]);
        self.store("", 0);
        self.sweep(Some("2026-11-07T11:55:00Z"));
    }

    /// `bd <args> --json` once, as the store asks for it.
    fn bd(&mut self, args: &[&str], stdout: &str) {
        let mut full: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        full.push("--json".into());
        let key = serde_json::to_string(&json!(["bd", full])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": stdout, "code": 0}));
    }

    /// The arguments of the read of the open escalations.
    fn open_args() -> Vec<String> {
        [
            "list",
            "--label",
            "escalation",
            "--status",
            "open,in_progress,blocked",
            "-n",
            "0",
        ]
        .map(String::from)
        .to_vec()
    }

    /// The arguments of the read of the closed escalations of this run.
    fn closed_args(&self) -> Vec<String> {
        let since = match self.state_file().get("last_run").and_then(Value::as_str) {
            Some(last) => Utc::parse(last).unwrap().0 - 600,
            None => Utc::parse(NOW).unwrap().0 - 7 * 86_400,
        };
        let after = Utc(since - 1).to_string();
        [
            "list",
            "--label",
            "escalation",
            "--status",
            "closed",
            "--closed-after",
            &after,
            "-n",
            "0",
        ]
        .map(String::from)
        .to_vec()
    }

    /// The store lists no escalation bead, open or closed, for this run.
    fn no_escalations(&mut self) {
        let open = Watch::open_args();
        let closed = self.closed_args();
        self.bd(&open.iter().map(String::as_str).collect::<Vec<_>>(), "[]");
        self.bd(&closed.iter().map(String::as_str).collect::<Vec<_>>(), "[]");
    }

    /// `bd <args> --json` answers `stdout` after `secs` seconds, once.
    fn slow_bd(&mut self, args: &[&str], secs: u64) {
        let mut full: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        full.push("--json".into());
        let key = serde_json::to_string(&json!(["bd", full])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": "[]", "code": 0, "sleep_secs": secs}));
    }

    /// `gc --city <city> <args>` answers after `secs` seconds, once.
    fn slow_gc(&mut self, args: &[&str], secs: u64) {
        let mut full = vec!["--city".to_string(), self.city.display().to_string()];
        full.extend(args.iter().map(|arg| arg.to_string()));
        let key = serde_json::to_string(&json!(["gc", full])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": "", "code": 0, "sleep_secs": secs}));
    }

    /// Delay an already queued answer, keeping its JSON response.
    fn delay_gc_answer(&mut self, args: &[&str], secs: u64) {
        let mut full = vec!["--city".to_string(), self.city.display().to_string()];
        full.extend(args.iter().map(|arg| arg.to_string()));
        let key = serde_json::to_string(&json!(["gc", full])).unwrap();
        let answer = self.answers[&key]
            .as_array_mut()
            .unwrap()
            .last_mut()
            .unwrap();
        answer["sleep_secs"] = json!(secs);
    }

    /// The next runs find a state directory that cannot be made: the
    /// directory above it is a regular file.
    fn with_unwritable_state_directory(&mut self) {
        let packs = self.city.join(".gc/runtime/packs");
        fs::remove_dir_all(&packs).unwrap();
        fs::write(&packs, "a file").unwrap();
    }

    /// The next runs find the state directory and the sweep's record, but the
    /// watchdog's own state cannot be written: the file it stages is a
    /// directory.
    fn with_unwritable_state_file(&mut self) {
        fs::create_dir_all(self.state.join("watchdog.json.new")).unwrap();
    }

    fn run(&mut self) -> Outcome {
        self.no_escalations();
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        self.answers.clear();
        let mut env = self.h.env();
        env.insert("GC_CITY".into(), self.city.display().to_string());
        // What gc gives an order of a pack pinned by a version: a directory
        // named by the cache's hash, which each move of the pin changes.
        env.insert(
            "GC_PACK_STATE_DIR".into(),
            self.city
                .join(".gc/runtime/packs")
                .join("c".repeat(64))
                .display()
                .to_string(),
        );
        env.insert(
            "WEFORGE_WATCHDOG_CITY_PING".into(),
            self.ping.display().to_string(),
        );
        env.insert(
            "WEFORGE_CHANNEL_ESCALATION_PING".into(),
            self.carrier_ping.display().to_string(),
        );
        env.insert("WEFORGE_NOW".into(), NOW.into());
        for (name, value) in &self.env {
            env.insert(name.into(), value.into());
        }
        env.insert("GC_HOME".into(), self.supervisor.home.display().to_string());
        env.insert(
            "GC_ORDER_OUTCOME_FILE".into(),
            self.outcome_file.display().to_string(),
        );
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        env.insert("TMPDIR".into(), self.h.root.path().display().to_string());
        let output = Command::new(env!("CARGO_BIN_EXE_weforge-watchdog"))
            .current_dir(&self.city)
            .env_clear()
            .envs(&env)
            .output()
            .unwrap();
        Outcome {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// The state file's object, empty when there is none.
    fn state_file(&self) -> Map<String, Value> {
        match fs::read_to_string(self.state.join("watchdog.json")) {
            Ok(text) => serde_json::from_str(&text).unwrap(),
            Err(_) => Map::new(),
        }
    }

    /// Seed a previous failing run in `watchdog.json` so the next failing run
    /// pings `/fail`.
    fn seed_prior_failure(&self) {
        fs::write(
            self.state.join("watchdog.json"),
            json!({"last_lines": {"at": NOW, "lines": ["2. The store: failed: prior"]}})
                .to_string(),
        )
        .unwrap();
    }

    /// Stand in for `curl`, recording each ping URL sent on standard input so
    /// tests of dead-man's transitions run without `curl` on `PATH`.
    fn stub_curl(&mut self) -> PathBuf {
        let log = self.h.root.path().join("curl.log");
        support::stand_in(
            &self.h.bin.join("curl"),
            "#!/bin/sh\ncat >> \"$STUB_CURL_LOG\"\n",
        );
        self.env
            .push(("STUB_CURL_LOG".into(), log.display().to_string()));
        log
    }

    /// Whether each dead-man's ping recorded by `stub_curl` was a `/fail` ping.
    fn stub_fail_pings(log: &PathBuf) -> Vec<bool> {
        fs::read_to_string(log)
            .unwrap_or_default()
            .lines()
            .filter(|line| line.contains(SECRET))
            .map(|line| line.contains("/fail\""))
            .collect()
    }

    /// `(method, path)` of each ping received.
    fn pings(&self) -> Vec<(String, String)> {
        self.endpoint
            .requests()
            .into_iter()
            .map(|request| (request.method, request.path))
            .collect()
    }

    fn success_path() -> String {
        format!("/ping/{SECRET}")
    }

    fn fail_path() -> String {
        format!("/ping/{SECRET}/fail")
    }

    /// What the program printed and pinged, to be searched for the secret.
    fn everything(&self, outcome: &Outcome) -> String {
        let mut text = format!("{}{}", outcome.stdout, outcome.stderr);
        for request in self.endpoint.requests() {
            text.push_str(&request.body);
        }
        text
    }
}

/// The outcome the run declared, `None` where it declared none.
fn declared(watch: &Watch) -> Option<Value> {
    let text = fs::read_to_string(&watch.outcome_file).ok()?;
    Some(serde_json::from_str(&text).expect("the outcome file holds one JSON object"))
}

fn assert_held(line: &str) {
    assert!(
        line.ends_with(": held") || line.contains(": held:"),
        "not held: {line}"
    );
}

#[test]
#[ignore = "needs curl on PATH"]
fn each_run_keeps_its_printed_condition_lines_and_time() {
    let mut watch = Watch::new();
    // Diagnostics do not depend on a configured or reachable ping endpoint.
    fs::remove_file(&watch.ping).unwrap();
    watch.all_hold();
    let first = watch.run();
    let first_lines = first.lines();
    assert_eq!(first_lines.len(), 5);
    first_lines.iter().for_each(|line| assert_held(line));
    assert_eq!(
        watch.state_file().get("last_lines"),
        Some(&json!({"at": NOW, "lines": first_lines}))
    );

    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("dolt server unreachable", 1);
    watch.sweep(Some("2026-11-07T11:55:00Z"));
    let second = watch.run();
    assert!(second.lines()[1].contains("dolt server unreachable"));
    let state = watch.state_file();
    assert_eq!(
        state.get("last_lines"),
        Some(&json!({"at": NOW, "lines": second.lines()}))
    );
    assert_eq!(state.get("last_run"), Some(&json!(NOW)));
    assert!(!json!(state).to_string().contains(SECRET));
}

#[test]
fn condition_lines_are_kept_even_when_the_ping_cannot_be_sent() {
    let mut watch = Watch::new();
    fs::remove_file(&watch.ping).unwrap();
    asleep_and_well(&mut watch);
    let outcome = watch.run();
    assert_eq!(outcome.code, 1);
    assert!(outcome.lines()[0].contains("failed: the Mayor's session is asleep"));
    let state = watch.state_file();
    assert_eq!(
        state.get("last_lines"),
        Some(&json!({"at": NOW, "lines": outcome.lines()}))
    );
    assert_eq!(
        state.get("last_failure"),
        Some(&json!({"at": NOW, "lines": outcome.lines()}))
    );
}

#[test]
fn a_failed_run_keeps_its_cause_across_a_later_passing_run() {
    let mut watch = Watch::new();
    unset(&mut watch, "WEFORGE_WATCHDOG_CITY_PING");
    unset(&mut watch, "WEFORGE_CHANNEL_ESCALATION_PING");

    // Run 1: a store probe fails.
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("dolt server unreachable", 1);
    watch.sweep(Some("2026-11-07T11:55:00Z"));
    let failed = watch.run();
    assert_eq!(failed.code, 0, "{}", failed.stderr);
    assert!(failed.lines()[1].contains("dolt server unreachable"));
    assert_eq!(
        watch.state_file().get("last_failure"),
        Some(&json!({"at": NOW, "lines": failed.lines()}))
    );

    // Run 2: five minutes later every condition holds. `last_lines` moves on,
    // while `last_failure` keeps the failing run's time and lines.
    let later = "2026-11-07T12:05:00Z";
    watch.env.push(("WEFORGE_NOW".into(), later.into()));
    watch.all_hold();
    let passed = watch.run();
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    passed.lines().iter().for_each(|line| assert_held(line));
    let state = watch.state_file();
    assert_eq!(
        state.get("last_lines"),
        Some(&json!({"at": later, "lines": passed.lines()}))
    );
    assert_eq!(
        state.get("last_failure"),
        Some(&json!({"at": NOW, "lines": failed.lines()}))
    );
    assert!(!json!(state).to_string().contains(SECRET));
}

#[test]
fn a_first_failure_pings_success_two_in_a_row_fail_and_unsaved_state_fails_at_once() {
    let mut watch = Watch::new();
    let log = watch.stub_curl();

    // Run 1: a first failure prints and keeps its cause without pinging /fail.
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("dolt server unreachable", 1);
    watch.sweep(Some("2026-11-07T11:55:00Z"));
    let first = watch.run();
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert!(first.lines()[1].ends_with("failed: dolt server unreachable"));
    assert_eq!(Watch::stub_fail_pings(&log), vec![false]);
    assert_eq!(
        watch.state_file().get("last_failure"),
        Some(&json!({"at": NOW, "lines": first.lines()}))
    );

    // Run 2: all hold. The streak resets and the earlier cause stays kept.
    watch.all_hold();
    let second = watch.run();
    assert_eq!(second.code, 0, "{}", second.stderr);
    assert_eq!(Watch::stub_fail_pings(&log), vec![false, false]);
    assert_eq!(
        watch.state_file().get("last_failure"),
        Some(&json!({"at": NOW, "lines": first.lines()}))
    );

    // Run 3: any failure after a pass starts again and pings success.
    watch.all_hold();
    watch.sweep(Some("2026-11-07T10:59:00Z"));
    let third = watch.run();
    assert_eq!(third.code, 0, "{}", third.stderr);
    assert!(third.lines()[3].contains("failed: the sweep has completed no run"));
    assert_eq!(Watch::stub_fail_pings(&log), vec![false, false, false]);

    // Run 4: a second failing run in a row pings /fail.
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("dolt server unreachable", 1);
    watch.sweep(Some("2026-11-07T11:55:00Z"));
    let fourth = watch.run();
    assert_eq!(fourth.code, 0, "{}", fourth.stderr);
    assert_eq!(
        Watch::stub_fail_pings(&log),
        vec![false, false, false, true]
    );

    // A held run whose state cannot be saved pings /fail at once.
    let mut watch = Watch::new();
    let log = watch.stub_curl();
    watch.all_hold();
    watch.with_unwritable_state_file();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    outcome.lines().iter().for_each(|line| assert_held(line));
    assert_eq!(Watch::stub_fail_pings(&log), vec![true]);

    // A failing run whose state cannot be saved pings /fail at once too.
    let mut watch = Watch::new();
    let log = watch.stub_curl();
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("dolt server unreachable", 1);
    watch.sweep(Some("2026-11-07T11:55:00Z"));
    watch.with_unwritable_state_file();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_eq!(Watch::stub_fail_pings(&log), vec![true]);
}

#[test]
#[ignore = "needs curl on PATH and waits 30 seconds for the gc read"]
fn a_gc_read_answering_after_30_seconds_holds_its_condition() {
    let mut watch = Watch::new();
    watch.all_hold();
    watch.delay_gc_answer(&["session", "list", "--json"], 30);
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_held(outcome.lines()[0]);
    assert_eq!(watch.pings(), vec![("POST".into(), Watch::success_path())]);
}

#[test]
#[ignore = "needs curl on PATH and waits for the 45-second gc read bound"]
fn a_gc_read_answering_after_50_seconds_fails_with_the_45_second_bound() {
    let mut watch = Watch::new();
    watch.seed_prior_failure();
    watch.all_hold();
    watch.delay_gc_answer(&["session", "list", "--json"], 50);
    let started = Instant::now();
    let outcome = watch.run();
    let took = started.elapsed();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert!(
        outcome.lines()[0].contains("failed: `gc session list --json`: timed out after 45s"),
        "{:?}",
        outcome.lines()
    );
    assert!(took < Duration::from_secs(50), "the run took {took:?}");
    let requests = watch.endpoint.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, Watch::fail_path());
    assert!(requests[0].body.contains("timed out after 45s"));
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_city_not_yet_ready_ends_skipped() {
    let mut watch = Watch::new();
    // The supervisor answers, and has no such city yet: it is starting.
    watch.supervisor.starting();
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    let declared = declared(&watch).expect("a skipped run declares its outcome");
    assert_eq!(declared["outcome"], "skipped", "{declared}");
    assert!(
        declared["reason"]
            .as_str()
            .is_some_and(|why| !why.is_empty()),
        "{declared}"
    );
    assert_eq!(declared["scopes"], json!([]));
    // It asked the supervisor whether the city is ready, and asked nothing
    // else: no gc call, no ping, no state.
    assert_eq!(watch.supervisor.asked(), vec![Supervisor::health("city")]);
    assert_eq!(watch.h.calls(), Vec::<Value>::new());
    assert_eq!(watch.pings(), vec![]);
    assert!(watch.state_file().is_empty());
}

#[test]
#[ignore = "needs curl on PATH"]
fn no_answer_is_not_a_city_starting() {
    let mut watch = Watch::new();
    // The supervisor is not there at all, which is not a city that is starting.
    watch.supervisor.gone();
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_eq!(outcome.lines().len(), 5, "{:?}", outcome.lines());
    assert!(declared(&watch).is_none());
    assert_eq!(
        watch.pings(),
        vec![("POST".to_string(), Watch::success_path())]
    );
}

#[test]
#[ignore = "needs curl on PATH"]
fn when_every_condition_holds_it_pings_success_once() {
    let mut watch = Watch::new();
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    let lines = outcome.lines();
    assert_eq!(lines.len(), 5, "{lines:?}");
    lines.iter().for_each(|line| assert_held(line));
    assert_eq!(
        watch.pings(),
        vec![("POST".to_string(), Watch::success_path())]
    );
    assert!(!watch.everything(&outcome).contains(SECRET));
}

#[test]
#[ignore = "needs curl on PATH"]
fn the_mayor_not_active_fails_on_the_second_run_and_not_the_first() {
    let mut watch = Watch::new();

    asleep_and_well(&mut watch);
    let first = watch.run();
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert!(
        first.lines()[0].ends_with("failed: the Mayor's session is asleep"),
        "{:?}",
        first.lines()
    );
    assert_eq!(
        watch.pings(),
        vec![("POST".to_string(), Watch::success_path())]
    );
    assert!(!watch.state_file().contains_key("mayor_down_since"));

    asleep_and_well(&mut watch);
    let second = watch.run();
    assert_eq!(second.code, 0, "{}", second.stderr);
    let requests = watch.endpoint.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].path, Watch::fail_path());
    assert_eq!(
        requests[1].body.lines().next(),
        Some("the Mayor's session is asleep")
    );

    // An active Mayor again resets it.
    watch.all_hold();
    let third = watch.run();
    assert_eq!(third.code, 0, "{}", third.stderr);
    assert_eq!(watch.endpoint.requests()[2].path, Watch::success_path());

    // And the next time it is down is a first failing run again.
    asleep_and_well(&mut watch);
    watch.run();
    assert_eq!(watch.endpoint.requests()[3].path, Watch::success_path());
}

/// The Mayor asleep and everything else well, for one run.
fn asleep_and_well(watch: &mut Watch) {
    watch.sessions(Some(("asleep", false)));
    watch.inbox(&[]);
    watch.store("", 0);
    watch.sweep(Some("2026-11-07T11:55:00Z"));
}

#[test]
#[ignore = "needs curl on PATH"]
fn an_unsaved_state_fails_the_run_at_once_whatever_the_conditions_say() {
    // Every condition holds (including an event log present and a recent sweep
    // completion), yet the state file cannot be written: the conditions stay
    // held and `/fail` is pinged at once with the save failure alone.
    let mut watch = Watch::new();
    let _log = Log::new(&watch);
    watch.all_hold();
    watch.with_unwritable_state_file();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    outcome.lines().iter().for_each(|line| assert_held(line));
    assert!(
        outcome.stderr.contains("was not written"),
        "{}",
        outcome.stderr
    );
    let requests = watch.endpoint.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].path, Watch::fail_path());
    let body: Vec<&str> = requests[0].body.lines().collect();
    assert_eq!(body.len(), 1, "{body:?}");
    assert!(body[0].contains("was not written"), "{body:?}");

    // When a condition fails and the state directory cannot be written (no
    // sweep record and an event log present), no condition answers for the
    // unsaved state; `/fail` carries the condition's reasons and the save
    // failure once.
    let mut watch = Watch::new();
    let _log = Log::new(&watch);
    watch.with_unwritable_state_directory();
    watch.sessions(Some(("asleep", false)));
    watch.inbox(&[("someone", "2026-11-07T10:00:00Z")]);
    watch.store("", 0);
    watch.sweep(Some("2026-11-07T11:55:00Z"));
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    let lines = outcome.lines();
    assert!(
        lines[0].starts_with("1. The Mayor: failed: the Mayor's session is asleep"),
        "{lines:?}"
    );
    for line in &lines[1..] {
        assert_held(line);
    }
    let requests = watch.endpoint.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].path, Watch::fail_path());
    let body: Vec<&str> = requests[0].body.lines().collect();
    assert_eq!(body.len(), 3, "{body:?}");
    assert_eq!(body[0], "the Mayor's session is asleep");
    assert_eq!(body[1], "1 message to the Mayor unread past 60 minutes");
    assert!(body[2].contains("was not written"), "{body:?}");
}

#[test]
fn the_state_an_earlier_pin_s_directory_holds_is_taken_up() {
    let mut watch = Watch::new();
    let earlier = watch.city.join(".gc/runtime/packs").join("f".repeat(64));
    fs::create_dir_all(&earlier).unwrap();
    fs::write(
        earlier.join("watchdog.json"),
        r#"{"kept": "across the move"}"#,
    )
    .unwrap();
    asleep_and_well(&mut watch);
    watch.run();
    let state = watch.state_file();
    assert_eq!(state["kept"], "across the move");
    assert!(state.contains_key("last_lines"));
    assert!(state.contains_key("last_failure"));
}

#[test]
fn a_state_file_lost_keeps_the_other_fields_it_finds() {
    let mut watch = Watch::new();
    fs::write(
        watch.state.join("watchdog.json"),
        r#"{"kept": "as it was", "mayor_down_since": "2026-11-07T11:50:00Z"}"#,
    )
    .unwrap();
    asleep_and_well(&mut watch);
    let outcome = watch.run();
    assert!(outcome.lines()[0].ends_with("failed: the Mayor's session is asleep"));
    let state = watch.state_file();
    assert_eq!(state["kept"], "as it was");
    assert!(state.contains_key("last_lines"));
    assert!(state.contains_key("last_failure"));
}

#[test]
fn a_mayor_that_is_not_listed_or_is_closed_is_down() {
    for mayor in [None, Some(("closed", true))] {
        let mut watch = Watch::new();
        watch.sessions(mayor);
        watch.inbox(&[]);
        watch.store("", 0);
        watch.sweep(Some("2026-11-07T11:55:00Z"));
        let outcome = watch.run();
        let line = outcome.lines()[0].to_string();
        assert!(line.contains(": failed"), "{line}");
        let reason = match mayor {
            None => "the Mayor's session is not listed",
            Some(_) => "the Mayor's session is closed",
        };
        assert!(line.contains(reason), "{line}");
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn the_mayor_is_found_by_its_alias_and_by_either_template() {
    for (alias, template) in [
        ("mayor", "weforge-method.mayor"),
        ("mayor", "another"),
        ("", "mayor"),
        ("", "weforge-method.mayor"),
    ] {
        let mut watch = Watch::new();
        let listing = json!({"ok": true, "schema_version": "1", "sessions": [{
            "template": template,
            "alias": alias,
            "state": "active",
            "closed": false,
            "last_active": MAYOR_ACTIVE,
        }]});
        watch.gc(&["session", "list", "--json"], &listing.to_string(), "", 0);
        watch.inbox(&[]);
        watch.store("", 0);
        watch.sweep(Some("2026-11-07T11:55:00Z"));
        let outcome = watch.run();
        let line = outcome.lines()[0].to_string();
        assert!(line.contains(": held"), "{alias} {template}: {line}");
        assert!(!line.contains("not listed"), "{alias} {template}: {line}");
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_message_unread_past_sixty_minutes_fails_the_mayor_condition() {
    let cases = [
        ("2026-11-07T10:59:00Z", "human", true),
        ("2026-11-07T11:01:00Z", "human", false),
        ("2026-11-07T02:00:00Z", "mayor", false),
    ];
    for (created_at, from, fails) in cases {
        let mut watch = Watch::new();
        watch.seed_prior_failure();
        watch.sessions(Some(("active", false)));
        watch.inbox(&[(from, created_at)]);
        watch.store("", 0);
        watch.sweep(Some("2026-11-07T11:55:00Z"));
        let outcome = watch.run();
        assert_eq!(outcome.code, 0, "{}", outcome.stderr);
        let line = outcome.lines()[0];
        if fails {
            assert!(
                line.contains("failed: 1 message to the Mayor unread past 60 minutes"),
                "{line}"
            );
            assert_eq!(watch.pings(), vec![("POST".into(), Watch::fail_path())]);
        } else {
            assert_held(line);
            assert_eq!(watch.pings(), vec![("POST".into(), Watch::success_path())]);
        }
    }
}

#[test]
fn messages_unread_are_counted() {
    let mut watch = Watch::new();
    watch.sessions(Some(("active", false)));
    watch.inbox(&[
        ("human", "2026-11-07T01:00:00Z"),
        ("mayor", "2026-11-07T01:00:00Z"),
        ("weforge-method/hand", "2026-11-07T09:00:00Z"),
        ("human", "2026-11-07T11:30:00Z"),
    ]);
    watch.store("", 0);
    watch.sweep(Some("2026-11-07T11:55:00Z"));
    let outcome = watch.run();
    assert!(
        outcome.lines()[0].contains("failed: 2 messages to the Mayor unread past 60 minutes"),
        "{:?}",
        outcome.lines()
    );
}

/// gc 1.5.1 printed an empty inbox's `messages` as `[]`, and 1.5.2 prints it
/// as `null`: both are an empty inbox. A field missing, or of another kind, is
/// a fault of gc and fails the condition.
#[test]
fn an_empty_inbox_holds_whether_gc_lists_it_as_empty_or_null() {
    let cases = [
        (json!({"ok": true, "messages": []}), true),
        (json!({"ok": true, "messages": null}), true),
        (json!({"ok": true}), false),
        (json!({"ok": true, "messages": "none"}), false),
        (json!({"ok": true, "messages": {}}), false),
    ];
    for (listing, holds) in cases {
        let mut watch = Watch::new();
        watch.sessions(Some(("active", false)));
        watch.gc(
            &["mail", "inbox", "mayor", "--json"],
            &listing.to_string(),
            "",
            0,
        );
        watch.store("", 0);
        watch.sweep(Some("2026-11-07T11:55:00Z"));
        let outcome = watch.run();
        let line = outcome.lines()[0];
        if holds {
            assert_held(line);
        } else {
            assert!(
                line.contains("failed: `gc mail inbox mayor --json` listed no messages"),
                "{listing}: {line}"
            );
        }
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_command_that_fails_fails_the_condition_and_names_the_command() {
    let mut watch = Watch::new();
    watch.sessions(Some(("active", false)));
    watch.gc(
        &["mail", "inbox", "mayor", "--json"],
        "",
        "the mail store is locked\nsecond line",
        1,
    );
    watch.store("", 0);
    watch.sweep(Some("2026-11-07T11:55:00Z"));
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    let line = outcome.lines()[0];
    assert!(line.contains("failed: "), "{line}");
    assert!(line.contains("gc mail inbox mayor --json"), "{line}");
    assert!(line.contains("the mail store is locked"), "{line}");
    assert!(!line.contains("second line"), "{line}");
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_store_that_fails_fails_condition_two_with_its_line() {
    let mut watch = Watch::new();
    for expected_path in [Watch::success_path(), Watch::fail_path()] {
        watch.sessions(Some(("active", false)));
        watch.inbox(&[]);
        watch.store("dolt server unreachable\nmore", 1);
        watch.sweep(Some("2026-11-07T11:55:00Z"));
        let outcome = watch.run();
        assert_eq!(outcome.code, 0, "{}", outcome.stderr);
        let lines = outcome.lines();
        assert_held(lines[0]);
        assert!(
            lines[1].ends_with("failed: dolt server unreachable"),
            "{lines:?}"
        );
        assert_eq!(watch.pings().last().unwrap().1, expected_path);
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_turn_owed_thirty_minutes_fails_the_mayor() {
    // The mail came after the Mayor's last turn, which ended at 11:00.
    for (created_at, fails) in [
        ("2026-11-07T11:29:00Z", true),
        ("2026-11-07T11:30:00Z", false),
    ] {
        let mut watch = Watch::new();
        watch.seed_prior_failure();
        watch.mayor_active("2026-11-07T11:00:00Z");
        watch.sessions(Some(("active", false)));
        watch.inbox(&[("human", created_at)]);
        watch.store("", 0);
        watch.sweep(Some("2026-11-07T11:55:00Z"));
        let outcome = watch.run();
        assert_eq!(outcome.code, 0, "{}", outcome.stderr);
        let line = outcome.lines()[0];
        if fails {
            assert!(
                line.contains("failed: a mail to the Mayor has been owed a turn for 31 minutes"),
                "{line}"
            );
            assert_eq!(watch.pings(), vec![("POST".into(), Watch::fail_path())]);
        } else {
            assert_held(line);
        }
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_mail_shown_at_a_later_turn_is_not_owed() {
    // Unread for 40 minutes, but the Mayor was active since: it saw the mail.
    let mut watch = Watch::new();
    watch.sessions(Some(("active", false)));
    watch.inbox(&[("human", "2026-11-07T11:20:00Z")]);
    watch.store("", 0);
    watch.sweep(Some("2026-11-07T11:55:00Z"));
    let outcome = watch.run();
    assert_held(outcome.lines()[0]);
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_turn_owed_past_the_echo_of_a_nudge_fails_the_mayor() {
    // The Mayor's last activity is a nudge's keystrokes, which the sweep
    // recorded sending, or gc delivering: the mail before it is still owed.
    let sweeps = json!({"own": "2026-11-07T11:00:00Z",
        "nudges": [["2026-11-07T11:50:00Z", "2026-11-07T11:50:12Z"]]});
    let gcs = json!({"own": "2026-11-07T11:00:00Z"});
    for (activity, delivered) in [(sweeps, None), (gcs, Some("2026-11-07T11:50:06Z"))] {
        let mut watch = Watch::new();
        watch.mayor_active("2026-11-07T11:50:05Z");
        watch.nudge_delivered = delivered.map(str::to_owned);
        watch.sessions(Some(("active", false)));
        watch.inbox(&[("human", "2026-11-07T11:20:00Z")]);
        watch.store("", 0);
        watch.sweep(Some("2026-11-07T11:55:00Z"));
        watch.sweep_saw("mayor", activity);
        let outcome = watch.run();
        assert_eq!(outcome.code, 0, "{}", outcome.stderr);
        let line = outcome.lines()[0];
        assert!(
            line.contains("failed: a mail to the Mayor has been owed a turn for 40 minutes"),
            "{line}"
        );
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_sweep_with_no_completed_run_for_sixty_minutes_fails() {
    for (completed, fails) in [
        ("2026-11-07T10:59:00Z", true),
        ("2026-11-07T11:00:00Z", false),
    ] {
        let mut watch = Watch::new();
        watch.seed_prior_failure();
        watch.all_hold();
        watch.sweep(Some(completed));
        let outcome = watch.run();
        assert_eq!(outcome.code, 0, "{}", outcome.stderr);
        let line = outcome.lines()[3];
        if fails {
            assert!(
                line.starts_with("4. The sweep: failed: the sweep has completed no run of its core cases for 1 hour"),
                "{line}"
            );
            assert_eq!(watch.pings(), vec![("POST".into(), Watch::fail_path())]);
        } else {
            assert_held(line);
            assert!(line.starts_with("4. The sweep: "), "{line}");
        }
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_partial_run_whose_core_cases_ran_counts() {
    // The sweep's state after runs that skipped cases outside the core: the
    // watchdog reads only when the core cases last completed.
    let mut watch = Watch::new();
    watch.all_hold();
    watch.sweep(Some("2026-11-07T11:30:00Z"));
    let outcome = watch.run();
    assert_held(outcome.lines()[3]);
    assert_eq!(watch.pings(), vec![("POST".into(), Watch::success_path())]);
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_first_run_waits_for_the_sweep() {
    let mut watch = Watch::new();
    watch.all_hold();
    watch.sweep(None);
    std::fs::remove_file(watch.state.join("wake-sweep.json")).unwrap();
    let outcome = watch.run();
    assert_held(outcome.lines()[3]);
    assert_eq!(watch.pings(), vec![("POST".into(), Watch::success_path())]);
    assert!(watch.state_file().contains_key("first_run"));
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_sweep_that_never_completes_fails_once_the_watchdog_has_waited_the_limit() {
    let mut watch = Watch::new();
    watch.all_hold();
    watch.sweep(None);
    // The watchdog's first run was 61 minutes ago and the sweep recorded none.
    fs::write(
        watch.state.join("watchdog.json"),
        json!({"first_run": "2026-11-07T10:59:00Z"}).to_string(),
    )
    .unwrap();
    let outcome = watch.run();
    assert!(
        outcome.lines()[3].contains(
            "failed: the sweep has recorded no completed run, and the watchdog began 1 hour ago"
        ),
        "{:?}",
        outcome.lines()
    );
}

#[test]
#[ignore = "needs curl on PATH"]
fn the_sweep_limit_is_set_by_its_variable() {
    let mut watch = Watch::new();
    watch.all_hold();
    watch.sweep(Some("2026-11-07T11:20:00Z"));
    watch
        .env
        .push(("WEFORGE_WATCHDOG_SWEEP_LIMIT".into(), "30m".into()));
    let outcome = watch.run();
    assert!(
        outcome.lines()[3]
            .contains("failed: the sweep has completed no run of its core cases for 40 minutes"),
        "{:?}",
        outcome.lines()
    );
    // A value that is no duration in minutes fails the condition naming it.
    let mut watch = Watch::new();
    watch.all_hold();
    watch.sweep(Some("2026-11-07T11:55:00Z"));
    watch
        .env
        .push(("WEFORGE_WATCHDOG_SWEEP_LIMIT".into(), "an hour".into()));
    let outcome = watch.run();
    assert!(
        outcome.lines()[3]
            .contains("failed: WEFORGE_WATCHDOG_SWEEP_LIMIT is not a duration in <n>m"),
        "{:?}",
        outcome.lines()
    );
}

#[test]
#[ignore = "needs curl on PATH"]
fn two_failures_give_one_fail_ping_with_both_lines_the_first_first() {
    let mut watch = Watch::new();
    watch.seed_prior_failure();
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("dolt server unreachable", 1);
    watch.sweep(Some("2026-11-07T10:55:00Z"));
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    let requests = watch.endpoint.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, Watch::fail_path());
    assert_eq!(
        requests[0].body.lines().collect::<Vec<_>>(),
        vec![
            "dolt server unreachable",
            "the sweep has completed no run of its core cases for 1 hour"
        ]
    );
    assert!(!watch.everything(&outcome).contains(SECRET));
}

#[test]
fn a_missing_dead_mans_file_exits_one_and_pings_nothing() {
    let mut watch = Watch::new();
    fs::remove_file(&watch.ping).unwrap();
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 1);
    assert!(
        outcome.stderr.contains(&watch.ping.display().to_string()),
        "{}",
        outcome.stderr
    );
    assert!(watch.endpoint.requests().is_empty());
    assert!(!watch.everything(&outcome).contains(SECRET));
}

#[test]
fn an_empty_dead_mans_file_exits_one() {
    let mut watch = Watch::new();
    fs::write(&watch.ping, "\n").unwrap();
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 1);
    assert!(
        outcome.stderr.contains(&watch.ping.display().to_string()),
        "{}",
        outcome.stderr
    );
    assert!(watch.endpoint.requests().is_empty());
}

#[test]
#[ignore = "needs curl on PATH"]
fn an_endpoint_answering_500_exits_one() {
    let mut watch = Watch::new();
    watch.endpoint.answer_always(500);
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 1);
    assert!(!outcome.stderr.is_empty());
    assert!(!watch.everything(&outcome).contains(SECRET));
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_failure_ping_that_is_taken_exits_zero() {
    let mut watch = Watch::new();
    watch.seed_prior_failure();
    watch.all_hold();
    watch.sweep(Some("2026-11-07T10:55:00Z"));
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_eq!(watch.pings(), vec![("POST".into(), Watch::fail_path())]);
}

const RAN_OUT: &str = "not evaluated: the run's time ran out";

/// The arguments as `&str`.
fn strs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

#[test]
#[ignore = "needs curl on PATH and waits for the store's bounds, about 120 seconds"]
fn a_store_that_hangs_gives_a_fail_ping_within_the_budget() {
    let mut watch = Watch::new();
    watch.seed_prior_failure();
    // The store never answers: the open read, condition 2's probe and the
    // closed read all outlast any bound. The Mayor's session, its inbox and
    // the sweep's state answer at once.
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.slow_bd(&strs(&Watch::open_args()), 300);
    watch.slow_gc(&["bd", "list", "-n", "1"], 300);
    let closed = watch.closed_args();
    watch.slow_bd(&strs(&closed), 300);
    watch.sweep(Some("2026-11-07T11:55:00Z"));

    let started = Instant::now();
    let outcome = watch.run();
    let took = started.elapsed();

    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    // The two bd reads take 30 seconds each, and the store probe takes 60.
    // The larger budget lets all three finish and still evaluates the sweep.
    assert!(took >= Duration::from_secs(110), "the run took {took:?}");
    assert!(took < Duration::from_secs(210), "the run took {took:?}");
    let requests = watch.endpoint.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].path, Watch::fail_path());
    assert!(
        requests[0]
            .body
            .contains("the city's store did not answer within 60 seconds"),
        "{:?}",
        requests[0].body
    );
    assert!(
        outcome.lines()[2].contains("the closed escalations:"),
        "{:?}",
        outcome.lines()
    );
    assert!(!requests[0].body.contains(RAN_OUT));
    assert_held(outcome.lines()[3]);
    assert!(!watch.everything(&outcome).contains(SECRET));
}

#[test]
#[ignore = "needs curl on PATH and waits out the run's budget, about 180 seconds"]
fn beads_after_the_deadline_are_not_attended_and_the_run_still_fails_in_time() {
    let mut watch = Watch::new();
    watch.seed_prior_failure();
    let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let beads: Vec<Value> = names
        .iter()
        .map(|name| {
            json!({
                "id": format!("wf-{name}"),
                "title": format!("Proposal: slug-{name}: Do it."),
                "status": "open",
                "labels": ["escalation", format!("slug-{name}")],
                "metadata": {"weforge.escalation.pinged_at": "2026-11-07T10:00:00Z"},
                "description": "",
            })
        })
        .collect();
    watch.all_hold();
    watch.bd(&strs(&Watch::open_args()), &Value::Array(beads).to_string());
    // Every bead's comments hang past the store's own bound.
    for name in names {
        watch.slow_bd(&["comments", &format!("wf-{name}")], 300);
    }

    let started = Instant::now();
    let outcome = watch.run();
    let took = started.elapsed();

    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert!(took >= Duration::from_secs(170), "the run took {took:?}");
    assert!(took < Duration::from_secs(210), "the run took {took:?}");
    let requests = watch.endpoint.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].path, Watch::fail_path());
    let body: Vec<&str> = requests[0].body.lines().collect();
    assert!(body.contains(&RAN_OUT), "{body:?}");
    // Six 30-second comment reads use the condition window. The timeout is
    // the run's failure, not a bead's; the seventh and eighth are not started.
    assert!(
        body.iter()
            .all(|line| !line.ends_with("the run's time ran out") || *line == RAN_OUT),
        "{body:?}"
    );
    let commented: Vec<String> = watch
        .h
        .calls()
        .iter()
        .filter(|call| call["tool"] == "bd" && call["argv"][0] == "comments")
        .map(|call| call["argv"][1].as_str().unwrap().to_string())
        .collect();
    assert!(
        !commented.contains(&"wf-g".to_string()) && !commented.contains(&"wf-h".to_string()),
        "{commented:?}"
    );
    assert_eq!(commented.len(), 6, "{commented:?}");
}

// Condition 5: an order whose runs keep failing reaches the Mayor once.

/// The warnings 1.5.1 prints before every command's own output on the live
/// city, which made the wake's failure on 22 November unreadable.
const WARNINGS: &str = "named_session \"mayor\": mode \"always\" with wake_mode \"fresh\" on template \"mayor\" starts a fresh provider session after every drain; use only for a deliberate restart-per-cycle actor\nnamed_session \"liaison\": mode \"always\" with wake_mode \"fresh\" on template \"weforge-method.liaison\" starts a fresh provider session after every drain; use only for a deliberate restart-per-cycle actor\n";
const CAUSE: &str = "gc events: request failed: Get \"http://127.0.0.1:8372/v0/city/weforge/events\": context deadline exceeded";

/// The city's event log, written as Gas City writes it.
struct Log {
    path: PathBuf,
    seq: u64,
}

impl Log {
    fn new(watch: &Watch) -> Log {
        let path = watch.city.join(".gc/events.jsonl");
        let mut log = Log { path, seq: 0 };
        // A log a city has run with: the watchdog's first read starts at its end.
        log.event("controller.started", "2026-11-07T08:00:00.5Z", "", "");
        log
    }

    fn event(&mut self, kind: &str, ts: &str, subject: &str, message: &str) {
        self.seq += 1;
        let mut event = json!({"seq": self.seq, "type": kind, "ts": ts, "actor": "controller"});
        if !subject.is_empty() {
            event["subject"] = json!(subject);
        }
        if !message.is_empty() {
            event["message"] = json!(message);
        }
        let mut text = fs::read_to_string(&self.path).unwrap_or_default();
        text.push_str(&event.to_string());
        text.push('\n');
        fs::write(&self.path, text).unwrap();
    }

    /// The wake failing as it did on 22 November, at `ts`.
    fn wake_failed(&mut self, ts: &str) {
        let message = format!("exit status 1: wake: gc exited 1: {WARNINGS}{CAUSE}");
        self.event("order.failed", ts, "wake-closed", &message);
    }

    fn completed(&mut self, subject: &str, ts: &str) {
        self.event("order.completed", ts, subject, "");
    }
}

/// The mail about the wake's streak that began at `since`.
fn wake_mail(watch: &Watch, since: &str, runs: usize, last: &str, ago: &str) -> [String; 3] {
    let city = watch.city.display();
    [
        "weforge-watchdog: the order wake-closed is failing".to_string(),
        format!(
            "The order wake-closed has failed every run for {ago}, since {since}: {runs} runs, the last at {last}.\n\nIts last failure said:\nexit status 1: wake: gc exited 1:\n{CAUSE}\n\nIts runs: gc --city {city} order history wake-closed\nEach failure is an order.failed event in {city}/.gc/events.jsonl.\n"
        ),
        format!("weforge-watchdog:order:wake-closed:{since}"),
    ]
}

impl Watch {
    /// This mail to the Mayor is answered `code`, once. The city has no
    /// `city.toml`, so the run reads its store's prefixes from `gc rig list`.
    fn expect_order_mail(&mut self, mail: &[String; 3], code: i64) {
        let rigs = json!({"ok": true, "rigs": [
            {"name": "weforge", "prefix": "wf", "hq": true},
            {"name": "weforge-method", "prefix": "wm", "hq": false},
        ]});
        self.gc(&["rig", "list", "--json"], &rigs.to_string(), "", 0);
        self.gc(
            &[
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                "controller",
                "-s",
                &mail[0],
                "-m",
                &mail[1],
                "--dedup",
                &mail[2],
            ],
            "",
            if code == 0 {
                ""
            } else {
                "dolt server unreachable"
            },
            code,
        );
    }

    /// Every mail sent so far, as `[subject, body, key]`.
    fn mails_sent(&self) -> Vec<[String; 3]> {
        self.h
            .calls()
            .iter()
            .filter_map(|call| {
                let argv: Vec<&str> = call["argv"]
                    .as_array()?
                    .iter()
                    .filter_map(Value::as_str)
                    .collect();
                if !argv.windows(2).any(|pair| pair == ["mail", "send"]) {
                    return None;
                }
                let after = |flag: &str| {
                    let at = argv.iter().position(|arg| *arg == flag)?;
                    argv.get(at + 1).map(|text| text.to_string())
                };
                Some([after("-s")?, after("-m")?, after("--dedup")?])
            })
            .collect()
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn an_order_failing_every_run_is_mailed_once_and_is_quiet_after_a_run_that_passes() {
    let mut watch = Watch::new();
    let mut log = Log::new(&watch);
    // The first run starts at the log's end.
    watch.all_hold();
    let first = watch.run();
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_held(first.lines()[4]);

    // 22 November's case: the wake fails every run, past the streak of three.
    let failures = [
        "2026-11-07T10:00:00.123456789Z",
        "2026-11-07T10:30:00Z",
        "2026-11-07T11:00:00Z",
        "2026-11-07T11:30:00Z",
        "2026-11-07T11:50:00Z",
    ];
    for ts in failures {
        log.wake_failed(ts);
    }
    log.completed("reaper", "2026-11-07T11:51:00Z");
    let mail = wake_mail(
        &watch,
        "2026-11-07T10:00:00Z",
        5,
        "2026-11-07T11:50:00Z",
        "2 hours",
    );
    watch.all_hold();
    watch.expect_order_mail(&mail, 0);
    let second = watch.run();
    assert_eq!(second.code, 0, "{}", second.stderr);
    assert_eq!(
        second.lines()[4],
        "5. The orders: held: wake-closed has failed its last 5 runs"
    );
    assert_eq!(watch.mails_sent(), vec![mail.clone()]);
    assert!(!mail[1].contains("named_session"));
    assert!(!mail[1].contains("wf-"), "the mail names no store ID");

    // It goes on failing: the Mayor is not mailed again.
    log.wake_failed("2026-11-07T11:55:00Z");
    log.wake_failed("2026-11-07T11:56:00Z");
    watch.all_hold();
    let third = watch.run();
    assert_eq!(third.code, 0, "{}", third.stderr);
    assert_eq!(
        third.lines()[4],
        "5. The orders: held: wake-closed has failed its last 7 runs"
    );
    assert_eq!(watch.mails_sent().len(), 1);

    // A run that passes ends the streak, quietly.
    log.completed("wake-closed", "2026-11-07T11:57:00Z");
    watch.all_hold();
    let fourth = watch.run();
    assert_eq!(fourth.code, 0, "{}", fourth.stderr);
    assert_eq!(fourth.lines()[4], "5. The orders: held");
    assert_eq!(watch.mails_sent().len(), 1);
    assert_eq!(
        watch.pings(),
        vec![("POST".to_string(), Watch::success_path()); 4]
    );

    // A new streak is a new mail.
    for ts in [
        "2026-11-07T11:58:00Z",
        "2026-11-07T11:58:30Z",
        "2026-11-07T11:59:00Z",
    ] {
        log.wake_failed(ts);
    }
    let again = wake_mail(
        &watch,
        "2026-11-07T11:58:00Z",
        3,
        "2026-11-07T11:59:00Z",
        "2 minutes",
    );
    watch.all_hold();
    watch.expect_order_mail(&again, 0);
    let fifth = watch.run();
    assert_eq!(fifth.code, 0, "{}", fifth.stderr);
    assert_eq!(watch.mails_sent(), vec![mail, again]);
}

#[test]
#[ignore = "needs curl on PATH"]
fn two_failures_and_a_pass_mail_no_one() {
    let mut watch = Watch::new();
    let mut log = Log::new(&watch);
    watch.all_hold();
    watch.run();
    log.wake_failed("2026-11-07T11:00:00Z");
    log.wake_failed("2026-11-07T11:10:00Z");
    log.completed("wake-closed", "2026-11-07T11:20:00Z");
    log.wake_failed("2026-11-07T11:30:00Z");
    log.wake_failed("2026-11-07T11:40:00Z");
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_eq!(outcome.lines()[4], "5. The orders: held");
    assert!(watch.mails_sent().is_empty());
}

#[test]
#[ignore = "needs curl on PATH"]
fn failures_just_after_the_controller_starts_are_not_counted() {
    let mut watch = Watch::new();
    let mut log = Log::new(&watch);
    watch.all_hold();
    watch.run();
    // Upstream's rule: for ten minutes after a start, an exec order can fail
    // only because its pack is still being staged.
    log.event("controller.started", "2026-11-07T11:00:00Z", "", "");
    log.wake_failed("2026-11-07T11:01:00Z");
    log.wake_failed("2026-11-07T11:05:00Z");
    log.wake_failed("2026-11-07T11:10:00Z");
    log.wake_failed("2026-11-07T11:20:00Z");
    log.wake_failed("2026-11-07T11:30:00Z");
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_eq!(outcome.lines()[4], "5. The orders: held");
    assert!(watch.mails_sent().is_empty());
}

#[test]
#[ignore = "needs curl on PATH"]
fn the_watchdogs_own_failures_are_left_to_the_dead_mans_check() {
    let mut watch = Watch::new();
    let mut log = Log::new(&watch);
    watch.all_hold();
    watch.run();
    for ts in [
        "2026-11-07T11:00:00Z",
        "2026-11-07T11:05:00Z",
        "2026-11-07T11:10:00Z",
    ] {
        log.event("order.failed", ts, "watchdog", "exit status 1");
    }
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_eq!(outcome.lines()[4], "5. The orders: held");
    assert!(watch.mails_sent().is_empty());
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_mail_not_sent_fails_the_condition_and_is_sent_by_the_next_run() {
    let mut watch = Watch::new();
    let mut log = Log::new(&watch);
    watch.all_hold();
    watch.run();
    for ts in [
        "2026-11-07T11:00:00Z",
        "2026-11-07T11:10:00Z",
        "2026-11-07T11:20:00Z",
    ] {
        log.wake_failed(ts);
    }
    let mail = wake_mail(
        &watch,
        "2026-11-07T11:00:00Z",
        3,
        "2026-11-07T11:20:00Z",
        "1 hour",
    );
    for expected_path in [Watch::success_path(), Watch::fail_path()] {
        watch.all_hold();
        watch.expect_order_mail(&mail, 1);
        let failed = watch.run();
        assert_eq!(failed.code, 0, "{}", failed.stderr);
        assert_eq!(
            failed.lines()[4],
            "5. The orders: failed: wake-closed: mailing the Mayor: gc mail send exited 1"
        );
        assert_eq!(watch.pings().last().unwrap().1, expected_path);
    }

    watch.all_hold();
    watch.expect_order_mail(&mail, 0);
    let sent = watch.run();
    assert_eq!(sent.code, 0, "{}", sent.stderr);
    assert_eq!(
        sent.lines()[4],
        "5. The orders: held: wake-closed has failed its last 3 runs"
    );
    assert_eq!(watch.mails_sent(), vec![mail.clone(), mail.clone(), mail]);
    assert_eq!(watch.pings().last().unwrap().1, Watch::success_path());
}

#[test]
#[ignore = "needs curl on PATH"]
fn an_event_log_that_cannot_be_read_fails_the_condition() {
    let mut watch = Watch::new();
    let mut log = Log::new(&watch);
    watch.all_hold();
    watch.run();
    log.wake_failed("2026-11-07T11:00:00Z");
    let mut text = fs::read_to_string(&log.path).unwrap();
    text.push_str("not an event\n");
    fs::write(&log.path, text).unwrap();
    for expected_path in [Watch::success_path(), Watch::fail_path()] {
        watch.all_hold();
        let outcome = watch.run();
        assert_eq!(outcome.code, 0, "{}", outcome.stderr);
        assert!(
            outcome.lines()[4].starts_with("5. The orders: failed: the event log: "),
            "{:?}",
            outcome.lines()
        );
        assert_eq!(watch.pings().last().unwrap().1, expected_path);
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_city_with_no_event_log_yet_holds() {
    let mut watch = Watch::new();
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_eq!(outcome.lines()[4], "5. The orders: held");
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_store_id_in_a_failure_is_not_mailed() {
    let mut watch = Watch::new();
    let mut log = Log::new(&watch);
    watch.all_hold();
    watch.run();
    for ts in [
        "2026-11-07T11:00:00Z",
        "2026-11-07T11:10:00Z",
        "2026-11-07T11:20:00Z",
    ] {
        log.event(
            "order.failed",
            ts,
            "gate-sweep:rig:weforge-method",
            "exec tracking bead wf-wisp-abcde label failed: closing wm-fghij: dolt down",
        );
    }
    let city = watch.city.display().to_string();
    let mail = [
        "weforge-watchdog: the order gate-sweep of the rig weforge-method is failing".to_string(),
        format!(
            "The order gate-sweep of the rig weforge-method has failed every run for 1 hour, since 2026-11-07T11:00:00Z: 3 runs, the last at 2026-11-07T11:20:00Z.\n\nIts last failure said:\nexec tracking bead label failed: closing a bead: dolt down\n\nIts runs: gc --city {city} order history gate-sweep --rig weforge-method\nEach failure is an order.failed event in {city}/.gc/events.jsonl.\n"
        ),
        "weforge-watchdog:order:gate-sweep:rig:weforge-method:2026-11-07T11:00:00Z".to_string(),
    ];
    watch.all_hold();
    watch.expect_order_mail(&mail, 0);
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_eq!(watch.mails_sent(), vec![mail]);
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_gap_in_the_log_starts_every_count_again() {
    let mut watch = Watch::new();
    let mut log = Log::new(&watch);
    watch.all_hold();
    watch.run();
    for ts in [
        "2026-11-07T10:00:00Z",
        "2026-11-07T10:10:00Z",
        "2026-11-07T10:20:00Z",
    ] {
        log.wake_failed(ts);
    }
    let first = wake_mail(
        &watch,
        "2026-11-07T10:00:00Z",
        3,
        "2026-11-07T10:20:00Z",
        "2 hours",
    );
    watch.all_hold();
    watch.expect_order_mail(&first, 0);
    watch.run();

    // The log is replaced from a later sequence, and nothing holds what came
    // between: the completion that ended the streak may be lost there.
    fs::remove_file(&log.path).unwrap();
    log.seq += 10;
    for ts in [
        "2026-11-07T11:30:00Z",
        "2026-11-07T11:40:00Z",
        "2026-11-07T11:50:00Z",
    ] {
        log.wake_failed(ts);
    }
    let after = wake_mail(
        &watch,
        "2026-11-07T11:30:00Z",
        3,
        "2026-11-07T11:50:00Z",
        "30 minutes",
    );
    watch.all_hold();
    watch.expect_order_mail(&after, 0);
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_eq!(
        outcome.lines()[4],
        "5. The orders: held: wake-closed has failed its last 3 runs"
    );
    assert_eq!(watch.mails_sent(), vec![first, after]);
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_streak_with_no_failure_for_thirty_days_is_dropped() {
    let mut watch = Watch::new();
    let mut log = Log::new(&watch);
    watch.all_hold();
    watch.run();
    // An order renamed while it failed records no outcome again, and a
    // failure 37 days old is not mailed as one that keeps failing.
    for ts in [
        "2026-10-01T11:00:00Z",
        "2026-10-01T11:10:00Z",
        "2026-10-01T11:20:00Z",
    ] {
        log.event("order.failed", ts, "renamed", "exit status 1");
    }
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert_eq!(outcome.lines()[4], "5. The orders: held");
    assert!(watch.mails_sent().is_empty());
}

impl Watch {
    /// The city's settings file holds `text`.
    fn settings(&self, text: &str) {
        fs::write(self.city.join("weforge.toml"), text).unwrap();
    }
}

/// A variable the run holds but sets to nothing is not set.
fn unset(watch: &mut Watch, variable: &str) {
    watch.env.push((variable.into(), String::new()));
}

#[test]
#[ignore = "needs curl on PATH"]
fn the_settings_file_alone_turns_the_pings_on() {
    let mut watch = Watch::new();
    unset(&mut watch, "WEFORGE_WATCHDOG_CITY_PING");
    unset(&mut watch, "WEFORGE_CHANNEL_ESCALATION_PING");
    watch.settings(&format!(
        "[watchdog]\ncity_ping = \"{}\"\n[channel]\nescalation_ping = \"{}\"\n",
        watch.ping.display(),
        watch.carrier_ping.display()
    ));
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
    assert_eq!(watch.pings(), [("POST".to_string(), Watch::success_path())]);
    // The escalation check's file was read too: with no proposal open it is
    // pinged up.
    let escalation: Vec<String> = watch
        ._carrier
        .requests()
        .into_iter()
        .map(|request| request.path)
        .collect();
    assert_eq!(escalation, ["/ping/escalation-secret-path"]);
    assert!(
        outcome.lines().contains(&"3. The escalations: held"),
        "{}",
        outcome.stdout
    );
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_variable_wins_over_the_settings_file() {
    let mut watch = Watch::new();
    watch.settings("[watchdog]\ncity_ping = \"/nonexistent/ping\"\n");
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    assert!(!outcome.stderr.contains("/nonexistent/ping"));
}

#[test]
#[ignore = "needs curl on PATH"]
fn an_invalid_settings_file_is_said_once_and_read_for_nothing() {
    let mut watch = Watch::new();
    unset(&mut watch, "WEFORGE_WATCHDOG_CITY_PING");
    watch.settings(&format!(
        "[watchdog]\ncity_ping = \"{}\"\nnonsense = 1\n",
        watch.ping.display()
    ));
    watch.all_hold();
    let outcome = watch.run();
    assert!(watch.pings().is_empty(), "{}", outcome.stderr);
    assert_eq!(
        outcome.stderr.matches("[watchdog] nonsense").count(),
        1,
        "{}",
        outcome.stderr
    );
}

#[test]
fn the_watchdog_reports_no_failure_for_an_unset_ping() {
    let mut watch = Watch::new();
    unset(&mut watch, "WEFORGE_WATCHDOG_CITY_PING");
    unset(&mut watch, "WEFORGE_CHANNEL_ESCALATION_PING");
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
    assert!(
        outcome.lines().contains(&"3. The escalations: held"),
        "{}",
        outcome.stdout
    );
    assert!(!outcome.stderr.contains("is not set"), "{}", outcome.stderr);
    assert!(watch.pings().is_empty());
}

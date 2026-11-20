//! The watchdog's run: its conditions, their lines and the dead-man's ping.
//! `gc` is the test double in answers mode, answering the live shapes of
//! `session list`, `mail inbox`, `bd list`, `order list` and `order history`;
//! the check is a `StubEndpoint`, and `WEFORGE_NOW` is fixed.

mod support;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use support::{Harness, StubEndpoint, Supervisor};
use weforge_method::clock::Utc;

const NOW: &str = "2026-11-07T12:00:00Z";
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
                json!({"from": from, "subject": "s", "created_at": created_at})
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

    /// The order list holds an enabled `bridge`, last run at `executed`.
    fn bridge(&mut self, executed: Option<&str>) {
        let orders = json!({"orders": [
            {"name": "reaper", "enabled": true},
            {"name": "bridge", "enabled": true},
        ]});
        self.gc(&["order", "list", "--json"], &orders.to_string(), "", 0);
        let entries: Vec<Value> = executed
            .map(|at| json!({"order": "bridge", "executed": at, "created_at": at}))
            .into_iter()
            .collect();
        self.gc(
            &["order", "history", "bridge", "--json", "--limit", "1"],
            &json!({"ok": true, "entries": entries}).to_string(),
            "",
            0,
        );
    }

    /// The order list holds `orders` and no history is asked for.
    fn orders_without_bridge(&mut self, orders: Value) {
        self.gc(
            &["order", "list", "--json"],
            &json!({"orders": orders}).to_string(),
            "",
            0,
        );
    }

    /// Every condition holds.
    fn all_hold(&mut self) {
        self.sessions(Some(("active", false)));
        self.inbox(&[]);
        self.store("", 0);
        self.bridge(Some("2026-11-07T11:55:00Z"));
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
    assert_eq!(first_lines.len(), 4);
    first_lines.iter().for_each(|line| assert_held(line));
    assert_eq!(
        watch.state_file().get("last_lines"),
        Some(&json!({"at": NOW, "lines": first_lines}))
    );

    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("dolt server unreachable", 1);
    watch.bridge(Some("2026-11-07T11:55:00Z"));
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
    let first = watch.run();
    assert_eq!(first.code, 1);
    assert!(first.lines()[0].contains("first seen"));
    assert_eq!(
        watch.state_file().get("last_lines"),
        Some(&json!({"at": NOW, "lines": first.lines()}))
    );

    asleep_and_well(&mut watch);
    let second = watch.run();
    assert_eq!(second.code, 1);
    assert!(second.lines()[0].contains("failed: the Mayor's session is asleep"));
    assert_eq!(
        watch.state_file().get("last_lines"),
        Some(&json!({"at": NOW, "lines": second.lines()}))
    );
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
    assert_eq!(outcome.lines().len(), 4, "{:?}", outcome.lines());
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
    assert_eq!(lines.len(), 4, "{lines:?}");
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

    watch.sessions(Some(("asleep", false)));
    watch.inbox(&[]);
    watch.store("", 0);
    watch.bridge(Some("2026-11-07T11:55:00Z"));
    let first = watch.run();
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert!(
        first
            .lines()
            .iter()
            .any(|line| line.ends_with("held: the Mayor's session is asleep (first seen)")),
        "{:?}",
        first.lines()
    );
    assert_eq!(
        watch.pings(),
        vec![("POST".to_string(), Watch::success_path())]
    );
    assert!(watch.state_file().contains_key("mayor_down_since"));

    watch.sessions(Some(("asleep", false)));
    watch.inbox(&[]);
    watch.store("", 0);
    watch.bridge(Some("2026-11-07T11:55:00Z"));
    let second = watch.run();
    assert_eq!(second.code, 0, "{}", second.stderr);
    assert!(
        second.lines()[0].contains("failed: the Mayor's session is asleep"),
        "{:?}",
        second.lines()
    );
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
    assert!(!watch.state_file().contains_key("mayor_down_since"));

    // And the next time it is down is a first time.
    watch.sessions(Some(("asleep", false)));
    watch.inbox(&[]);
    watch.store("", 0);
    watch.bridge(Some("2026-11-07T11:55:00Z"));
    watch.run();
    assert_eq!(watch.endpoint.requests()[3].path, Watch::success_path());
}

/// The Mayor asleep and everything else well, for one run.
fn asleep_and_well(watch: &mut Watch) {
    watch.sessions(Some(("asleep", false)));
    watch.inbox(&[]);
    watch.store("", 0);
    watch.bridge(Some("2026-11-07T11:55:00Z"));
}

/// A not-active Mayor, found for the first time by a run that cannot keep
/// the sighting for the next, fails condition 1 at once and says why it did
/// not wait.
fn assert_fails_at_once(watch: &Watch, outcome: &Outcome, why: &str) {
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    let lines = outcome.lines();
    assert!(
        lines[0].starts_with("1. The Mayor: failed: the Mayor's session is asleep"),
        "{lines:?}"
    );
    assert!(!lines[0].contains("first seen"), "{lines:?}");
    assert!(lines[0].contains(why), "{lines:?}");
    let requests = watch.endpoint.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].path, Watch::fail_path());
    let first = requests[0].body.lines().next().unwrap();
    assert!(
        first.starts_with("the Mayor's session is asleep"),
        "{first}"
    );
    assert!(first.contains(why), "{first}");
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_mayor_not_active_fails_at_once_when_the_state_cannot_be_written() {
    let mut watch = Watch::new();
    watch.with_unwritable_state_directory();
    asleep_and_well(&mut watch);
    let outcome = watch.run();
    assert_fails_at_once(&watch, &outcome, "was not written");
    assert!(outcome.stderr.contains("was not written"));
}

#[test]
#[ignore = "needs curl on PATH"]
fn an_unkept_sighting_leaves_the_mayors_other_failures_after_it() {
    let mut watch = Watch::new();
    watch.with_unwritable_state_directory();
    watch.sessions(Some(("asleep", false)));
    watch.inbox(&[("someone", "2026-11-07T10:00:00Z")]);
    watch.store("", 0);
    watch.bridge(Some("2026-11-07T11:55:00Z"));
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    let requests = watch.endpoint.requests();
    assert_eq!(requests.len(), 1);
    let body: Vec<&str> = requests[0].body.lines().collect();
    assert_eq!(body.len(), 2, "{body:?}");
    assert!(body[0].starts_with("the Mayor's session is asleep"));
    assert_eq!(body[1], "1 message to the Mayor unread past 60 minutes");
}

#[test]
#[ignore = "needs curl on PATH"]
fn an_active_mayor_whose_state_cannot_be_written_holds_and_pings_success() {
    let mut watch = Watch::new();
    watch.with_unwritable_state_directory();
    watch.all_hold();
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    outcome.lines().iter().for_each(|line| assert_held(line));
    assert_eq!(
        watch.pings(),
        vec![("POST".to_string(), Watch::success_path())]
    );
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
    watch.sessions(Some(("asleep", false)));
    watch.inbox(&[]);
    watch.store("", 0);
    watch.bridge(Some("2026-11-07T11:55:00Z"));
    watch.run();
    let state = watch.state_file();
    assert_eq!(state["kept"], "across the move");
    assert!(state.contains_key("mayor_down_since"));
}

#[test]
fn a_state_file_lost_keeps_the_other_fields_it_finds() {
    let mut watch = Watch::new();
    fs::write(
        watch.state.join("watchdog.json"),
        r#"{"kept": "as it was"}"#,
    )
    .unwrap();
    watch.sessions(Some(("asleep", false)));
    watch.inbox(&[]);
    watch.store("", 0);
    watch.bridge(Some("2026-11-07T11:55:00Z"));
    watch.run();
    let state = watch.state_file();
    assert_eq!(state["kept"], "as it was");
    assert!(state.contains_key("mayor_down_since"));
}

#[test]
fn a_mayor_that_is_not_listed_or_is_closed_is_down() {
    for mayor in [None, Some(("closed", true))] {
        let mut watch = Watch::new();
        for expected in ["held", "failed"] {
            watch.sessions(mayor);
            watch.inbox(&[]);
            watch.store("", 0);
            watch.bridge(Some("2026-11-07T11:55:00Z"));
            let outcome = watch.run();
            let line = outcome.lines()[0].to_string();
            assert!(line.contains(&format!(": {expected}")), "{line}");
            let reason = match mayor {
                None => "the Mayor's session is not listed",
                Some(_) => "the Mayor's session is closed",
            };
            assert!(line.contains(reason), "{line}");
        }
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
        watch.sessions(Some(("active", false)));
        watch.inbox(&[(from, created_at)]);
        watch.store("", 0);
        watch.bridge(Some("2026-11-07T11:55:00Z"));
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
    watch.bridge(Some("2026-11-07T11:55:00Z"));
    let outcome = watch.run();
    assert!(
        outcome.lines()[0].contains("failed: 2 messages to the Mayor unread past 60 minutes"),
        "{:?}",
        outcome.lines()
    );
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
    watch.bridge(Some("2026-11-07T11:55:00Z"));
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
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("dolt server unreachable\nmore", 1);
    watch.bridge(Some("2026-11-07T11:55:00Z"));
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    let lines = outcome.lines();
    assert_held(lines[0]);
    assert!(
        lines[1].ends_with("failed: dolt server unreachable"),
        "{lines:?}"
    );
    assert_eq!(watch.pings(), vec![("POST".into(), Watch::fail_path())]);
}

#[test]
#[ignore = "needs curl on PATH"]
fn the_bridge_last_run_past_forty_five_minutes_fails_condition_four() {
    for (executed, held) in [
        ("2026-11-07T11:14:00Z", false),
        ("2026-11-07T11:15:00Z", true),
    ] {
        let mut watch = Watch::new();
        watch.sessions(Some(("active", false)));
        watch.inbox(&[]);
        watch.store("", 0);
        watch.bridge(Some(executed));
        let outcome = watch.run();
        let line = outcome.lines()[3];
        if held {
            assert_held(line);
        } else {
            assert!(
                line.ends_with("failed: the bridge last ran 46 minutes ago"),
                "{line}"
            );
            let requests = watch.endpoint.requests();
            assert_eq!(requests.len(), 1);
            assert_eq!(requests[0].path, Watch::fail_path());
            assert_eq!(
                requests[0].body.trim(),
                "the bridge last ran 46 minutes ago"
            );
        }
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_bridge_with_no_run_recorded_fails() {
    let mut watch = Watch::new();
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("", 0);
    watch.bridge(None);
    let outcome = watch.run();
    assert!(
        outcome.lines()[3].ends_with("failed: no bridge run is recorded"),
        "{:?}",
        outcome.lines()
    );
}

#[test]
#[ignore = "needs curl on PATH"]
fn a_bridge_not_listed_or_not_enabled_holds() {
    let orders = [
        json!([{"name": "reaper", "enabled": true}]),
        json!([{"name": "bridge", "enabled": false}]),
    ];
    for orders in orders {
        let mut watch = Watch::new();
        watch.sessions(Some(("active", false)));
        watch.inbox(&[]);
        watch.store("", 0);
        watch.orders_without_bridge(orders);
        let outcome = watch.run();
        assert_eq!(outcome.code, 0, "{}", outcome.stderr);
        assert_held(outcome.lines()[3]);
        assert_eq!(watch.pings(), vec![("POST".into(), Watch::success_path())]);
        // No history was asked for.
        assert!(
            !watch
                .h
                .calls()
                .iter()
                .any(|call| call["argv"].to_string().contains("history"))
        );
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn two_failures_give_one_fail_ping_with_both_lines_the_first_first() {
    let mut watch = Watch::new();
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("dolt server unreachable", 1);
    watch.bridge(Some("2026-11-07T11:14:00Z"));
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    let requests = watch.endpoint.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, Watch::fail_path());
    assert_eq!(
        requests[0].body.lines().collect::<Vec<_>>(),
        vec![
            "dolt server unreachable",
            "the bridge last ran 46 minutes ago"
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
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.store("dolt server unreachable", 1);
    watch.bridge(Some("2026-11-07T11:55:00Z"));
    let outcome = watch.run();
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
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
    // The store never answers: the open read, condition 2's probe and the
    // closed read all outlast any bound. The Mayor's session, its inbox and
    // the bridge answer at once.
    watch.sessions(Some(("active", false)));
    watch.inbox(&[]);
    watch.slow_bd(&strs(&Watch::open_args()), 300);
    watch.slow_gc(&["bd", "list", "-n", "1"], 300);
    let closed = watch.closed_args();
    watch.slow_bd(&strs(&closed), 300);
    watch.bridge(Some("2026-11-07T11:55:00Z"));

    let started = Instant::now();
    let outcome = watch.run();
    let took = started.elapsed();

    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    // The two bd reads take 30 seconds each, and the store probe takes 60.
    // The larger budget lets all three finish and still evaluates the bridge.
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

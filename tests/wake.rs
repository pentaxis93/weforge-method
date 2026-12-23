//! loop-in-city: the wake starts at the event head and reports later stops.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use support::{Harness, Supervisor};

struct WakeTest {
    h: Harness,
    city: PathBuf,
    state: PathBuf,
    /// The supervisor's API, which says the city is ready unless a test says
    /// it is starting.
    supervisor: Supervisor,
    answers: Map<String, Value>,
}

impl WakeTest {
    fn new() -> Self {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        // The pack's own directory, which no move of the pin changes; the
        // order is given the one its pinned cache names.
        let state = city.join(".gc/runtime/packs/weforge-method");
        fs::create_dir(&city).unwrap();
        fs::create_dir_all(&state).unwrap();
        let supervisor = Supervisor::new(h.root.path());
        // The city's pending list, empty unless a test puts a prompt in it.
        supervisor.pending("city", &[], PROMPT_MARKER);
        Self {
            h,
            city,
            state,
            supervisor,
            answers: Map::new(),
        }
    }

    fn answer(&mut self, args: &[&str], answer: Value) {
        let mut full = vec!["--city", self.city.to_str().unwrap()];
        full.extend_from_slice(args);
        let key = json!(["gc", full]).to_string();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(answer);
    }

    fn command(&self) -> Command {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        env.insert("GC_CITY".into(), self.city.display().to_string());
        env.insert("GC_PACK_STATE_DIR".into(), pinned_dir(&self.city));
        env.insert("GC_HOME".into(), self.supervisor.home.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        // A `curl` double reaches the supervisor's stand-in as the real one.
        env.insert(
            "STUB_CURL_LOOPBACK".into(),
            self.supervisor.endpoint.port.to_string(),
        );
        env.insert("STUB_NUDGES".into(), self.nudge_log().display().to_string());
        // The environment's workspace configuration, absent unless a test
        // writes it, so that no run reads the account's own scratch share.
        env.insert(
            "WEFORGE_WORKSPACE_SETTINGS".into(),
            self.workspace().display().to_string(),
        );
        let mut command = Command::new(
            Path::new(env!("CARGO_BIN_EXE_weforge-test-double")).with_file_name("weforge-wake"),
        );
        command.current_dir(&self.city).env_clear().envs(env);
        command
    }

    /// The file the wake reads as the environment's workspace configuration.
    fn workspace(&self) -> PathBuf {
        self.h.root.path().join("workspace.toml")
    }

    fn nudge_log(&self) -> PathBuf {
        self.h.root.path().join("nudges.jsonl")
    }

    /// The nudges the double's gc delivered, in order: who and by which call.
    fn nudges(&self) -> Vec<Value> {
        fs::read_to_string(self.nudge_log())
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn calls(&self) -> Vec<Vec<String>> {
        self.h
            .calls()
            .iter()
            .filter(|call| call["tool"] != "weforge-close")
            .map(|call| {
                assert_eq!(call["tool"], "gc");
                assert_eq!(call["argv"][0], "--city");
                assert_eq!(call["argv"][1], self.city.to_str().unwrap());
                call["argv"].as_array().unwrap()[2..]
                    .iter()
                    .map(|arg| arg.as_str().unwrap().to_string())
                    .collect()
            })
            .collect()
    }
}

/// The state directory Gas City gives an order of the pack pinned by a
/// version: one named by the cache's hash, which each move of the pin changes.
fn pinned_dir(city: &Path) -> String {
    city.join(".gc/runtime/packs")
        .join("7ac9c7c334e26a40bfd726c4ed914a382da9ab47537539ece200bd97239e2dc7")
        .display()
        .to_string()
}

fn success(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_first_run_over_old_failures_mails_nothing() {
    let mut t = WakeTest::new();
    t.answer(&["events", "--seq"], json!({"stdout": "250\n"}));
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "seeded: bead.closed at 250\n"
    );
    let recorded: Value =
        serde_json::from_slice(&fs::read(t.state.join("wake-closed.json")).unwrap()).unwrap();
    assert_eq!(recorded["last_seq"], 250);
    assert_eq!(t.calls(), vec![vec!["events", "--seq"]]);
}

const NUDGE: [&str; 4] = ["session", "nudge", "mayor", "You have mail from controller"];

#[test]
fn a_relative_explicit_city_resolves_from_the_callers_directory() {
    let t = waiting();
    let output = t
        .command()
        .current_dir(t.h.root.path())
        .env("GC_CITY", "missing-city")
        .args(["closed", "--city", "./city"])
        .output()
        .unwrap();
    success(&output);
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn a_relative_gc_city_resolves_from_the_callers_directory() {
    let t = waiting();
    let output = t
        .command()
        .current_dir(t.h.root.path())
        .env("GC_CITY", "./city")
        .arg("closed")
        .output()
        .unwrap();
    success(&output);
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn a_run_given_no_state_dir_keeps_its_state_in_the_pack_s_own() {
    let mut t = WakeTest::new();
    t.answer(&["events", "--seq"], json!({"stdout": "250\n"}));
    let output = t
        .command()
        .env_remove("GC_PACK_STATE_DIR")
        .arg("closed")
        .output()
        .unwrap();
    success(&output);
    assert_eq!(closed_state(&t)["last_seq"], 250);
}

#[test]
fn a_pin_move_leaves_the_wake_its_cursor() {
    // Each order of a pinned pack is given a directory named by the cache's
    // hash; the cursor lives where no move of the pin reaches.
    let mut t = waiting();
    success(&run_closed(&t));
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert!(
        !Path::new(&pinned_dir(&t.city))
            .join("wake-closed.json")
            .exists()
    );
    closed_watch(&mut t, 10, &[]);
    let output = run_closed(&t);
    success(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "quiet: nothing stopped\n"
    );
}

#[test]
fn the_first_run_in_the_pack_s_own_directory_takes_the_newest_earlier_state() {
    // State left under the directories earlier pins gave the pack is taken
    // up once, from the newest, so the move to the pack's own loses nothing.
    let mut t = WakeTest::new();
    let packs = t.city.join(".gc/runtime/packs");
    let older = packs.join("a".repeat(64));
    let newer = packs.join("b".repeat(64));
    for (dir, seq) in [(&newer, 10), (&older, 3)] {
        fs::create_dir_all(dir).unwrap();
        fs::write(
            dir.join("wake-closed.json"),
            json!({"last_seq": seq}).to_string(),
        )
        .unwrap();
    }
    let past = std::time::SystemTime::now() - Duration::from_secs(3600);
    fs::File::options()
        .write(true)
        .open(older.join("wake-closed.json"))
        .unwrap()
        .set_modified(past - Duration::from_secs(3600))
        .unwrap();
    fs::File::options()
        .write(true)
        .open(newer.join("wake-closed.json"))
        .unwrap()
        .set_modified(past)
        .unwrap();
    // The older copy's cursor, 3, would ask the double for a watch it does not
    // answer.
    closed_watch(&mut t, 10, &[]);
    success(&run_closed(&t));
    assert_eq!(closed_state(&t)["last_seq"], 10);
    // A second run reads the pack's own, not an earlier copy.
    fs::remove_file(newer.join("wake-closed.json")).unwrap();
    closed_watch(&mut t, 10, &[]);
    success(&run_closed(&t));
}

#[test]
fn no_city_is_refused_with_2() {
    let t = WakeTest::new();
    let output = t
        .command()
        .env_remove("GC_CITY")
        .arg("closed")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("GC_CITY"));
    assert!(t.calls().is_empty());
}

#[test]
fn the_crash_form_is_refused() {
    let t = WakeTest::new();
    let output = t.command().arg("crashed").output().unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("unrecognized subcommand 'crashed'"),
        "an unknown form, not a refused run: {stderr}"
    );
    assert!(t.calls().is_empty());
    assert!(!t.state.join("wake-crashed.json").exists());
}

#[test]
fn unreadable_or_invalid_state_seeds_again() {
    for unreadable in [true, false] {
        let mut t = WakeTest::new();
        let path = t.state.join("wake-closed.json");
        if unreadable {
            std::os::unix::fs::symlink(t.state.join("missing"), &path).unwrap();
        } else {
            fs::write(&path, "invalid JSON").unwrap();
        }
        t.answer(&["events", "--seq"], json!({"stdout": "42\n"}));
        success(&run_closed(&t));
        assert_eq!(closed_state(&t)["last_seq"], 42);
        assert_eq!(t.calls().len(), 1);
    }
}

#[test]
fn a_failed_head_query_creates_no_cursor() {
    let mut t = WakeTest::new();
    t.answer(
        &["events", "--seq"],
        json!({"code": 3, "stderr": "events unavailable\n"}),
    );
    let output = run_closed(&t);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("events unavailable"));
    assert!(!t.state.join("wake-closed.json").exists());
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn a_failed_read_keeps_the_cursor_and_says_gc_s_reason_first() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    head(&mut t, 15);
    // gc's configuration warnings come before its error, and a journal that
    // keeps a line's start keeps only them.
    t.answer(
        &["events", "--follow", "--after", "10"],
        json!({"code": 1, "stderr": "named_session \"mayor\": a warning\ngc events: stream unavailable\n"}),
    );
    let output = run_closed(&t);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "wake: cannot read the events after 10: gc exited 1: gc events: stream unavailable\n"
    );
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert_eq!(t.calls().len(), 2);
}

#[test]
fn a_read_that_gets_nothing_in_its_bound_fails_with_gc_s_reason() {
    // gc's stream retries a connection it cannot make, without end.
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    head(&mut t, 15);
    t.answer(
        &["events", "--follow", "--after", "10"],
        json!({"stderr": "gc events: connect failed, retrying: refused\n", "sleep_after_secs": 60}),
    );
    let started = Instant::now();
    let output = run_closed(&t);
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "wake: cannot read the events after 10: no event arrived within 20s: gc events: connect failed, retrying: refused\n"
    );
    assert_eq!(closed_state(&t)["last_seq"], 10);
}

#[test]
fn a_stalled_command_is_bounded_and_creates_no_cursor() {
    let mut t = WakeTest::new();
    t.answer(
        &["events", "--seq"],
        json!({"stdout": "42\n", "sleep_after_secs": 35}),
    );
    let started = Instant::now();
    let output = run_closed(&t);
    assert_eq!(output.status.code(), Some(1));
    assert!(started.elapsed() < Duration::from_secs(35));
    assert!(String::from_utf8_lossy(&output.stderr).contains("timed out after 30s"));
    assert!(!t.state.join("wake-closed.json").exists());
}

#[test]
fn an_explicit_city_overrides_the_environment() {
    let mut t = WakeTest::new();
    t.answer(&["events", "--seq"], json!({"stdout": "1\n"}));
    let output = t
        .command()
        .env("GC_CITY", "/wrong-city")
        .args(["closed", "--city", t.city.to_str().unwrap()])
        .output()
        .unwrap();
    success(&output);
    assert_eq!(closed_state(&t)["last_seq"], 1);
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn an_event_the_stream_leaves_out_is_named_and_passed() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let pass = |seq| closed_event(seq, bead("wm-a", json!({"gc.outcome":"pass"})), true);
    closed_watch(&mut t, 10, &[pass(11), pass(14)]);
    let output = run_closed(&t);
    success(&output);
    assert_eq!(
        stdout(&output),
        "gap: gc's stream has no event 12 to 13\nquiet: nothing stopped\n"
    );
    assert_eq!(closed_state(&t)["last_seq"], 14);
}

#[test]
fn a_stream_that_breaks_after_some_events_keeps_them_and_says_why() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    head(&mut t, 15);
    let pass = closed_event(11, bead("wm-a", json!({"gc.outcome":"pass"})), true);
    t.answer(
        &["events", "--follow", "--after", "10"],
        json!({
            "stdout": format!("{pass}\n"),
            "stderr": "named_session \"mayor\": a warning\ngc events: connect failed, retrying: refused\n",
            "sleep_after_secs": 60,
        }),
    );
    let output = run_closed(&t);
    success(&output);
    assert_eq!(
        stdout(&output),
        "cut short: gc events: connect failed, retrying: refused\nbehind: read through 11, the head is 15\nquiet: nothing stopped\n"
    );
    assert_eq!(closed_state(&t)["last_seq"], 11);
}

#[test]
fn a_held_lock_makes_a_second_run_busy() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let failed = closed_event(
        11,
        bead(
            "wm-t2",
            json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
        ),
        true,
    );
    // Each call stays within its bound, while together they hold the lock
    // for longer than the second run's 30-second wait.
    head(&mut t, 11);
    t.answer(
        &["events", "--follow", "--after", "10"],
        json!({"stdout": format!("{failed}\n"), "sleep_secs": 17}),
    );
    t.answer(
        &["rig", "list", "--json"],
        json!({"stdout": "{}", "sleep_secs": 17}),
    );
    let mut first = t
        .command()
        .arg("closed")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while t.h.calls().is_empty() {
        assert!(
            first.try_wait().unwrap().is_none(),
            "first run exited before its read"
        );
        assert!(
            Instant::now() < deadline,
            "first run did not reach its read"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let started = Instant::now();
    let second = run_closed(&t);
    success(&second);
    assert!(started.elapsed() >= Duration::from_secs(30));
    assert!(String::from_utf8_lossy(&second.stdout).starts_with("busy:"));
    assert_eq!(
        closed_state(&t)["last_seq"],
        10,
        "busy run writes no cursor"
    );
    // The double logs a call before it sleeps, so the holder's head, read and
    // rig list are the three calls; a busy run that called anything would make four.
    assert_eq!(
        t.calls().len(),
        3,
        "busy run calls no command: {:?}",
        t.calls()
    );
    // The holder's rig list answers `{}`, so its own run ends in an error; its
    // outcome is not what this test reads, only that it held the lock.
    first.wait_with_output().unwrap();
}

// Closed-event tests use the same strict double; all store answers name a rig.
fn closed_cursor(t: &WakeTest, seq: u64) {
    fs::write(
        t.state.join("wake-closed.json"),
        json!({"last_seq":seq}).to_string(),
    )
    .unwrap();
}

fn run_closed(t: &WakeTest) -> Output {
    t.command().arg("closed").output().unwrap()
}

/// A city whose cursor is at 10 and in which nothing has closed since.
fn waiting() -> WakeTest {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    closed_watch(&mut t, 10, &[]);
    t
}

fn closed_state(t: &WakeTest) -> Value {
    serde_json::from_slice(&fs::read(t.state.join("wake-closed.json")).unwrap()).unwrap()
}

/// A run's read: the head, the last of `events` or the cursor itself, and
/// the events after the cursor, which the read takes when the head is past it.
fn closed_watch(t: &mut WakeTest, after: u64, events: &[Value]) {
    let last = events
        .iter()
        .filter_map(|event| event["seq"].as_u64())
        .max();
    let seq = last.unwrap_or(after).max(after);
    head(t, seq);
    if seq > after {
        stream(t, after, events);
    }
}

/// The stream of the events after `after`, which ends after the last.
fn stream(t: &mut WakeTest, after: u64, events: &[Value]) {
    t.answer(
        &["events", "--follow", "--after", &after.to_string()],
        json!({"stdout": events.iter().map(|event| format!("{event}\n")).collect::<String>()}),
    );
}

fn bead(id: &str, metadata: Value) -> Value {
    json!({"id": id, "status": "closed", "metadata": metadata})
}

fn closed_event(seq: u64, bead: Value, nested: bool) -> Value {
    json!({"seq":seq, "type":"bead.closed", "payload": if nested {json!({"bead":bead})} else {bead}})
}

fn answer_json(t: &mut WakeTest, args: &[&str], value: Value) {
    t.answer(args, json!({"stdout":value.to_string()}));
}

/// The three mails of case `next`, open and read, so that the case sends none:
/// a scenario about another case holds them among its open mail.
fn next_told() -> Vec<Value> {
    [
        ("mayor", "next-offer"),
        ("mayor", "next-overdue"),
        ("liaison", "next-empty"),
    ]
    .into_iter()
    .map(|(to, case)| {
        json!({"id":format!("wf-wisp-{case}"), "status":"open", "issue_type":"message",
            "assignee":to, "created_at":"2026-11-11T05:00:00Z", "labels":["read"],
            "metadata":{"mail.dedup_key": wake_key(case, case)}})
    })
    .collect()
}

/// What the sweep's one read of the open mail answers, and the doctor's read
/// of the Mayor's: `messages`, each open to the Mayor.
fn open_mail(t: &mut WakeTest, messages: Value) {
    let rows = to_recipient(messages.as_array().unwrap(), "mayor");
    let mut mayor = OPEN_MAIL.to_vec();
    mayor.extend(["--assignee", "mayor"]);
    answer_json(t, &mayor, json!(rows));
    let mut all = rows;
    all.extend(next_told());
    answer_json(t, &OPEN_MAIL, json!(all));
}

/// The records of the open sessions `sessions`, as the city's store lists
/// their beads.
fn records_of(sessions: &[Value]) -> Vec<Value> {
    sessions
        .iter()
        .filter(|row| row["closed"] == false)
        .map(|row| {
            json!({"id":row["id"], "issue_type":"session", "status":"open",
                "metadata":{"alias":row["alias"], "session_name":row["session_name"]}})
        })
        .collect()
}

/// `rows` as the store lists mail, each addressed to `name` where it names no
/// recipient of its own.
fn to_recipient(rows: &[Value], name: &str) -> Vec<Value> {
    rows.iter()
        .cloned()
        .map(|mut row| {
            if row.get("assignee").is_none() {
                row["assignee"] = json!(name);
            }
            row
        })
        .collect()
}

/// What the sessions case's two reads answer where a scenario sets none: the
/// records of `sessions` and no start failure.
fn session_reads(t: &mut WakeTest, sessions: &[Value]) {
    answer_json(
        t,
        &[
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--include-ephemeral",
            "--type",
            "session",
            "--status",
            "open",
        ],
        json!(records_of(sessions)),
    );
    answer_json(
        t,
        &[
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--type",
            "startup-health-episode",
            "--status",
            "open",
        ],
        json!([]),
    );
}

fn rigs(t: &mut WakeTest) {
    answer_json(
        t,
        &["rig", "list", "--json"],
        json!({"rigs":[
            {"name":"weforge-method", "prefix":"wm", "hq":false},
            {"name":"weforge", "prefix":"wf", "hq":true}
        ]}),
    );
}

#[test]
fn the_sweep_lists_each_scope_once() {
    let mut t = WakeTest::new();
    answer_json(
        &mut t,
        &["rig", "list", "--json"],
        json!({"rigs":[
            {"name":"weforge-method", "prefix":"wm", "hq":false},
            {"name":"weforge", "prefix":"wf", "hq":true},
            {"name":"other", "prefix":"ot", "hq":false}
        ]}),
    );
    answer_json(
        &mut t,
        &["session", "list", "--json"],
        json!({"sessions":[]}),
    );
    open_mail(&mut t, json!([]));
    session_reads(&mut t, &[]);
    let mut expected = Vec::new();
    for rig in [None, Some("weforge-method"), Some("other")] {
        let mut scope = vec!["bd"];
        if let Some(rig) = rig {
            scope.extend(["--rig", rig]);
        }
        scope.extend(["list", "--json", "-n", "0"]);
        scope.extend(["--include-ephemeral", "--exclude-type", "session,message"]);
        scope.push("--status");
        // Permit both forms so the old sweep fails on its extra reads.
        for status in [
            "open",
            "in_progress",
            "blocked",
            "deferred",
            "open,in_progress,blocked,deferred",
        ] {
            let mut args = scope.clone();
            args.push(status);
            answer_json(&mut t, &args, json!([]));
        }
        scope.push("open,in_progress,blocked,deferred");
        expected.push(scope);
    }

    success(&t.command().arg("sweep").output().unwrap());
    let calls = t
        .calls()
        .into_iter()
        .filter(|args| args[0] == "bd" && args.iter().any(|arg| arg == "list"))
        // The mail open to the Mayor is read once, apart from the scopes, and
        // so are the sessions case's own reads.
        .filter(|args| !args.iter().any(|arg| arg == "message"))
        .filter(|args| !args.iter().any(|arg| arg == "--type"))
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 3, "one list call per scope: {calls:?}");
    assert_eq!(calls, expected);
}

#[test]
fn a_charge_with_no_session_has_not_started() {
    let mut t = WakeTest::new();
    rigs(&mut t);
    answer_json(
        &mut t,
        &["session", "list", "--json"],
        json!({"sessions": []}),
    );
    let charge = json!({
        "id": "wm-charge", "status": "open", "labels": ["loop-in-city"],
        "assignee": "weforge-method.loop-in-city-hand", "comment_count": 1,
        "metadata": {"weforge.publish.slug": "loop-in-city"}
    });
    answer_json(
        &mut t,
        &[
            "bd",
            "--rig",
            "weforge-method",
            "comments",
            "wm-charge",
            "--json",
        ],
        json!([record_comment(
            "weforge-method.loop-in-city-hand",
            "alone",
            "2026-01-01T00:00:00Z"
        )]),
    );
    answer_json(
        &mut t,
        &[
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--include-ephemeral",
            "--exclude-type",
            "session,message",
            "--status",
            "open,in_progress,blocked,deferred",
        ],
        json!([charge]),
    );
    answer_json(
        &mut t,
        &[
            "bd",
            "--rig",
            "weforge-method",
            "list",
            "--json",
            "-n",
            "0",
            "--include-ephemeral",
            "--exclude-type",
            "session,message",
            "--status",
            "open,in_progress,blocked,deferred",
        ],
        json!([]),
    );
    open_mail(&mut t, json!([]));
    let body = format!(
        "Hand weforge-method.loop-in-city-hand has not started.\nRead gc --city {} session peek weforge-method.loop-in-city-hand.",
        t.city.display()
    );
    t.answer(
        &[
            "mail",
            "send",
            "mayor",
            "--from",
            "controller",
            "--dedup",
            "weforge.wake.hand-not-started.5a9284da7ce1",
            "-s",
            "loop-in-city: a hand has not started",
            "-m",
            &body,
            "--json",
        ],
        json!({}),
    );
    t.answer(&NUDGE, json!({}));

    let output = t.command().arg("sweep").output().unwrap();
    success(&output);
    let calls = t.calls();
    let mail = calls
        .iter()
        .filter(|args| args[0] == "mail")
        .collect::<Vec<_>>();
    assert_eq!(mail.len(), 1);
    // The sweep's mail goes without gc's nudge, and one nudge follows it.
    assert_eq!(t.nudges(), [json!({"to":"mayor", "by":"session"})]);
    assert!(t.state.join("wake-sweep.json").is_file());
    assert!(!t.state.join("wake-closed.json").exists());
    let record: Value =
        serde_json::from_slice(&fs::read(t.state.join("wake-sweep.json")).unwrap()).unwrap();
    assert!(record.is_object());
}

/// `gc bd show` answered for `id`, from the city's store, which gc reaches
/// with no selector, or the rig's.
fn show(t: &mut WakeTest, id: &str, value: Value) {
    let mut args = vec!["bd"];
    if !id.starts_with("wf-") {
        args.extend(["--rig", "weforge-method"]);
    }
    args.extend(["show", id, "--json"]);
    answer_json(t, &args, json!([value]));
}

fn closed_mail_args(
    t: &WakeTest,
    root: &str,
    case: &str,
    seq: u64,
    slug: Option<&str>,
) -> Vec<String> {
    use std::io::Write;
    let mut hash = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    write!(hash.stdin.take().unwrap(), "{root}:{case}:{seq}").unwrap();
    let hash = hash.wait_with_output().unwrap();
    assert!(hash.status.success());
    let hash = String::from_utf8(hash.stdout).unwrap();
    let rig = if root.starts_with("wf-") {
        "the city"
    } else {
        "weforge-method"
    };
    let lookup = if root.starts_with("wf-") {
        "bd".to_owned()
    } else {
        format!("bd --rig {rig}")
    };
    let mut body = format!(
        "A build {case} in {rig}.\nRead gc --city {} {lookup} list",
        t.city.display()
    );
    if let Some(slug) = slug {
        body.push_str(&format!(" --label {slug}"));
    }
    body.push('.');
    vec![
        "mail".into(),
        "send".into(),
        "mayor".into(),
        "--notify".into(),
        "--from".into(),
        "controller".into(),
        "--dedup".into(),
        format!("weforge.wake.closed.{}", &hash[..12]),
        "-s".into(),
        format!("{}: a build {case} in {rig}", slug.unwrap_or("wake")),
        "-m".into(),
        body,
        "--json".into(),
    ]
}

fn closed_mail(
    t: &mut WakeTest,
    root: &str,
    case: &str,
    seq: u64,
    slug: Option<&str>,
    answer: Value,
) {
    let args = closed_mail_args(t, root, case, seq, slug);
    t.answer(&args.iter().map(String::as_str).collect::<Vec<_>>(), answer);
}

fn mail_ok() -> Value {
    json!({"id":"notice-one"})
}

fn inbox(t: &mut WakeTest, unread: bool) {
    answer_json(
        t,
        &["mail", "inbox", "mayor", "--json"],
        json!({"schema_version":"1","recipient":"mayor","messages":if unread {json!([{"id":"notice-one","read":false}])} else {json!([])}}),
    );
}

fn sent(t: &WakeTest) -> Vec<Vec<String>> {
    t.calls()
        .into_iter()
        .filter(|a| a.starts_with(&["mail".into(), "send".into()]))
        .collect()
}

#[test]
fn an_attempt_skip_or_cancel_is_not_an_incident() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let events = vec![
        closed_event(
            11,
            bead(
                "wm-t1",
                json!({"gc.kind":"workflow","gc.outcome":"skipped"}),
            ),
            true,
        ),
        closed_event(
            12,
            bead(
                "wm-t2",
                json!({"gc.kind":"workflow","gc.outcome":"canceled"}),
            ),
            false,
        ),
        closed_event(
            13,
            bead(
                "wm-t3",
                json!({"gc.kind":"workflow","gc.outcome":"fail","gc.attempt":"1"}),
            ),
            true,
        ),
        closed_event(
            14,
            bead(
                "wm-t4",
                json!({"gc.kind":"workflow","gc.outcome":"pass","gc.drain_control_id":"wm-t5"}),
            ),
            true,
        ),
        closed_event(16, bead("wm-t8", json!({"gc.outcome":"fail"})), true),
    ];
    closed_watch(&mut t, 10, &events);
    success(&t.command().arg("closed").output().unwrap());
    assert!(sent(&t).is_empty());
    assert_eq!(closed_state(&t)["last_seq"], 16);
    // The head and the read: no event led to a store read.
    assert_eq!(t.calls().len(), 2);
}

fn helper_merge(t: &mut WakeTest, after: u64, seq: u64, build: Value) {
    closed_watch(
        t,
        after,
        &[closed_event(
            seq,
            bead(
                "wm-t6",
                json!({"gc.kind":"workflow","gc.outcome":"pass",
                    "weforge.publish.caller_root":"wm-t1",
                    "weforge.publish.resumed_at":"2026-11-14T03:16:00Z"}),
            ),
            true,
        )],
    );
    rigs(t);
    show(t, "wm-t1", build);
}

#[test]
fn a_resumed_publish_that_merges_after_its_build_failed_mails_the_merge() {
    // The publish parked, which closed the build's root failed; the Mayor
    // resumed it, and the helper's root closed in success with the merge.
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let mut build = root_at("closed", Some("2026-11-14T03:15:36Z"));
    build["metadata"]["gc.outcome"] = json!("fail");
    helper_merge(&mut t, 10, 11, build);
    closed_mail(
        &mut t,
        "wm-t1",
        "merged",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "mailed: build-merged weforge-method\n"
    );
    assert_eq!(sent(&t).len(), 1);
    assert_eq!(closed_state(&t)["last_seq"], 11);
}

#[test]
fn a_helper_s_merge_under_a_build_still_open_or_merged_is_left_to_the_build() {
    // The build's root reports its own end when it closes.
    for build in [root_at("open", None), {
        let mut merged = root_at("closed", Some("2026-11-14T03:30:00Z"));
        merged["metadata"]["gc.outcome"] = json!("pass");
        merged
    }] {
        let mut t = WakeTest::new();
        closed_cursor(&t, 10);
        helper_merge(&mut t, 10, 11, build);
        let output = t.command().arg("closed").output().unwrap();
        success(&output);
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "quiet: nothing stopped\n"
        );
        assert!(sent(&t).is_empty());
        assert_eq!(closed_state(&t)["last_seq"], 11);
    }
}

fn failed_build() -> WakeTest {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let root = bead(
        "wm-t1",
        json!({"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}),
    );
    let events = vec![11, 12]
        .into_iter()
        .map(|seq| {
            closed_event(
                seq,
                bead(
                    "wm-t2",
                    json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
                ),
                seq == 11,
            )
        })
        .collect::<Vec<_>>();
    closed_watch(&mut t, 10, &events);
    // Rig listing may be cached for the run or read again at each hop.
    for _ in 0..8 {
        rigs(&mut t);
    }
    show(&mut t, "wm-t1", root.clone());
    show(&mut t, "wm-t1", root);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    t
}

/// A backlog of events after seq 10, of many kinds, longer than one of gc's
/// pages of five hundred, ending in a failed build's close at 1210.
fn backlog() -> Vec<Value> {
    let mut events = (11..1210)
        .map(|seq| match seq % 7 {
            0 => closed_event(
                seq,
                bead(&format!("wm-q{seq}"), json!({"gc.outcome":"pass"})),
                true,
            ),
            _ => json!({"seq": seq, "type": "order.completed", "payload": {}}),
        })
        .collect::<Vec<_>>();
    events.push(closed_event(
        1210,
        bead(
            "wm-t2",
            json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
        ),
        true,
    ));
    events
}

/// A stream that gives the backlog after any cursor at forty events a second,
/// so that the whole of it takes thirty seconds, longer than one read may.
fn slow_stream(t: &mut WakeTest) {
    t.answer(
        &["events", "--follow", "--after", "*"],
        json!({"events": backlog(), "line_ms": 25, "sleep_after_secs": 60}),
    );
}

/// The cursor a read cut short by its bound left, after more than a page and
/// short of the head.
fn cut_short(t: &WakeTest) -> u64 {
    let through = closed_state(t)["last_seq"].as_u64().unwrap();
    assert!((510..1210).contains(&through), "read through {through}");
    through
}

#[test]
fn a_run_far_behind_the_head_catches_up_over_its_runs() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    for _ in 0..2 {
        head(&mut t, 1210);
        slow_stream(&mut t);
    }
    for _ in 0..8 {
        rigs(&mut t);
    }
    let root = bead(
        "wm-t1",
        json!({"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}),
    );
    show(&mut t, "wm-t1", root.clone());
    show(&mut t, "wm-t1", root);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        1210,
        Some("loop-in-city"),
        mail_ok(),
    );
    // The first run reads what its bound allows, moves its cursor over it,
    // and says how far behind it is.
    let output = run_closed(&t);
    success(&output);
    let through = cut_short(&t);
    assert_eq!(
        stdout(&output),
        format!("behind: read through {through}, the head is 1210\nquiet: nothing stopped\n")
    );
    assert!(sent(&t).is_empty());
    // The next goes on from there, reaches the head and mails the failure.
    let output = run_closed(&t);
    success(&output);
    assert!(
        t.calls().contains(
            &["events", "--follow", "--after", &through.to_string()]
                .map(String::from)
                .to_vec()
        ),
        "{:?}",
        t.calls()
    );
    assert!(
        stdout(&output).contains("mailed: build-failed weforge-method"),
        "{}",
        stdout(&output)
    );
    assert_eq!(sent(&t).len(), 1);
    assert_eq!(closed_state(&t)["last_seq"], 1210);
}

#[test]
fn a_check_far_behind_the_head_catches_up_over_its_checks() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    for _ in 0..2 {
        head(&mut t, 1210);
        slow_stream(&mut t);
    }
    // The first check is not due: it read only closes that end no build.
    let output = due(&t, "closed");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let through = cut_short(&t);
    // The second reads on to the failure and is due, its cursor before it.
    let output = due(&t, "closed");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert!(
        t.calls().contains(
            &["events", "--follow", "--after", &through.to_string()]
                .map(String::from)
                .to_vec()
        )
    );
    assert_eq!(closed_state(&t)["last_seq"], 1209);
}

#[test]
fn a_second_close_under_a_failed_root_mails_nothing_once_the_first_is_read() {
    // A failed step and its root close a moment apart: one failure, one mail,
    // read or not.
    let mut t = failed_build();
    inbox(&mut t, false);
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("folded: build-failed weforge-method")
    );
    assert_eq!(sent(&t).len(), 1);
    assert_eq!(closed_state(&t)["last_seq"], 12);
    assert_eq!(closed_state(&t)["last_mail"]["wm-t1"], "notice-one");
}

fn failure_under(t: &mut WakeTest, after: u64, seq: u64, root: Value) {
    closed_watch(
        t,
        after,
        &[closed_event(
            seq,
            bead(
                "wm-t2",
                json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
            ),
            true,
        )],
    );
    rigs(t);
    show(t, "wm-t1", root);
}

fn root_at(status: &str, closed_at: Option<&str>) -> Value {
    let mut root = json!({"id":"wm-t1", "status":status,
        "metadata":{"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}});
    if let Some(at) = closed_at {
        root["closed_at"] = json!(at);
    }
    root
}

#[test]
fn a_build_mails_once_per_close_of_its_root() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    // A step fails while its root is still open: the build's failure is mailed.
    failure_under(&mut t, 10, 11, root_at("open", None));
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&t.command().arg("closed").output().unwrap());
    // The root's own failed close follows while that mail is unread: it folds.
    t.answers.clear();
    failure_under(
        &mut t,
        11,
        12,
        root_at("closed", Some("2026-11-12T19:42:43Z")),
    );
    inbox(&mut t, true);
    success(&t.command().arg("closed").output().unwrap());
    // The Mayor reads it; every later close beneath that closed root is the
    // same failure.
    t.answers.clear();
    failure_under(
        &mut t,
        12,
        13,
        root_at("closed", Some("2026-11-12T19:42:43Z")),
    );
    inbox(&mut t, false);
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(sent(&t).len(), 1);
    // A root closed again, after a resume, is a new failure.
    t.answers.clear();
    failure_under(
        &mut t,
        13,
        14,
        root_at("closed", Some("2026-11-12T20:30:00Z")),
    );
    inbox(&mut t, false);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        14,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(sent(&t).len(), 2);
    assert_eq!(closed_state(&t)["failed"]["wm-t1"], "2026-11-12T20:30:00Z");
}

#[test]
fn a_failure_mailed_while_its_root_was_open_and_read_does_not_hide_the_root_s_close() {
    // The Mayor read the mail and resumed the build; when the root later
    // closes failed, the build has ended, and that is mailed.
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    failure_under(&mut t, 10, 11, root_at("open", None));
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&t.command().arg("closed").output().unwrap());
    t.answers.clear();
    failure_under(
        &mut t,
        11,
        12,
        root_at("closed", Some("2026-11-12T21:00:00Z")),
    );
    inbox(&mut t, false);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        12,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(sent(&t).len(), 2);
}

#[test]
fn unread_failure_is_folded_and_the_closed_mail_carries_no_id() {
    let mut t = failed_build();
    inbox(&mut t, true);
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("folded: build-failed weforge-method")
    );
    let mails = sent(&t);
    assert_eq!(mails.len(), 1);
    for arg in &mails[0] {
        for id in ["wm-t1", "wm-t2"] {
            assert!(!arg.contains(id), "{arg}");
        }
    }
    assert_eq!(closed_state(&t)["last_seq"], 12);
    assert_eq!(t.nudges().len(), 1, "a nudged mail folds in silence");
}

fn one_failure(t: &mut WakeTest, after: u64, seq: u64) {
    closed_watch(
        t,
        after,
        &[closed_event(
            seq,
            bead(
                "wm-t2",
                json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
            ),
            true,
        )],
    );
    rigs(t);
    show(
        t,
        "wm-t1",
        bead(
            "wm-t1",
            json!({"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}),
        ),
    );
}

#[test]
fn an_unread_mail_never_nudged_is_nudged_before_it_folds() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    one_failure(&mut t, 10, 11);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        json!({"notified": false}),
    );
    t.answer(&NUDGE, json!({"code": 1, "stderr": "store unavailable\n"}));
    assert_eq!(
        t.command().arg("closed").output().unwrap().status.code(),
        Some(1)
    );
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert_eq!(closed_state(&t)["last_mail"]["wm-t1"], "notice-one");
    assert!(t.nudges().is_empty());
    // The retry finds that mail unread and never nudged, and nudges it.
    t.answers.clear();
    one_failure(&mut t, 10, 11);
    inbox(&mut t, true);
    t.answer(&NUDGE, json!({}));
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert_eq!(output.stdout, b"nudged: build-failed weforge-method\n");
    assert_eq!(closed_state(&t)["last_seq"], 11);
    assert_eq!(t.nudges(), vec![json!({"to":"mayor","by":"session"})]);
    // A later failure while it stays unread folds in silence.
    t.answers.clear();
    one_failure(&mut t, 11, 12);
    inbox(&mut t, true);
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert_eq!(output.stdout, b"folded: build-failed weforge-method\n");
    assert_eq!(closed_state(&t)["last_seq"], 12);
    assert_eq!(t.nudges().len(), 1);
    assert_eq!(sent(&t).len(), 1);
}

fn replay(name: &str) -> (WakeTest, Output) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/wake")
        .join(name);
    let events = fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect::<Vec<_>>();
    let mut t = WakeTest::new();
    let after = events[0]["seq"].as_u64().unwrap() - 1;
    closed_cursor(&t, after);
    let closed = events
        .iter()
        .filter(|e| e["type"] == "bead.closed")
        .map(|e| closed_event(e["seq"].as_u64().unwrap(), e["payload"].clone(), true))
        .collect::<Vec<_>>();
    closed_watch(&mut t, after, &closed);
    let mut states = std::collections::HashMap::<String, Value>::new();
    for event in &events {
        let b = &event["payload"];
        states.insert(b["id"].as_str().unwrap().into(), b.clone());
        if event["type"] != "bead.closed" {
            continue;
        }
        let m = &b["metadata"];
        let merge = m["gc.outcome"] == "pass"
            && m["gc.kind"] == "workflow"
            && [
                "gc.root_bead_id",
                "gc.drain_control_id",
                "weforge.publish.caller_root",
            ]
            .iter()
            .all(|k| m.get(k).is_none());
        let failure = m["gc.outcome"] == "fail"
            && m.get("gc.attempt").is_none()
            && (m["gc.kind"] == "workflow" || m.get("gc.root_bead_id").is_some());
        // A publish helper's merge is its build's when the build failed first.
        let helper = m["gc.outcome"] == "pass"
            && m["gc.kind"] == "workflow"
            && ["gc.root_bead_id", "gc.drain_control_id"]
                .iter()
                .all(|k| m.get(k).is_none())
            && m.get("weforge.publish.caller_root").is_some();
        if !merge && !failure && !helper {
            continue;
        }
        rigs(&mut t);
        let mut root = b.clone();
        if helper {
            let caller = m["weforge.publish.caller_root"].as_str().unwrap();
            root = states
                .get(caller)
                .expect("replay build is known at the helper's close")
                .clone();
            show(&mut t, caller, root.clone());
            if root["status"] != "closed" || root["metadata"]["gc.outcome"] != "fail" {
                continue;
            }
        }
        let merge = merge || helper;
        if failure {
            let mut id = m["gc.root_bead_id"]
                .as_str()
                .unwrap_or(b["id"].as_str().unwrap())
                .to_string();
            loop {
                root = states
                    .get(&id)
                    .expect("replay root is known at the event")
                    .clone();
                show(&mut t, &id, root.clone());
                if let Some(drain) = root["metadata"]["gc.drain_control_id"].as_str() {
                    let control = states
                        .get(drain)
                        .expect("replay drain is known at the event");
                    show(&mut t, drain, control.clone());
                    id = control["metadata"]["gc.root_bead_id"]
                        .as_str()
                        .unwrap()
                        .into();
                } else if let Some(caller) =
                    root["metadata"]["weforge.publish.caller_root"].as_str()
                {
                    id = caller.into();
                } else {
                    break;
                }
            }
        }
        let slug = root["metadata"]["weforge.publish.slug"].as_str();
        if slug.is_none()
            && let Some(convoy) = root["metadata"]["gc.input_convoy_id"].as_str()
        {
            answer_json(
                &mut t,
                &[
                    "bd",
                    "--rig",
                    "weforge-method",
                    "dep",
                    "list",
                    convoy,
                    "--type",
                    "tracks",
                    "--json",
                ],
                json!([]),
            );
        }
        inbox(&mut t, true);
        closed_mail(
            &mut t,
            root["id"].as_str().unwrap(),
            if merge { "merged" } else { "failed" },
            event["seq"].as_u64().unwrap(),
            slug,
            mail_ok(),
        );
    }
    let output = t.command().arg("closed").output().unwrap();
    (t, output)
}

#[test]
fn the_night_mails_once_for_each_failure() {
    for name in ["part3-run1.jsonl", "part3-run2.jsonl", "part3-run3.jsonl"] {
        let (t, output) = replay(name);
        success(&output);
        let mails = sent(&t);
        assert_eq!(mails.len(), 1, "{name}");
        assert!(
            mails[0]
                .iter()
                .any(|a| a.contains(": a build failed in weforge-method")),
            "{name}"
        );
        if name == "part3-run1.jsonl" {
            assert!(
                String::from_utf8_lossy(&output.stdout)
                    .contains("folded: build-failed weforge-method")
            );
        }
    }
}

#[test]
fn each_clean_build_mails_once_for_its_merge() {
    for name in ["part3-run4.jsonl", "part4.jsonl", "drill.jsonl"] {
        let (t, output) = replay(name);
        success(&output);
        let mails = sent(&t);
        assert_eq!(mails.len(), 1, "{name}");
        assert!(
            mails[0]
                .iter()
                .any(|a| a == "parking-recovery: a build merged in weforge-method"),
            "{name}"
        );
    }
}

#[test]
fn an_item_root_and_the_helper_fold_into_their_build() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    closed_watch(
        &mut t,
        10,
        &[
            closed_event(
                11,
                bead(
                    "wm-t2",
                    json!({"gc.kind":"workflow","gc.outcome":"fail","gc.drain_control_id":"wf-t3"}),
                ),
                true,
            ),
            closed_event(
                12,
                bead(
                    "wm-t4",
                    json!({"gc.outcome":"fail","gc.root_bead_id":"wf-t5"}),
                ),
                true,
            ),
        ],
    );
    for _ in 0..8 {
        rigs(&mut t);
    }
    show(
        &mut t,
        "wm-t2",
        bead(
            "wm-t2",
            json!({"gc.kind":"workflow","gc.drain_control_id":"wf-t3"}),
        ),
    );
    show(
        &mut t,
        "wf-t3",
        bead("wf-t3", json!({"gc.root_bead_id":"wm-t1"})),
    );
    show(
        &mut t,
        "wf-t5",
        bead(
            "wf-t5",
            json!({"gc.kind":"workflow","weforge.publish.caller_root":"wm-t1"}),
        ),
    );
    for _ in 0..2 {
        show(
            &mut t,
            "wm-t1",
            bead(
                "wm-t1",
                json!({"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}),
            ),
        );
    }
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    inbox(&mut t, true);
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(sent(&t).len(), 1);
    assert_eq!(closed_state(&t)["last_mail"]["wm-t1"], "notice-one");
}

#[test]
fn the_slug_comes_from_the_root_or_the_convoys_first_task() {
    for root_slug in [true, false] {
        let mut t = WakeTest::new();
        closed_cursor(&t, 10);
        rigs(&mut t);
        let metadata = if root_slug {
            json!({"gc.kind":"workflow","gc.outcome":"pass","weforge.publish.slug":"loop-in-city","gc.input_convoy_id":"wf-t2"})
        } else {
            json!({"gc.kind":"workflow","gc.outcome":"pass","gc.input_convoy_id":"wf-t2"})
        };
        closed_watch(
            &mut t,
            10,
            &[closed_event(11, bead("wm-t1", metadata), true)],
        );
        if !root_slug {
            answer_json(
                &mut t,
                &["bd", "dep", "list", "wf-t2", "--type", "tracks", "--json"],
                json!([{"id":"wm-t3","dependency_type":"tracks"},{"id":"wm-t4","dependency_type":"tracks"}]),
            );
            let mut task = bead("wm-t3", json!({}));
            task["labels"] = json!(["member:weforge-method", "loop-in-city"]);
            show(&mut t, "wm-t3", task);
        }
        closed_mail(
            &mut t,
            "wm-t1",
            "merged",
            11,
            Some("loop-in-city"),
            mail_ok(),
        );
        success(&t.command().arg("closed").output().unwrap());
        assert_eq!(sent(&t).len(), 1);
        if root_slug {
            assert!(!t.calls().iter().any(|a| a.iter().any(|v| v == "dep")));
        }
    }
}

#[test]
fn a_merge_always_mails_and_city_scope_has_a_readable_name() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    rigs(&mut t);
    let mut state = closed_state(&t);
    state["last_mail"] = json!({"wf-t1":"notice-one"});
    fs::write(t.state.join("wake-closed.json"), state.to_string()).unwrap();
    closed_watch(
        &mut t,
        10,
        &[closed_event(
            11,
            bead("wf-t1", json!({"gc.kind":"workflow","gc.outcome":"pass"})),
            false,
        )],
    );
    closed_mail(&mut t, "wf-t1", "merged", 11, None, mail_ok());
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(sent(&t).len(), 1);
    assert!(!t.calls().iter().any(|a| a.iter().any(|v| v == "inbox")));
}

#[test]
fn the_closed_mail_carries_no_id() {
    for name in [
        "part3-run1.jsonl",
        "part3-run2.jsonl",
        "part3-run3.jsonl",
        "part3-run4.jsonl",
        "part4.jsonl",
        "drill.jsonl",
    ] {
        let (t, output) = replay(name);
        success(&output);
        let text = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/wake")
                .join(name),
        )
        .unwrap();
        let events = text
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .collect::<Vec<_>>();
        let mut ids = std::collections::HashSet::new();
        for e in &events {
            ids.insert(e["payload"]["id"].as_str().unwrap());
            for key in [
                "gc.root_bead_id",
                "gc.drain_control_id",
                "gc.input_convoy_id",
                "weforge.publish.caller_root",
            ] {
                if let Some(id) = e["payload"]["metadata"][key]
                    .as_str()
                    .filter(|s| !s.is_empty())
                {
                    ids.insert(id);
                }
            }
        }
        for args in sent(&t) {
            for arg in args {
                for id in &ids {
                    assert!(!arg.contains(id), "{name}: mail contains {id}");
                }
            }
        }
    }
}

#[test]
fn a_send_cut_off_before_its_nudge_is_nudged_when_retried() {
    for read in [false, true] {
        let mut t = WakeTest::new();
        closed_cursor(&t, 10);
        one_failure(&mut t, 10, 11);
        // gc writes the mail, then the call ends before its nudge.
        closed_mail(
            &mut t,
            "wm-t1",
            "failed",
            11,
            Some("loop-in-city"),
            json!({"code": 1, "stderr": "timed out\n"}),
        );
        assert_eq!(
            t.command().arg("closed").output().unwrap().status.code(),
            Some(1)
        );
        assert!(t.nudges().is_empty());
        assert_eq!(closed_state(&t)["last_seq"], 10);
        t.answers.clear();
        one_failure(&mut t, 10, 11);
        // The retry is the same mail: gc suppresses it and nudges nothing.
        closed_mail(
            &mut t,
            "wm-t1",
            "failed",
            11,
            Some("loop-in-city"),
            json!({"already_done": true, "id": "notice-one"}),
        );
        inbox(&mut t, !read);
        t.answer(&NUDGE, json!({}));
        let output = t.command().arg("closed").output().unwrap();
        success(&output);
        assert_eq!(closed_state(&t)["last_seq"], 11);
        if read {
            assert!(t.nudges().is_empty(), "a read mail needs no turn");
        } else {
            assert_eq!(t.nudges(), vec![json!({"to":"mayor","by":"session"})]);
            assert_eq!(
                output.stdout,
                b"mailed: build-failed weforge-method\nnudged: build-failed weforge-method\n"
            );
        }
    }
}

#[test]
fn a_failed_closed_send_keeps_progress_and_retries_the_same_incident() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    one_failure(&mut t, 10, 11);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        json!({"code":1,"stderr":"mail service unavailable"}),
    );
    let output = t.command().arg("closed").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert!(closed_state(&t).get("failed").is_none());
    t.answers.clear();
    one_failure(&mut t, 10, 11);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(closed_state(&t)["last_seq"], 11);
    let mails = sent(&t);
    assert_eq!(mails.len(), 2);
    assert_eq!(mails[0], mails[1], "retry uses the same dedup key");
}

#[test]
fn a_failed_ancestry_lookup_keeps_the_closed_event_for_retry() {
    let mut t = failed_build();
    let key = json!([
        "gc",
        [
            "--city",
            t.city.to_str().unwrap(),
            "bd",
            "--rig",
            "weforge-method",
            "show",
            "wm-t1",
            "--json"
        ]
    ])
    .to_string();
    t.answers
        .insert(key, json!([{"code":1,"stderr":"store unavailable"}]));
    let output = t.command().arg("closed").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert!(sent(&t).is_empty());
}

#[test]
fn the_closed_state_survives_a_bad_later_event_and_ignores_old_sequences() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    head(&mut t, 12);
    stream(
        &mut t,
        10,
        &[
            closed_event(
                10,
                bead("wm-t1", json!({"gc.kind":"workflow","gc.outcome":"pass"})),
                true,
            ),
            closed_event(11, bead("wm-t2", json!({"gc.outcome":"skipped"})), true),
            json!({"payload":{"bead":{"private":"not a valid event"}}}),
        ],
    );
    let output = t.command().arg("closed").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(closed_state(&t)["last_seq"], 11);
    assert!(sent(&t).is_empty());
    assert!(!String::from_utf8_lossy(&output.stderr).contains("private"));
}

/// A charge's record as a comment of the bead, in the fragment's form.
fn record_comment(alias: &str, works: &str, at: &str) -> Value {
    let works = match works {
        "alone" => "alone",
        _ => "with a person",
    };
    json!({"id":"c-record", "author":"mayor", "created_at":at,
        "text": format!("Charge for {alias}\nWorks: {works}\nCharge: below\nDo the work.")})
}

/// What the quiet case's mail says of a wait the sweep can read.
const QUIET_WAITS: &str = "If it waits on something the store can check, record that on its bead, as a blocking dependency, with gc weforge-method wait --for, or, for a time, as a due date, and the sweep reads it as waiting.\n";

// A sweep run answers only the calls this scenario permits. Repeated runs keep
// the program's state, while giving each run a fresh strict command fixture.
struct SweepTest {
    t: WakeTest,
    beads: Vec<Value>,
    city_beads: Vec<Value>,
    sessions: Vec<Value>,
    now: String,
    quiet: Option<String>,
    messages: Vec<Value>,
    roots: Vec<Value>,
    checks: Option<Value>,
    // Answers that replace the scenario's own, by the gc call they stand for.
    replaced: Vec<(Vec<&'static str>, Value)>,
    mail_failure: bool,
    // The mail exists, so gc suppresses the send and nudges nothing.
    mail_duplicate: bool,
    mail_delay: u64,
    // Whether the three mails of case `next` are open already, so that the
    // case sends none: a scenario about another case leaves it so.
    next_told: bool,
    // What the nudge after the run's mail answers.
    nudge: Value,
    // The runs in a row a case has been skipped, for the mail that tells it.
    skipped_runs: u32,
    // More mails the run may send, each by its case.
    also: Vec<String>,
    // The comments of a bead, by its ID, as `gc bd comments` lists them.
    comments: Vec<(String, Value)>,
    // The alias the uncharged hand's mail is answered for.
    uncharged: &'static str,
    // What the mail of case `meter-stopped` concerns: a meter's ID, a failing
    // reader's provider, or the readings themselves.
    stopped: &'static str,
    // Why that mail says it has stopped.
    stopped_why: String,
    // Further stops, each the next mail of case `meter-stopped` in the run, as
    // a meter's ID and why.
    stops: Vec<(&'static str, String)>,
    // The city's open session records, as `gc bd list --type session` lists
    // them, and its open start-failure records.
    records: Vec<Value>,
    episodes: Vec<Value>,
    // The mail open to the liaison, as `gc bd list --type message` lists it;
    // `messages` holds the Mayor's and any that names another recipient.
    liaison_messages: Vec<Value>,
    // Whom the mail of case `prompt` goes to, and what its key concerns.
    prompt_to: &'static str,
    prompt_identity: String,
    // The turning of a credit condition the next credit mails are for: the
    // first turning on is 0, and a later one's identity carries it.
    credit_turn: u32,
    // What `gc doctor` answers the boot's report, and the start the report is
    // for, as the log's event recorded it.
    doctor: Value,
    boot_start: String,
}

impl SweepTest {
    fn new() -> Self {
        let t = WakeTest::new();
        t.h.link("bd");
        Self {
            t,
            beads: vec![],
            city_beads: vec![],
            sessions: vec![],
            now: "2026-11-11T06:00:00Z".into(),
            quiet: None,
            messages: vec![],
            roots: vec![],
            checks: None,
            replaced: vec![],
            mail_failure: false,
            mail_duplicate: false,
            mail_delay: 0,
            nudge: json!({}),
            skipped_runs: 3,
            also: vec![],
            comments: vec![],
            uncharged: "weforge-method.late-hand",
            stopped: "claude",
            stopped_why: "its newest reading is from 2026-11-11T04:00:00Z, more than 2 hours old"
                .into(),
            stops: vec![],
            next_told: true,
            records: vec![],
            episodes: vec![],
            liaison_messages: vec![],
            prompt_to: "mayor",
            prompt_identity: PROMPT_IDENTITY.into(),
            credit_turn: 0,
            doctor: doctor_answer(&[]),
            boot_start: BOOT_START.into(),
        }
    }

    // A second hand's bead, whose charge's record is the comment `text`, made
    // at `at`; with neither, a bead with no comment.
    fn late_charge(&mut self, comment: Option<(&str, &str)>) {
        self.beads.push(json!({"id":"wm-late", "status":"open",
            "assignee":"weforge-method.late-hand", "labels":["late-change"],
            "comment_count": u64::from(comment.is_some()),
            "metadata":{"weforge.publish.slug":"late-change"}}));
        if let Some((text, at)) = comment {
            self.comments.push((
                "wm-late".into(),
                json!([{"id":"c-1", "author":"mayor", "text":text, "created_at":at}]),
            ));
        }
    }

    // A hand's bead whose charge's record says it works `works`, made at `at`.
    fn charge_with(&mut self, status: &str, works: &str, at: &str) {
        self.beads.push(json!({"id":"wm-charge", "status":status,
            "assignee":"weforge-method.loop-in-city-hand", "labels":["loop-in-city"],
            "comment_count": 1,
            "metadata":{"weforge.publish.slug":"loop-in-city"}}));
        self.comments.retain(|(id, _)| id != "wm-charge");
        self.comments.push((
            "wm-charge".into(),
            json!([record_comment(
                "weforge-method.loop-in-city-hand",
                works,
                at
            )]),
        ));
    }

    fn charge(&mut self, status: &str) {
        self.charge_with(status, "alone", "2026-11-11T05:00:00Z");
    }

    fn session(&mut self, state: &str, at: &str) {
        self.sessions = vec![
            json!({"id":"s-hand", "alias":"weforge-method.loop-in-city-hand", "closed":false,
            "state":state, "last_active":at, "created_at":"2026-11-11T05:00:00Z"}),
        ];
    }

    fn run(&mut self, mail: Option<&str>) -> Output {
        self.command(mail).output().unwrap()
    }

    fn command(&mut self, mail: Option<&str>) -> Command {
        self.command_with_answers(mail, |_| {})
    }

    fn command_with_answers(
        &mut self,
        mail: Option<&str>,
        extra: impl FnOnce(&mut WakeTest),
    ) -> Command {
        self.t.answers.clear();
        rigs(&mut self.t);
        answer_json(
            &mut self.t,
            &["session", "list", "--json"],
            json!({"sessions":self.sessions}),
        );
        // A bead is as young as the run where a scenario gives it no last
        // update, so that no wait of it is old enough to tell of.
        let listed = |beads: &[Value]| {
            beads
                .iter()
                .filter(|b| b["status"] != "closed")
                .cloned()
                .map(|mut bead| {
                    if bead.get("updated_at").is_none() {
                        bead["updated_at"] = json!(self.now);
                    }
                    bead
                })
                .collect::<Vec<_>>()
        };
        let (city, rig) = (listed(&self.city_beads), listed(&self.beads));
        answer_json(
            &mut self.t,
            &[
                "bd",
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--exclude-type",
                "session,message",
                "--status",
                "open,in_progress,blocked,deferred",
            ],
            json!(city),
        );
        answer_json(
            &mut self.t,
            &[
                "bd",
                "--rig",
                "weforge-method",
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--exclude-type",
                "session,message",
                "--status",
                "open,in_progress,blocked,deferred",
            ],
            json!(rig),
        );
        for root in &self.roots {
            show(&mut self.t, root["id"].as_str().unwrap(), root.clone());
        }
        // Each listed session has its record, beside those a scenario sets.
        let mut records = records_of(&self.sessions);
        records.extend(self.records.iter().cloned());
        // The sessions case's own reads, answered by default as the other
        // cases' are, so that a scenario that sets none sees none.
        answer_json(
            &mut self.t,
            &[
                "bd",
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--type",
                "session",
                "--status",
                "open",
            ],
            json!(records),
        );
        answer_json(
            &mut self.t,
            &[
                "bd",
                "list",
                "--json",
                "-n",
                "0",
                "--type",
                "startup-health-episode",
                "--status",
                "open",
            ],
            json!(self.episodes),
        );
        // The open mail of every recipient, read once.
        let mut open = to_recipient(&self.messages, "mayor");
        open.extend(to_recipient(&self.liaison_messages, "liaison"));
        if self.next_told {
            open.extend(next_told());
        }
        for mail in &mut open {
            if mail.get("created_at").is_none() {
                mail["created_at"] = json!(self.now);
            }
            if mail.get("id").is_none() {
                mail["id"] = json!("wf-wisp-mail");
            }
        }
        answer_json(&mut self.t, &OPEN_MAIL, json!(open));
        // The boot's report asks `gc doctor` for the three checks of the store,
        // the sessions and the orders, answered by default as a pass.
        answer_json(&mut self.t, &BOOT_DOCTOR, self.doctor.clone());
        let mut mails = self.also.clone();
        if let Some(case) = mail {
            mails.push(case.to_owned());
        }
        // A city bead's comments are read with no selector: gc refuses the
        // city's own name after --rig.
        for (id, comments) in &self.comments {
            let mut args = vec!["bd"];
            if !id.starts_with("wf-") {
                args.extend(["--rig", "weforge-method"]);
            }
            args.extend(["comments", id, "--json"]);
            answer_json(&mut self.t, &args, comments.clone());
        }
        for case in &mails {
            let case = case.as_str();
            if case == "meter-stopped" && !self.stops.is_empty() {
                (self.stopped, self.stopped_why) = self.stops.remove(0);
            }
            if case == "check-due" {
                self.due_mail();
                continue;
            }
            let words = match case {
                "hand-not-started" => "has not started",
                "hand-quiet" => "is quiet",
                "hand-gone" => "is gone",
                "hand-waited" => "can be woken",
                "step-blocked" => "is blocked",
                "check-down" => "is down",
                "hand-uncharged" => "has no charge's record the sweep can read",
                "session-quarantined"
                | "session-held"
                | "session-provider-error"
                | "session-failing"
                | "step-stalled"
                | "worker-stranded" => "does not come back",
                "prompt" => "waits on a prompt",
                "boot" => "was started",
                "meter-stopped" => "has stopped",
                "credit-exhausted" | "credit-spike" | "credit-drift" => "is told",
                "case-unwatched" => "is not being watched",
                _ => panic!("unknown case"),
            };
            let credit_identity = format!(
                "gemini-api:{}{}",
                match case {
                    "credit-exhausted" => "exhausted-402",
                    "credit-spike" => "spike",
                    _ => "drift",
                },
                match self.credit_turn {
                    0 => String::new(),
                    turn => format!("#{turn}"),
                }
            );
            let identity = match case {
                "step-blocked" | "step-stalled" => "wm-step",
                "worker-stranded" => "wm-sess",
                "hand-uncharged" => self.uncharged,
                "meter-stopped" => self.stopped,
                "credit-exhausted" | "credit-spike" | "credit-drift" => &credit_identity,
                "prompt" => &self.prompt_identity,
                "boot" => &self.boot_start,
                "check-down" => "machine",
                "case-unwatched" => "checks",
                _ => "weforge-method.loop-in-city-hand",
            };
            // The credit case's three mails are told by one case and each by
            // its condition.
            let key = wake_key(
                if case.starts_with("credit-") {
                    "credit"
                } else {
                    case
                },
                identity,
            );
            let subject = if case == "check-down" {
                "wake: a check is down".into()
            } else if case == "meter-stopped" && self.stopped == "readings" {
                "wake: the capacity readings cannot be read".into()
            } else if case == "meter-stopped" && self.stopped == "claude:Fable" {
                "wake: Fable has stopped".into()
            } else if case == "meter-stopped" && self.stopped == "gemini-api" {
                "wake: Gemini API has stopped".into()
            } else if case == "meter-stopped" {
                "wake: Claude has stopped".into()
            } else if case == "case-unwatched" {
                "wake: the checks case is not being watched".into()
            } else if case == "hand-uncharged"
                || case == "prompt"
                || case == "boot"
                || case.starts_with("credit-")
                || case.starts_with("session-")
                || matches!(case, "step-stalled" | "worker-stranded")
            {
                // Its words are the program's: the tests read its facts.
                "*".into()
            } else if case == "step-blocked" {
                "loop-in-city: a step is blocked in weforge-method".into()
            } else {
                format!("loop-in-city: a hand {words}")
            };
            let waits = if case == "hand-quiet" {
                QUIET_WAITS
            } else {
                ""
            };
            let body = format!(
                "Hand weforge-method.loop-in-city-hand {words}.\n{waits}Read gc --city {} session peek weforge-method.loop-in-city-hand.",
                self.t.city.display()
            );
            let body = if case == "check-down" {
                "A check is down.\nCheck: machine.".into()
            } else if case == "meter-stopped" && self.stopped == "readings" {
                format!(
                    "The capacity readings cannot be read, so no meter can be told.\nRead gc --city {} weforge-method capacity.",
                    self.t.city.display()
                )
            } else if case == "meter-stopped" {
                let label = match self.stopped {
                    "claude:Fable" => "Fable",
                    "gemini-api" => "Gemini API",
                    _ => "Claude",
                };
                format!(
                    "{label} has stopped: {}.\nRead gc --city {} weforge-method capacity.",
                    self.stopped_why,
                    self.t.city.display()
                )
            } else if case == "hand-waited" {
                format!(
                    "Hand weforge-method.loop-in-city-hand {words}: what its bead waited for has happened.\nWake it with gc --city {} session wake weforge-method.loop-in-city-hand.",
                    self.t.city.display()
                )
            } else if case == "case-unwatched" {
                format!(
                    "The checks case of the sweep was skipped at {} runs in a row, so it is not being watched.\nThe reason is on the skipped: checks line of the sweep's last run.",
                    self.skipped_runs
                )
            } else if case == "hand-uncharged"
                || case == "prompt"
                || case == "boot"
                || case.starts_with("credit-")
                || case.starts_with("session-")
                || matches!(case, "step-stalled" | "worker-stranded")
            {
                "*".into()
            } else if case == "step-blocked" {
                format!(
                    "A step is blocked in weforge-method.\nRead gc --city {} bd --rig weforge-method list --label loop-in-city.",
                    self.t.city.display()
                )
            } else {
                body
            };
            let to = if case == "prompt" {
                self.prompt_to
            } else {
                "mayor"
            };
            // The sweep's mail goes without gc's nudge, which the run makes
            // itself after it, so that it can record when.
            let mut send = vec!["mail", "send", to];
            send.extend([
                "--from",
                "controller",
                "--dedup",
                &key,
                "-s",
                &subject,
                "-m",
                &body,
                "--json",
            ]);
            self.t.answer(
                &send,
                if self.mail_failure {
                    json!({"code":1,"stderr":"mail unavailable"})
                } else if self.mail_duplicate {
                    json!({"already_done":true})
                } else {
                    json!({"sleep_after_secs":self.mail_delay})
                },
            );
        }
        // The one nudge that follows a run's mail to each recipient.
        for to in ["mayor", "liaison"] {
            self.t.answer(
                &["session", "nudge", to, "You have mail from controller"],
                self.nudge.clone(),
            );
        }
        if let Some(answer) = &self.checks {
            let key = json!([
                "curl",
                [
                    "--silent",
                    "--show-error",
                    "--fail",
                    "--max-time",
                    "30",
                    "--config",
                    "-",
                    "https://healthchecks.io/api/v3/checks/"
                ]
            ])
            .to_string();
            self.t.answers.insert(key, json!([answer]));
        }
        for (args, answer) in &self.replaced {
            let mut full = vec!["--city", self.t.city.to_str().unwrap()];
            full.extend_from_slice(args);
            self.t
                .answers
                .insert(json!(["gc", full]).to_string(), json!([answer]));
        }
        extra(&mut self.t);
        let mut command = self.t.command();
        if self.checks.is_some() {
            command.env(
                "WEFORGE_WAKE_CHECKS_KEY",
                self.t.h.root.path().join("checks-key"),
            );
        }
        command.arg("sweep").env("WEFORGE_NOW", &self.now);
        if let Some(quiet) = &self.quiet {
            command.env("WEFORGE_WAKE_QUIET", quiet);
        }
        command
    }

    /// The `mail send` calls the runs made, in order, as their arguments.
    fn sends(&self) -> Vec<Vec<String>> {
        self.t
            .h
            .calls()
            .iter()
            .filter(|call| call["tool"] == "gc" && call["argv"][2] == "mail")
            .filter(|call| call["argv"][3] == "send")
            .map(|call| {
                call["argv"].as_array().unwrap()[2..]
                    .iter()
                    .map(|arg| arg.as_str().unwrap().to_string())
                    .collect()
            })
            .collect()
    }

    fn mails(&self) -> usize {
        self.t
            .h
            .calls()
            .iter()
            .filter(|call| call["tool"] == "gc" && call["argv"][2] == "mail")
            .count()
    }
}

/// A session's record as the city's store lists it: the alias it is for and
/// the metadata that says why it sleeps.
fn session_record(alias: &str, metadata: Value) -> Value {
    let mut metadata = metadata;
    metadata["alias"] = json!(alias);
    metadata["session_name"] = json!("s-record");
    json!({"id":"wm-record", "status":"open", "issue_type":"session", "metadata":metadata})
}

/// The facts a session's mail carries, where a reader finds them: its key
/// names the case and the alias and holds no time, and its words name the
/// alias. Nothing else is asserted of the words.
fn assert_session_mail(t: &SweepTest, case: &str, alias: &str) {
    let key = wake_key(case, alias);
    let sends = t.sends();
    let send = sends
        .iter()
        .find(|args| dedup_of(args) == key)
        .unwrap_or_else(|| panic!("no mail for {key}: {sends:?}"));
    let body = &send[send.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert!(body.contains(alias), "{body}");
    assert_mail_omits_city(t, send);
}

/// A mail is public text, so neither its subject nor its body holds the path
/// of the city, which lies beneath the operator's home.
fn assert_mail_omits_city(t: &SweepTest, send: &[String]) {
    let city = t.t.city.to_str().unwrap();
    for flag in ["-s", "-m"] {
        let text = &send[send.iter().position(|arg| arg == flag).unwrap() + 1];
        assert!(!text.contains(city), "{text}");
    }
}

/// The mail a run sent under `case` and `identity`.
fn mail_for<'a>(sends: &'a [Vec<String>], case: &str, identity: &str) -> &'a [String] {
    let key = wake_key(case, identity);
    sends
        .iter()
        .find(|args| dedup_of(args) == key)
        .unwrap_or_else(|| panic!("no mail for {key}: {sends:?}"))
}

#[test]
fn a_session_in_quarantine_is_mailed_with_its_alias_and_a_key_that_holds_no_time() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = SweepTest::new();
    t.records = vec![session_record(
        alias,
        json!({"sleep_reason":"quarantine", "quarantined_until":"2026-11-11T06:30:00Z"}),
    )];
    success(&t.run(Some("session-quarantined")));
    assert_eq!(t.mails(), 1);
    assert_session_mail(&t, "session-quarantined", alias);
    // The next run, with the quarantine standing, sends under the same key.
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(Some("session-quarantined")));
    let sends = t.sends();
    assert_eq!(sends.len(), 2);
    assert_eq!(dedup_of(&sends[0]), dedup_of(&sends[1]));
}

/// A run whose city records `records` and `episodes` must mail the Mayor once
/// of `case`, by the alias.
fn assert_session_case(case: &str, records: Vec<Value>, episodes: Vec<Value>) {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = SweepTest::new();
    t.records = records;
    t.episodes = episodes;
    success(&t.run(Some(case)));
    assert_eq!(t.mails(), 1);
    assert_session_mail(&t, case, alias);
}

#[test]
fn a_session_held_for_a_rate_limit_is_mailed() {
    let alias = "weforge-method.loop-in-city-hand";
    let record = session_record(
        alias,
        json!({"sleep_reason":"rate_limit", "quarantined_until":"2026-11-11T06:30:00Z"}),
    );
    assert_session_case("session-held", vec![record], vec![]);
}

#[test]
fn a_session_stopped_on_a_provider_s_error_is_mailed() {
    let alias = "weforge-method.loop-in-city-hand";
    let record = session_record(alias, json!({"sleep_reason":"provider-terminal-error"}));
    assert_session_case("session-provider-error", vec![record], vec![]);
}

#[test]
fn a_session_whose_start_keeps_failing_is_mailed() {
    let alias = "weforge-method.loop-in-city-hand";
    // The count is a number in one record and the text of one in another.
    for count in [json!(2), json!("3")] {
        let episode = json!({"id":"wm-episode", "status":"open",
            "metadata":{"startup_health_session_name":alias,
                "startup_health_consecutive":count}});
        assert_session_case("session-failing", vec![], vec![episode]);
    }
}

#[test]
fn a_first_failed_start_is_not_yet_a_session_that_keeps_failing() {
    let mut t = SweepTest::new();
    t.episodes = vec![json!({"id":"wm-episode", "status":"open",
        "metadata":{"startup_health_session_name":"weforge-method.loop-in-city-hand",
            "startup_health_consecutive":1}})];
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_quarantine_past_its_time_is_not_reported() {
    let mut t = SweepTest::new();
    t.records = vec![session_record(
        "weforge-method.loop-in-city-hand",
        json!({"sleep_reason":"quarantine", "quarantined_until":"2026-11-11T05:59:00Z"}),
    )];
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_quarantined_hand_is_reported_once() {
    // The hand's bead is claimed and its session is quarantined, which the
    // hands' case would call gone: the sessions' case tells of it and the
    // hands' case does not, so one mail goes.
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = SweepTest::new();
    t.charge("in_progress");
    t.session("quarantined", "2026-11-11T05:00:00Z");
    t.records = vec![session_record(
        alias,
        json!({"sleep_reason":"quarantine", "quarantined_until":"2026-11-11T06:30:00Z"}),
    )];
    success(&t.run(Some("session-quarantined")));
    assert_eq!(t.mails(), 1);
    assert_session_mail(&t, "session-quarantined", alias);
    assert!(
        t.sends()
            .iter()
            .all(|send| dedup_of(send) != wake_key("hand-gone", alias))
    );
}

/// What the double's pending prompt shows in its dialog: a mail never holds
/// it, so a test looks for it in every send's arguments.
const PROMPT_MARKER: &str = "synthetic-prompt-marker-4f2a";

/// The identity of a prompt's mail: the session's alias and the prompt's
/// request ID, which holds no time, so that a later prompt in the same session
/// has a key of its own.
const PROMPT_IDENTITY: &str = "weforge-method.loop-in-city-hand:req-1";

/// The mail a run sent of a prompt waiting in `alias`: to `to`, naming the
/// alias, and holding none of the prompt's or the pane's text.
fn assert_prompt_mail(t: &SweepTest, identity: &str, alias: &str, to: &str) {
    let sends = t.sends();
    let send = mail_for(&sends, "prompt", identity);
    assert_eq!(send[2], to, "{send:?}");
    let body = &send[send.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert!(body.contains(alias), "{body}");
    assert_mail_omits_city(t, send);
    // The command selects the city whose pending list was read, by its name
    // (the one the supervisor served), not by a path.
    let words: Vec<&str> = body.split_whitespace().collect();
    assert!(
        words
            .windows(2)
            .any(|pair| pair[0] == "--city" && pair[1].trim_end_matches('.') == "city"),
        "{body}"
    );
    for send in &sends {
        assert!(
            send.iter().all(|arg| !arg.contains(PROMPT_MARKER)),
            "{send:?}"
        );
    }
}

#[test]
fn a_prompt_in_a_hand_that_works_alone_is_mailed_to_the_mayor() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = SweepTest::new();
    t.charge("in_progress");
    t.session("active", "2026-11-11T05:55:00Z");
    t.t.supervisor
        .pending("city", &[("s-hand", "req-1")], PROMPT_MARKER);
    success(&t.run(Some("prompt")));
    assert_eq!(t.mails(), 1);
    assert_prompt_mail(&t, PROMPT_IDENTITY, alias, "mayor");
}

/// A session row that is running and recently active, as the session list
/// gives it, for the prompt tests whose session is not the hand of `session`.
fn prompt_session(alias: &str, template: &str) -> Value {
    json!({"id":"s-hand", "alias":alias, "template":template, "closed":false,
        "state":"active", "last_active":"2026-11-11T05:59:00Z",
        "created_at":"2026-11-11T05:00:00Z"})
}

/// A run of the sweep over a prompt waiting in `alias`'s session, which is
/// told to `to` under the identity `alias:req-1`.
fn prompt_scenario(alias: &str, template: &str, to: &'static str) -> SweepTest {
    let mut t = SweepTest::new();
    t.sessions = vec![prompt_session(alias, template)];
    t.prompt_to = to;
    t.prompt_identity = format!("{alias}:req-1");
    t.t.supervisor
        .pending("city", &[("s-hand", "req-1")], PROMPT_MARKER);
    t
}

#[test]
fn a_prompt_in_a_pool_worker_is_mailed_to_the_mayor() {
    let alias = "weforge-method/superpowers.implementer-1";
    let mut t = prompt_scenario(alias, "weforge-method/superpowers.implementer", "mayor");
    success(&t.run(Some("prompt")));
    assert_eq!(t.mails(), 1);
    assert_prompt_mail(&t, &format!("{alias}:req-1"), alias, "mayor");
}

#[test]
fn a_prompt_in_a_hand_a_person_works_in_is_mailed_to_the_liaison() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = prompt_scenario(alias, "weforge-method/hand", "liaison");
    t.charge_with("in_progress", "with a person", "2026-11-11T05:00:00Z");
    success(&t.run(Some("prompt")));
    assert_eq!(t.mails(), 1);
    assert_prompt_mail(&t, &format!("{alias}:req-1"), alias, "liaison");
}

#[test]
fn a_prompt_in_an_uncharged_hand_is_mailed_to_the_liaison() {
    let alias = "weforge-method.late-hand";
    let mut t = prompt_scenario(alias, "weforge-method/hand", "liaison");
    // The hand's bead holds no record of its charge, which the hands' case
    // tells the Mayor of beside.
    t.late_charge(None);
    t.also.push("hand-uncharged".into());
    success(&t.run(Some("prompt")));
    assert_eq!(t.mails(), 2);
    assert_prompt_mail(&t, &format!("{alias}:req-1"), alias, "liaison");
}

#[test]
fn a_prompt_in_the_mayor_s_session_is_mailed_to_the_liaison() {
    let mut t = prompt_scenario("mayor", "mayor", "liaison");
    success(&t.run(Some("prompt")));
    assert_eq!(t.mails(), 1);
    assert_prompt_mail(&t, "mayor:req-1", "mayor", "liaison");
}

#[test]
fn a_prompt_in_the_liaison_s_session_is_mailed_to_the_mayor() {
    let mut t = prompt_scenario("liaison", "weforge-method.liaison", "mayor");
    success(&t.run(Some("prompt")));
    assert_eq!(t.mails(), 1);
    assert_prompt_mail(&t, "liaison:req-1", "liaison", "mayor");
}

#[test]
fn a_prompt_answered_between_runs_is_not_mailed_again() {
    let mut t = SweepTest::new();
    t.charge("in_progress");
    t.session("active", "2026-11-11T05:55:00Z");
    t.t.supervisor
        .pending("city", &[("s-hand", "req-1")], PROMPT_MARKER);
    success(&t.run(Some("prompt")));
    assert_eq!(t.mails(), 1);
    // The prompt was answered: the city's list no longer holds it.
    t.t.supervisor.pending("city", &[], PROMPT_MARKER);
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_hand_waiting_on_a_prompt_is_not_quiet() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = SweepTest::new();
    t.charge("in_progress");
    // Inactive for thirty minutes, past the quiet limit, and waiting.
    t.session("active", "2026-11-11T05:30:00Z");
    t.t.supervisor
        .pending("city", &[("s-hand", "req-1")], PROMPT_MARKER);
    // Let the double answer a quiet mail, so that one sent shows in the sends.
    t.also.push("hand-quiet".into());
    success(&t.run(Some("prompt")));
    assert_prompt_mail(&t, PROMPT_IDENTITY, alias, "mayor");
    let keys: Vec<String> = t
        .sends()
        .iter()
        .map(|args| dedup_of(args).to_owned())
        .collect();
    assert_eq!(keys, [wake_key("prompt", PROMPT_IDENTITY)]);
    // The prompt is answered and the hand has not been active since: it is
    // quiet again.
    t.t.supervisor.pending("city", &[], PROMPT_MARKER);
    t.also.clear();
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(Some("hand-quiet")));
    let sends = t.sends();
    mail_for(&sends, "hand-quiet", alias);
}

#[test]
fn a_quiet_hand_is_told_of_at_a_run_whose_prompt_case_was_skipped() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = SweepTest::new();
    t.charge("in_progress");
    t.session("active", "2026-11-11T05:30:00Z");
    t.t.supervisor.gone();
    let output = t.run(Some("hand-quiet"));
    success(&output);
    assert!(stdout(&output).contains("skipped: prompts: "));
    let sends = t.sends();
    mail_for(&sends, "hand-quiet", alias);
}

#[test]
fn a_person_s_prompt_returns_to_the_liaison_after_six_hours() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = prompt_scenario(alias, "weforge-method/hand", "liaison");
    t.charge_with("in_progress", "with a person", "2026-11-11T05:00:00Z");
    success(&t.run(Some("prompt")));
    assert_eq!(t.mails(), 1);
    // Still waiting, with the first mail neither open nor read: not within
    // six hours.
    t.now = "2026-11-11T11:59:00Z".into();
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
    t.now = "2026-11-11T12:00:00Z".into();
    success(&t.run(Some("prompt")));
    assert_eq!(t.mails(), 2);
}

#[test]
fn a_second_prompt_in_one_session_is_mailed() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = SweepTest::new();
    t.charge("in_progress");
    t.session("active", "2026-11-11T05:55:00Z");
    // The first prompt's mail is read and still open to the Mayor; a new
    // prompt, with a new request ID, is waiting in the same session.
    t.messages
        .push(json!({"metadata":{"mail.dedup_key":wake_key("prompt", &format!("{alias}:req-1"))}}));
    t.prompt_identity = format!("{alias}:req-2");
    t.t.supervisor
        .pending("city", &[("s-hand", "req-2")], PROMPT_MARKER);
    success(&t.run(Some("prompt")));
    assert_eq!(t.mails(), 1);
    assert_prompt_mail(&t, &format!("{alias}:req-2"), alias, "mayor");
}

#[test]
fn an_open_key_to_the_liaison_makes_no_send() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = prompt_scenario(alias, "weforge-method/hand", "liaison");
    t.charge_with("in_progress", "with a person", "2026-11-11T05:00:00Z");
    t.liaison_messages
        .push(json!({"metadata":{"mail.dedup_key":wake_key("prompt", &format!("{alias}:req-1"))}}));
    success(&t.run(None));
    assert!(t.sends().is_empty());
}

#[test]
fn a_key_open_to_the_mayor_does_not_hold_back_the_liaison_s_mail() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = prompt_scenario(alias, "weforge-method/hand", "liaison");
    t.charge_with("in_progress", "with a person", "2026-11-11T05:00:00Z");
    t.messages
        .push(json!({"metadata":{"mail.dedup_key":wake_key("prompt", &format!("{alias}:req-1"))}}));
    success(&t.run(Some("prompt")));
    assert_prompt_mail(&t, &format!("{alias}:req-1"), alias, "liaison");
}

#[test]
fn an_api_that_does_not_answer_skips_only_this_case() {
    let mut t = SweepTest::new();
    t.blocked();
    t.also.push("step-blocked".into());
    t.t.supervisor.gone();
    let (output, declared) = run_declaring(&mut t, None);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(stdout(&output).contains("skipped: prompts: "));
    // Every other case read the stores and went on: the blocked step is told.
    assert_eq!(t.mails(), 1);
    assert_eq!(scopes_of(&declared.unwrap()), ["prompts"]);
}

/// Add events to the city's log, each as its sequence, kind and subject, in
/// the form Gas City writes them.
fn log_events(t: &SweepTest, events: &[(u64, &str, &str)]) {
    use std::io::Write;
    let dir = t.t.city.join(".gc");
    fs::create_dir_all(&dir).unwrap();
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("events.jsonl"))
        .unwrap();
    for (seq, kind, subject) in events {
        let at = format!("2026-11-11T05:{:02}:00Z", seq % 60);
        writeln!(
            log,
            "{}",
            json!({"seq":seq, "type":kind, "ts":at, "subject":subject, "message":""})
        )
        .unwrap();
    }
}

const STALLED: &str = "execution.step_stalled";
const STRANDED: &str = "session.stranded";
const STARTED: &str = "controller.started";

/// A step's bead, claimed and in progress.
fn step_bead() -> Value {
    json!({"id":"wm-step", "status":"in_progress", "labels":[], "metadata":{}})
}

/// The start the log's first event records, at the time `log_events` gives
/// the event with sequence 1.
const BOOT_START: &str = "2026-11-11T05:01:00Z";

/// The call the boot's report makes of `gc doctor`: the store, the sessions
/// and the orders, in one call.
const BOOT_DOCTOR: [&str; 4] = [
    "doctor",
    "--check",
    "beads-store,agent-sessions,order-firing-current",
    "--json",
];

/// What `gc doctor --json` answers for the checks `names`, the ones of
/// `failing` as an error and the others passing.
fn doctor_results(names: &[&str], failing: &[&str]) -> Value {
    let results = names
        .iter()
        .map(|name| {
            let status = if failing.contains(name) {
                "error"
            } else {
                "ok"
            };
            json!({"name":name, "status":status, "severity":"blocking",
                "message":format!("{name} {status}")})
        })
        .collect::<Vec<_>>();
    json!({"ok":failing.is_empty(), "failed":failing.len(),
        "passed":names.len() - failing.len(), "warned":0, "fixed":0,
        "blocking_failed":failing.len(), "results":results})
}

/// What `gc doctor --json` answers for the boot's three checks.
fn doctor_answer(failing: &[&str]) -> Value {
    doctor_results(
        &["beads-store", "agent-sessions", "order-firing-current"],
        failing,
    )
}

/// Mark the controller start at `at` as already reported, so that a test of
/// what the pool's case reads from the log is not also a test of the boot's
/// report.
fn start_reported(t: &SweepTest, at: &str) {
    fs::write(
        t.t.state.join("wake-sweep.json"),
        json!({"reported_start": at}).to_string(),
    )
    .unwrap();
}

/// The Mayor's and the liaison's sessions, the ones of `names`, running and in
/// the middle of a turn at `now`, beside the sessions the test holds.
fn standing_running(t: &mut SweepTest, names: &[&str]) {
    t.sessions
        .retain(|row| !names.contains(&row["alias"].as_str().unwrap_or("")));
    for name in names {
        t.sessions.push(
            json!({"id":format!("s-{name}"), "alias":name, "closed":false,
            "state":"active", "last_active":"2026-11-11T05:59:30Z",
            "created_at":"2026-11-11T05:00:00Z"}),
        );
    }
}

/// How many calls of `gc doctor` the runs made.
fn doctor_calls(t: &SweepTest) -> usize {
    t.t.h
        .calls()
        .iter()
        .filter(|call| call["tool"] == "gc" && call["argv"][2] == "doctor")
        .count()
}

/// The body of the one boot report a run sent for the start at `start`.
fn boot_report(t: &SweepTest, start: &str) -> String {
    let sends = t.sends();
    let send = mail_for(&sends, "boot", start);
    assert_eq!(send[2], "mayor", "{send:?}");
    send[send.iter().position(|arg| arg == "-m").unwrap() + 1].clone()
}

#[test]
fn a_start_is_reported_once() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["mayor", "liaison"]);
    log_events(&t, &[(1, STARTED, "")]);
    t.also.push("boot".into());
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
    assert_mail_omits_city(&t, mail_for(&t.sends(), "boot", BOOT_START));
    // The next run finds the same start, reported, and mails nothing more.
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
    assert_eq!(sweep_state(&t)["reported_start"], BOOT_START);
}

#[test]
fn a_start_under_five_minutes_old_waits() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["mayor", "liaison"]);
    // Sequence 58 is recorded at 05:58, two minutes before the run.
    log_events(&t, &[(58, STARTED, "")]);
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    let state = sweep_state(&t);
    assert_eq!(state["started"], "2026-11-11T05:58:00Z");
    assert!(state.get("reported_start").is_none(), "{state}");
}

#[test]
fn a_start_read_young_is_reported_at_a_later_run() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["mayor", "liaison"]);
    log_events(&t, &[(58, STARTED, "")]);
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    // No event is new at the next run, which falls five minutes after the
    // start: the start the pool kept is reported then.
    t.now = "2026-11-11T06:03:00Z".into();
    standing_running(&mut t, &["mayor", "liaison"]);
    t.sessions.iter_mut().for_each(|row| {
        row["last_active"] = json!("2026-11-11T06:02:30Z");
    });
    t.boot_start = "2026-11-11T05:58:00Z".into();
    t.also.push("boot".into());
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
    boot_report(&t, "2026-11-11T05:58:00Z");
    assert_eq!(sweep_state(&t)["reported_start"], "2026-11-11T05:58:00Z");
}

#[test]
fn the_report_names_what_failed() {
    let mut t = SweepTest::new();
    // The liaison is not running, and a hand's bead holds no session.
    t.charge("in_progress");
    standing_running(&mut t, &["mayor"]);
    log_events(&t, &[(1, STARTED, "")]);
    t.also.extend(["hand-gone".into(), "boot".into()]);
    success(&t.run(None));
    let body = boot_report(&t, BOOT_START);
    assert!(body.contains("liaison"), "{body}");
    assert!(body.contains("weforge-method.loop-in-city-hand"), "{body}");
    assert_mail_omits_city(&t, mail_for(&t.sends(), "boot", BOOT_START));
}

#[test]
fn a_quarantined_session_is_named_by_the_report() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = SweepTest::new();
    standing_running(&mut t, &["mayor", "liaison"]);
    t.records = vec![session_record(
        alias,
        json!({"sleep_reason":"quarantine", "quarantined_until":"2026-11-11T06:30:00Z"}),
    )];
    log_events(&t, &[(1, STARTED, "")]);
    t.also.extend(["session-quarantined".into(), "boot".into()]);
    success(&t.run(None));
    let body = boot_report(&t, BOOT_START);
    assert!(body.contains(alias), "{body}");
}

#[test]
fn a_failing_check_of_the_doctor_is_named_by_the_report() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["mayor", "liaison"]);
    t.doctor = doctor_answer(&["order-firing-current"]);
    log_events(&t, &[(1, STARTED, "")]);
    t.also.push("boot".into());
    success(&t.run(None));
    let body = boot_report(&t, BOOT_START);
    assert!(body.contains("order-firing-current"), "{body}");
    assert!(!body.contains("beads-store"), "{body}");
}

#[test]
fn a_boot_check_without_a_status_keeps_the_start_unreported() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["mayor", "liaison"]);
    // The doctor names `beads-store` and gives it no verdict, and
    // `order-firing-current` fails: no report may call the start clean, and
    // none may leave the failing check out, so the start waits.
    t.doctor = doctor_answer(&["order-firing-current"]);
    t.doctor["results"][0]
        .as_object_mut()
        .unwrap()
        .remove("status");
    log_events(&t, &[(1, STARTED, "")]);
    t.also.push("boot".into());
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    let state = sweep_state(&t);
    assert!(state.get("reported_start").is_none(), "{state}");
}

#[test]
fn a_clean_start_says_so() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["mayor", "liaison"]);
    log_events(&t, &[(1, STARTED, "")]);
    t.also.push("boot".into());
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
    let body = boot_report(&t, BOOT_START);
    assert!(body.contains("clean"), "{body}");
    // The doctor was asked once, for the three checks.
    assert_eq!(doctor_calls(&t), 1);
}

#[test]
fn a_run_with_no_start_to_report_does_not_ask_the_doctor() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["mayor", "liaison"]);
    success(&t.run(None));
    assert_eq!(doctor_calls(&t), 0);
}

#[test]
fn a_first_read_reports_nothing_the_log_held() {
    let mut t = SweepTest::new();
    start_reported(&t, BOOT_START);
    t.beads = vec![step_bead()];
    t.sessions = vec![
        json!({"id":"wm-sess", "alias":"pool-worker", "closed":false,
        "state":"active", "last_active":"2026-11-11T05:59:00Z"}),
    ];
    log_events(
        &t,
        &[
            (1, STARTED, ""),
            (2, STALLED, "wm-step"),
            (3, STRANDED, "wm-sess"),
        ],
    );
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    // What the log held still gave the newest start of the controller.
    assert_eq!(sweep_state(&t)["started"], "2026-11-11T05:01:00Z");
}

/// The pool worker `wm-sess`, listed open in `state`.
fn pool_worker(state: &str) -> Value {
    json!({"id":"wm-sess", "alias":"pool-worker", "closed":false,
        "state":state, "last_active":"2026-11-11T05:59:00Z"})
}

/// The step `wm-step`, in progress and held by the pool worker, its claim's
/// lease running out at `lease`.
fn held_step(lease: &str) -> Value {
    json!({"id":"wm-step", "status":"in_progress", "assignee":"wm-sess",
        "lease_expires_at":lease, "labels":[], "metadata":{}})
}

/// A lease that has run out at the scenario's time, and one that has not.
const LEASE_OUT: &str = "2026-11-11T05:30:00Z";
const LEASE_ON: &str = "2026-11-11T06:30:00Z";

/// A scenario whose log has recorded the controller's start and that has
/// made its first read, with `beads` and `sessions` as Gas City lists them.
fn pool_scenario(beads: Vec<Value>, sessions: Vec<Value>) -> SweepTest {
    let mut t = SweepTest::new();
    start_reported(&t, BOOT_START);
    log_events(&t, &[(1, STARTED, "")]);
    t.beads = beads;
    t.sessions = sessions;
    success(&t.run(None));
    t
}

#[test]
fn a_stalled_step_no_running_worker_holds_is_reported_at_the_second_run_that_finds_it() {
    let mut t = pool_scenario(vec![step_bead()], vec![]);
    log_events(&t, &[(2, STALLED, "wm-step")]);
    // The run that reads the event waits a run to see if upstream clears it.
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    // The next finds it unattended once, which a worker that a drain
    // restarts can be.
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    success(&t.run(Some("step-stalled")));
    assert_eq!(t.mails(), 1);
    let sends = t.sends();
    let send = mail_for(&sends, "step-stalled", "wm-step");
    assert_mail_omits_city(&t, send);
    // The mail still names the rig and the condition, and says why it is one.
    let body = &send[send.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert!(
        body.contains("weforge-method")
            && body.contains("stalled")
            && body.contains("no running worker holds it")
            && body.contains("lease has run out"),
        "{body}"
    );
}

#[test]
fn a_stalled_step_cleared_by_the_next_run_is_not_reported() {
    let mut t = pool_scenario(vec![step_bead()], vec![]);
    log_events(&t, &[(2, STALLED, "wm-step")]);
    success(&t.run(None));
    // The controller cleared it: its bead is no longer in progress.
    t.beads[0]["status"] = json!("open");
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_stalled_step_whose_worker_runs_is_not_reported_however_long_it_works() {
    // Gas City reports a step stalled when its worker's pane is quiet, as a
    // worker's is that waits on a long command; the worker runs, and its
    // claim's lease ran out long before.
    let mut t = pool_scenario(vec![held_step(LEASE_OUT)], vec![pool_worker("active")]);
    log_events(&t, &[(2, STALLED, "wm-step")]);
    for _ in 0..4 {
        success(&t.run(None));
    }
    t.sessions = vec![pool_worker("awake")];
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    // It stays held while the step is in progress.
    assert_eq!(sweep_state(&t)["stalled"], json!(["wm-step"]));
}

#[test]
fn a_stalled_step_is_reported_only_when_two_runs_in_a_row_find_it_unattended() {
    let mut t = pool_scenario(vec![held_step(LEASE_OUT)], vec![pool_worker("active")]);
    log_events(&t, &[(2, STALLED, "wm-step")]);
    success(&t.run(None));
    // Gas City drains the worker after the report and starts it again on the
    // same step: a run can find it asleep between the two.
    t.sessions = vec![pool_worker("asleep")];
    success(&t.run(None));
    t.sessions = vec![pool_worker("active")];
    success(&t.run(None));
    t.sessions = vec![pool_worker("asleep")];
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    // Asleep at a second run in a row, with its lease run out: it is told.
    success(&t.run(Some("step-stalled")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_stalled_step_whose_worker_sleeps_with_a_current_lease_is_reported_once_it_runs_out() {
    let mut t = pool_scenario(vec![held_step(LEASE_ON)], vec![pool_worker("asleep")]);
    log_events(&t, &[(2, STALLED, "wm-step")]);
    for _ in 0..3 {
        success(&t.run(None));
    }
    assert_eq!(t.mails(), 0);
    t.now = "2026-11-11T06:40:00Z".into();
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    success(&t.run(Some("step-stalled")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_stalled_step_whose_worker_is_gone_is_reported() {
    let mut t = pool_scenario(vec![held_step(LEASE_OUT)], vec![pool_worker("active")]);
    log_events(&t, &[(2, STALLED, "wm-step")]);
    success(&t.run(None));
    // Its session is closed, or quarantined: neither runs.
    t.sessions[0]["closed"] = json!(true);
    success(&t.run(None));
    t.sessions = vec![pool_worker("quarantined")];
    success(&t.run(Some("step-stalled")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_stranded_worker_still_not_running_with_its_work_is_reported() {
    let mut t = pool_scenario(vec![held_step(LEASE_OUT)], vec![pool_worker("asleep")]);
    log_events(&t, &[(2, STRANDED, "wm-sess")]);
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    success(&t.run(Some("worker-stranded")));
    assert_eq!(t.mails(), 1);
    let sends = t.sends();
    let send = mail_for(&sends, "worker-stranded", "wm-sess");
    assert_mail_omits_city(&t, send);
    // The mail still names the worker and the condition.
    let body = &send[send.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert!(
        body.contains("pool-worker") && body.contains("stranded"),
        "{body}"
    );
    // A worker the controller has returned is not told of.
    let mut gone = pool_scenario(vec![held_step(LEASE_OUT)], vec![pool_worker("asleep")]);
    log_events(&gone, &[(2, STRANDED, "wm-sess")]);
    success(&gone.run(None));
    success(&gone.run(None));
    gone.sessions[0]["closed"] = json!(true);
    success(&gone.run(None));
    assert_eq!(gone.mails(), 0);
}

#[test]
fn a_stranded_worker_that_runs_again_is_not_reported() {
    // Gas City reports a worker stranded when its runtime is not alive with
    // work assigned, as a worker's is for seconds between two steps; by the
    // next run it has claimed its next step and runs.
    let mut t = pool_scenario(vec![held_step(LEASE_OUT)], vec![pool_worker("active")]);
    log_events(&t, &[(2, STRANDED, "wm-sess")]);
    for _ in 0..4 {
        success(&t.run(None));
    }
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_stranded_worker_with_no_lapsed_work_is_not_reported() {
    // Asleep, and holding nothing in progress.
    let mut t = pool_scenario(vec![], vec![pool_worker("asleep")]);
    log_events(&t, &[(2, STRANDED, "wm-sess")]);
    for _ in 0..3 {
        success(&t.run(None));
    }
    // Asleep, and holding a step whose lease is current.
    t.beads = vec![held_step(LEASE_ON)];
    for _ in 0..3 {
        success(&t.run(None));
    }
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_stranded_worker_whose_only_work_is_a_pinned_continuation_is_reported() {
    // Asleep, with the next step pinned to it and not yet claimed: open,
    // assigned and with no lease.
    let mut pinned = held_step(LEASE_OUT);
    pinned["status"] = json!("open");
    pinned.as_object_mut().unwrap().remove("lease_expires_at");
    let mut t = pool_scenario(vec![pinned], vec![pool_worker("asleep")]);
    log_events(&t, &[(2, STRANDED, "wm-sess")]);
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    success(&t.run(Some("worker-stranded")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_stalled_step_still_held_is_reported_again_once_its_mail_is_closed() {
    let mut t = pool_scenario(vec![step_bead()], vec![]);
    log_events(&t, &[(2, STALLED, "wm-step")]);
    success(&t.run(None));
    success(&t.run(None));
    success(&t.run(Some("step-stalled")));
    assert_eq!(t.mails(), 1);
    // The mail stands, read or not: the step is kept, and nothing is sent.
    t.messages.push(
        json!({"issue_type":"message", "assignee":"mayor", "status":"open",
        "labels":[], "metadata":{"mail.dedup_key":wake_key("step-stalled", "wm-step")}}),
    );
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
    // The Mayor closed it with no new event: the step still stalled is told of.
    t.messages.clear();
    success(&t.run(Some("step-stalled")));
    assert_eq!(t.mails(), 2);
    // The controller cleared it: nothing more is sent.
    t.beads[0]["status"] = json!("open");
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(t.mails(), 2);
}

#[test]
fn a_stranded_worker_still_listed_is_reported_again_once_its_mail_is_closed() {
    let mut t = pool_scenario(vec![held_step(LEASE_OUT)], vec![pool_worker("asleep")]);
    log_events(&t, &[(2, STRANDED, "wm-sess")]);
    success(&t.run(None));
    success(&t.run(None));
    success(&t.run(Some("worker-stranded")));
    assert_eq!(t.mails(), 1);
    t.messages.push(
        json!({"issue_type":"message", "assignee":"mayor", "status":"open",
        "labels":[], "metadata":{"mail.dedup_key":wake_key("worker-stranded", "wm-sess")}}),
    );
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
    t.messages.clear();
    success(&t.run(Some("worker-stranded")));
    assert_eq!(t.mails(), 2);
    // The controller returned the worker: nothing more is sent.
    t.sessions[0]["closed"] = json!(true);
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(t.mails(), 2);
}

#[test]
fn a_skipped_pool_case_reads_its_events_again() {
    let mut t = SweepTest::new();
    start_reported(&t, BOOT_START);
    log_events(&t, &[(1, STARTED, "")]);
    t.beads = vec![json!({"id":"wm-first", "status":"in_progress", "labels":[],
        "metadata":{}})];
    success(&t.run(None));
    log_events(&t, &[(2, STALLED, "wm-first")]);
    // This run holds the first stall and moves the cursor past it.
    success(&t.run(None));
    log_events(&t, &[(3, STALLED, "wm-step")]);
    // This run reads the second event, needs the open beads to check the stall
    // it holds, cannot read them, and so skips the case: its read is undone.
    t.replaced.push((
        vec![
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--include-ephemeral",
            "--exclude-type",
            "session,message",
            "--status",
            "open,in_progress,blocked,deferred",
        ],
        json!({"code":1, "stderr":"store unavailable"}),
    ));
    let skipped = t.run(None);
    assert!(
        stdout(&skipped).contains("skipped: pool"),
        "{}",
        stdout(&skipped)
    );
    t.replaced.clear();
    // The first stall is cleared; the next run reads the second event again,
    // and the two after it find the step unattended.
    t.beads = vec![step_bead()];
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    success(&t.run(Some("step-stalled")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_hand_quiet_past_the_limit_is_mailed_at_each_run() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:30:00Z");
    success(&t.run(Some("hand-quiet")));
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(Some("hand-quiet")));
    // Activity ends the condition, and a later quiet is the condition again.
    t.session("active", "2026-11-11T06:05:00Z");
    success(&t.run(None));
    t.now = "2026-11-11T07:00:00Z".into();
    success(&t.run(Some("hand-quiet")));
    assert_eq!(t.mails(), 3);
}

/// The dedup key of a sweep mail: its case, and the first 12 hex digits of the
/// SHA-256 of what it concerns, with no time in it.
fn wake_key(case: &str, identity: &str) -> String {
    use std::io::Write;
    let mut hash = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    hash.stdin
        .take()
        .unwrap()
        .write_all(identity.as_bytes())
        .unwrap();
    let digest = String::from_utf8(hash.wait_with_output().unwrap().stdout).unwrap();
    format!("weforge.wake.{case}.{}", &digest[..12])
}

/// The dedup key a `mail send` call carries.
fn dedup_of(send: &[String]) -> &str {
    let at = send.iter().position(|arg| arg == "--dedup").unwrap();
    &send[at + 1]
}

#[test]
fn a_standing_hand_case_is_sent_with_one_key_at_each_run() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:30:00Z");
    // The hand stays quiet, and no mail with the key is open: the first run
    // and each later run send, and the key holds no episode's time.
    success(&t.run(Some("hand-quiet")));
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(Some("hand-quiet")));
    let sends = t.sends();
    assert_eq!(sends.len(), 2);
    assert_eq!(dedup_of(&sends[0]), dedup_of(&sends[1]));
}

#[test]
fn a_key_holds_no_time() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:30:00Z");
    success(&t.run(Some("hand-quiet")));
    t.now = "2026-11-12T06:00:00Z".into();
    success(&t.run(Some("hand-quiet")));
    let sends = t.sends();
    assert_eq!(sends.len(), 2);
    for send in &sends {
        assert_eq!(
            dedup_of(send),
            wake_key("hand-quiet", "weforge-method.loop-in-city-hand")
        );
    }
}

#[test]
fn a_closed_or_missing_session_is_gone() {
    for closed in [false, true] {
        let mut t = SweepTest::new();
        t.charge("in_progress");
        t.session("active", "2026-11-11T06:00:00Z");
        success(&t.run(None));
        if closed {
            t.sessions[0]["closed"] = json!(true);
        } else {
            t.sessions.clear();
        }
        success(&t.run(Some("hand-gone")));
        success(&t.run(Some("hand-gone")));
        assert_eq!(t.mails(), 2);
    }
}

#[test]
fn the_quiet_limit_is_the_orders_setting() {
    for limit in ["61m", "3601s"] {
        let mut t = SweepTest::new();
        t.charge("open");
        t.quiet = Some(limit.into());
        success(&t.run(None));
        assert_eq!(t.mails(), 0);
        t.now = "2026-11-11T06:02:00Z".into();
        success(&t.run(Some("hand-not-started")));
    }
}

#[test]
fn a_bead_with_no_charge_is_never_reported() {
    let mut t = SweepTest::new();
    t.beads.push(json!({"id":"wm-work", "status":"open"}));
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_bead_in_progress_or_blocked_with_no_session_is_gone() {
    for status in ["in_progress", "blocked"] {
        let mut t = SweepTest::new();
        t.charge(status);
        success(&t.run(Some("hand-gone")));
        assert_eq!(t.mails(), 1);
    }
}

#[test]
fn a_bead_started_but_open_again_with_no_session_is_gone() {
    // A claim's `started_at` says the hand once ran, as the old `seen` did.
    let mut t = SweepTest::new();
    t.charge("open");
    t.beads[0]["started_at"] = json!("2026-11-11T05:10:00Z");
    success(&t.run(Some("hand-gone")));
}

#[test]
fn an_asleep_hand_past_the_limit_is_quiet() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("asleep", "2026-11-11T05:00:00Z");
    success(&t.run(Some("hand-quiet")));
}

#[test]
fn a_hand_showing_activity_is_not_quiet() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:59:59Z");
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_hand_in_a_stopped_state_is_gone() {
    for state in [
        "suspended",
        "draining",
        "drained",
        "archived",
        "quarantined",
        "failed-create",
    ] {
        let mut t = SweepTest::new();
        t.charge("in_progress");
        t.session(state, "2026-11-11T06:00:00Z");
        success(&t.run(Some("hand-gone")));
    }
}

/// A hand whose proposal waits for its owner: its charged bead carries the
/// wait's record, and its session has ended.
fn wait_on_proposal(t: &mut SweepTest) {
    t.beads[0]["metadata"]["weforge.wait.proposal"] = json!("42");
}

#[test]
fn a_waiting_hand_is_reported_by_no_case() {
    // The bead's wait's record holds a proposal, and no session is open: the
    // hand claimed its bead, and any other bead would be reported gone.
    let mut t = SweepTest::new();
    t.charge("in_progress");
    wait_on_proposal(&mut t);
    t.now = "2026-11-11T08:00:00Z".into();

    success(&t.run(None));
    success(&t.run(None));

    assert_eq!(t.mails(), 0);
}

#[test]
fn a_charged_bead_with_no_record_whose_hand_is_quiet_is_reported_quiet() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:30:00Z");
    // Only the proposal's key makes a wait: another of the record's keys alone
    // leaves the hand to the sweep.
    t.beads[0]["metadata"]["weforge.wait.repository"] = json!("/repository");

    success(&t.run(Some("hand-quiet")));

    assert_eq!(t.mails(), 1);
}

#[test]
fn a_record_removed_returns_the_bead_to_the_sweep() {
    let mut t = SweepTest::new();
    t.charge("in_progress");
    t.session("active", "2026-11-11T05:59:00Z");
    success(&t.run(None));
    t.sessions[0]["closed"] = json!(true);
    wait_on_proposal(&mut t);
    success(&t.run(None));
    assert_eq!(t.mails(), 0);

    // The Mayor removes the record: the hand is gone, as it was seen to be
    // before the wait, and the mail is the sweep's own.
    t.beads[0]["metadata"]
        .as_object_mut()
        .unwrap()
        .remove("weforge.wait.proposal");
    success(&t.run(Some("hand-gone")));

    assert_eq!(t.mails(), 1);
}

/// A hand's bead that waits on `on`, a bead in the city's scope with
/// `status`, by an edge of `kind` as `gc bd list` records it.
fn depends_on(t: &mut SweepTest, kind: &str, on: &str, status: &str) {
    t.beads[0]["dependencies"] = json!([{"issue_id":"wm-charge",
        "depends_on_id":on, "type":kind, "created_at":"2026-11-11T05:10:00Z",
        "created_by":"mayor", "metadata":"{}"}]);
    t.city_beads
        .push(json!({"id":on, "status":status, "assignee":"operator"}));
}

#[test]
fn a_hand_waiting_on_an_open_blocking_dependency_is_not_quiet() {
    for status in ["open", "in_progress", "blocked"] {
        let mut t = SweepTest::new();
        t.charge("in_progress");
        t.session("active", "2026-11-11T05:30:00Z");
        depends_on(&mut t, "blocks", "wf-word", status);

        success(&t.run(None));

        assert_eq!(t.mails(), 0, "a dependency that is {status}");
    }
}

#[test]
fn a_hand_whose_bead_is_blocked_is_not_quiet() {
    let mut t = SweepTest::new();
    t.charge("blocked");
    t.session("active", "2026-11-11T05:30:00Z");

    success(&t.run(None));

    assert_eq!(t.mails(), 0);
}

#[test]
fn a_dependency_closed_or_not_blocking_leaves_a_quiet_hand_quiet() {
    // A closed bead is absent from the sweep's listing of open beads.
    for (kind, status) in [
        ("blocks", "closed"),
        ("parent-child", "open"),
        ("related", "open"),
    ] {
        let mut t = SweepTest::new();
        t.charge("in_progress");
        t.session("active", "2026-11-11T05:30:00Z");
        depends_on(&mut t, kind, "wf-word", status);

        success(&t.run(Some("hand-quiet")));

        assert_eq!(t.mails(), 1, "a {kind} dependency that is {status}");
    }
}

#[test]
fn a_hand_waiting_on_a_dependency_whose_session_ended_is_gone() {
    let mut t = SweepTest::new();
    t.charge("in_progress");
    t.session("drained", "2026-11-11T05:30:00Z");
    depends_on(&mut t, "blocks", "wf-word", "open");

    success(&t.run(Some("hand-gone")));

    assert_eq!(t.mails(), 1);
}

#[test]
fn a_dependency_that_closes_returns_a_quiet_hand_to_the_sweep() {
    let mut t = SweepTest::new();
    t.charge("in_progress");
    t.session("active", "2026-11-11T05:30:00Z");
    depends_on(&mut t, "blocks", "wf-word", "open");
    success(&t.run(None));
    assert_eq!(t.mails(), 0);

    t.city_beads[0]["status"] = json!("closed");
    success(&t.run(Some("hand-quiet")));

    assert_eq!(t.mails(), 1);
    // The mail says how a wait is recorded, so that one answer ends it.
    let sends = sent(&t.t);
    let mail = mail_for(&sends, "hand-quiet", "weforge-method.loop-in-city-hand");
    assert!(mail.iter().any(|arg| arg.contains(QUIET_WAITS)), "{mail:?}");
}

#[test]
fn a_starting_session_is_neither_gone_nor_unstarted() {
    // Gas City lists a session it has reserved or is creating as start-pending
    // or creating, and wakes an asleep hand through the same states.
    for state in ["start-pending", "creating", "a-state-gas-city-adds"] {
        for status in ["open", "in_progress"] {
            let mut t = SweepTest::new();
            t.charge(status);
            t.session(state, "0001-01-01T00:00:00Z");
            for now in ["2026-11-11T05:02:00Z", "2026-11-11T06:00:00Z"] {
                t.now = now.into();
                success(&t.run(None));
            }
            assert_eq!(t.mails(), 0, "{state} {status}");
        }
    }
}

#[test]
fn an_awake_hand_is_live() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("awake", "2026-11-11T05:59:00Z");
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_charge_without_its_rig_s_prefix_finds_the_rig_s_hand() {
    // The Mayor recorded the city form of a rig hand's alias; the session is
    // listed under the rig's prefix.
    let mut t = SweepTest::new();
    t.charge("in_progress");
    t.session("active", "2026-11-11T05:59:00Z");
    t.sessions[0]["alias"] = json!("weforge-method/weforge-method.loop-in-city-hand");
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    // Gone once it closes, its bead being in progress.
    t.sessions[0]["closed"] = json!(true);
    success(&t.run(Some("hand-gone")));
}

#[test]
fn a_charge_s_exact_alias_is_its_hand_before_a_rig_s_of_the_same_name() {
    // A city hand and a rig hand of one slug differ by the rig's prefix alone.
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:59:00Z");
    t.sessions.push(
        json!({"alias":"weforge-method/weforge-method.loop-in-city-hand", "closed":false,
        "state":"asleep", "last_active":"0001-01-01T00:00:00Z",
        "created_at":"2026-11-10T05:00:00Z"}),
    );
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_closed_charge_ends_its_episode() {
    let mut t = SweepTest::new();
    t.charge("open");
    success(&t.run(Some("hand-not-started")));
    t.beads.clear();
    success(&t.run(None));
    t.charge_with("open", "alone", "2026-11-11T05:01:00Z");
    success(&t.run(Some("hand-not-started")));
    assert_eq!(t.mails(), 2);
}

const LATE_RECORD: &str = "Charge for weforge-method.late-hand\nWorks: alone\nCharge: below\nx";

#[test]
fn a_charge_the_wake_cannot_read_is_mailed_as_uncharged_at_each_run() {
    // A record the form does not allow, a time that is no time, and no
    // comment at all each leave the hand uncharged.
    for comment in [
        Some((
            "Charge for weforge-method.late-hand\nWorks: private words",
            "2026-11-11T05:00:00Z",
        )),
        Some((LATE_RECORD, "private invalid timestamp")),
        None,
    ] {
        let mut t = SweepTest::new();
        t.late_charge(comment);
        let output = t.run(Some("hand-uncharged"));
        success(&output);
        t.now = "2026-11-11T06:05:00Z".into();
        success(&t.run(Some("hand-uncharged")));
        assert_eq!(t.mails(), 2);
        let recorded = sweep_state(&t).to_string();
        assert!(!stdout(&output).contains("private"), "{}", stdout(&output));
        assert!(!recorded.contains("private"), "{recorded}");
    }
}

#[test]
fn a_charge_the_wake_cannot_read_stops_no_other_report() {
    let mut t = SweepTest::new();
    t.late_charge(None);
    t.charge("open");
    t.also = vec!["hand-uncharged".into()];
    success(&t.run(Some("hand-not-started")));
    assert_eq!(t.mails(), 2);
}

#[test]
fn a_charge_made_readable_ends_its_episode() {
    let mut t = SweepTest::new();
    t.late_charge(Some((
        "Charge for weforge-method.late-hand\nWorks: sometimes",
        "2026-11-11T05:59:00Z",
    )));
    success(&t.run(Some("hand-uncharged")));
    // The Mayor writes the record, and the bead has one more comment.
    t.beads[0]["comment_count"] = json!(2);
    t.comments[0].1 = json!([{"id":"c-2", "author":"mayor", "text":LATE_RECORD,
        "created_at":"2026-11-11T05:59:00Z"}]);
    success(&t.run(None));
    // A newer record that cannot be read leaves the hand uncharged again.
    t.beads[0]["comment_count"] = json!(3);
    t.comments[0].1 = json!([{"id":"c-3", "author":"mayor",
        "text":"Charge for weforge-method.late-hand\nWorks: sometimes",
        "created_at":"2026-11-11T06:00:00Z"}]);
    t.now = "2026-11-11T06:10:00Z".into();
    success(&t.run(Some("hand-uncharged")));
    assert_eq!(t.mails(), 2);
}

#[test]
fn a_person_s_hand_is_never_quiet() {
    // A hand a person works in, and a hand whose record cannot be read, are
    // a person's: their sessions are as idle as a person's may be.
    let mut t = SweepTest::new();
    t.charge_with("in_progress", "with a person", "2026-11-11T05:00:00Z");
    t.session("active", "2026-11-11T01:00:00Z");
    t.now = "2026-11-11T09:00:00Z".into();
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    // The record is replaced by one that says alone, and the same idleness is
    // quiet.
    t.charge_with("in_progress", "alone", "2026-11-11T05:00:00Z");
    t.beads.remove(0);
    t.beads[0]["comment_count"] = json!(2);
    success(&t.run(Some("hand-quiet")));
    assert_eq!(t.mails(), 1);
}

/// The facts an uncharged hand's mail carries, where a reader finds them: its
/// dedup key names the case and the alias, and its words name the alias, with
/// nothing else asserted of them.
fn assert_uncharged_mail(t: &SweepTest, alias: &str) {
    let key = wake_key("hand-uncharged", alias);
    let sends = t.sends();
    let send = sends
        .iter()
        .find(|args| {
            args.windows(2)
                .any(|pair| pair[0] == "--dedup" && pair[1] == key)
        })
        .unwrap_or_else(|| panic!("no mail for {key}: {sends:?}"));
    let after = |flag: &str| {
        let at = send.iter().position(|arg| arg == flag).unwrap();
        send[at + 1].clone()
    };
    let (subject, body) = (after("-s"), after("-m"));
    assert!(body.contains(alias), "{body}");
    for words in [&subject, &body] {
        assert!(!words.contains('\u{2014}'), "{words}");
    }
}

#[test]
fn a_hand_s_beads_are_each_judged_by_their_own_record() {
    // The first bead's record says alone and the second's says with a person:
    // the hand is quiet on the first, and the second's record does not hide it.
    let mut t = SweepTest::new();
    t.charge_with("in_progress", "alone", "2026-11-11T05:00:00Z");
    t.beads.push(json!({"id":"wm-second", "status":"open",
        "assignee":"weforge-method.loop-in-city-hand", "comment_count": 1}));
    t.comments.push((
        "wm-second".into(),
        json!([record_comment(
            "weforge-method.loop-in-city-hand",
            "with a person",
            "2026-11-11T05:30:00Z"
        )]),
    ));
    t.session("active", "2026-11-11T01:00:00Z");
    success(&t.run(Some("hand-quiet")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_second_bead_s_missing_or_unreadable_record_is_not_hidden_by_the_first() {
    let record = ("wm-late", LATE_RECORD, "2026-11-11T05:59:00Z");
    // The second bead has no comment, and then a newer record it cannot read.
    for second in [
        None,
        Some((
            "Charge for weforge-method.late-hand\nWorks: sometimes",
            "2026-11-11T05:59:30Z",
        )),
    ] {
        let mut t = SweepTest::new();
        t.late_charge(Some((record.1, record.2)));
        t.beads.push(json!({"id":"wm-late-2", "status":"open",
            "assignee":"weforge-method.late-hand",
            "comment_count": u64::from(second.is_some())}));
        if let Some((text, at)) = second {
            t.comments.push((
                "wm-late-2".into(),
                json!([{"id":"c-1", "author":"mayor", "text":text, "created_at":at}]),
            ));
        }
        success(&t.run(Some("hand-uncharged")));
        assert_eq!(t.mails(), 1);
        assert_uncharged_mail(&t, "weforge-method.late-hand");
    }
}

#[test]
fn a_hand_with_two_beads_that_are_both_uncharged_is_mailed_once() {
    let mut t = SweepTest::new();
    t.late_charge(None);
    t.beads.push(json!({"id":"wm-late-2", "status":"open",
        "assignee":"weforge-method.late-hand", "comment_count": 0}));
    success(&t.run(Some("hand-uncharged")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_bead_assigned_to_another_hand_takes_none_of_the_first_s_record() {
    // The bead's comments are read once, and only the first hand has a record
    // among them. When the bead is assigned to a second hand with no new
    // comment, the second hand is uncharged and the first's record is no
    // answer for it.
    let mut t = SweepTest::new();
    t.charge_with("open", "alone", "2026-11-11T05:00:00Z");
    t.session("active", "2026-11-11T01:00:00Z");
    t.now = "2026-11-11T09:00:00Z".into();
    success(&t.run(Some("hand-quiet")));
    assert_eq!(comment_reads(&t), 1);
    t.sessions.clear();
    t.beads[0]["assignee"] = json!("weforge-method.late-hand");
    success(&t.run(Some("hand-uncharged")));
    assert_eq!(comment_reads(&t), 1, "the count stood");
    assert_uncharged_mail(&t, "weforge-method.late-hand");
}

fn comment_reads(t: &SweepTest) -> usize {
    t.t.calls()
        .iter()
        .filter(|args| args[0] == "bd" && args.iter().any(|arg| arg == "comments"))
        .count()
}

#[test]
fn the_record_is_read_again_only_when_its_comments_change() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:59:00Z");
    success(&t.run(None));
    assert_eq!(comment_reads(&t), 1);
    success(&t.run(None));
    success(&t.run(None));
    assert_eq!(comment_reads(&t), 1, "the count stood");
    // A comment is added: the record is read again, and the newer one governs.
    t.beads[0]["comment_count"] = json!(2);
    t.session("active", "2026-11-11T05:30:00Z");
    success(&t.run(Some("hand-quiet")));
    assert_eq!(comment_reads(&t), 2);
    // A bead with no comments has no record and costs no read.
    let mut t = SweepTest::new();
    t.late_charge(None);
    success(&t.run(Some("hand-uncharged")));
    assert_eq!(comment_reads(&t), 0);
}

const CLOSED_BY_ALIAS: [&str; 11] = [
    "bd",
    "list",
    "--json",
    "-n",
    "0",
    "--status",
    "closed",
    "--assignee",
    "weforge-method.late-hand",
    "--limit",
    "1",
];

impl SweepTest {
    // A session of the hand agent whose alias holds no bead, and the closed
    // beads that alias had.
    fn beadless_hand(&mut self, closed: Value) {
        self.sessions = vec![json!({"alias":"weforge-method.late-hand",
            "template":"weforge-method.hand", "closed":false, "state":"active",
            "last_active":"2026-11-11T05:59:00Z", "created_at":"2026-11-11T05:00:00Z"})];
        self.replaced.push((
            CLOSED_BY_ALIAS.to_vec(),
            json!({"stdout": closed.to_string()}),
        ));
    }
}

#[test]
fn a_hand_session_that_holds_no_bead_is_uncharged() {
    let mut t = SweepTest::new();
    t.beadless_hand(json!([]));
    let out = t.run(Some("hand-uncharged"));
    success(&out);
    assert_eq!(t.mails(), 1, "{}", stdout(&out));
    assert_uncharged_mail(&t, "weforge-method.late-hand");
    // A bead that closed before the session began does not charge it.
    let mut t = SweepTest::new();
    t.beadless_hand(json!([{"id":"wm-old", "closed_at":"2026-11-10T05:00:00Z"}]));
    success(&t.run(Some("hand-uncharged")));
}

#[test]
fn a_session_with_the_alias_of_an_assigned_hand_s_short_name_is_still_judged() {
    // The city's hand holds the bead; a rig's hand of the same short name holds
    // none, and the other's bead does not hide its missing charge.
    let rig_alias = "workshop/weforge-method.loop-in-city-hand";
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:59:00Z");
    t.sessions
        .push(json!({"alias":rig_alias, "template":"weforge-method.hand",
        "closed":false, "state":"active", "last_active":"2026-11-11T05:59:00Z",
        "created_at":"2026-11-11T05:00:00Z"}));
    t.uncharged = rig_alias;
    t.replaced.push((
        vec![
            "bd",
            "--rig",
            "workshop",
            "list",
            "--json",
            "-n",
            "0",
            "--status",
            "closed",
            "--assignee",
            rig_alias,
            "--limit",
            "1",
        ],
        json!({"stdout":"[]"}),
    ));
    let out = t.run(Some("hand-uncharged"));
    success(&out);
    assert_eq!(t.mails(), 1, "{}", stdout(&out));
    assert_uncharged_mail(&t, rig_alias);
}

fn closed_reads(t: &SweepTest) -> usize {
    t.t.calls()
        .iter()
        .filter(|args| args[0] == "bd" && args.iter().any(|arg| arg == "closed"))
        .count()
}

fn rig_hand(alias: &str) -> Value {
    json!({"alias":alias, "template":"weforge-method.hand", "closed":false,
        "state":"active", "last_active":"2026-11-11T05:59:00Z",
        "created_at":"2026-11-11T05:00:00Z"})
}

#[test]
fn the_one_session_an_unprefixed_assignment_names_holds_the_bead() {
    // The charge names the hand without its rig's prefix, and one open session
    // is so listed: it holds the bead and is read for no closed bead.
    let mut t = SweepTest::new();
    t.charge("open");
    t.sessions = vec![rig_hand("workshop/weforge-method.loop-in-city-hand")];
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    assert_eq!(closed_reads(&t), 0);
}

#[test]
fn two_sessions_an_unprefixed_assignment_names_leave_it_with_neither() {
    // The name is ambiguous, so neither session holds the bead: each is read
    // for the beads it closed, as a hand that holds none. The charge is fresh,
    // so the hand is not yet unstarted.
    let mut t = SweepTest::new();
    t.charge_with("open", "alone", "2026-11-11T05:59:30Z");
    t.sessions = vec![
        rig_hand("workshop/weforge-method.loop-in-city-hand"),
        rig_hand("annex/weforge-method.loop-in-city-hand"),
    ];
    for rig in ["workshop", "annex"] {
        t.replaced.push((
            vec![
                "bd",
                "--rig",
                rig,
                "list",
                "--json",
                "-n",
                "0",
                "--status",
                "closed",
                "--assignee",
                if rig == "workshop" {
                    "workshop/weforge-method.loop-in-city-hand"
                } else {
                    "annex/weforge-method.loop-in-city-hand"
                },
                "--limit",
                "1",
            ],
            json!({"stdout":"[]"}),
        ));
    }
    t.uncharged = "workshop/weforge-method.loop-in-city-hand";
    t.also = vec!["hand-uncharged".into()];
    let out = t.run(None);
    success(&out);
    assert_eq!(closed_reads(&t), 2, "{}", stdout(&out));
}

#[test]
fn a_hand_whose_bead_closed_is_not_uncharged() {
    let mut t = SweepTest::new();
    t.beadless_hand(json!([{"id":"wm-done", "closed_at":"2026-11-11T05:30:00Z"}]));
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_session_whose_alias_holds_a_bead_is_read_for_no_closed_bead() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:59:00Z");
    t.sessions[0]["template"] = json!("weforge-method.hand");
    success(&t.run(None));
    let closed =
        t.t.calls()
            .iter()
            .filter(|args| args[0] == "bd" && args.iter().any(|arg| arg == "closed"))
            .count();
    assert_eq!(closed, 0);
}

impl SweepTest {
    fn blocked(&mut self) {
        self.beads
            .push(json!({"id":"wm-step", "status":"blocked", "metadata":{
            "gc.root_bead_id":"wm-root", "weforge.park.count":"1"}}));
        self.roots.push(json!({"id":"wm-root", "metadata":{
            "gc.kind":"workflow", "weforge.publish.slug":"loop-in-city"}}));
    }
}

#[test]
fn a_park_is_not_mailed_while_its_lane_s_mail_is_open() {
    for key in [
        "weforge.parked:wm-step:1",
        "weforge.publish.parked:wm-root:none",
        "weforge.build.drain_failed:wm-root",
    ] {
        for read in [false, true] {
            let mut t = SweepTest::new();
            t.blocked();
            t.messages.push(
                json!({"issue_type":"message", "assignee":"mayor", "status":"open",
                "labels": if read {vec!["read"]} else {vec![]}, "metadata":{"mail.dedup_key":key}}),
            );
            success(&t.run(None));
            assert_eq!(t.mails(), 0);
        }
    }
}

#[test]
fn a_blocked_step_no_lane_mailed_is_mailed_at_each_run() {
    let mut t = SweepTest::new();
    t.blocked();
    success(&t.run(Some("step-blocked")));
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(Some("step-blocked")));
    assert_eq!(t.mails(), 2);
    // Leaving blocked ends the condition.
    t.beads[0]["status"] = json!("in_progress");
    success(&t.run(None));
    assert_eq!(t.mails(), 2);
}

#[test]
fn a_step_parked_again_is_mailed_once_its_lane_s_mail_is_not_open() {
    let mut t = SweepTest::new();
    t.blocked();
    t.messages
        .push(json!({"metadata":{"mail.dedup_key":"weforge.parked:wm-step:1"}}));
    success(&t.run(None));
    t.beads[0]["metadata"]["weforge.park.count"] = json!("2");
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(Some("step-blocked")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_state_of_the_old_shape_is_read_for_owed_and_the_rest_dropped() {
    let mut t = SweepTest::new();
    let old = json!({
        "owed": {"mayor": ["wf-mail"]},
        "hands": {"gone-hand": {"charge": "c", "seen": true,
            "episode": {"start": "2026-11-11T05:00:00Z", "mailed": true, "hand_case": "hand-quiet"}}},
        "blocked": {"wm-step": {"fingerprint": "f",
            "episode": {"start": "2026-11-11T05:00:00Z", "mailed": true}}},
        "checks": {"machine": {"start": "2026-11-11T05:00:00Z", "mailed": true}},
        "unreadable": {"wm-late": {"start": "2026-11-11T05:00:00Z", "mailed": true}},
        "room": {"claude": {"start": "2026-11-11T05:00:00Z", "mailed": true}}
    });
    fs::write(t.t.state.join("wake-sweep.json"), old.to_string()).unwrap();
    success(&t.run(None));
    let recorded: Value =
        serde_json::from_slice(&fs::read(t.t.state.join("wake-sweep.json")).unwrap()).unwrap();
    assert_eq!(recorded["owed"], old["owed"]);
    for dropped in ["blocked", "checks", "unreadable", "room"] {
        assert!(recorded.get(dropped).is_none(), "{dropped}");
    }
    assert!(recorded.get("hands").is_none());
}

#[test]
fn the_sweep_and_the_closed_order_keep_separate_state() {
    let mut t = SweepTest::new();
    t.blocked();
    let before = json!({"last_seq":42,"last_mail":{"wm-old":"wf-mail"}}).to_string();
    fs::write(t.t.state.join("wake-closed.json"), &before).unwrap();
    success(&t.run(Some("step-blocked")));
    assert_eq!(
        fs::read_to_string(t.t.state.join("wake-closed.json")).unwrap(),
        before
    );
}

impl SweepTest {
    fn checks(&mut self, status: &str) {
        if self.checks.is_none() {
            self.t.h.link("curl");
        }
        fs::write(
            self.t.h.root.path().join("checks-key"),
            "synthetic-loop-in-city-key\n",
        )
        .unwrap();
        self.checks = Some(json!({"stdout":json!({"checks":[
            {"name":"machine", "status":status},
            {"name":"city-healthy", "status":"down"},
            {"name":"mayor-escalation", "status":"down"}
        ]}).to_string()}));
    }
}

#[test]
fn a_check_that_goes_down_is_mailed_and_the_channels_two_are_skipped() {
    let mut t = SweepTest::new();
    t.checks("up");
    success(&t.run(None));
    t.checks("down");
    success(&t.run(Some("check-down")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn one_slow_call_skips_one_case() {
    let mut t = SweepTest::new();
    t.blocked();
    t.checks("down");
    t.also.push("check-down".into());
    t.sessions
        .push(OwedTest::row("mayor", "active", "2026-11-11T05:50:00Z"));
    // A mail the idle Mayor owes a turn for, whose nudge takes longer than the
    // owed case's minute but less than the run's budget: only owed is skipped.
    t.messages.push(
        json!({"id":"mail-1", "status":"open", "issue_type":"message",
        "assignee":"mayor", "created_at":"2026-11-11T05:55:00Z",
        "metadata":{"from":"human"}, "labels":[]}),
    );
    t.replaced.push((
        vec![
            "session",
            "nudge",
            "mayor",
            "You have 1 unread mail. Read it with gc mail inbox.",
        ],
        json!({"sleep_secs": 61}),
    ));
    let outcome = t.t.h.root.path().join("outcome.json");
    let output = t
        .command(Some("step-blocked"))
        .env("GC_ORDER_OUTCOME_FILE", &outcome)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}{}",
        stdout(&output),
        String::from_utf8_lossy(&output.stderr)
    );
    let sends = t.sends();
    assert_eq!(sends.len(), 2, "{sends:?}");
    for key in [
        wake_key("step-blocked", "wm-step"),
        wake_key("check-down", "machine"),
    ] {
        assert!(sends.iter().any(|send| dedup_of(send) == key));
    }
    let declaration: Value = serde_json::from_slice(
        &fs::read(&outcome).expect("a skipped case must declare the partial outcome"),
    )
    .unwrap();
    assert_eq!(declaration["outcome"], "partial");
    let scopes = declaration["scopes"].as_array().unwrap();
    assert_eq!(scopes.len(), 1, "{declaration}");
    assert_eq!(scopes[0]["scope"], "owed");
    assert!(!scopes[0]["reason"].as_str().unwrap().is_empty());
    assert!(stdout(&output).contains("skipped: owed:"));
}

/// A sweep run that names an outcome file, and what it declared there.
fn run_declaring(t: &mut SweepTest, mail: Option<&str>) -> (Output, Option<Value>) {
    let outcome = t.t.h.root.path().join("outcome.json");
    let _ = fs::remove_file(&outcome);
    let output = t
        .command(mail)
        .env("GC_ORDER_OUTCOME_FILE", &outcome)
        .output()
        .unwrap();
    let declared = fs::read(&outcome)
        .ok()
        .map(|bytes| serde_json::from_slice(&bytes).unwrap());
    (output, declared)
}

fn scopes_of(declared: &Value) -> Vec<&str> {
    declared["scopes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|scope| scope["scope"].as_str().unwrap())
        .collect()
}

fn sweep_state(t: &SweepTest) -> Value {
    serde_json::from_slice(&fs::read(t.t.state.join("wake-sweep.json")).unwrap()).unwrap()
}

const SESSION_LIST: [&str; 3] = ["session", "list", "--json"];
/// The one read of the open mail of every recipient.
const OPEN_MAIL: [&str; 9] = [
    "bd", "list", "--json", "-n", "0", "--type", "message", "--status", "open",
];

fn unavailable() -> Value {
    json!({"code":1, "stderr":"synthetic outage"})
}

#[test]
fn a_failed_shared_read_skips_the_cases_that_need_it() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.checks("down");
    t.replaced.push((SESSION_LIST.to_vec(), unavailable()));
    let (output, declared) = run_declaring(&mut t, Some("check-down"));
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    // The session list is read by prompts, owed, hands and the mail holders
    // leave; the checks case needs the open mail and mails.
    let told = stdout(&output);
    assert!(told.contains("skipped: prompts: "), "{told}");
    assert!(told.contains("skipped: owed: "), "{told}");
    assert!(told.contains("skipped: hands: "), "{told}");
    assert!(told.contains("skipped: holder-owed: "), "{told}");
    assert_eq!(
        told.lines().filter(|l| l.starts_with("skipped:")).count(),
        4
    );
    let sends = t.sends();
    assert_eq!(sends.len(), 1, "{sends:?}");
    assert_eq!(dedup_of(&sends[0]), wake_key("check-down", "machine"));
    let declared = declared.expect("a skipped case declares the partial outcome");
    assert_eq!(declared["outcome"], "partial");
    assert_eq!(
        scopes_of(&declared),
        ["prompts", "owed", "hands", "holder-owed"]
    );
}

#[test]
fn every_case_skipped_is_a_skipped_run() {
    let mut t = SweepTest::new();
    // Configure the optional cases, then lose their reads and the shared reads.
    t.meter("behind", "2026-11-11T06:00:00Z");
    t.checks("down");
    // A start the pool read at an earlier run and the boot's case has yet to
    // report: without one the boot's case has nothing to do.
    fs::write(
        t.t.state.join("wake-sweep.json"),
        json!({"started": BOOT_START}).to_string(),
    )
    .unwrap();
    for args in [
        vec!["rig", "list", "--json"],
        SESSION_LIST.to_vec(),
        OPEN_MAIL.to_vec(),
    ] {
        t.replaced.push((args, unavailable()));
    }
    let outcome = t.t.h.root.path().join("outcome.json");
    let output = t
        .command_with_answers(None, |test| answer_liaison_store(test, unavailable()))
        .env("GC_ORDER_OUTCOME_FILE", &outcome)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    let declared: Value = serde_json::from_slice(&fs::read(outcome).unwrap()).unwrap();
    assert_eq!(declared["outcome"], "skipped");
    assert_eq!(
        scopes_of(&declared),
        [
            "prompts",
            "owed",
            "sessions",
            "hands",
            "pool",
            "parks",
            "checks",
            "dated",
            "item-due",
            "boot",
            "meter",
            "credit",
            "next",
            "holder-owed",
            "letters",
            "open-waits"
        ]
    );
    assert_eq!(t.mails(), 0);
    assert!(sweep_state(&t).get("last_complete").is_none());
}

#[test]
fn a_case_past_its_own_time_is_skipped() {
    let mut t = SweepTest::new();
    t.blocked();
    t.also.push("step-blocked".into());
    t.checks("down");
    // The checks case has twenty seconds, and the read takes twenty-five.
    t.checks = Some(json!({"sleep_secs": 25, "stdout": "{}"}));
    let (output, declared) = run_declaring(&mut t, None);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    let told = stdout(&output);
    assert!(told.contains("skipped: checks: "), "{told}");
    // The cases before it were not held back by it.
    assert_eq!(t.sends().len(), 1);
    assert_eq!(scopes_of(&declared.unwrap()), ["checks"]);
}

#[test]
fn a_case_past_the_run_s_time_is_skipped() {
    let mut t = SweepTest::new();
    t.blocked();
    t.charge("open");
    // The hand has a second bead, so that its records take two reads.
    t.beads.push(json!({"id":"wm-second", "status":"open",
        "assignee":"weforge-method.loop-in-city-hand", "comment_count": 1}));
    t.comments.push((
        "wm-second".into(),
        json!([record_comment(
            "weforge-method.loop-in-city-hand",
            "alone",
            "2026-11-11T05:00:00Z"
        )]),
    ));
    t.session("active", "2026-11-11T05:59:30Z");
    t.checks("down");
    t.also.push("check-down".into());
    // The shared reads, each just inside its bound, spend 145 of the run's 210
    // seconds, and the hands' reads of its records 43 more (29 and 14, inside
    // the case's 45), which leaves the run 22. Every case judges in that time;
    // the parks' mail, sent first, then runs into the run's deadline, and the
    // checks' mail comes to a run with no time left.
    t.mail_delay = 60;
    slow_reads(&mut t, &json!([]));
    slow_comments(&mut t, "wm-charge", 29);
    slow_comments(&mut t, "wm-second", 14);
    let (output, declared) = run_declaring(&mut t, Some("step-blocked"));
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    let told = stdout(&output);
    // Every case judged: none is skipped for its reads.
    for case in ["owed", "hands", "dated", "boot", "meter", "next"] {
        assert!(!told.contains(&format!("skipped: {case}:")), "{told}");
    }
    // A mail the deadline cut short skips its case, as does one that could
    // not be begun.
    assert!(told.contains("skipped: parks: "), "{told}");
    assert!(
        told.contains("skipped: checks: the run's time ran out before its mail\n"),
        "{told}"
    );
    // Only the parks mail was tried.
    assert_eq!(t.sends().len(), 1, "{:?}", t.sends());
    let declared = declared.expect("a run short of time declares itself");
    assert_eq!(declared["outcome"], "partial");
    // The cases of what is lost, which judge after every other case's mail,
    // are the ones that find no time left.
    assert_eq!(
        scopes_of(&declared),
        ["parks", "checks", "holder-owed", "letters", "open-waits"]
    );
}

#[test]
fn a_completed_run_is_recorded() {
    let mut t = SweepTest::new();
    success(&t.run(None));
    assert_eq!(sweep_state(&t)["last_complete"], t.now);
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(None));
    assert_eq!(sweep_state(&t)["last_complete"], t.now);
}

#[test]
fn a_completed_run_is_one_whose_core_cases_ran() {
    let mut t = SweepTest::new();
    t.checks("up");
    success(&t.run(None));
    let first = t.now.clone();
    // A core case skipped: the record stands at the earlier run.
    t.now = "2026-11-11T06:05:00Z".into();
    t.replaced.push((SESSION_LIST.to_vec(), unavailable()));
    let (output, _) = run_declaring(&mut t, None);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(sweep_state(&t)["last_complete"], first);
    // A case outside the core skipped: the run is complete.
    t.replaced.clear();
    t.checks = Some(unavailable());
    t.now = "2026-11-11T06:10:00Z".into();
    let (output, declared) = run_declaring(&mut t, None);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(scopes_of(&declared.unwrap()), ["checks"]);
    assert_eq!(sweep_state(&t)["last_complete"], t.now);
}

#[test]
fn a_case_skipped_three_runs_in_a_row_is_told() {
    let mut t = SweepTest::new();
    t.checks("down");
    t.checks = Some(unavailable());
    for count in 1..=2 {
        success_or_skipped(&t.run(None));
        assert_eq!(sweep_state(&t)["skips"]["checks"], count);
        assert_eq!(t.mails(), 0);
    }
    // The third run tells the Mayor, under a key that names the case.
    let (output, _) = run_declaring(&mut t, Some("case-unwatched"));
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    let sends = t.sends();
    assert_eq!(sends.len(), 1, "{sends:?}");
    assert_eq!(dedup_of(&sends[0]), wake_key("case-unwatched", "checks"));
    // The sweep nudges for the tell itself and records it: gc's own nudge would
    // leave no record where the Mayor takes no turn.
    assert_eq!(t.t.nudges(), [json!({"to":"mayor", "by":"session"})]);
    let nudges = &sweep_state(&t)["activity"]["mayor"]["nudges"];
    assert_eq!(nudges.as_array().map(Vec::len), Some(1), "{nudges}");
    // The fourth does not, while that mail is open.
    t.messages
        .push(json!({"metadata":{"mail.dedup_key": wake_key("case-unwatched", "checks")}}));
    t.skipped_runs = 4;
    success_or_skipped(&t.run(None));
    assert_eq!(t.sends().len(), 1);
    assert_eq!(sweep_state(&t)["skips"]["checks"], 4);
    // A run that completes the case resets its count.
    t.checks("up");
    success(&t.run(None));
    assert!(sweep_state(&t).get("skips").is_none());
    t.messages.clear();
    t.checks = Some(unavailable());
    for _ in 0..2 {
        success_or_skipped(&t.run(None));
    }
    assert_eq!(t.sends().len(), 1);
}

#[test]
fn a_case_skipped_for_the_run_s_time_is_told_all_the_same() {
    let mut t = SweepTest::new();
    t.checks("down");
    // The checks case has been skipped twice, so this run holds back the
    // tell's time from the cases after the core. The shared reads spend past
    // their part of the budget, so the cases after the core are skipped for the
    // run's time, and the tell is sent in the time held back, inside the 210 s
    // budget.
    fs::write(
        t.t.state.join("wake-sweep.json"),
        json!({"skips": {"checks": 2}}).to_string(),
    )
    .unwrap();
    slow_shared_reads(&mut t, &json!([]));
    t.checks = Some(json!({"sleep_secs": 40, "stdout": "{}"}));
    let started = Instant::now();
    let (output, declared) = run_declaring(&mut t, Some("case-unwatched"));
    let took = started.elapsed();
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(
        took < Duration::from_secs(210),
        "the run took {took:?}, past its 210 s budget"
    );
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout(&output).contains("skipped: checks: "),
        "{}",
        stdout(&output)
    );
    assert_eq!(sweep_state(&t)["skips"]["checks"], 3);
    // The Mayor is told, in the time held back for it.
    let sends = t.sends();
    assert_eq!(sends.len(), 1, "{sends:?}");
    assert_eq!(dedup_of(&sends[0]), wake_key("case-unwatched", "checks"));
    assert!(scopes_of(&declared.unwrap()).contains(&"checks"));
}

/// The scopes' open beads, as the sweep reads them.
const CITY_BEADS: [&str; 10] = [
    "bd",
    "list",
    "--json",
    "-n",
    "0",
    "--include-ephemeral",
    "--exclude-type",
    "session,message",
    "--status",
    "open,in_progress,blocked,deferred",
];
const RIG_BEADS: [&str; 12] = [
    "bd",
    "--rig",
    "weforge-method",
    "list",
    "--json",
    "-n",
    "0",
    "--include-ephemeral",
    "--exclude-type",
    "session,message",
    "--status",
    "open,in_progress,blocked,deferred",
];

/// Make the sweep's reads take their time. Each shared read, the rig list,
/// the session list, the two scopes' open beads and the Mayor's open mail,
/// which answers `open_mail`, takes 29 of its 30 seconds bound: 145 of the
/// run's 210. The hands' read of the one hand's record takes 29 more, so that
/// 174 are spent when the cases after the core begin, past the 150 that remain
/// to them once a tell's 60 is held back, with 36 left. The run has one hand,
/// with a recent session and a record that says it works alone.
fn slow_shared_reads(t: &mut SweepTest, open_mail: &Value) {
    t.charge("open");
    t.session("active", "2026-11-11T05:59:30Z");
    slow_reads(t, open_mail);
    slow_comments(t, "wm-charge", 29);
}

/// The answers of the shared reads, each after 29 seconds, with the beads and
/// sessions the scenario holds.
fn slow_reads(t: &mut SweepTest, open_mail: &Value) {
    let rig = json!(t.beads);
    let sessions = json!({"sessions": t.sessions});
    for (args, stdout) in [
        (
            vec!["rig", "list", "--json"],
            json!({"rigs":[{"name":"weforge-method", "prefix":"wm", "hq":false},
                           {"name":"weforge", "prefix":"wf", "hq":true}]})
            .to_string(),
        ),
        (SESSION_LIST.to_vec(), sessions.to_string()),
        (CITY_BEADS.to_vec(), "[]".into()),
        (RIG_BEADS.to_vec(), rig.to_string()),
        (OPEN_MAIL.to_vec(), {
            let mut open = open_mail.as_array().unwrap().clone();
            if t.next_told {
                open.extend(next_told());
            }
            json!(open).to_string()
        }),
    ] {
        t.replaced
            .push((args, json!({"sleep_secs": 29, "stdout": stdout})));
    }
}

/// A bead's comments, read after `seconds`.
fn slow_comments(t: &mut SweepTest, id: &'static str, seconds: u64) {
    let comments = t
        .comments
        .iter()
        .find(|(held, _)| held == id)
        .unwrap()
        .1
        .clone();
    t.replaced.push((
        vec!["bd", "--rig", "weforge-method", "comments", id, "--json"],
        json!({"sleep_secs": seconds, "stdout": comments.to_string()}),
    ));
}

#[test]
fn a_tell_that_is_due_does_not_starve_the_core_cases() {
    let mut t = SweepTest::new();
    t.checks("down");
    fs::write(
        t.t.state.join("wake-sweep.json"),
        json!({"skips": {"checks": 2}}).to_string(),
    )
    .unwrap();
    // The reads take 174 s, past the 150 s that remain to the cases after the
    // core once the tell's 60 s is held back, and inside the 210 s budget.
    slow_shared_reads(&mut t, &json!([]));
    t.checks = Some(unavailable());
    let (output, declared) = run_declaring(&mut t, Some("case-unwatched"));
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    // The core ran: neither owed nor hands is skipped, and the run is complete.
    let declared = declared.unwrap();
    let scopes = scopes_of(&declared);
    assert!(
        !scopes.contains(&"owed") && !scopes.contains(&"hands"),
        "{scopes:?}"
    );
    assert!(scopes.contains(&"checks"), "{scopes:?}");
    assert_eq!(sweep_state(&t)["last_complete"], t.now);
    // The tell still went out, from the time held back.
    let sends = t.sends();
    assert_eq!(sends.len(), 1, "{sends:?}");
    assert_eq!(dedup_of(&sends[0]), wake_key("case-unwatched", "checks"));
}

#[test]
fn a_tell_already_open_holds_back_no_time() {
    let mut t = SweepTest::new();
    t.checks("up");
    fs::write(
        t.t.state.join("wake-sweep.json"),
        json!({"skips": {"checks": 3}}).to_string(),
    )
    .unwrap();
    // The Mayor's mail for the case is open, so the send would be suppressed.
    // The reads leave 36 s: the checks case runs only if no time is held back
    // for a tell that cannot be sent.
    slow_shared_reads(
        &mut t,
        &json!([{"id": "wf-wisp-mail", "assignee": "mayor",
            "created_at": "2026-11-11T05:59:00Z",
            "metadata": {"mail.dedup_key": wake_key("case-unwatched", "checks")}}]),
    );
    success(&t.run(None));
    assert!(sweep_state(&t).get("skips").is_none());
    assert!(t.sends().is_empty());
}

/// Thirteen hands that work alone, each quiet, with a blocked step beside
/// them: the city of 2026-11-28's evening, whose sends took about half a
/// minute each.
fn a_dozen_quiet_hands(t: &mut SweepTest) -> Vec<String> {
    t.blocked();
    t.also.push("step-blocked".into());
    let mut keys = Vec::new();
    for n in 1..=13 {
        let alias = format!("weforge-method.hand-{n:02}");
        let id = format!("wm-hand{n:02}");
        t.beads
            .push(json!({"id":id, "status":"in_progress", "assignee":alias,
            "labels":[format!("change-{n:02}")], "comment_count": 1}));
        t.comments.push((
            id,
            json!([record_comment(&alias, "alone", "2026-11-11T04:00:00Z")]),
        ));
        t.sessions
            .push(json!({"id":format!("s-hand{n:02}"), "alias":alias,
            "closed":false, "state":"active", "last_active":"2026-11-11T05:00:00Z",
            "created_at":"2026-11-11T04:00:00Z"}));
        keys.push(wake_key("hand-quiet", &alias));
    }
    keys
}

/// Answer each hand's quiet mail, after `delay` seconds.
fn quiet_mail(t: &mut SweepTest, keys: &[String], delay: u64) {
    for key in keys {
        let key: &'static str = Box::leak(key.clone().into_boxed_str());
        t.replaced.push((
            vec![
                "mail",
                "send",
                "mayor",
                "--from",
                "controller",
                "--dedup",
                key,
                "-s",
                "*",
                "-m",
                "*",
                "--json",
            ],
            json!({"sleep_after_secs": delay}),
        ));
    }
}

#[test]
fn a_dozen_quiet_hands_leave_every_case_watched_and_are_mailed_over_runs() {
    let mut t = SweepTest::new();
    let keys = a_dozen_quiet_hands(&mut t);
    // Each send takes 25 s: the hands' case had 45 s, in which a second send
    // timed out and skipped it, run after run, while the cases after it
    // waited for the run's time.
    t.mail_delay = 25;
    quiet_mail(&mut t, &keys, 25);
    let started = Instant::now();
    let (output, declared) = run_declaring(&mut t, Some("step-blocked"));
    let took = started.elapsed();
    let told = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{told}");
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(took < Duration::from_secs(210), "the run took {took:?}");
    // Every case ran to its end: none is skipped, and the run is complete.
    assert!(!told.contains("skipped:"), "{told}");
    assert!(declared.is_none(), "{declared:?}");
    assert_eq!(sweep_state(&t)["last_complete"], t.now);
    // The hands' first mail and the step's go before the hands' second.
    let first = t.sends();
    assert!(first.len() >= 3, "{first:?}");
    assert!(keys.contains(&dedup_of(&first[0]).to_owned()));
    assert_eq!(dedup_of(&first[1]), wake_key("step-blocked", "wm-step"));
    // What the run's time did not allow is left to the next run, and the
    // Mayor is nudged once for all that went.
    let hands_sent = first.len() - 1;
    assert!(hands_sent < keys.len(), "{first:?}");
    assert!(
        told.contains(&format!(
            "hands: {} mail(s) left to the next run",
            keys.len() - hands_sent
        )),
        "{told}"
    );
    assert_eq!(t.t.nudges(), [json!({"to":"mayor", "by":"session"})]);
    // The next run passes over the mail already open and sends the rest,
    // each hand's once.
    for send in &first {
        t.messages
            .push(json!({"metadata":{"mail.dedup_key": dedup_of(send)}}));
    }
    t.also.clear();
    t.mail_delay = 0;
    quiet_mail(&mut t, &keys, 0);
    let output = t.run(None);
    success(&output);
    let sends = t.sends();
    let mut told_hands = sends
        .iter()
        .map(|send| dedup_of(send).to_owned())
        .filter(|key| keys.contains(key))
        .collect::<Vec<_>>();
    told_hands.sort();
    let mut all = keys.clone();
    all.sort();
    assert_eq!(told_hands, all);
}

/// A run that exits 0 and may say that it skipped a case on stdout.
fn success_or_skipped(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "{}", stdout(output));
    assert!(output.stderr.is_empty());
}

#[test]
fn a_hand_on_a_city_bead_has_its_record_read_from_the_city() {
    let mut t = SweepTest::new();
    // The hand's bead is the city's, and its record is a comment the sweep
    // has not read before.
    t.city_beads.push(json!({"id":"wf-charge", "status":"open",
        "assignee":"weforge-method.loop-in-city-hand", "labels":["loop-in-city"],
        "comment_count": 1, "metadata":{"weforge.publish.slug":"loop-in-city"}}));
    t.comments.push((
        "wf-charge".into(),
        json!([record_comment(
            "weforge-method.loop-in-city-hand",
            "alone",
            "2026-11-11T05:00:00Z"
        )]),
    ));
    t.session("active", "2026-11-11T05:30:00Z");
    let output = t.run(Some("hand-quiet"));
    success(&output);
    assert!(!stdout(&output).contains("skipped:"), "{}", stdout(&output));
    assert_eq!(sweep_state(&t)["charges"]["wf-charge"]["comments"], 1);
    // The city's store is reached with no --rig selector.
    assert!(
        t.t.calls()
            .iter()
            .any(|call| call[..] == ["bd", "comments", "wf-charge", "--json"]),
        "{:?}",
        t.t.calls()
    );
    assert!(
        !t.t.calls()
            .iter()
            .any(|call| call.windows(2).any(|pair| pair == ["--rig", "weforge"])),
        "{:?}",
        t.t.calls()
    );
}

#[test]
fn a_skipped_case_says_gcs_error_rather_than_its_warnings() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:30:00Z");
    // gc writes its warnings before its error, and the error is the reason.
    t.replaced.push((
        vec![
            "bd",
            "--rig",
            "weforge-method",
            "comments",
            "wm-charge",
            "--json",
        ],
        json!({"code":1, "stderr":
            "named_session \"mayor\": mode \"always\" starts a fresh provider session\ngc bd: rig \"weforge-method\" not found\n"}),
    ));
    let output = t.run(None);
    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output)
            .contains("skipped: hands: gc exited 1: gc bd: rig \"weforge-method\" not found\n"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_skipped_case_leaves_its_state_as_it_was() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:30:00Z");
    // The hand has a second bead whose record cannot be read: the hands case
    // is skipped after it has read the first, and records nothing of it.
    t.beads.push(json!({"id":"wm-second", "status":"open",
        "assignee":"weforge-method.loop-in-city-hand", "comment_count": 1}));
    t.replaced.push((
        vec![
            "bd",
            "--rig",
            "weforge-method",
            "comments",
            "wm-second",
            "--json",
        ],
        json!({"code":1, "stderr":"store unavailable"}),
    ));
    let output = t.run(None);
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout(&output).contains("skipped: hands: "));
    assert!(sweep_state(&t).get("charges").is_none());
    // The next run completes the case and records what it read of the hand.
    t.beads.retain(|bead| bead["id"] != "wm-second");
    t.replaced.clear();
    success(&t.run(Some("hand-quiet")));
    assert_eq!(sweep_state(&t)["charges"]["wm-charge"]["comments"], 1);
}

#[test]
fn a_check_down_is_repeated_no_oftener_than_six_hours() {
    let mut t = SweepTest::new();
    t.checks("down");
    success(&t.run(Some("check-down")));
    t.now = "2026-11-11T07:00:00Z".into();
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
    // Up and down again within the six hours is still the same condition.
    t.checks("up");
    success(&t.run(None));
    t.checks("down");
    t.now = "2026-11-11T11:59:00Z".into();
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
    t.now = "2026-11-11T12:00:00Z".into();
    success(&t.run(Some("check-down")));
    assert_eq!(t.mails(), 2);
    let sends = t.sends();
    assert_eq!(dedup_of(&sends[0]), dedup_of(&sends[1]));
}

#[test]
fn an_open_key_makes_no_send() {
    let mut t = SweepTest::new();
    t.checks("down");
    t.messages
        .push(json!({"metadata":{"mail.dedup_key":wake_key("check-down", "machine")}}));
    let output = t.run(None);
    success(&output);
    assert_eq!(output.stdout, b"quiet: nothing stopped\n");
    assert!(t.sends().is_empty());
}

/// Whether a logged `curl` is the readiness question to the supervisor, which
/// the tests that count the checks' `curl` leave out.
fn asks_readiness(call: &Value) -> bool {
    call["argv"]
        .as_array()
        .and_then(|argv| argv.last())
        .and_then(Value::as_str)
        .is_some_and(|url| url.ends_with("/health"))
}

#[test]
fn the_key_never_reaches_an_argument() {
    let mut t = SweepTest::new();
    t.checks("up");
    success(&t.run(None));
    let calls = t.t.h.calls();
    for call in &calls {
        assert!(
            !call["argv"]
                .to_string()
                .contains("synthetic-loop-in-city-key")
        );
    }
    let curls = calls
        .iter()
        .filter(|call| call["tool"] == "curl" && !asks_readiness(call))
        .collect::<Vec<_>>();
    assert_eq!(curls.len(), 1);
    assert_eq!(
        curls[0]["stdin"],
        "header = \"X-Api-Key: synthetic-loop-in-city-key\"\n"
    );
}

#[test]
fn no_key_no_check_row() {
    let mut t = SweepTest::new();
    let output = t.run(None);
    success(&output);
    assert!(!String::from_utf8_lossy(&output.stdout).contains("check"));
    assert!(t.t.h.calls().iter().all(|call| call["tool"] != "curl"));
}

#[test]
fn a_failed_checks_read_exposes_no_key_and_keeps_the_episode() {
    let mut t = SweepTest::new();
    t.checks("down");
    success(&t.run(Some("check-down")));
    t.checks =
        Some(json!({"code":22,"stderr":"synthetic-loop-in-city-key private server response"}));
    let outcome = t.t.h.root.path().join("outcome.json");
    let output = t
        .command(None)
        .env("GC_ORDER_OUTCOME_FILE", &outcome)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    // The skip is told on stdout and in the outcome, and neither holds the
    // key or the server's answer.
    let told = stdout(&output) + &fs::read_to_string(&outcome).unwrap();
    assert!(told.contains("skipped: checks: "), "{told}");
    assert!(!told.contains("synthetic-loop-in-city-key"));
    assert!(!told.contains("private server response"));
    assert!(output.stderr.is_empty());
    t.checks("down");
    success(&t.run(None));
    assert_eq!(t.mails(), 1);
}

#[test]
fn an_invalid_checks_file_cannot_inject_curl_config() {
    let mut t = SweepTest::new();
    t.checks("down");
    fs::write(
        t.t.h.root.path().join("checks-key"),
        "synthetic-loop-in-city-key\nurl = bad",
    )
    .unwrap();
    let output = t.run(None);
    assert_eq!(output.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("synthetic-loop-in-city-key"));
    assert!(
        t.t.h
            .calls()
            .iter()
            .all(|call| call["tool"] != "curl" || asks_readiness(call))
    );
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_charged_tasks_label_names_its_wake() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.beads[0]["metadata"]
        .as_object_mut()
        .unwrap()
        .remove("weforge.publish.slug");
    success(&t.run(Some("hand-not-started")));
}

#[test]
fn an_invalid_quiet_setting_is_reported_without_a_panic() {
    for setting in ["🤨", "18446744073709551615m", "-1m", "2h", ""] {
        let mut t = SweepTest::new();
        t.quiet = Some(setting.into());
        let output = t.run(None);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stderr).contains("WEFORGE_WAKE_QUIET"));
        assert!(!String::from_utf8_lossy(&output.stderr).contains("panicked"));
    }
}

#[test]
fn an_invalid_checks_response_exposes_none_of_its_body() {
    let mut t = SweepTest::new();
    t.checks("up");
    t.checks = Some(json!({"stdout":"private response synthetic-loop-in-city-key"}));
    let output = t.run(None);
    assert_eq!(output.status.code(), Some(0));
    let told = stdout(&output);
    assert!(told.contains("skipped: checks: "), "{told}");
    assert!(!told.contains("private response"));
    assert!(!told.contains("synthetic-loop-in-city-key"));
    assert_eq!(t.mails(), 0);
}

#[test]
fn an_asleep_hand_with_gas_citys_zero_activity_time_is_quiet() {
    let mut t = SweepTest::new();
    t.charge("open");
    // Gas City's live activity overlay runs only for active sessions. An
    // asleep row can therefore expose Go's zero time rather than a timestamp.
    t.session("asleep", "0001-01-01T00:00:00Z");
    success(&t.run(Some("hand-quiet")));
}

#[test]
fn a_failed_sweep_mail_is_sent_again_with_the_same_key() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:00:00Z");
    t.mail_failure = true;
    // The send fails, so the hands case is skipped and the run still ends 0.
    let output = t.run(Some("hand-quiet"));
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout(&output).contains("skipped: hands: "));
    t.mail_failure = false;
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(Some("hand-quiet")));
    success(&t.run(Some("hand-quiet")));
    let sends = t.sends();
    assert_eq!(sends.len(), 3);
    assert!(
        sends
            .iter()
            .all(|send| dedup_of(send) == dedup_of(&sends[0]))
    );
}

#[test]
fn a_failed_nudge_after_the_mail_skips_the_cases_it_followed() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:00:00Z");
    t.nudge = json!({"code":1, "stderr":"nudge unavailable"});
    // The mail is sent and the one nudge after it fails: the mail is not yet
    // handled, so the hands case is skipped, and no other case is.
    let (output, declared) = run_declaring(&mut t, Some("hand-quiet"));
    assert_eq!(output.status.code(), Some(0));
    let told = stdout(&output);
    assert!(
        told.contains("mailed: hand-quiet weforge-method\n"),
        "{told}"
    );
    assert!(
        told.contains("skipped: hands: the nudge to mayor: "),
        "{told}"
    );
    assert_eq!(scopes_of(&declared.unwrap()), ["hands"]);
    assert!(t.t.nudges().is_empty());
    assert_eq!(
        sweep_state(&t)["unnudged"],
        json!([{"to":"mayor", "cases":["hands"]}])
    );
    // The mail is open, so the next run sends nothing; the nudge it owes
    // fails again, and the hands case is skipped again for it.
    let key = wake_key("hand-quiet", "weforge-method.loop-in-city-hand");
    t.messages.push(json!({"metadata":{"mail.dedup_key": key}}));
    let (output, declared) = run_declaring(&mut t, None);
    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).contains("skipped: hands: the nudge to mayor: "),
        "{}",
        stdout(&output)
    );
    assert_eq!(scopes_of(&declared.unwrap()), ["hands"]);
    assert_eq!(sweep_state(&t)["skips"]["hands"], 2);
    // Then it is made, with no mail to send.
    t.nudge = json!({});
    success(&t.run(None));
    assert_eq!(t.sends().len(), 1);
    assert_eq!(t.t.nudges(), [json!({"to":"mayor", "by":"session"})]);
    assert!(sweep_state(&t).get("unnudged").is_none());
    // Once made, it is not made again.
    success(&t.run(None));
    assert_eq!(t.t.nudges().len(), 1);
}

#[test]
fn an_unconfirmed_nudge_after_the_mail_skips_no_case() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:00:00Z");
    // The keys reached the pane: a Mayor that never turns busy is nudged, and
    // the ladder, not a retry at every run, takes it from there.
    t.nudge = json!({"code":1, "stderr":"gc session nudge: nudge: submit Enter delivered to tmux but not confirmed (busy state never observed): session \"mayor\""});
    let output = t.run(Some("hand-quiet"));
    success(&output);
    assert!(
        !stdout(&output).contains("skipped: "),
        "{}",
        stdout(&output)
    );
    assert!(sweep_state(&t).get("unnudged").is_none());
}

#[test]
fn a_send_that_fails_owes_its_nudge() {
    let mut t = SweepTest::new();
    t.charge("open");
    t.session("active", "2026-11-11T05:00:00Z");
    // gc may have written the mail before it failed, and its key would then
    // hold the mail back from every later run: the run nudges for it all the
    // same, and the case is skipped for the failed send.
    t.mail_failure = true;
    let output = t.run(Some("hand-quiet"));
    assert!(stdout(&output).contains("skipped: hands: "));
    assert_eq!(t.t.nudges(), [json!({"to":"mayor", "by":"session"})]);
    assert!(sweep_state(&t).get("unnudged").is_none());
    // The next run finds the mail open and owes nothing more.
    let key = wake_key("hand-quiet", "weforge-method.loop-in-city-hand");
    t.messages.push(json!({"metadata":{"mail.dedup_key": key}}));
    t.mail_failure = false;
    success(&t.run(None));
    assert_eq!(t.sends().len(), 1);
    assert_eq!(t.t.nudges().len(), 1);
}

#[test]
fn mail_that_fails_run_after_run_is_told_as_an_unwatched_case() {
    let mut t = SweepTest::new();
    t.checks("down");
    t.mail_failure = true;
    // The checks read passes at each run and its mail fails: the count still
    // rises, as it would for a read that failed.
    for count in 1..=2 {
        success_or_skipped(&t.run(Some("check-down")));
        assert_eq!(sweep_state(&t)["skips"]["checks"], count);
    }
    t.mail_failure = false;
    t.checks = Some(unavailable());
    let (output, _) = run_declaring(&mut t, Some("case-unwatched"));
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(sweep_state(&t)["skips"]["checks"], 3);
    let sends = t.sends();
    assert_eq!(
        dedup_of(sends.last().unwrap()),
        wake_key("case-unwatched", "checks")
    );
}

#[test]
fn a_suppressed_send_is_not_nudged() {
    // gc suppresses a send whose key is open, as it does at a race with the
    // run's read, and a mail it suppressed is shown at its recipient's prompts.
    let mut t = SweepTest::new();
    t.checks("down");
    t.mail_duplicate = true;
    let output = t.run(Some("check-down"));
    success(&output);
    assert_eq!(output.stdout, b"quiet: nothing stopped\n");
    assert!(t.t.nudges().is_empty());
}

// liaison-agent: the owed turn. A sweep run answers only the calls the scenario
// permits, as `SweepTest` does: a session list, empty scopes, and for each
// standing session the inbox and nudge a run may make.
const NUDGE_TEXT: &str = "You have {n} unread mail. Read it with gc mail inbox.";

struct OwedTest {
    t: WakeTest,
    sessions: Vec<Value>,
    // The rig's open beads.
    beads: Vec<Value>,
    now: String,
    // What the double answers a restart of the Mayor.
    reset: Value,
    // What gc says of a nudge that does not work.
    nudge_error: &'static str,
}

// gc's words for a nudge whose keys reached the pane while the session was
// never seen to turn busy.
const UNCONFIRMED: &str = "gc session nudge: nudge: submit Enter delivered to tmux but not confirmed (busy state never observed): session \"mayor\"";

impl OwedTest {
    fn new() -> Self {
        Self {
            t: WakeTest::new(),
            sessions: vec![],
            beads: vec![],
            now: "2026-11-11T06:00:00Z".into(),
            reset: json!({}),
            nudge_error: "nudge unavailable",
        }
    }

    // The session `name` was last active at `at`, as its row lists it.
    fn touched(&mut self, name: &str, at: &str) {
        let row = self
            .sessions
            .iter_mut()
            .find(|row| row["alias"] == name)
            .unwrap();
        row["last_active"] = json!(at);
    }

    // A standing session's row, last active at `at`.
    fn row(name: &str, state: &str, at: &str) -> Value {
        json!({"id":format!("{name}-id"), "alias":name, "template":name, "closed":false,
            "state":state, "attached":false, "last_active":at,
            "created_at":"2026-11-11T05:00:00Z"})
    }

    fn idle(&mut self, name: &str) {
        self.sessions
            .push(Self::row(name, "active", "2026-11-11T05:50:00Z"));
    }

    // An unread mail row, as gc mail inbox --json lists it.
    fn mail(id: &str, from: &str, at: &str) -> Value {
        json!({"id":id, "from":from, "to":"mayor", "subject":"a private subject",
            "body":"private body", "created_at":at, "read":false})
    }

    // One run. `inboxes` is what each session's inbox answers, `nudges` the
    // nudges the run may send, as (session, count, whether it works).
    fn run(
        &mut self,
        inboxes: &[(&str, Option<Vec<Value>>)],
        nudges: &[(&str, usize, bool)],
    ) -> Output {
        self.t.answers.clear();
        rigs(&mut self.t);
        session_reads(&mut self.t, &self.sessions);
        answer_json(
            &mut self.t,
            &["session", "list", "--json"],
            json!({"sessions":self.sessions}),
        );
        for rig in [None, Some("weforge-method")] {
            let mut args = vec!["bd"];
            if let Some(rig) = rig {
                args.extend(["--rig", rig]);
            }
            args.extend([
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--exclude-type",
                "session,message",
                "--status",
                "open,in_progress,blocked,deferred",
            ]);
            let beads = if rig.is_some() {
                json!(self.beads)
            } else {
                json!([])
            };
            answer_json(&mut self.t, &args, beads);
        }
        // Each session's unread mail is among the open mail, which the run
        // reads once from the store: a mail marked read carries the label.
        if inboxes.iter().any(|(_, mails)| mails.is_none()) {
            self.t
                .answer(&OPEN_MAIL, json!({"code":1, "stderr":"store unavailable"}));
        } else {
            let rows = inboxes
                .iter()
                .flat_map(|(name, mails)| {
                    mails.iter().flatten().map(move |mail| {
                        json!({"id":mail["id"], "title":mail["subject"],
                        "description":mail["body"], "status":"open",
                        "issue_type":"message", "assignee":name,
                        "created_at":mail["created_at"],
                        "metadata":{"from":mail["from"]},
                        "labels": if mail["read"] == true {
                            json!(["read", "thread:t-1"])
                        } else {
                            json!(["thread:t-1"])
                        }})
                    })
                })
                .chain(next_told())
                .collect::<Vec<_>>();
            answer_json(&mut self.t, &OPEN_MAIL, json!(rows));
        }
        self.t
            .answer(&["session", "reset", "mayor"], self.reset.clone());
        self.t.answer(
            &[
                "mail", "send", "mayor", "--from", "controller", "--dedup",
                &wake_key("liaison-stuck", "mail-1"),
                "-s", "wake: the liaison has not taken its turn",
                "-m", "The liaison still owes a turn after a nudge and 15 minutes of unread mail. Check its pane and whether it took a first turn after restart.",
                "--json",
            ],
            json!({"stdout":r#"{"id":"alert"}"#}),
        );
        self.t.answer(
            &["session", "nudge", "mayor", "You have mail from controller"],
            json!({}),
        );
        for (name, count, works) in nudges {
            let text = NUDGE_TEXT.replace("{n}", &count.to_string());
            self.t.answer(
                &["session", "nudge", name, &text],
                if *works {
                    json!({})
                } else {
                    json!({"code":1, "stderr":self.nudge_error})
                },
            );
        }
        self.t
            .command()
            .arg("sweep")
            .env("WEFORGE_NOW", &self.now)
            .output()
            .unwrap()
    }

    fn nudged(&self) -> Vec<String> {
        self.t
            .nudges()
            .iter()
            .map(|n| n["to"].as_str().unwrap().to_owned())
            .collect()
    }

    // How many nudges the sweep asked gc for, made or not: `nudged` lists only
    // those that worked.
    fn nudge_tries(&self) -> usize {
        self.t
            .calls()
            .iter()
            .filter(|call| call[..2] == ["session", "nudge"])
            .count()
    }

    // How many times the Mayor was restarted.
    fn resets(&self) -> usize {
        self.t
            .calls()
            .iter()
            .filter(|call| call[..] == ["session", "reset", "mayor"])
            .count()
    }

    // A standing session last active at `at`, the mail's age to be set by the
    // test's mail times.
    fn active_at(&mut self, name: &str, at: &str) {
        self.sessions.push(Self::row(name, "active", at));
    }

    // Whether any run asked gc for this session's inbox, which the sweep
    // reads from the store instead.
    fn read_inbox(&self, name: &str) -> bool {
        self.t
            .calls()
            .iter()
            .any(|call| call[..2] == ["mail", "inbox"] && call[2] == name)
    }

    fn state(&self) -> String {
        fs::read_to_string(self.t.state.join("wake-sweep.json")).unwrap_or_default()
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn an_idle_standing_session_with_mail_past_the_grace_is_nudged_once() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:55:00Z")];
    let output = t.run(&[("mayor", Some(mails.clone()))], &[("mayor", 1, true)]);
    success(&output);
    assert!(stdout(&output).contains("nudged: mayor: 1 unread mail\n"));
    assert_eq!(t.nudged(), ["mayor"]);
    // The next run finds the same mail unread and covered: no second nudge.
    success(&t.run(&[("mayor", Some(mails))], &[]));
    assert_eq!(t.nudged(), ["mayor"]);
}

#[test]
fn an_owed_turn_is_nudged_at_two_minutes() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    // Two minutes less a second after the mail: no nudge and no restart.
    t.now = "2026-11-11T05:59:59Z".into();
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:57:59Z")];
    success(&t.run(&[("mayor", Some(mails.clone()))], &[]));
    assert!(t.nudged().is_empty());
    // Two minutes and a second after it: nudged once, and not restarted.
    t.now = "2026-11-11T06:00:00Z".into();
    success(&t.run(&[("mayor", Some(mails))], &[("mayor", 1, true)]));
    assert_eq!(t.nudged(), ["mayor"]);
    assert_eq!(t.resets(), 0);
}

#[test]
fn mail_the_session_was_active_after_is_not_nudged() {
    // The Mayor's last turn came after the mail, which it was shown at its prompts.
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:55:00Z");
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:40:00Z")];
    success(&t.run(&[("mayor", Some(mails))], &[]));
    assert!(t.nudged().is_empty());
    assert_eq!(t.resets(), 0);
}

#[test]
fn an_owed_turn_resets_the_mayor_at_fifteen() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    // Fourteen minutes owed: nudged, not yet restarted.
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:46:00Z")];
    success(&t.run(&[("mayor", Some(mails))], &[("mayor", 1, true)]));
    assert_eq!(t.resets(), 0);
    // Fifteen minutes owed: restarted.
    t.now = "2026-11-11T06:01:00Z".into();
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:46:00Z")];
    let output = t.run(&[("mayor", Some(mails))], &[]);
    success(&output);
    assert_eq!(t.resets(), 1);
    assert!(stdout(&output).contains("restarted: mayor: a turn owed 15 minutes\n"));
}

#[test]
fn the_reset_is_made_once_for_a_mail() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    let first = OwedTest::mail("mail-1", "human", "2026-11-11T05:40:00Z");
    success(&t.run(
        &[("mayor", Some(vec![first.clone()]))],
        &[("mayor", 1, true)],
    ));
    assert_eq!(t.resets(), 1);
    // The same mail still owed at the next run is not a second reason.
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(&[("mayor", Some(vec![first.clone()]))], &[]));
    assert_eq!(t.resets(), 1);
    // A newer mail owed beside it is not a second reason either.
    let second = OwedTest::mail("mail-2", "human", "2026-11-11T05:50:00Z");
    success(&t.run(
        &[("mayor", Some(vec![first, second.clone()]))],
        &[("mayor", 1, true)],
    ));
    assert_eq!(t.resets(), 1);
    // The first read, the second is now the oldest owed mail: one more.
    success(&t.run(&[("mayor", Some(vec![second]))], &[]));
    assert_eq!(t.resets(), 2);
}

#[test]
fn a_reset_that_fails_is_tried_again() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    t.reset = json!({"code":1, "stderr":"reset unavailable"});
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:40:00Z")];
    let output = t.run(&[("mayor", Some(mails.clone()))], &[("mayor", 1, true)]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(stdout(&output).contains("skipped: owed: the owed turn of mayor: "));
    // The next run is not told the mail was handled: it restarts.
    t.reset = json!({});
    success(&t.run(&[("mayor", Some(mails))], &[]));
    assert_eq!(t.resets(), 2);
}

#[test]
fn an_attached_mayor_is_not_reset() {
    let mut t = OwedTest::new();
    let mut row = OwedTest::row("mayor", "active", "2026-11-11T05:30:00Z");
    row["attached"] = json!(true);
    t.sessions.push(row);
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:40:00Z")];
    success(&t.run(&[("mayor", Some(mails))], &[("mayor", 1, true)]));
    assert_eq!(t.resets(), 0);
}

#[test]
fn a_mayor_waiting_on_a_prompt_is_not_reset() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    t.t.supervisor
        .pending("city", &[("mayor-id", "req-1")], PROMPT_MARKER);
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:40:00Z")];
    success(&t.run(&[("mayor", Some(mails))], &[("mayor", 1, true)]));
    assert_eq!(t.resets(), 0);
    // It is still nudged: the prompt is not what the nudge waits on.
    assert_eq!(t.nudged(), ["mayor"]);
}

#[test]
fn no_reset_at_a_run_whose_prompt_case_was_skipped() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    t.t.supervisor.gone();
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:40:00Z")];
    let output = t.run(&[("mayor", Some(mails))], &[("mayor", 1, true)]);
    success(&output);
    assert!(stdout(&output).contains("skipped: prompts: "));
    assert_eq!(t.resets(), 0);
    // The nudge is not held back by it.
    assert_eq!(t.nudged(), ["mayor"]);
}

#[test]
fn no_reset_at_a_run_whose_prompt_case_was_skipped_after_it_read_the_list() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    // A hand's session, whose prompt the case reads and then cannot judge:
    // the double answers no read of its bead's record, so the case fails
    // after it read the list.
    t.sessions.push(json!({"id":"hand-id",
        "alias":"weforge-method.loop-in-city-hand", "template":"weforge-method/hand",
        "closed":false, "state":"active", "last_active":"2026-11-11T05:59:00Z",
        "created_at":"2026-11-11T05:00:00Z"}));
    t.beads
        .push(json!({"id":"wm-charge", "status":"in_progress",
        "assignee":"weforge-method.loop-in-city-hand", "comment_count": 1}));
    t.t.supervisor
        .pending("city", &[("hand-id", "req-1")], PROMPT_MARKER);
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:40:00Z")];
    let output = t.run(&[("mayor", Some(mails))], &[("mayor", 1, true)]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(stdout(&output).contains("skipped: prompts: "));
    assert_eq!(t.resets(), 0);
    assert_eq!(t.nudged(), ["mayor"]);
}

#[test]
fn a_liaison_that_never_took_a_turn_is_reported_after_a_nudge() {
    let mut t = OwedTest::new();
    t.active_at("liaison", "0001-01-01T00:00:00Z");
    let inbox = [(
        "liaison",
        Some(vec![OwedTest::mail(
            "mail-1",
            "mayor",
            "2026-11-11T05:46:00Z",
        )]),
    )];
    success(&t.run(&inbox, &[("liaison", 1, true)]));
    assert_eq!(t.nudged(), ["liaison"]);
    t.now = "2026-11-11T06:01:00Z".into();
    let output = t.run(&inbox, &[]);
    success(&output);
    assert!(
        stdout(&output).contains("mailed: liaison stuck"),
        "{output:?}"
    );
    success(&t.run(&inbox, &[]));
    assert_eq!(t.nudged(), ["liaison", "mayor"]);
    assert_eq!(t.resets(), 0);
}

#[test]
fn the_liaison_is_nudged_and_never_reset() {
    let mut t = OwedTest::new();
    t.active_at("liaison", "2026-11-11T05:00:00Z");
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:10:00Z")];
    success(&t.run(&[("liaison", Some(mails))], &[("liaison", 1, true)]));
    assert_eq!(t.nudged(), ["liaison"]);
    assert_eq!(t.resets(), 0);
    let reset =
        t.t.calls()
            .into_iter()
            .any(|call| call[..2] == ["session", "reset"]);
    assert!(!reset);
}

#[test]
fn two_unread_mails_send_one_nudge() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    let mails = vec![
        OwedTest::mail("mail-1", "human", "2026-11-11T05:55:00Z"),
        OwedTest::mail("mail-2", "controller", "2026-11-11T05:56:00Z"),
    ];
    let output = t.run(&[("mayor", Some(mails))], &[("mayor", 2, true)]);
    success(&output);
    assert!(stdout(&output).contains("nudged: mayor: 2 unread mail\n"));
    assert_eq!(t.nudged(), ["mayor"]);
}

#[test]
fn a_busy_session_is_not_nudged_until_it_is_idle() {
    let mut t = OwedTest::new();
    t.sessions
        .push(OwedTest::row("mayor", "active", "2026-11-11T05:59:30Z"));
    // Thirty seconds of activity: the case passes the session by before it
    // looks at its mail, so mail that could not be read skips no owed turn.
    let output = t.run(&[("mayor", None)], &[]);
    assert!(
        !stdout(&output).contains("skipped: owed"),
        "{}",
        stdout(&output)
    );
    assert!(t.nudged().is_empty());
    // A session at the grace's edge is still busy.
    t.sessions[0]["last_active"] = json!("2026-11-11T05:58:00Z");
    let output = t.run(&[("mayor", None)], &[]);
    assert!(
        !stdout(&output).contains("skipped: owed"),
        "{}",
        stdout(&output)
    );
    assert!(t.nudged().is_empty());
    // Four minutes after its last activity the turn is over and the mail is owed.
    t.now = "2026-11-11T06:02:00Z".into();
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:58:30Z")];
    success(&t.run(&[("mayor", Some(mails))], &[("mayor", 1, true)]));
    assert_eq!(t.nudged(), ["mayor"]);
}

// The echo of a nudge: the keys a nudge types set the session's last activity,
// which is no turn of its own.

/// A run at `now` over one unread mail to the Mayor, created at `created`, that
/// may nudge `nudges` times over it.
fn mayor_run(t: &mut OwedTest, now: &str, created: &str, nudges: &[(&str, usize, bool)]) -> Output {
    t.now = now.into();
    let mails = vec![OwedTest::mail("mail-1", "human", created)];
    let output = t.run(&[("mayor", Some(mails))], nudges);
    success(&output);
    output
}

const ONE: [(&str, usize, bool); 1] = [("mayor", 1, true)];

/// The Mayor, last active at 05:30, nudged at 05:50 for a mail of 05:47.
fn stuck_mayor_nudged() -> OwedTest {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    mayor_run(&mut t, "2026-11-11T05:50:00Z", "2026-11-11T05:47:00Z", &ONE);
    assert_eq!(t.nudged(), ["mayor"]);
    t
}

#[test]
fn the_echo_of_the_sweeps_own_nudge_leaves_the_mail_owed_and_the_mayor_is_reset() {
    let mut t = stuck_mayor_nudged();
    // The nudge's keystrokes are now the Mayor's last activity.
    t.touched("mayor", "2026-11-11T05:50:02Z");
    mayor_run(&mut t, "2026-11-11T05:55:00Z", "2026-11-11T05:47:00Z", &[]);
    assert_eq!(t.resets(), 0);
    // Fifteen minutes after the mail, with no activity but the echo.
    let output = mayor_run(&mut t, "2026-11-11T06:03:00Z", "2026-11-11T05:47:00Z", &[]);
    assert_eq!(t.resets(), 1, "{}", stdout(&output));
    assert!(stdout(&output).contains("restarted: mayor: a turn owed 16 minutes\n"));
    assert_eq!(t.nudged(), ["mayor"]);
}

#[test]
fn a_mail_that_came_before_a_nudge_for_another_is_owed_past_its_echo() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    // The second mail is too young for the nudge the first brings.
    let first = OwedTest::mail("mail-1", "human", "2026-11-11T05:47:00Z");
    let second = OwedTest::mail("mail-2", "human", "2026-11-11T05:49:00Z");
    t.now = "2026-11-11T05:50:00Z".into();
    let mails = vec![first, second.clone()];
    success(&t.run(&[("mayor", Some(mails))], &ONE));
    t.touched("mayor", "2026-11-11T05:50:02Z");
    // The first is read; the second came before the echo and is still owed.
    t.now = "2026-11-11T05:55:00Z".into();
    success(&t.run(&[("mayor", Some(vec![second]))], &ONE));
    assert_eq!(t.nudged(), ["mayor", "mayor"]);
}

#[test]
fn a_mail_the_sweep_sends_is_owed_past_the_echo_of_the_nudge_after_it() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    t.active_at("liaison", "2026-11-11T05:00:00Z");
    let to_liaison = OwedTest::mail("mail-1", "mayor", "2026-11-11T05:40:00Z");
    let inbox = [("liaison", Some(vec![to_liaison.clone()]))];
    t.now = "2026-11-11T05:46:00Z".into();
    success(&t.run(&inbox, &[("liaison", 1, true)]));
    // The liaison has not taken its turn: the sweep mails the Mayor of it and
    // nudges, and the nudge's keystrokes come after the mail.
    t.now = "2026-11-11T06:00:00Z".into();
    success(&t.run(&inbox, &[]));
    assert_eq!(t.nudged(), ["liaison", "mayor"]);
    t.touched("mayor", "2026-11-11T06:00:01Z");
    let told = OwedTest::mail("alert", "controller", "2026-11-11T06:00:00Z");
    let inboxes = [
        ("liaison", Some(vec![to_liaison])),
        ("mayor", Some(vec![told])),
    ];
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(&inboxes, &ONE));
    assert_eq!(t.nudged(), ["liaison", "mayor", "mayor"]);
    t.touched("mayor", "2026-11-11T06:05:01Z");
    t.now = "2026-11-11T06:16:00Z".into();
    success(&t.run(&inboxes, &[]));
    assert_eq!(t.resets(), 1);
}

#[test]
fn a_nudge_delivered_but_not_confirmed_is_made() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    t.nudge_error = UNCONFIRMED;
    let output = mayor_run(
        &mut t,
        "2026-11-11T05:50:00Z",
        "2026-11-11T05:47:00Z",
        &[("mayor", 1, false)],
    );
    assert!(
        !stdout(&output).contains("skipped: owed"),
        "{}",
        stdout(&output)
    );
    t.touched("mayor", "2026-11-11T05:50:02Z");
    // Nudged once for the mail, and reset at fifteen minutes.
    mayor_run(&mut t, "2026-11-11T05:55:00Z", "2026-11-11T05:47:00Z", &[]);
    mayor_run(&mut t, "2026-11-11T06:03:00Z", "2026-11-11T05:47:00Z", &[]);
    assert_eq!(t.nudge_tries(), 1);
    assert_eq!(t.resets(), 1);
}

#[test]
fn the_echo_of_a_nudge_that_failed_leaves_the_mail_owed() {
    // gc may have typed before it failed or was stopped at its bound.
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    t.now = "2026-11-11T05:50:00Z".into();
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:47:00Z")];
    let output = t.run(&[("mayor", Some(mails))], &[("mayor", 1, false)]);
    assert!(stdout(&output).contains("skipped: owed: the owed turn of mayor: "));
    t.touched("mayor", "2026-11-11T05:50:02Z");
    mayor_run(&mut t, "2026-11-11T05:55:00Z", "2026-11-11T05:47:00Z", &ONE);
    assert_eq!(t.nudge_tries(), 2);
}

#[test]
fn an_echo_does_not_keep_the_session_busy_for_the_grace() {
    let mut t = stuck_mayor_nudged();
    t.touched("mayor", "2026-11-11T05:50:02Z");
    let inbox = [(
        "mayor",
        Some(vec![
            OwedTest::mail("mail-1", "human", "2026-11-11T05:47:00Z"),
            OwedTest::mail("mail-2", "human", "2026-11-11T05:48:00Z"),
        ]),
    )];
    // Keys typed under half a minute ago may be a turn's first output.
    t.now = "2026-11-11T05:50:30Z".into();
    success(&t.run(&inbox, &[]));
    assert_eq!(t.nudged(), ["mayor"]);
    // A pane silent since is not in a turn, though its keys are not yet two
    // minutes old.
    t.now = "2026-11-11T05:51:30Z".into();
    success(&t.run(&inbox, &ONE));
    assert_eq!(t.nudged(), ["mayor", "mayor"]);
}

#[test]
fn a_fresh_mayor_that_never_takes_a_turn_is_reset() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "0001-01-01T00:00:00Z");
    mayor_run(&mut t, "2026-11-11T05:50:00Z", "2026-11-11T05:47:00Z", &ONE);
    // The nudge's keystrokes are the first activity its row ever lists.
    t.touched("mayor", "2026-11-11T05:50:02Z");
    mayor_run(&mut t, "2026-11-11T06:03:00Z", "2026-11-11T05:47:00Z", &[]);
    assert_eq!(t.resets(), 1);
}

#[test]
fn a_mayor_that_answers_the_nudge_is_not_reset() {
    let mut t = stuck_mayor_nudged();
    // Its turn went on past the nudge's keystrokes, and left the mail unread.
    t.touched("mayor", "2026-11-11T05:50:40Z");
    mayor_run(&mut t, "2026-11-11T06:03:00Z", "2026-11-11T05:47:00Z", &[]);
    mayor_run(&mut t, "2026-11-11T06:30:00Z", "2026-11-11T05:47:00Z", &[]);
    assert_eq!(t.resets(), 0);
    assert_eq!(t.nudged(), ["mayor"]);
}

#[test]
fn a_mayor_in_a_long_turn_is_not_reset() {
    let mut t = stuck_mayor_nudged();
    // In a turn at fifteen minutes, and idle some minutes after it ended.
    t.touched("mayor", "2026-11-11T06:02:50Z");
    mayor_run(&mut t, "2026-11-11T06:03:00Z", "2026-11-11T05:47:00Z", &[]);
    t.touched("mayor", "2026-11-11T06:04:00Z");
    mayor_run(&mut t, "2026-11-11T06:10:00Z", "2026-11-11T05:47:00Z", &[]);
    assert_eq!(t.resets(), 0);
    assert_eq!(t.nudged(), ["mayor"]);
}

#[test]
fn a_mayor_that_read_the_mail_is_not_reset() {
    let mut t = stuck_mayor_nudged();
    t.touched("mayor", "2026-11-11T05:50:02Z");
    let mut mail = OwedTest::mail("mail-1", "human", "2026-11-11T05:47:00Z");
    mail["read"] = json!(true);
    t.now = "2026-11-11T06:03:00Z".into();
    success(&t.run(&[("mayor", Some(vec![mail]))], &[]));
    assert_eq!(t.resets(), 0);
}

#[test]
fn a_mail_shown_at_a_turn_the_sweep_saw_stays_shown_past_a_later_echo() {
    let mut t = OwedTest::new();
    // In a turn when the sweep looks, after the first mail came.
    t.active_at("mayor", "2026-11-11T05:39:30Z");
    t.now = "2026-11-11T05:40:00Z".into();
    success(&t.run(&[("mayor", None)], &[]));
    let shown = OwedTest::mail("shown", "human", "2026-11-11T05:35:00Z");
    let new = OwedTest::mail("new", "human", "2026-11-11T05:47:00Z");
    let inbox = [("mayor", Some(vec![shown, new]))];
    t.now = "2026-11-11T05:50:00Z".into();
    success(&t.run(&inbox, &ONE));
    t.touched("mayor", "2026-11-11T05:50:02Z");
    // The shown mail is twenty-five minutes old and the new one thirteen.
    t.now = "2026-11-11T06:00:00Z".into();
    success(&t.run(&inbox, &[]));
    assert_eq!(t.resets(), 0);
    t.now = "2026-11-11T06:03:00Z".into();
    success(&t.run(&inbox, &[]));
    assert_eq!(t.resets(), 1);
    assert!(
        t.state().contains(r#""restarted":["new"]"#),
        "{}",
        t.state()
    );
}

#[test]
fn the_echo_of_a_delivered_nudge_gc_records_leaves_the_mail_owed() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    t.now = "2026-11-11T05:40:00Z".into();
    success(&t.run(&[("mayor", Some(vec![]))], &[]));
    // Another process sends the mail and nudges, and gc records the delivery.
    t.touched("mayor", "2026-11-11T05:47:03Z");
    t.sessions[0]["last_nudge_delivered_at"] = json!("2026-11-11T05:47:05Z");
    mayor_run(&mut t, "2026-11-11T05:50:00Z", "2026-11-11T05:47:00Z", &ONE);
    t.touched("mayor", "2026-11-11T05:50:01Z");
    mayor_run(&mut t, "2026-11-11T06:03:00Z", "2026-11-11T05:47:00Z", &[]);
    assert_eq!(t.resets(), 1);
}

#[test]
fn a_turn_after_a_nudge_gc_records_is_the_sessions_own() {
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:30:00Z");
    t.now = "2026-11-11T05:40:00Z".into();
    success(&t.run(&[("mayor", Some(vec![]))], &[]));
    t.touched("mayor", "2026-11-11T05:48:00Z");
    t.sessions[0]["last_nudge_delivered_at"] = json!("2026-11-11T05:47:05Z");
    mayor_run(&mut t, "2026-11-11T06:03:00Z", "2026-11-11T05:47:00Z", &[]);
    assert!(t.nudged().is_empty());
    assert_eq!(t.resets(), 0);
}

#[test]
fn an_echo_with_no_activity_seen_before_it_owes_nothing_older() {
    // A sweep with no record of the Mayor's own activity reads its last.
    let mut t = OwedTest::new();
    t.active_at("mayor", "2026-11-11T05:47:03Z");
    t.sessions[0]["last_nudge_delivered_at"] = json!("2026-11-11T05:47:05Z");
    mayor_run(&mut t, "2026-11-11T06:03:00Z", "2026-11-11T05:47:00Z", &[]);
    assert!(t.nudged().is_empty());
    assert_eq!(t.resets(), 0);
}

#[test]
fn the_liaison_is_told_of_past_the_echo_of_its_nudge() {
    let mut t = OwedTest::new();
    t.active_at("liaison", "2026-11-11T05:30:00Z");
    let inbox = [(
        "liaison",
        Some(vec![OwedTest::mail(
            "mail-1",
            "mayor",
            "2026-11-11T05:46:00Z",
        )]),
    )];
    t.now = "2026-11-11T05:50:00Z".into();
    success(&t.run(&inbox, &[("liaison", 1, true)]));
    t.touched("liaison", "2026-11-11T05:50:01Z");
    t.now = "2026-11-11T06:01:00Z".into();
    let output = t.run(&inbox, &[]);
    success(&output);
    assert!(
        stdout(&output).contains("mailed: liaison stuck"),
        "{}",
        stdout(&output)
    );
    assert_eq!(t.resets(), 0);
}

#[test]
fn a_mail_younger_than_the_grace_is_not_nudged() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    let mails = vec![OwedTest::mail("mail-1", "human", "2026-11-11T05:59:00Z")];
    success(&t.run(&[("mayor", Some(mails.clone()))], &[]));
    assert!(t.nudged().is_empty());
    // Two minutes after the mail it is past the grace; the session is still idle.
    t.now = "2026-11-11T06:01:01Z".into();
    success(&t.run(&[("mayor", Some(mails))], &[("mayor", 1, true)]));
    assert_eq!(t.nudged(), ["mayor"]);
}

#[test]
fn the_session_s_own_mail_is_never_counted() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    t.idle("liaison");
    let own = |id| OwedTest::mail(id, "liaison", "2026-11-11T05:55:00Z");
    // The liaison's note to itself stands unread; its mail to the Mayor does not.
    let output = t.run(
        &[
            ("mayor", Some(vec![own("note-1")])),
            ("liaison", Some(vec![own("note-2")])),
        ],
        &[("mayor", 1, true)],
    );
    success(&output);
    assert_eq!(t.nudged(), ["mayor"]);
    assert!(!stdout(&output).contains("nudged: liaison"));
}

#[test]
fn a_covered_mail_is_not_nudged_again_and_a_new_one_is() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    let first = OwedTest::mail("mail-1", "human", "2026-11-11T05:55:00Z");
    let second = OwedTest::mail("mail-2", "human", "2026-11-11T06:00:00Z");
    success(&t.run(
        &[("mayor", Some(vec![first.clone()]))],
        &[("mayor", 1, true)],
    ));
    success(&t.run(&[("mayor", Some(vec![first.clone()]))], &[]));
    // The second mail arrives and ages past the grace; the first is still covered.
    t.now = "2026-11-11T06:03:00Z".into();
    let both = vec![first, second];
    let output = t.run(&[("mayor", Some(both.clone()))], &[("mayor", 1, true)]);
    success(&output);
    assert!(stdout(&output).contains("nudged: mayor: 1 unread mail\n"));
    assert_eq!(t.nudged(), ["mayor", "mayor"]);
    success(&t.run(&[("mayor", Some(both))], &[]));
    assert_eq!(t.nudged(), ["mayor", "mayor"]);
}

#[test]
fn a_read_mail_is_forgotten() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    let mails = vec![OwedTest::mail(
        "mail-forgotten",
        "human",
        "2026-11-11T05:55:00Z",
    )];
    success(&t.run(&[("mayor", Some(mails.clone()))], &[("mayor", 1, true)]));
    assert!(t.state().contains("mail-forgotten"));
    // Read: no longer listed unread, so the state drops it.
    success(&t.run(&[("mayor", Some(vec![]))], &[]));
    assert!(!t.state().contains("mail-forgotten"), "{}", t.state());
    // The same ID unread again is a mail nothing has covered.
    success(&t.run(&[("mayor", Some(mails))], &[("mayor", 1, true)]));
    assert_eq!(t.nudged(), ["mayor", "mayor"]);
}

#[test]
fn the_unread_mail_is_read_from_the_store_and_a_read_label_ends_it() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    let mut read = OwedTest::mail("mail-read", "human", "2026-11-11T05:55:00Z");
    read["read"] = json!(true);
    let unread = OwedTest::mail("mail-unread", "human", "2026-11-11T05:55:00Z");
    let output = t.run(
        &[("mayor", Some(vec![read, unread]))],
        &[("mayor", 1, true)],
    );
    success(&output);
    assert!(stdout(&output).contains("nudged: mayor: 1 unread mail\n"));
    assert!(t.state().contains("mail-unread"), "{}", t.state());
    assert!(!t.state().contains("mail-read\""), "{}", t.state());
    // The run never asks gc for an inbox, which costs it seconds under load.
    assert!(!t.read_inbox("mayor") && !t.read_inbox("liaison"));
}

#[test]
fn the_liaison_is_nudged_as_the_mayor_is() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    t.idle("liaison");
    let mail = |id, from| OwedTest::mail(id, from, "2026-11-11T05:55:00Z");
    let output = t.run(
        &[
            ("mayor", Some(vec![mail("mail-1", "liaison")])),
            (
                "liaison",
                Some(vec![mail("mail-2", "mayor"), mail("mail-3", "human")]),
            ),
        ],
        &[("mayor", 1, true), ("liaison", 2, true)],
    );
    success(&output);
    let out = stdout(&output);
    assert!(out.contains("nudged: mayor: 1 unread mail\n"));
    assert!(out.contains("nudged: liaison: 2 unread mail\n"));
    assert_eq!(t.nudged(), ["mayor", "liaison"]);
}

#[test]
fn a_session_that_is_not_running_is_never_nudged() {
    let mut t = OwedTest::new();
    // A closed mayor, an asleep liaison: neither runs, so neither is nudged
    // for mail it would otherwise owe a turn for.
    let mut closed = OwedTest::row("mayor", "active", "2026-11-11T05:00:00Z");
    closed["closed"] = json!(true);
    t.sessions.push(closed);
    t.sessions
        .push(OwedTest::row("liaison", "asleep", "2026-11-11T05:00:00Z"));
    let owed = |id| vec![OwedTest::mail(id, "human", "2026-11-11T05:50:00Z")];
    success(&t.run(
        &[
            ("mayor", Some(owed("mail-1"))),
            ("liaison", Some(owed("mail-2"))),
        ],
        &[],
    ));
    // No nudge was even tried.
    assert!(
        !t.t.calls()
            .iter()
            .any(|call| call[..2] == ["session", "nudge"]),
        "{:?}",
        t.t.calls()
    );
    assert!(t.nudged().is_empty());
    // No row at all is the same.
    t.sessions.clear();
    success(&t.run(&[], &[]));
    assert!(t.nudged().is_empty());
}

#[test]
fn a_failed_nudge_is_tried_again_and_stops_no_other_case() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    t.idle("liaison");
    let mail = |id| OwedTest::mail(id, "human", "2026-11-11T05:55:00Z");
    // The Mayor's nudge fails: one line of output, nothing recorded, and the
    // liaison's case still runs.
    let output = t.run(
        &[
            ("mayor", Some(vec![mail("mail-1")])),
            ("liaison", Some(vec![mail("mail-2")])),
        ],
        &[("mayor", 1, false), ("liaison", 1, true)],
    );
    let said = format!(
        "{}{}",
        stdout(&output),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(said.contains("mayor"), "{said}");
    assert!(!said.contains("nudged: mayor"), "{said}");
    assert!(said.contains("nudged: liaison: 1 unread mail"), "{said}");
    assert_eq!(t.nudged(), ["liaison"]);
    assert!(!t.state().contains("mail-1"), "{}", t.state());
    // Next run: the Mayor's mail is tried again; the liaison's is covered.
    let output = t.run(
        &[
            ("mayor", Some(vec![mail("mail-1")])),
            ("liaison", Some(vec![mail("mail-2")])),
        ],
        &[("mayor", 1, true)],
    );
    assert!(stdout(&output).contains("nudged: mayor: 1 unread mail\n"));
    assert_eq!(t.nudged(), ["liaison", "mayor"]);
    // Mail that cannot be read is one read for both: the case is skipped and
    // no one is nudged.
    let mut t = OwedTest::new();
    t.idle("mayor");
    t.idle("liaison");
    let output = t.run(&[("mayor", None)], &[]);
    assert!(
        stdout(&output).contains("skipped: owed"),
        "{}",
        stdout(&output)
    );
    assert!(t.nudged().is_empty());
}

#[test]
fn the_output_names_no_subject_and_no_id() {
    let mut t = OwedTest::new();
    t.idle("mayor");
    let mails = vec![OwedTest::mail(
        "mail-private-id",
        "human",
        "2026-11-11T05:55:00Z",
    )];
    let output = t.run(&[("mayor", Some(mails))], &[("mayor", 1, true)]);
    success(&output);
    let said = format!(
        "{}{}",
        stdout(&output),
        String::from_utf8_lossy(&output.stderr)
    );
    for private in [
        "a private subject",
        "private body",
        "mail-private-id",
        "human",
    ] {
        assert!(!said.contains(private), "{said}");
    }
    assert!(said.contains("nudged: mayor: 1 unread mail"));
}

// The orders' condition checks: whether a run has an event to report.

/// A check's read of the events after `after`, once it has read the head.
fn due_watch(t: &mut WakeTest, after: u64, events: &[Value]) {
    stream(t, after, events);
}

fn head(t: &mut WakeTest, seq: u64) {
    t.answer(&["events", "--seq"], json!({"stdout": format!("{seq}\n")}));
}

fn due(t: &WakeTest, case: &str) -> Output {
    t.command().args([case, "--due"]).output().unwrap()
}

#[test]
fn a_city_not_yet_ready_ends_skipped() {
    for case in ["closed", "sweep", "doctor"] {
        let t = WakeTest::new();
        t.supervisor.starting();
        let outcome = t.h.root.path().join("outcome.json");
        let output = t
            .command()
            .arg(case)
            .env("GC_ORDER_OUTCOME_FILE", &outcome)
            .output()
            .unwrap();
        success(&output);
        let declared: Value = serde_json::from_slice(&fs::read(&outcome).unwrap()).unwrap();
        assert_eq!(declared["outcome"], "skipped", "{case}: {declared}");
        assert!(
            declared["reason"]
                .as_str()
                .is_some_and(|why| !why.is_empty())
        );
        assert_eq!(declared["scopes"], json!([]));
        // Only the readiness question was asked: no gc call, no state.
        assert!(t.calls().is_empty(), "{case}");
        assert_eq!(t.supervisor.asked(), vec![Supervisor::health("city")]);
        assert!(!t.state.join(format!("wake-{case}.json")).exists());
    }
}

#[test]
fn the_check_is_not_due_while_the_city_starts() {
    let t = WakeTest::new();
    closed_cursor(&t, 10);
    t.supervisor.starting();
    let output = due(&t, "closed");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(t.calls().is_empty());
    assert_eq!(closed_state(&t), json!({"last_seq": 10}));
}

#[test]
fn the_check_is_due_on_a_failed_read_once_the_city_answers() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    t.answer(
        &["events", "--seq"],
        json!({"code": 1, "stderr": "the city is not answering"}),
    );
    t.supervisor.starting();
    assert_eq!(due(&t, "closed").status.code(), Some(1));
    assert!(t.calls().is_empty());
    // The same read, failing once the city answers, is due, as it always was.
    t.supervisor.endpoint.answer_always(200);
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn no_answer_is_not_a_city_starting() {
    let mut t = WakeTest::new();
    t.supervisor.gone();
    // The check has no cursor, so it is due, as it is with the city ready.
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    // The run goes on: it seeds its cursor from the head.
    head(&mut t, 7);
    let outcome = t.h.root.path().join("outcome.json");
    let output = t
        .command()
        .arg("closed")
        .env("GC_ORDER_OUTCOME_FILE", &outcome)
        .output()
        .unwrap();
    success(&output);
    assert!(!outcome.exists());
    assert_eq!(closed_state(&t)["last_seq"], 7);
}

#[test]
fn a_check_with_no_cursor_is_due_so_that_the_run_seeds_it() {
    let t = WakeTest::new();
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    assert!(t.calls().is_empty());
}

#[test]
fn the_closed_check_moves_past_closes_that_end_no_build_and_stops_at_one_that_may() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let quiet = [
        closed_event(11, bead("wm-a", json!({"gc.outcome":"pass"})), true),
        closed_event(
            12,
            bead("wm-b", json!({"gc.kind":"workflow","gc.outcome":"skipped"})),
            false,
        ),
    ];
    head(&mut t, 12);
    due_watch(&mut t, 10, &quiet);
    let output = due(&t, "closed");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(closed_state(&t)["last_seq"], 12);
    // The next check reads from there, and a failure is due; the cursor stays
    // before it, for the run to report.
    let failure = closed_event(
        14,
        bead(
            "wm-t2",
            json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
        ),
        true,
    );
    t.answers.clear();
    head(&mut t, 14);
    due_watch(
        &mut t,
        12,
        &[
            closed_event(13, bead("wm-c", json!({"gc.outcome":"pass"})), true),
            failure,
        ],
    );
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    assert_eq!(closed_state(&t)["last_seq"], 13);
    // A publish helper's merge may end a build too.
    t.answers.clear();
    closed_cursor(&t, 20);
    head(&mut t, 21);
    due_watch(
        &mut t,
        20,
        &[closed_event(
            21,
            bead(
                "wm-t6",
                json!({"gc.kind":"workflow","gc.outcome":"pass",
                    "weforge.publish.caller_root":"wm-t1"}),
            ),
            true,
        )],
    );
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    assert!(sent(&t).is_empty());
}

#[test]
fn a_check_that_fails_is_due_so_that_the_run_shows_the_failure() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    head(&mut t, 15);
    t.answer(
        &["events", "--follow", "--after", "10"],
        json!({"code": 1, "stderr": "gc events: api unavailable\n"}),
    );
    let output = due(&t, "closed");
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stderr).contains("wake:"));
    assert_eq!(closed_state(&t)["last_seq"], 10);
}

// A log replaced below the cursor: Gas City's own rotation keeps sequence
// numbers, so only a log and archives replaced by hand can restart them.

#[test]
fn a_check_that_finds_the_head_below_its_cursor_reads_the_log_from_its_start() {
    let mut t = WakeTest::new();
    fs::write(
        t.state.join("wake-closed.json"),
        json!({"last_seq": 365000, "last_at": "2026-11-16T22:00:00.5Z"}).to_string(),
    )
    .unwrap();
    t.answer(&["events", "--seq"], json!({"stdout": "40\n"}));
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    // gc reads after a sequence number above zero only.
    assert_eq!(closed_state(&t)["last_seq"], 1);
    assert_eq!(closed_state(&t)["since"], "2026-11-16T22:00:00.5Z");
    // A head at or past the cursor is the same log.
    t.answers.clear();
    closed_cursor(&t, 40);
    t.answer(&["events", "--seq"], json!({"stdout": "40\n"}));
    assert_eq!(due(&t, "closed").status.code(), Some(1));
    assert_eq!(closed_state(&t)["last_seq"], 40);
}

#[test]
fn a_check_after_a_restart_moves_past_the_events_recorded_before_it() {
    // An archive's old events, read again after the restart, are passed by
    // once, not on every check.
    let mut t = WakeTest::new();
    fs::write(
        t.state.join("wake-closed.json"),
        json!({"last_seq": 1, "since": "2026-11-16T22:00:00Z"}).to_string(),
    )
    .unwrap();
    let mut old = closed_event(
        7,
        bead(
            "wm-t2",
            json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
        ),
        true,
    );
    old["ts"] = json!("2026-11-15T10:00:00Z");
    head(&mut t, 9);
    due_watch(&mut t, 1, &[old]);
    assert_eq!(due(&t, "closed").status.code(), Some(1));
    assert_eq!(closed_state(&t)["last_seq"], 7);
}

#[test]
fn a_seeded_cursor_records_its_time_so_that_a_later_restart_repeats_nothing() {
    let mut t = WakeTest::new();
    t.answer(&["events", "--seq"], json!({"stdout": "250\n"}));
    let output = t
        .command()
        .env("WEFORGE_NOW", "2026-11-16T22:00:00Z")
        .arg("closed")
        .output()
        .unwrap();
    success(&output);
    assert_eq!(closed_state(&t)["last_at"], "2026-11-16T22:00:00Z");
}

const METER_TABLE: &str = r#"dir = "capacity"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
meters = { "claude:Fable" = { within = "claude", use = "design" } }
brainstorm_cost = 2
groups = {}

[providers.claude]
reader = "claude-oauth-usage"

[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus" }
"#;

impl SweepTest {
    /// The city's capacity table and one reading of Claude's week at half
    /// its window, read at `at`: forty per cent projects eighty, which reads
    /// behind, and forty-six projects ninety-two, on pace.
    fn meter(&mut self, word: &str, at: &str) {
        let percent = match word {
            "behind" => 40,
            "on pace" => 46,
            _ => panic!("unknown word"),
        };
        fs::write(self.t.city.join("capacity.toml"), METER_TABLE).unwrap();
        fs::create_dir_all(self.t.city.join("capacity")).unwrap();
        let reading = json!({"at":at, "provider":"claude", "meter":"claude", "percent":percent,
            "resets_at":"2026-11-14T18:00:00Z", "window_seconds":604800});
        fs::write(
            self.t.city.join("capacity/readings.jsonl"),
            format!("{reading}\n"),
        )
        .unwrap();
    }
}

/// Who each mail was sent to, and under which key, in the sends the runs made.
fn keyed_sends(t: &SweepTest) -> Vec<(String, String)> {
    t.sends()
        .iter()
        .map(|send| (send[2].clone(), dedup_of(send).to_owned()))
        .collect()
}

impl SweepTest {
    /// The city's capacity table with a `credit-ledger` provider,
    /// `gemini-api`, beside Claude's, and the readings of both at `at`: Claude's
    /// week on pace, and the pool's credit reading with `basis`, a spike if
    /// `anomaly`, and the drifted models `drift`.
    fn credit(&mut self, basis: &str, anomaly: bool, drift: &[&str], at: &str) {
        self.meter("on pace", at);
        let table = self.t.city.join("capacity.toml");
        let mut text = fs::read_to_string(&table).unwrap();
        text.push_str(
            "\n[providers.gemini-api]\nreader = \"credit-ledger\"\nsocket = \"/nonexistent/gate.sock\"\nlabel = \"Gemini API\"\n",
        );
        fs::write(&table, text).unwrap();
        let credit = json!({"at":at, "provider":"gemini-api", "meter":"gemini-api",
            "remaining_micros":0u64, "burn_24h_micros":1_200_000u64,
            "burn_7d_micros":8_400_000u64, "daily_rate_micros":1_200_000u64,
            "anchored_at":"2026-11-10T00:00:00Z", "basis":basis, "assumed_grants":0,
            "burn_anomaly":anomaly, "model_drift":drift, "gauge_at":at});
        let path = self.t.city.join("capacity/readings.jsonl");
        let mut readings = fs::read_to_string(&path).unwrap();
        readings.push_str(&format!("{credit}\n"));
        fs::write(path, readings).unwrap();
    }
}

#[test]
fn an_exhausted_credit_pool_is_told_once_while_its_gate_stays_latched() {
    // The gate's latch is the operator's to lift, and the Mayor is told of it
    // once: a mail that is closed does not make the next sweep send it again.
    let mut t = SweepTest::new();
    t.credit("exhausted-402", false, &[], "2026-11-11T06:00:00Z");
    let output = t.run(Some("credit-exhausted"));
    success(&output);
    assert_eq!(
        keyed_sends(&t),
        [(
            "mayor".into(),
            wake_key("credit", "gemini-api:exhausted-402")
        )]
    );
    let sent = &t.sends()[0];
    let subject = &sent[sent.iter().position(|arg| arg == "-s").unwrap() + 1];
    let body = &sent[sent.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert_eq!(subject, "wake: Gemini API is exhausted (http 402)");
    assert!(body.contains("~/acts/gemini-api-resume.sh"), "{body}");
    // The mail is closed and the latch is held: nothing more is sent.
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit("exhausted-402", false, &[], "2026-11-11T06:10:00Z");
    success(&t.run(None));
    assert_eq!(keyed_sends(&t).len(), 1, "{:?}", keyed_sends(&t));
}

impl SweepTest {
    /// A failure of the credit pool's reader, recorded at `at` after the readings.
    fn credit_reader_fails(&mut self, at: &str) {
        let failure = json!({"at":at, "provider":"gemini-api", "failure":"unreachable"});
        let path = self.t.city.join("capacity/readings.jsonl");
        let mut readings = fs::read_to_string(&path).unwrap();
        readings.push_str(&format!("{failure}\n"));
        fs::write(path, readings).unwrap();
    }
}

/// One condition of the credit pool, as `SweepTest::credit` takes it:
/// the basis, the spike and the drifted models.
type Condition<'a> = (&'a str, bool, &'a [&'a str]);

/// A condition that turns on is told once; it is not told again while it
/// holds, though its mail is closed; and it is told again once it has cleared
/// and turned on again.
fn assert_told_on_each_turning_on(case: &str, identity: &str, on: Condition, off: Condition) {
    let mut t = SweepTest::new();
    // Each run's time, the condition then, and the mails sent in all by it.
    for (at, condition, sent) in [
        ("2026-11-11T06:00:00Z", on, 1),
        ("2026-11-11T06:10:00Z", on, 1),
        ("2026-11-11T06:20:00Z", off, 1),
        ("2026-11-11T06:30:00Z", on, 2),
        ("2026-11-11T06:40:00Z", on, 2),
    ] {
        // The turning on again is the condition's first turning cleared.
        t.credit_turn = u32::from(at > "2026-11-11T06:20:00Z");
        t.now = at.into();
        t.credit(condition.0, condition.1, condition.2, at);
        // A run is declared the mail it may send: the double fails a send it
        // was not told of.
        let told = keyed_sends(&t).len() < sent;
        success(&t.run(told.then_some(case)));
        assert_eq!(
            keyed_sends(&t).len(),
            sent,
            "at {at}: {:?}",
            keyed_sends(&t)
        );
    }
    // The first turning on is mailed under the condition's identity, and the
    // next under it with the turning, so that the mail of the first, were it
    // open still, would not stand for the second.
    assert_eq!(
        keyed_sends(&t),
        [
            ("mayor".into(), wake_key("credit", identity)),
            ("mayor".into(), wake_key("credit", &format!("{identity}#1"))),
        ]
    );
}

#[test]
fn an_exhausted_credit_pool_is_told_again_once_it_clears_and_latches_again() {
    assert_told_on_each_turning_on(
        "credit-exhausted",
        "gemini-api:exhausted-402",
        ("exhausted-402", false, &[]),
        ("ledger-est", false, &[]),
    );
}

#[test]
fn a_spike_in_a_credit_pools_spend_is_told_on_each_turning_on() {
    assert_told_on_each_turning_on(
        "credit-spike",
        "gemini-api:spike",
        ("ledger-est", true, &[]),
        ("ledger-est", false, &[]),
    );
}

#[test]
fn drifted_models_of_a_credit_pool_are_told_on_each_turning_on() {
    assert_told_on_each_turning_on(
        "credit-drift",
        "gemini-api:drift",
        ("ledger-est", false, &["gemini-3-pro"]),
        ("ledger-est", false, &[]),
    );
}

#[test]
fn a_drift_list_that_changes_while_it_stands_is_not_told_again() {
    let mut t = SweepTest::new();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-pro"],
        "2026-11-11T06:00:00Z",
    );
    success(&t.run(Some("credit-drift")));
    let sent = &t.sends()[0];
    let subject = &sent[sent.iter().position(|arg| arg == "-s").unwrap() + 1];
    let body = &sent[sent.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert_eq!(subject, "wake: Gemini API's models drifted");
    assert!(body.contains("gemini-3-pro"), "{body}");
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-pro", "gemini-3-flash"],
        "2026-11-11T06:10:00Z",
    );
    success(&t.run(None));
    assert_eq!(keyed_sends(&t).len(), 1, "{:?}", keyed_sends(&t));
}

#[test]
fn a_condition_that_turns_on_again_is_told_while_the_mail_of_its_last_turning_is_open() {
    // Drift of one model is told; the list clears; drift of another appears
    // while the first mail is still open. The new turning is the Mayor's to
    // read, and its mail names the new model.
    let mut t = SweepTest::new();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-pro"],
        "2026-11-11T06:00:00Z",
    );
    success(&t.run(Some("credit-drift")));
    let first = wake_key("credit", "gemini-api:drift");
    assert_eq!(keyed_sends(&t), [("mayor".into(), first.clone())]);
    t.messages
        .push(json!({"metadata":{"mail.dedup_key": first}}));
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit("ledger-est", false, &[], "2026-11-11T06:10:00Z");
    success(&t.run(None));
    t.now = "2026-11-11T06:20:00Z".into();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-flash"],
        "2026-11-11T06:20:00Z",
    );
    t.credit_turn = 1;
    let output = t.run(Some("credit-drift"));
    success(&output);
    assert_eq!(keyed_sends(&t).len(), 2, "{:?}", keyed_sends(&t));
    assert_eq!(
        keyed_sends(&t)[1],
        ("mayor".into(), wake_key("credit", "gemini-api:drift#1"))
    );
    let sent = &t.sends()[1];
    let body = &sent[sent.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert!(body.contains("gemini-3-flash"), "{body}");
    // The new mail is open too, and the condition standing sends nothing more.
    t.messages
        .push(json!({"metadata":{"mail.dedup_key": wake_key("credit", "gemini-api:drift#1")}}));
    t.now = "2026-11-11T06:30:00Z".into();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-flash"],
        "2026-11-11T06:30:00Z",
    );
    success(&t.run(None));
    assert_eq!(keyed_sends(&t).len(), 2, "{:?}", keyed_sends(&t));
}

#[test]
fn a_condition_turns_on_again_past_a_mail_written_before_its_send_failed() {
    // gc may write a mail before its send fails: the condition is not told,
    // and the mail is open at the next run. If the condition clears and turns
    // on again with that mail still open, the new turning is the Mayor's to
    // read, and its mail names the new model.
    let mut t = SweepTest::new();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-pro"],
        "2026-11-11T06:00:00Z",
    );
    t.mail_failure = true;
    let output = t.run(Some("credit-drift"));
    assert!(
        stdout(&output).contains("skipped: credit: "),
        "{}",
        stdout(&output)
    );
    assert!(sweep_state(&t).get("credit_told").is_none());
    // The mail the failed send wrote is open, and the condition clears.
    let first = wake_key("credit", "gemini-api:drift");
    t.messages
        .push(json!({"metadata":{"mail.dedup_key": first}}));
    t.mail_failure = false;
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit("ledger-est", false, &[], "2026-11-11T06:10:00Z");
    success(&t.run(None));
    let sends = keyed_sends(&t).len();
    // Drift of another model appears with the first mail still open.
    t.now = "2026-11-11T06:20:00Z".into();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-flash"],
        "2026-11-11T06:20:00Z",
    );
    t.credit_turn = 1;
    success(&t.run(Some("credit-drift")));
    assert_eq!(keyed_sends(&t).len(), sends + 1, "{:?}", keyed_sends(&t));
    assert_eq!(
        keyed_sends(&t)[sends],
        ("mayor".into(), wake_key("credit", "gemini-api:drift#1"))
    );
    let sent = t.sends().pop().unwrap();
    let body = &sent[sent.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert!(body.contains("gemini-3-flash"), "{body}");
}

#[test]
fn a_condition_whose_send_failed_is_sent_again_under_the_same_key_while_it_stands() {
    // The same-key retry stays: with no mail written, the condition standing
    // is sent at the next run under its first identity.
    let mut t = SweepTest::new();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-pro"],
        "2026-11-11T06:00:00Z",
    );
    t.mail_failure = true;
    let output = t.run(Some("credit-drift"));
    assert!(
        stdout(&output).contains("skipped: credit: "),
        "{}",
        stdout(&output)
    );
    t.mail_failure = false;
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-pro"],
        "2026-11-11T06:10:00Z",
    );
    success(&t.run(Some("credit-drift")));
    assert_eq!(
        keyed_sends(&t).last().unwrap(),
        &("mayor".to_string(), wake_key("credit", "gemini-api:drift"))
    );
    assert!(sweep_state(&t).get("credit_turns").is_none());
}

#[test]
fn a_cleared_condition_seen_by_a_reading_with_no_key_is_told_again_when_it_returns() {
    // Drift is told; the key is revoked and the pool reads `unconfigured` with
    // an empty list, which is told to no one and shows the drift cleared; the
    // pool is configured again with drift of another model, and the mail of
    // the first, closed by then, does not hold it back.
    let mut t = SweepTest::new();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-pro"],
        "2026-11-11T06:00:00Z",
    );
    success(&t.run(Some("credit-drift")));
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit("unconfigured", false, &[], "2026-11-11T06:10:00Z");
    success(&t.run(None));
    assert_eq!(keyed_sends(&t).len(), 1, "{:?}", keyed_sends(&t));
    assert_eq!(
        sweep_state(&t)["credit_told"],
        json!({"gemini-api:drift": false})
    );
    t.now = "2026-11-11T06:20:00Z".into();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-flash"],
        "2026-11-11T06:20:00Z",
    );
    t.credit_turn = 1;
    success(&t.run(Some("credit-drift")));
    assert_eq!(
        keyed_sends(&t)[1],
        ("mayor".into(), wake_key("credit", "gemini-api:drift#1"))
    );
}

#[test]
fn a_drift_that_stands_through_a_reading_with_no_key_is_not_told_again_on_its_return() {
    // Drift of a model is told; the pool reads `unconfigured` with it still held, which
    // is told to no one and clears nothing; the pool is configured again with
    // it held, and the mail, still open, stands for it.
    let mut t = SweepTest::new();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-pro"],
        "2026-11-11T06:00:00Z",
    );
    success(&t.run(Some("credit-drift")));
    assert_eq!(keyed_sends(&t).len(), 1, "{:?}", keyed_sends(&t));
    let told = sweep_state(&t)["credit_told"].clone();
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit(
        "unconfigured",
        false,
        &["gemini-3-pro"],
        "2026-11-11T06:10:00Z",
    );
    success(&t.run(None));
    assert_eq!(keyed_sends(&t).len(), 1, "{:?}", keyed_sends(&t));
    assert_eq!(sweep_state(&t)["credit_told"], told);
    assert!(sweep_state(&t).get("credit_turns").is_none());
    t.now = "2026-11-11T06:20:00Z".into();
    t.credit(
        "ledger-est",
        false,
        &["gemini-3-pro"],
        "2026-11-11T06:20:00Z",
    );
    success(&t.run(Some("credit-drift")));
    assert_eq!(keyed_sends(&t).len(), 1, "{:?}", keyed_sends(&t));
    assert_eq!(sweep_state(&t)["credit_told"], told);
}

#[test]
fn a_spike_that_stands_through_a_reading_with_no_key_is_not_told_again_on_its_return() {
    // A spike is told; the pool reads `unconfigured` with it still held, which
    // is told to no one and clears nothing; the pool is configured again with
    // it held, and the mail, still open, stands for it.
    let mut t = SweepTest::new();
    t.credit("ledger-est", true, &[], "2026-11-11T06:00:00Z");
    success(&t.run(Some("credit-spike")));
    assert_eq!(keyed_sends(&t).len(), 1, "{:?}", keyed_sends(&t));
    let told = sweep_state(&t)["credit_told"].clone();
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit("unconfigured", true, &[], "2026-11-11T06:10:00Z");
    success(&t.run(None));
    assert_eq!(keyed_sends(&t).len(), 1, "{:?}", keyed_sends(&t));
    assert_eq!(sweep_state(&t)["credit_told"], told);
    assert!(sweep_state(&t).get("credit_turns").is_none());
    t.now = "2026-11-11T06:20:00Z".into();
    t.credit("ledger-est", true, &[], "2026-11-11T06:20:00Z");
    success(&t.run(Some("credit-spike")));
    assert_eq!(keyed_sends(&t).len(), 1, "{:?}", keyed_sends(&t));
    assert_eq!(sweep_state(&t)["credit_told"], told);
}

#[test]
fn a_credit_pool_with_no_key_is_told_of_nothing_whatever_its_reading_holds() {
    // An unconfigured reading that still carries a spike or drift, or a
    // latch, is waiting on the operator and tells no one.
    let mut t = SweepTest::new();
    t.credit(
        "unconfigured",
        true,
        &["gemini-3-pro"],
        "2026-11-11T06:00:00Z",
    );
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    assert!(sweep_state(&t).get("credit_told").is_none());
}

#[test]
fn a_spike_is_told_with_its_burn_and_its_rate() {
    let mut t = SweepTest::new();
    t.credit("ledger-est", true, &[], "2026-11-11T06:00:00Z");
    success(&t.run(Some("credit-spike")));
    let sent = &t.sends()[0];
    let subject = &sent[sent.iter().position(|arg| arg == "-s").unwrap() + 1];
    let body = &sent[sent.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert_eq!(subject, "wake: Gemini API spend spiked");
    assert!(body.contains("$1.20 in the last 24 hours"), "{body}");
    assert!(body.contains("$1.20/d"), "{body}");
}

#[test]
fn a_credit_pool_with_no_key_yet_is_told_to_no_one() {
    let mut t = SweepTest::new();
    t.credit("unconfigured", false, &[], "2026-11-11T06:00:00Z");
    success(&t.run(None));
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit("unconfigured", false, &[], "2026-11-11T06:10:00Z");
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
}

#[test]
fn a_credit_pool_whose_reader_fails_is_told_as_a_stopped_meter_and_no_more() {
    // Even a latched gate is not told by the credit case while the reader
    // that tells of it fails: `meter-stopped` tells the pool.
    let mut t = SweepTest::new();
    t.now = "2026-11-11T06:30:00Z".into();
    t.credit("exhausted-402", false, &[], "2026-11-11T06:00:00Z");
    t.credit_reader_fails("2026-11-11T06:20:00Z");
    t.stopped = "gemini-api";
    t.stopped_why = "its reader fails (unreachable) since 2026-11-11T06:20:00Z".into();
    success(&t.run(Some("meter-stopped")));
    assert_eq!(
        keyed_sends(&t),
        [("mayor".into(), wake_key("meter-stopped", "gemini-api"))]
    );
}

#[test]
fn an_old_credit_reading_is_told_as_a_stopped_meter_and_no_more() {
    let mut t = SweepTest::new();
    // The pool was read three hours ago; Claude's week, appended below, is
    // current.
    t.credit(
        "exhausted-402",
        true,
        &["gemini-3-pro"],
        "2026-11-11T03:00:00Z",
    );
    let path = t.t.city.join("capacity/readings.jsonl");
    let fresh = json!({"at":"2026-11-11T05:55:00Z", "provider":"claude", "meter":"claude",
        "percent":46, "resets_at":"2026-11-14T18:00:00Z", "window_seconds":604800});
    let readings = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("{readings}{fresh}\n")).unwrap();
    t.stopped = "gemini-api";
    t.stopped_why = "its newest reading is from 2026-11-11T03:00:00Z, more than 2 hours old".into();
    success(&t.run(Some("meter-stopped")));
    assert_eq!(
        keyed_sends(&t),
        [("mayor".into(), wake_key("meter-stopped", "gemini-api"))]
    );
}

#[test]
fn a_told_credit_condition_stays_told_across_an_old_reading() {
    // The pool is told once; its reading then goes old (`meter-stopped` tells
    // that) and comes back with the gate still latched: the credit case has
    // not seen the condition clear, so it sends nothing more.
    let mut t = SweepTest::new();
    t.credit("exhausted-402", false, &[], "2026-11-11T06:00:00Z");
    success(&t.run(Some("credit-exhausted")));
    assert_eq!(keyed_sends(&t).len(), 1, "{:?}", keyed_sends(&t));
    t.now = "2026-11-11T09:00:00Z".into();
    let path = t.t.city.join("capacity/readings.jsonl");
    let fresh = json!({"at":"2026-11-11T08:55:00Z", "provider":"claude", "meter":"claude",
        "percent":46, "resets_at":"2026-11-14T18:00:00Z", "window_seconds":604800});
    let readings = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("{readings}{fresh}\n")).unwrap();
    t.stopped = "gemini-api";
    t.stopped_why = "its newest reading is from 2026-11-11T06:00:00Z, more than 2 hours old".into();
    success(&t.run(Some("meter-stopped")));
    assert_eq!(
        sweep_state(&t)["credit_told"],
        json!({"gemini-api:exhausted-402": true})
    );
    t.now = "2026-11-11T09:10:00Z".into();
    t.credit("exhausted-402", false, &[], "2026-11-11T09:10:00Z");
    success(&t.run(None));
    assert_eq!(
        keyed_sends(&t),
        [
            (
                "mayor".into(),
                wake_key("credit", "gemini-api:exhausted-402")
            ),
            ("mayor".into(), wake_key("meter-stopped", "gemini-api")),
        ]
    );
}

#[test]
fn a_told_credit_condition_stays_told_across_a_failed_reader() {
    // All three conditions hold at once and each mail is scripted, so the
    // state before the outage records all three as told.
    let mut t = SweepTest::new();
    t.credit(
        "exhausted-402",
        true,
        &["gemini-3-pro"],
        "2026-11-11T06:00:00Z",
    );
    t.also
        .extend(["credit-spike".into(), "credit-drift".into()]);
    success(&t.run(Some("credit-exhausted")));
    assert_eq!(t.sends().len(), 3, "{:?}", t.sends());
    let told = sweep_state(&t)["credit_told"].clone();
    assert_eq!(
        told,
        json!({
            "gemini-api:exhausted-402": true,
            "gemini-api:spike": true,
            "gemini-api:drift": true,
        })
    );
    t.also.clear();
    t.now = "2026-11-11T06:30:00Z".into();
    t.credit_reader_fails("2026-11-11T06:20:00Z");
    t.stopped = "gemini-api";
    t.stopped_why = "its reader fails (unreachable) since 2026-11-11T06:20:00Z".into();
    success(&t.run(Some("meter-stopped")));
    assert_eq!(sweep_state(&t)["credit_told"], told);
}

#[test]
fn a_cleared_credit_condition_is_kept_as_false() {
    let mut t = SweepTest::new();
    t.credit("exhausted-402", false, &[], "2026-11-11T06:00:00Z");
    success(&t.run(Some("credit-exhausted")));
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit("ledger-est", false, &[], "2026-11-11T06:10:00Z");
    success(&t.run(None));
    assert_eq!(
        sweep_state(&t)["credit_told"],
        json!({"gemini-api:exhausted-402": false})
    );
}

#[test]
fn a_credit_mail_that_fails_to_send_is_sent_at_the_next_run() {
    let mut t = SweepTest::new();
    t.credit("exhausted-402", false, &[], "2026-11-11T06:00:00Z");
    t.mail_failure = true;
    let output = t.run(Some("credit-exhausted"));
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(
        stdout(&output).contains("skipped: credit: "),
        "{}",
        stdout(&output)
    );
    assert!(sweep_state(&t).get("credit_told").is_none());
    t.mail_failure = false;
    t.now = "2026-11-11T06:10:00Z".into();
    t.credit("exhausted-402", false, &[], "2026-11-11T06:10:00Z");
    let output = t.run(Some("credit-exhausted"));
    success(&output);
    assert!(stdout(&output).contains("mailed: credit Gemini API exhausted-402"));
    let sends = t.sends();
    assert_eq!(sends.len(), 2);
    assert_eq!(dedup_of(&sends[0]), dedup_of(&sends[1]));
    assert_eq!(
        sweep_state(&t)["credit_told"],
        json!({"gemini-api:exhausted-402": true})
    );
}

#[test]
fn an_unreadable_table_is_one_line_and_stops_no_other_case() {
    let mut t = SweepTest::new();
    fs::write(t.t.city.join("capacity.toml"), "dir = 1\n").unwrap();
    t.charge("open");
    t.session("active", "2026-11-11T05:30:00Z");
    let output = t.run(Some("hand-quiet"));
    assert_eq!(output.status.code(), Some(0));
    let told = stdout(&output);
    let skips: Vec<_> = told.lines().filter(|l| l.starts_with("skipped:")).collect();
    assert_eq!(skips.len(), 2, "{told}");
    assert!(skips[0].starts_with("skipped: meter: "), "{told}");
    assert!(skips[1].starts_with("skipped: credit: "), "{told}");
    assert_eq!(t.mails(), 1);
}

const ITEM_DUE: &str = "2026-11-11T05:30:00Z";

fn liaison_item(id: &str, title: &str, status: &str, due: &str) -> Value {
    json!({
        "id": id, "title": title, "status": status, "due_at": due,
        "labels": ["to:liaison"], "priority": 2, "created_at": "2026-11-11T05:00:00Z"
    })
}

fn answer_liaison_store(test: &mut WakeTest, answer: Value) {
    fs::create_dir_all(test.city.join(".gc/weforge-liaison/.beads")).unwrap();
    // The liaison's store is read by another program, for three statuses alone.
    let args = [
        "list",
        "--json",
        "-n",
        "0",
        "--status",
        "open,in_progress,blocked",
    ];
    let key = json!(["bd", args]).to_string();
    test.answers.insert(key, json!([answer]));
}

fn answer_item_mail(test: &mut WakeTest, to: &str, key: &str) {
    test.answer(
        &[
            "mail",
            "send",
            to,
            "--from",
            "controller",
            "--dedup",
            key,
            "-s",
            "*",
            "-m",
            "*",
            "--json",
        ],
        json!({}),
    );
}

fn run_item_sweep(t: &mut SweepTest, item: &Value, to: &str) -> Output {
    let key = wake_key(
        "item-due",
        &format!("{} {}", item["id"].as_str().unwrap(), ITEM_DUE),
    );
    t.command_with_answers(None, |test| {
        answer_liaison_store(test, json!({"stdout": json!([item]).to_string()}));
        answer_item_mail(test, to, &key);
    })
    .output()
    .unwrap()
}

fn assert_item_mail(t: &SweepTest, item: &Value, to: &str) {
    let sends = t.sends();
    assert_eq!(sends.len(), 1, "{sends:?}");
    let send = &sends[0];
    let id = item["id"].as_str().unwrap();
    let key = wake_key("item-due", &format!("{id} {ITEM_DUE}"));
    assert_eq!(send[2], to, "{send:?}");
    assert_eq!(dedup_of(send), key);
    let body = &send[send.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert!(body.contains(item["title"].as_str().unwrap()), "{body}");
    assert!(body.contains(ITEM_DUE), "{body}");
    assert!(!body.contains(id), "{body}");
}

#[test]
fn a_due_queued_item_is_mailed_to_the_liaison() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["liaison"]);
    let item = liaison_item("lia-observe", "Check the instrument", "open", ITEM_DUE);
    success(&run_item_sweep(&mut t, &item, "liaison"));
    assert_item_mail(&t, &item, "liaison");
}

#[test]
fn a_due_waiting_item_is_mailed_to_the_liaison() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["liaison"]);
    let item = liaison_item("lia-sample", "Collect the sample", "blocked", ITEM_DUE);
    success(&run_item_sweep(&mut t, &item, "liaison"));
    assert_item_mail(&t, &item, "liaison");
}

#[test]
fn a_due_item_is_mailed_to_the_mayor_when_no_liaison_runs() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["mayor"]);
    let item = liaison_item("lia-observe", "Check the instrument", "open", ITEM_DUE);
    success(&run_item_sweep(&mut t, &item, "mayor"));
    assert_item_mail(&t, &item, "mayor");
}

#[test]
fn a_due_item_is_mailed_once_while_its_mail_is_open() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["liaison"]);
    let item = liaison_item("lia-observe", "Check the instrument", "open", ITEM_DUE);
    success(&run_item_sweep(&mut t, &item, "liaison"));
    assert_item_mail(&t, &item, "liaison");
    let key = dedup_of(&t.sends()[0]).to_owned();
    t.liaison_messages
        .push(json!({"labels": ["read"], "metadata": {"mail.dedup_key": key}}));
    t.now = "2026-11-11T06:05:00Z".into();
    success(&run_item_sweep(&mut t, &item, "liaison"));
    assert_eq!(t.sends().len(), 1);
}

#[test]
fn an_absent_liaison_store_makes_no_item_calls() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["liaison"]);
    success(&t.run(None));
    assert!(t.sends().is_empty());
    assert!(t.t.h.calls().iter().all(|call| call["tool"] != "bd"));
}

#[test]
fn liaison_items_leave_all_other_sweep_calls_and_mail_as_they_were() {
    let mut t = SweepTest::new();
    standing_running(&mut t, &["liaison", "mayor"]);
    t.dated(true, ITEM_DUE);
    success(&t.run(Some("check-due")));
    let before = t.t.calls();
    fs::remove_file(&t.t.h.log).unwrap();
    fs::remove_file(t.t.state.join("wake-sweep.json")).unwrap();

    let queued_key = wake_key("item-due", &format!("lia-observe {ITEM_DUE}"));
    let waiting_key = wake_key("item-due", &format!("lia-sample {ITEM_DUE}"));
    let items = json!([
        liaison_item("lia-observe", "Check the instrument", "open", ITEM_DUE),
        liaison_item("lia-sample", "Collect the sample", "blocked", ITEM_DUE),
        liaison_item("lia-frame", "Mount the frame", "in_progress", ITEM_DUE),
        liaison_item("lia-mark", "Mark the sample", "closed", ITEM_DUE),
        liaison_item(
            "lia-test",
            "Check the result",
            "open",
            "2026-11-11T07:00:00Z"
        )
    ]);
    let output = t
        .command_with_answers(Some("check-due"), |test| {
            answer_liaison_store(test, json!({"stdout": items.to_string()}));
            answer_item_mail(test, "liaison", &queued_key);
            answer_item_mail(test, "liaison", &waiting_key);
        })
        .output()
        .unwrap();
    success(&output);
    let calls = t.t.h.calls();
    let reads: Vec<_> = calls.iter().filter(|call| call["tool"] == "bd").collect();
    assert_eq!(reads.len(), 1, "{reads:?}");
    let store = t.t.city.join(".gc/weforge-liaison");
    assert_eq!(reads[0]["cwd"], json!(store));
    assert_eq!(reads[0]["gc_env"]["BEADS_DIR"], json!(store.join(".beads")));

    let sends = t.sends();
    assert_eq!(sends.len(), 3, "{sends:?}");
    let dated = mail_for(&sends, "check-due", &format!("wf-check {ITEM_DUE}"));
    assert_eq!(dated[2], "mayor");
    for key in [&queued_key, &waiting_key] {
        assert!(
            sends
                .iter()
                .any(|send| send[2] == "liaison" && dedup_of(send) == key)
        );
    }
    let other: Vec<Vec<String>> = calls
        .iter()
        .filter(|call| call["tool"] == "gc")
        .map(|call| serde_json::from_value::<Vec<String>>(call["argv"].clone()).unwrap())
        .map(|args| args[2..].to_vec())
        .filter(|args| match args.as_slice() {
            [mail, send, to, ..] if mail == "mail" && send == "send" && to == "liaison" => {
                ![queued_key.as_str(), waiting_key.as_str()].contains(&dedup_of(args))
            }
            [session, nudge, to, ..] if session == "session" && nudge == "nudge" => to != "liaison",
            _ => true,
        })
        .collect();
    assert_eq!(other, before);
}

impl SweepTest {
    /// A dated check in the rig's scope, or with `city` in the city's, open
    /// and due at `due`. The rig's belongs to a change by its record; both
    /// carry a label that is no change's slug.
    fn dated(&mut self, city: bool, due: &str) {
        if city {
            self.dated_as("wf-check", due);
        } else {
            self.dated_as("wm-check", due);
        }
    }

    /// A dated check of the given ID, in the scope its prefix names.
    fn dated_as(&mut self, id: &str, due: &str) {
        let metadata = if id.starts_with("wm-") {
            json!({"weforge.publish.slug":"mayor-craft"})
        } else {
            json!({})
        };
        let bead = json!({"id":id, "status":"open", "issue_type":"task",
            "title":"the second assessment", "labels":["finding"],
            "due_at":due, "metadata":metadata});
        if id.starts_with("wf-") {
            self.city_beads.push(bead);
        } else {
            self.beads.push(bead);
        }
    }

    fn checks_made(&self) -> impl Iterator<Item = &Value> {
        self.beads
            .iter()
            .chain(&self.city_beads)
            .filter(|b| b["id"].as_str().is_some_and(|id| id.contains("-check")))
    }

    /// The mail each dated check's case sends, answered as the scenario says.
    fn due_mail(&mut self) {
        let checks = self.checks_made().cloned().collect::<Vec<_>>();
        for check in checks {
            let (id, due) = (
                check["id"].as_str().unwrap(),
                check["due_at"].as_str().unwrap(),
            );
            let (store, rig) = if id.starts_with("wf-") {
                ("bd", "the city")
            } else {
                ("bd --rig weforge-method", "weforge-method")
            };
            let slug = check["metadata"]["weforge.publish.slug"]
                .as_str()
                .unwrap_or("wake");
            let key = wake_key("check-due", &format!("{id} {due}"));
            let body = format!(
                "A dated check in {rig} came due at {due}: the second assessment.\nRead gc --city {} {store} list --overdue.",
                self.t.city.display()
            );
            self.t.answer(
                &[
                    "mail",
                    "send",
                    "mayor",
                    "--from",
                    "controller",
                    "--dedup",
                    &key,
                    "-s",
                    &format!("{slug}: a dated check came due"),
                    "-m",
                    &body,
                    "--json",
                ],
                json!({"sleep_after_secs":self.mail_delay}),
            );
        }
    }
}

#[test]
fn several_checks_due_at_once_are_each_mailed() {
    let mut t = SweepTest::new();
    for id in ["wm-check", "wm-check2", "wf-check"] {
        t.dated_as(id, "2026-11-11T00:00:00Z");
    }
    success(&t.run(Some("check-due")));
    let sends = t.sends();
    assert_eq!(sends.len(), 3);
    let subjects = sends
        .iter()
        .map(|send| send[send.iter().position(|arg| arg == "-s").unwrap() + 1].clone())
        .collect::<Vec<_>>();
    // A change's record names the slug; a label alone names none.
    assert!(subjects.contains(&"mayor-craft: a dated check came due".to_owned()));
    assert!(subjects.contains(&"wake: a dated check came due".to_owned()));
}

#[test]
fn a_backlog_longer_than_the_run_s_time_is_mailed_over_runs_and_never_skipped() {
    let mut t = SweepTest::new();
    for id in ["wm-check", "wm-check2", "wm-check3", "wm-check4"] {
        t.dated_as(id, "2026-11-11T00:00:00Z");
    }
    // Each send takes 55 s: after three, the run has less than a send's room
    // and the nudge's left, so the fourth waits.
    t.mail_delay = 55;
    let (output, declared) = run_declaring(&mut t, Some("check-due"));
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    let told = stdout(&output);
    assert!(
        told.contains("dated: 1 mail(s) left to the next run"),
        "{told}"
    );
    assert!(!told.contains("skipped: dated"), "{told}");
    assert!(declared.is_none(), "{declared:?}");
    let first = t.sends();
    assert_eq!(first.len(), 3);
    // The next run passes over the mail already open and sends the rest.
    for send in &first {
        t.messages
            .push(json!({"metadata":{"mail.dedup_key": dedup_of(send)}}));
    }
    t.mail_delay = 0;
    success(&t.run(Some("check-due")));
    let sends = t.sends();
    assert_eq!(sends.len(), 4);
    assert!(
        first
            .iter()
            .all(|send| dedup_of(send) != dedup_of(&sends[3]))
    );
}

#[test]
fn a_check_past_its_due_date_is_mailed_until_the_mail_is_open() {
    for city in [false, true] {
        let mut t = SweepTest::new();
        t.dated(city, "2026-11-11T00:00:00Z");
        success(&t.run(Some("check-due")));
        let sends = t.sends();
        assert_eq!(sends.len(), 1);
        // The mail stays open once read, and holds its key.
        t.messages
            .push(json!({"metadata":{"mail.dedup_key": dedup_of(&sends[0])}}));
        t.now = "2026-11-11T06:05:00Z".into();
        success(&t.run(None));
        assert_eq!(t.mails(), 1);
    }
}

#[test]
fn a_check_comes_due_at_its_date_and_not_before() {
    let mut t = SweepTest::new();
    t.dated(false, "2026-11-12T00:00:00Z");
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    t.now = "2026-11-12T00:00:00Z".into();
    success(&t.run(Some("check-due")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_bead_with_no_due_date_or_one_in_hand_is_never_due() {
    let mut t = SweepTest::new();
    t.dated(false, "2026-11-11T00:00:00Z");
    // A defer date alone calls no one, and a check in progress is held.
    t.beads[0]["due_at"].take();
    t.beads[0]["defer_until"] = json!("2026-11-11T00:00:00Z");
    success(&t.run(None));
    t.beads[0]["due_at"] = json!("2026-11-11T00:00:00Z");
    t.beads[0]["status"] = json!("in_progress");
    success(&t.run(None));
    assert_eq!(t.mails(), 0);
    // A blocked check is not in hand.
    t.beads[0]["status"] = json!("blocked");
    success(&t.run(Some("check-due")));
    assert_eq!(t.mails(), 1);
}

#[test]
fn a_check_given_a_new_date_is_mailed_again_at_it() {
    let mut t = SweepTest::new();
    t.dated(false, "2026-11-11T00:00:00Z");
    success(&t.run(Some("check-due")));
    let first = dedup_of(&t.sends()[0]).to_owned();
    t.messages
        .push(json!({"metadata":{"mail.dedup_key": first.clone()}}));
    t.beads[0]["due_at"] = json!("2026-11-13T00:00:00Z");
    t.now = "2026-11-13T00:05:00Z".into();
    success(&t.run(Some("check-due")));
    let sends = t.sends();
    assert_eq!(sends.len(), 2);
    assert_ne!(dedup_of(&sends[1]), first);
}

#[test]
fn a_due_date_the_sweep_cannot_read_is_a_skip_after_the_other_checks() {
    let mut t = SweepTest::new();
    t.beads
        .push(json!({"id":"wm-odd", "status":"open", "title":"odd",
        "due_at":"next week", "metadata":{}}));
    // A bead whose scope the sweep cannot name stops no other check either.
    t.beads
        .push(json!({"id":"zz-odd", "status":"open", "title":"odd",
        "due_at":"2026-11-11T00:00:00Z", "metadata":{}}));
    t.dated(false, "2026-11-11T00:00:00Z");
    let (output, declared) = run_declaring(&mut t, Some("check-due"));
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    // The check it can read is mailed, and the case is not counted watched,
    // so that a date bd writes in a shape the sweep does not read is told.
    assert_eq!(t.mails(), 1);
    let told = stdout(&output);
    assert!(told.contains("skipped: dated: "), "{told}");
    assert_eq!(scopes_of(&declared.unwrap()), ["dated"]);
}

/// The checks the doctor order runs: the twelve that bear on the watch less
/// `order-outcome-healthy`, which the watchdog's condition on the orders reads.
const DOCTOR_CHECKS: [&str; 11] = [
    "controller",
    "supervisor-http-api",
    "agent-sessions",
    "zombie-sessions",
    "orphan-sessions",
    "startup-health-episodes",
    "order-firing-current",
    "beads-store",
    "events-log-size",
    "route-recovery-quarantine",
    "nudge-unconfirmed",
];

/// The wake's cursor as `wake-closed.json` records it: the sequence of the last
/// event handled, when it was recorded, and the head the log has now.
struct Cursor {
    last_seq: u64,
    last_at: &'static str,
    head: u64,
}

/// Run `weforge-wake doctor` at 06:00 over a doctor that fails the checks
/// `failing`, answering the mail the run may send for each of `mailed` by the
/// check's name, and the wake's cursor where one is given.
fn run_doctor(
    t: &mut WakeTest,
    failing: &[&str],
    mailed: &[&str],
    cursor: Option<Cursor>,
) -> Output {
    t.answers.clear();
    let checks = DOCTOR_CHECKS.join(",");
    answer_json(
        t,
        &["doctor", "--check", &checks, "--json"],
        doctor_results(&DOCTOR_CHECKS, failing),
    );
    open_mail(t, json!([]));
    if let Some(cursor) = cursor {
        fs::write(
            t.state.join("wake-closed.json"),
            json!({"last_seq":cursor.last_seq, "last_at":cursor.last_at}).to_string(),
        )
        .unwrap();
        head(t, cursor.head);
    }
    for name in mailed {
        t.answer(
            &[
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                "controller",
                "--dedup",
                &wake_key("doctor", name),
                "-s",
                "*",
                "-m",
                "*",
                "--json",
            ],
            json!({"sleep_after_secs":0}),
        );
    }
    t.command()
        .arg("doctor")
        .env("WEFORGE_NOW", "2026-11-11T06:00:00Z")
        .output()
        .unwrap()
}

/// The mail the doctor run sent, by the check each is for.
fn doctor_mails(t: &WakeTest) -> Vec<Vec<String>> {
    t.h.calls()
        .iter()
        .filter(|call| call["tool"] == "gc" && call["argv"][2] == "mail")
        .map(|call| {
            call["argv"].as_array().unwrap()[2..]
                .iter()
                .map(|arg| arg.as_str().unwrap().to_string())
                .collect()
        })
        .collect()
}

#[test]
fn each_failing_check_is_mailed_by_its_name() {
    let mut t = WakeTest::new();
    let failing = ["beads-store", "zombie-sessions"];
    success(&run_doctor(&mut t, &failing, &failing, None));
    let sends = doctor_mails(&t);
    assert_eq!(sends.len(), 2, "{sends:?}");
    for name in failing {
        let send = mail_for(&sends, "doctor", name);
        assert_eq!(send[2], "mayor");
        let body = &send[send.iter().position(|arg| arg == "-m").unwrap() + 1];
        assert!(body.contains(name), "{body}");
        let city = t.city.to_str().unwrap();
        assert!(!body.contains(city), "{body}");
    }
}

#[test]
fn the_order_outcome_check_is_not_run() {
    let mut t = WakeTest::new();
    success(&run_doctor(&mut t, &[], &[], None));
    let asked: Vec<Vec<String>> =
        t.h.calls()
            .iter()
            .filter(|call| call["tool"] == "gc" && call["argv"][2] == "doctor")
            .map(|call| {
                call["argv"].as_array().unwrap()[2..]
                    .iter()
                    .map(|arg| arg.as_str().unwrap().to_string())
                    .collect()
            })
            .collect();
    // One call, which names the eleven checks and not the twelfth.
    assert_eq!(asked.len(), 1, "{asked:?}");
    let checks = &asked[0][asked[0].iter().position(|arg| arg == "--check").unwrap() + 1];
    let names: Vec<&str> = checks.split(',').collect();
    assert_eq!(names, DOCTOR_CHECKS);
    assert!(!names.contains(&"order-outcome-healthy"));
}

#[test]
fn a_passing_doctor_mails_nothing() {
    let mut t = WakeTest::new();
    success(&run_doctor(&mut t, &[], &[], None));
    assert!(doctor_mails(&t).is_empty());
}

#[test]
fn a_warning_is_not_a_failing_check() {
    let mut t = WakeTest::new();
    let mut answer = doctor_results(&DOCTOR_CHECKS, &[]);
    answer["results"][2]["status"] = json!("warning");
    answer["warned"] = json!(1);
    t.answers.clear();
    let checks = DOCTOR_CHECKS.join(",");
    answer_json(&mut t, &["doctor", "--check", &checks, "--json"], answer);
    open_mail(&mut t, json!([]));
    success(
        &t.command()
            .arg("doctor")
            .env("WEFORGE_NOW", "2026-11-11T06:00:00Z")
            .output()
            .unwrap(),
    );
    assert!(doctor_mails(&t).is_empty());
}

#[test]
fn a_doctor_that_exits_with_its_answer_is_read() {
    let mut t = WakeTest::new();
    t.answers.clear();
    let checks = DOCTOR_CHECKS.join(",");
    t.answer(
        &["doctor", "--check", &checks, "--json"],
        json!({"code":1, "stdout":doctor_results(&DOCTOR_CHECKS, &["controller"]).to_string()}),
    );
    open_mail(&mut t, json!([]));
    t.answer(
        &[
            "mail",
            "send",
            "mayor",
            "--notify",
            "--from",
            "controller",
            "--dedup",
            &wake_key("doctor", "controller"),
            "-s",
            "*",
            "-m",
            "*",
            "--json",
        ],
        json!({"sleep_after_secs":0}),
    );
    success(
        &t.command()
            .arg("doctor")
            .env("WEFORGE_NOW", "2026-11-11T06:00:00Z")
            .output()
            .unwrap(),
    );
    assert_eq!(doctor_mails(&t).len(), 1);
}

#[test]
fn a_doctor_that_gives_no_answer_fails_the_run_and_mails_nothing() {
    let mut t = WakeTest::new();
    t.answers.clear();
    let checks = DOCTOR_CHECKS.join(",");
    t.answer(
        &["doctor", "--check", &checks, "--json"],
        json!({"code":2, "stderr":"gc: no doctor"}),
    );
    open_mail(&mut t, json!([]));
    let output = t
        .command()
        .arg("doctor")
        .env("WEFORGE_NOW", "2026-11-11T06:00:00Z")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    assert!(doctor_mails(&t).is_empty());
}

#[test]
fn a_doctor_that_leaves_out_a_check_still_mails_the_checks_it_gave() {
    let mut t = WakeTest::new();
    t.answers.clear();
    let checks = DOCTOR_CHECKS.join(",");
    // `supervisor-http-api` is asked for before `controller` fails, and the
    // answer leaves it out.
    let mut answer = doctor_results(&DOCTOR_CHECKS, &["controller", "zombie-sessions"]);
    let results = answer["results"].as_array_mut().unwrap();
    results.retain(|result| result["name"] != "supervisor-http-api");
    t.answer(
        &["doctor", "--check", &checks, "--json"],
        json!({"code":1, "stdout":answer.to_string()}),
    );
    open_mail(&mut t, json!([]));
    for name in ["controller", "zombie-sessions"] {
        t.answer(
            &[
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                "controller",
                "--dedup",
                &wake_key("doctor", name),
                "-s",
                "*",
                "-m",
                "*",
                "--json",
            ],
            json!({"sleep_after_secs":0}),
        );
    }
    let output = t
        .command()
        .arg("doctor")
        .env("WEFORGE_NOW", "2026-11-11T06:00:00Z")
        .output()
        .unwrap();
    // The run fails for the check it could not read, after mailing the others.
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let sends = doctor_mails(&t);
    assert_eq!(sends.len(), 2, "{sends:?}");
    mail_for(&sends, "doctor", "controller");
    mail_for(&sends, "doctor", "zombie-sessions");
}

#[test]
fn a_doctor_result_without_a_status_is_a_fault_beside_the_checks_it_gave() {
    let mut t = WakeTest::new();
    t.answers.clear();
    let checks = DOCTOR_CHECKS.join(",");
    // `supervisor-http-api` comes before the failing `controller` and names
    // itself with no verdict: a name is not a pass.
    let mut answer = doctor_results(&DOCTOR_CHECKS, &["controller"]);
    let result = answer["results"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|result| result["name"] == "supervisor-http-api")
        .unwrap();
    result.as_object_mut().unwrap().remove("status");
    t.answer(
        &["doctor", "--check", &checks, "--json"],
        json!({"code":1, "stdout":answer.to_string()}),
    );
    open_mail(&mut t, json!([]));
    t.answer(
        &[
            "mail",
            "send",
            "mayor",
            "--notify",
            "--from",
            "controller",
            "--dedup",
            &wake_key("doctor", "controller"),
            "-s",
            "*",
            "-m",
            "*",
            "--json",
        ],
        json!({"sleep_after_secs":0}),
    );
    let output = t
        .command()
        .arg("doctor")
        .env("WEFORGE_NOW", "2026-11-11T06:00:00Z")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let sends = doctor_mails(&t);
    assert_eq!(sends.len(), 1, "{sends:?}");
    mail_for(&sends, "doctor", "controller");
}

#[test]
fn a_status_the_doctor_does_not_use_is_a_fault() {
    let mut t = WakeTest::new();
    t.answers.clear();
    let checks = DOCTOR_CHECKS.join(",");
    let mut answer = doctor_results(&DOCTOR_CHECKS, &[]);
    answer["results"][0]["status"] = json!("unknown");
    answer_json(&mut t, &["doctor", "--check", &checks, "--json"], answer);
    open_mail(&mut t, json!([]));
    let output = t
        .command()
        .arg("doctor")
        .env("WEFORGE_NOW", "2026-11-11T06:00:00Z")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    assert!(doctor_mails(&t).is_empty());
}

#[test]
fn a_log_head_below_an_old_cursor_is_no_wake_behind() {
    let mut t = WakeTest::new();
    // The log was replaced since the cursor moved: its head is below the
    // cursor's sequence, so no event waits after it.
    let cursor = Cursor {
        last_seq: 9,
        last_at: "2026-11-11T05:30:00Z",
        head: 5,
    };
    success(&run_doctor(
        &mut t,
        &["beads-store"],
        &["beads-store"],
        Some(cursor),
    ));
    let sends = doctor_mails(&t);
    assert_eq!(sends.len(), 1, "{sends:?}");
    mail_for(&sends, "doctor", "beads-store");
}

#[test]
fn a_standing_cursor_fails_its_check() {
    let mut t = WakeTest::new();
    // Last moved at 05:30, thirty minutes before the run, with events since.
    let cursor = Cursor {
        last_seq: 5,
        last_at: "2026-11-11T05:30:00Z",
        head: 9,
    };
    success(&run_doctor(
        &mut t,
        &[],
        &["wake-closed-cursor"],
        Some(cursor),
    ));
    let sends = doctor_mails(&t);
    assert_eq!(sends.len(), 1, "{sends:?}");
    mail_for(&sends, "doctor", "wake-closed-cursor");
}

#[test]
fn a_cursor_at_the_head_passes() {
    let mut t = WakeTest::new();
    // No event since the cursor's, however long ago it moved.
    let cursor = Cursor {
        last_seq: 9,
        last_at: "2026-11-11T05:30:00Z",
        head: 9,
    };
    success(&run_doctor(&mut t, &[], &[], Some(cursor)));
    assert!(doctor_mails(&t).is_empty());
}

#[test]
fn a_cursor_behind_for_under_fifteen_minutes_passes() {
    let mut t = WakeTest::new();
    let cursor = Cursor {
        last_seq: 5,
        last_at: "2026-11-11T05:50:00Z",
        head: 9,
    };
    success(&run_doctor(&mut t, &[], &[], Some(cursor)));
    assert!(doctor_mails(&t).is_empty());
}

#[test]
fn a_wake_that_has_not_run_has_no_cursor_to_fail() {
    let mut t = WakeTest::new();
    // No `wake-closed.json`: no cursor, and so no question to the log's head.
    success(&run_doctor(&mut t, &[], &[], None));
    assert!(doctor_mails(&t).is_empty());
}

impl SweepTest {
    /// The city's capacity table and readings for Claude and its design meter
    /// near the midpoint of their shared window.
    fn design_meter(&mut self, design: &str, claude: &str, at: &str) {
        let percent = |word: &str| match word {
            "behind" => 40,
            "on pace" => 46,
            "past target" => 48, // Projects 96% against a 95% target.
            "used past target" => 96,
            "over" => 60,
            _ => panic!("unknown word"),
        };
        self.design_readings(percent(design), percent(claude), at);
    }

    fn design_readings(&self, design: u32, claude: u32, at: &str) {
        fs::write(self.t.city.join("capacity.toml"), METER_TABLE).unwrap();
        fs::create_dir_all(self.t.city.join("capacity")).unwrap();
        let readings: Vec<String> = [("claude", claude), ("claude:Fable", design)]
            .into_iter()
            .map(|(meter, percent)| {
                json!({"at":at, "provider":"claude", "meter":meter, "percent":percent,
                    "resets_at":"2026-11-14T18:00:00Z", "window_seconds":604800})
                .to_string()
            })
            .collect();
        fs::write(
            self.t.city.join("capacity/readings.jsonl"),
            readings.join("\n") + "\n",
        )
        .unwrap();
    }

    /// A failure of Claude's reader, recorded at `at` after the readings.
    fn reader_fails(&mut self, at: &str) {
        let failure = json!({"at":at, "provider":"claude", "failure":"auth"});
        let path = self.t.city.join("capacity/readings.jsonl");
        let mut readings = fs::read_to_string(&path).unwrap();
        readings.push_str(&format!("{failure}\n"));
        fs::write(path, readings).unwrap();
    }
}

#[test]
fn a_meter_two_hours_old_is_told() {
    // A meter that has stopped is itself a stop: its newest reading is more
    // than two hours old, and the Mayor is told at each run while it stands.
    let mut t = SweepTest::new();
    t.meter("on pace", "2026-11-11T04:00:00Z");
    success(&t.run(None));
    assert_eq!(t.mails(), 0, "two hours exactly is not more");
    t.now = "2026-11-11T06:01:00Z".into();
    let output = t.run(Some("meter-stopped"));
    success(&output);
    assert!(
        stdout(&output).contains("mailed: meter-stopped Claude"),
        "{}",
        stdout(&output)
    );
    t.now = "2026-11-11T07:00:00Z".into();
    success(&t.run(Some("meter-stopped")));
    assert_eq!(
        keyed_sends(&t),
        [
            ("mayor".into(), wake_key("meter-stopped", "claude")),
            ("mayor".into(), wake_key("meter-stopped", "claude")),
        ]
    );
    // A meter read again is no longer told.
    t.now = "2026-11-11T07:30:00Z".into();
    t.meter("on pace", "2026-11-11T07:25:00Z");
    success(&t.run(None));
    assert_eq!(t.mails(), 2);
}

#[test]
fn a_design_meter_two_hours_old_is_told_by_its_own_id() {
    // Claude's meter is read; the design meter's last reading is stale.
    let mut t = SweepTest::new();
    t.design_meter("on pace", "on pace", "2026-11-11T03:00:00Z");
    let fresh = json!({"at":"2026-11-11T05:55:00Z", "provider":"claude", "meter":"claude",
        "percent":46, "resets_at":"2026-11-14T18:00:00Z", "window_seconds":604800});
    let path = t.t.city.join("capacity/readings.jsonl");
    let readings = fs::read_to_string(&path).unwrap().replace(
        &format!(
            "{}\n",
            json!({"at":"2026-11-11T03:00:00Z", "provider":"claude",
            "meter":"claude", "percent":46, "resets_at":"2026-11-14T18:00:00Z",
            "window_seconds":604800})
        ),
        &format!("{fresh}\n"),
    );
    fs::write(&path, readings).unwrap();
    t.stopped = "claude:Fable";
    t.stopped_why = "its newest reading is from 2026-11-11T03:00:00Z, more than 2 hours old".into();
    success(&t.run(Some("meter-stopped")));
    assert_eq!(
        keyed_sends(&t),
        [("mayor".into(), wake_key("meter-stopped", "claude:Fable"))]
    );
}

#[test]
fn an_unreadable_reader_is_told() {
    // A reader that fails is the readings' Failure record; each meter it reads
    // is told by its own ID, so that the design meter's stop is not lost in
    // its provider's.
    let mut t = SweepTest::new();
    t.design_meter("on pace", "on pace", "2026-11-11T05:30:00Z");
    t.reader_fails("2026-11-11T05:45:00Z");
    let why = "its reader fails (auth) since 2026-11-11T05:45:00Z";
    t.stops = vec![("claude", why.into()), ("claude:Fable", why.into())];
    t.also.push("meter-stopped".into());
    let output = t.run(Some("meter-stopped"));
    success(&output);
    let mut sends = keyed_sends(&t);
    sends.sort();
    assert_eq!(
        sends,
        [
            ("mayor".into(), wake_key("meter-stopped", "claude")),
            ("mayor".into(), wake_key("meter-stopped", "claude:Fable")),
        ]
    );
}

#[test]
fn readings_that_cannot_be_read_are_told() {
    let mut t = SweepTest::new();
    t.meter("on pace", "2026-11-11T06:00:00Z");
    // A file that cannot be read, not one whose lines are malformed, which
    // readings skip.
    let path = t.t.city.join("capacity/readings.jsonl");
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    t.stopped = "readings";
    let output = t.run(Some("meter-stopped"));
    success(&output);
    assert_eq!(
        keyed_sends(&t),
        [("mayor".into(), wake_key("meter-stopped", "readings"))]
    );
}

#[test]
fn the_scratch_share_is_told_at_its_line_and_not_below() {
    let mut t = WakeTest::new();
    let share = t.h.root.path().join("share");
    fs::create_dir(&share).unwrap();
    fs::write(
        t.workspace(),
        format!("format_version = 1\nscratch = \"{}\"\n", share.display()),
    )
    .unwrap();
    // The share is the test's own file system, whose fill the run reads as
    // the test does.
    let percent = weforge_method::workspace::fill(&share).unwrap().percent();
    let told: &[&str] = if percent >= 70 {
        &["scratch-share"]
    } else {
        &[]
    };
    success(&run_doctor(&mut t, &[], told, None));
    let sends = doctor_mails(&t);
    assert_eq!(sends.len(), told.len(), "{percent}: {sends:?}");
    if let Some(name) = told.first() {
        let send = mail_for(&sends, "doctor", name);
        let body = &send[send.iter().position(|arg| arg == "-m").unwrap() + 1];
        assert!(body.contains(&format!("{percent} percent full")), "{body}");
    }
}

#[test]
fn a_scratch_share_that_cannot_be_read_fails_the_run_and_mails_nothing() {
    let mut t = WakeTest::new();
    let share = t.h.root.path().join("no-share");
    fs::write(
        t.workspace(),
        format!("format_version = 1\nscratch = \"{}\"\n", share.display()),
    )
    .unwrap();
    let output = run_doctor(&mut t, &[], &[], None);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let said = format!(
        "{}{}",
        stdout(&output),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(said.contains("scratch-share: "), "{said}");
    assert!(doctor_mails(&t).is_empty());
}

/// The city's settings file holds `text`.
fn settings_file(t: &SweepTest, text: &str) {
    std::fs::write(t.t.city.join("weforge.toml"), text).unwrap();
}

#[test]
fn the_settings_file_alone_sets_the_quiet_limit() {
    // A hand quiet for an hour is told of at the default of fifteen minutes,
    // and not under the file's day.
    let hour_quiet = |t: &mut SweepTest| {
        t.charge("in_progress");
        t.session("active", "2026-11-11T05:00:00Z");
    };
    let mut t = SweepTest::new();
    hour_quiet(&mut t);
    success(&t.run(Some("hand-quiet")));
    assert_eq!(t.mails(), 1);

    let mut t = SweepTest::new();
    hour_quiet(&mut t);
    settings_file(&t, "[wake]\nquiet = \"1d\"\n");
    success(&t.run(None));
    assert_eq!(t.mails(), 0);

    // A variable that is set wins over the file.
    let mut t = SweepTest::new();
    hour_quiet(&mut t);
    settings_file(&t, "[wake]\nquiet = \"1d\"\n");
    t.quiet = Some("15m".into());
    success(&t.run(Some("hand-quiet")));
    assert_eq!(t.mails(), 1);

    // One that is set though empty is refused, whatever the file gives.
    let mut t = SweepTest::new();
    settings_file(&t, "[wake]\nquiet = \"1d\"\n");
    t.quiet = Some(String::new());
    let output = t.run(None);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("WEFORGE_WAKE_QUIET"));
}

#[test]
fn the_settings_file_alone_turns_the_checks_on() {
    let mut t = SweepTest::new();
    t.checks("down");
    let key = t.t.h.root.path().join("checks-key");
    settings_file(&t, &format!("[wake]\nchecks_key = \"{}\"\n", key.display()));
    let mut command = t.command(Some("check-down"));
    command.env_remove("WEFORGE_WAKE_CHECKS_KEY");
    success(&command.output().unwrap());
    assert_eq!(t.mails(), 1);
}

#[test]
fn with_no_variable_and_no_line_the_checks_are_not_read() {
    let mut t = SweepTest::new();
    let output = t.run(None);
    success(&output);
    assert_eq!(t.mails(), 0);
    assert!(
        t.t.h.calls().iter().all(|call| call["tool"] != "curl"),
        "the checks service was asked"
    );
}

impl SweepTest {
    /// Answer the mail of `case` about `identity`, whatever its words.
    fn answer_tell(&mut self, case: &str, identity: &str) {
        let key: &'static str = Box::leak(wake_key(case, identity).into_boxed_str());
        self.replaced.push((
            vec![
                "mail",
                "send",
                "mayor",
                "--from",
                "controller",
                "--dedup",
                key,
                "-s",
                "*",
                "-m",
                "*",
                "--json",
            ],
            json!({}),
        ));
    }

    /// An open mail to `to`, unread, made at `at`.
    fn mail_for(&mut self, id: &str, to: &str, at: &str) {
        self.messages
            .push(json!({"id":id, "assignee":to, "created_at":at,
            "metadata":{"from":"mayor"}, "labels":["thread:t-1"]}));
    }

    /// The hand of `charge`, idle for ten minutes, with a mail left for twenty.
    fn hand_with_mail(&mut self, works: &str) {
        self.charge_with("in_progress", works, "2026-11-11T05:00:00Z");
        self.session("active", "2026-11-11T05:50:00Z");
        self.mail_for("wf-mail-1", HAND, "2026-11-11T05:40:00Z");
    }

    /// The keys of the mail the runs sent.
    fn told(&self) -> Vec<String> {
        self.sends()
            .iter()
            .map(|send| dedup_of(send).to_owned())
            .collect()
    }
}

const HAND: &str = "weforge-method.loop-in-city-hand";

#[test]
fn a_hand_that_leaves_its_mail_is_told_to_the_mayor_and_never_nudged() {
    let mut t = SweepTest::new();
    t.hand_with_mail("alone");
    let identity = format!("{HAND} wf-mail-1");
    t.answer_tell("holder-owed", &identity);
    success(&t.run(None));
    assert_eq!(t.told(), [wake_key("holder-owed", &identity)]);
    let send = &t.sends()[0];
    assert!(send.iter().any(|arg| arg.contains(HAND)), "{send:?}");
    assert!(
        !send.iter().any(|arg| arg.contains("wf-mail-1")),
        "{send:?}"
    );
    // The one nudge is the Mayor's, and nothing wakes or restarts the hand.
    assert_eq!(t.t.nudges(), [json!({"to":"mayor", "by":"session"})]);
    assert!(
        !t.t.calls().iter().any(|call| call[0] == "session"
            && matches!(call[1].as_str(), "reset" | "wake")
            || call[0] == "session" && call[1] == "nudge" && call[2] != "mayor"),
        "{:?}",
        t.t.calls()
    );
    // Closed or not, the same mail is not told again within six hours; a
    // later one, once the first is read, is.
    success(&t.run(None));
    assert_eq!(t.told().len(), 1);
    t.messages.clear();
    t.mail_for("wf-mail-2", HAND, "2026-11-11T05:41:00Z");
    t.answer_tell("holder-owed", &format!("{HAND} wf-mail-2"));
    success(&t.run(None));
    assert_eq!(t.told().len(), 2);
}

#[test]
fn a_hand_a_person_works_in_keeps_its_mail_for_them() {
    let mut t = SweepTest::new();
    t.hand_with_mail("with a person");
    success(&t.run(None));
    assert!(t.sends().is_empty(), "{:?}", t.sends());
}

#[test]
fn a_hand_with_no_readable_record_is_told_of_beside_its_charge() {
    let mut t = SweepTest::new();
    t.hand_with_mail("alone");
    t.comments.clear();
    t.beads[0]["comment_count"] = json!(0);
    t.uncharged = HAND;
    t.answer_tell("holder-owed", &format!("{HAND} wf-mail-1"));
    success(&t.run(Some("hand-uncharged")));
    assert_eq!(t.told().len(), 2, "{:?}", t.told());
}

#[test]
fn a_hand_the_hands_case_told_of_is_not_told_again_for_its_mail() {
    // Quiet past the limit, with mail left as long.
    let mut t = SweepTest::new();
    t.hand_with_mail("alone");
    t.session("active", "2026-11-11T05:30:00Z");
    success(&t.run(Some("hand-quiet")));
    assert_eq!(t.told(), [wake_key("hand-quiet", HAND)]);
}

#[test]
fn a_hands_case_that_fails_after_it_filed_a_mail_still_keeps_the_hand_from_a_second() {
    // The hand is quiet and its mail is filed; then another hand's session has
    // no time the case can read, and the case is skipped.
    let mut t = SweepTest::new();
    t.hand_with_mail("alone");
    t.session("active", "2026-11-11T05:30:00Z");
    t.sessions
        .push(json!({"id":"s-late", "alias":"weforge-method.late-hand",
        "closed":false, "state":"asleep", "last_active":"not a time",
        "created_at":"2026-11-11T05:00:00Z"}));
    t.late_charge(Some((LATE_RECORD, "2026-11-11T05:00:00Z")));
    let output = t.run(Some("hand-quiet"));
    assert!(
        stdout(&output).contains("skipped: hands"),
        "{}",
        stdout(&output)
    );
    assert_eq!(t.told(), [wake_key("hand-quiet", HAND)]);
}

#[test]
fn a_session_told_of_as_not_coming_back_is_not_told_again_for_its_mail() {
    let mut t = SweepTest::new();
    t.hand_with_mail("alone");
    t.records = vec![session_record(HAND, json!({"sleep_reason":"rate_limit"}))];
    success(&t.run(Some("session-held")));
    assert_eq!(t.told(), [wake_key("session-held", HAND)]);
}

#[test]
fn a_hand_waiting_on_a_prompt_is_told_of_for_its_mail_too() {
    let mut t = SweepTest::new();
    t.hand_with_mail("alone");
    t.t.supervisor
        .pending("city", &[("s-hand", "req-1")], PROMPT_MARKER);
    t.answer_tell("holder-owed", &format!("{HAND} wf-mail-1"));
    success(&t.run(Some("prompt")));
    assert_eq!(t.told().len(), 2, "{:?}", t.told());
}

#[test]
fn a_pool_worker_that_leaves_its_mail_is_named_by_its_rig_and_no_id() {
    let mut t = SweepTest::new();
    t.sessions = vec![
        json!({"id":"wf-wisp-w1", "session_name":"implementer-wf-wisp-w1",
        "template":"weforge-method/superpowers.implementer", "rig":"weforge-method",
        "closed":false, "state":"active", "last_active":"2026-11-11T05:50:00Z",
        "created_at":"2026-11-11T05:00:00Z"}),
    ];
    t.beads = vec![
        json!({"id":"wm-step", "status":"in_progress", "assignee":"wf-wisp-w1",
        "issue_type":"task", "labels":["loop-in-city"], "metadata":{}}),
    ];
    t.mail_for("wf-mail-1", "wf-wisp-w1", "2026-11-11T05:40:00Z");
    t.answer_tell("holder-owed", "wf-wisp-w1 wf-mail-1");
    success(&t.run(None));
    let sends = t.sends();
    assert_eq!(sends.len(), 1, "{sends:?}");
    assert!(
        sends[0].iter().any(|arg| arg.contains("weforge-method")),
        "{sends:?}"
    );
    assert!(!sends[0].iter().any(|arg| arg.contains("wf-")), "{sends:?}");
}

#[test]
fn letters_are_told_as_one_mail_every_six_hours() {
    let mut t = SweepTest::new();
    // Sixty, past bd's own limit of fifty rows, to one closed session, and one
    // to an alias no session holds. A mail to the person is no letter.
    for n in 0..60 {
        t.mail_for(
            &format!("wf-mail-{n}"),
            "wf-wisp-gone",
            "2026-11-11T05:00:00Z",
        );
    }
    t.mail_for("wf-old", "weforge-method.gone", "2026-11-09T06:00:00Z");
    t.mail_for("wf-person", "human", "2026-11-01T06:00:00Z");
    t.answer_tell("letters", "letters");
    success(&t.run(None));
    assert_eq!(t.told(), [wake_key("letters", "letters")]);
    let send = t.sends().remove(0);
    let body = &send[send.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert!(
        body.contains(": 61, to 2 ") && body.contains("2d"),
        "{body}"
    );
    assert!(
        !send
            .iter()
            .any(|arg| arg.contains("wf-") || arg.contains("gone")),
        "{send:?}"
    );
    // Not again within six hours, closed or not, and again after them.
    t.now = "2026-11-11T11:59:00Z".into();
    success(&t.run(None));
    assert_eq!(t.told().len(), 1);
    t.now = "2026-11-11T12:00:01Z".into();
    success(&t.run(None));
    assert_eq!(t.told().len(), 2);
    // The mail is read once a run, for every recipient and with no limit.
    let reads =
        t.t.calls()
            .iter()
            .filter(|call| call.iter().any(|arg| arg == "message"))
            .cloned()
            .collect::<Vec<_>>();
    assert_eq!(reads.len(), 3, "{reads:?}");
    assert!(reads.iter().all(|call| call[..] == OPEN_MAIL), "{reads:?}");
}

#[test]
fn a_start_failure_read_that_fails_hides_no_lost_mail() {
    // The sessions case is skipped by its second read, after the first gave
    // the mailboxes.
    let mut t = SweepTest::new();
    t.mail_for("wf-mail-1", "wf-wisp-gone", "2026-11-11T05:00:00Z");
    t.replaced.push((
        vec![
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--type",
            "startup-health-episode",
            "--status",
            "open",
        ],
        unavailable(),
    ));
    t.answer_tell("letters", "letters");
    let output = t.run(None);
    assert!(
        stdout(&output).contains("skipped: sessions"),
        "{}",
        stdout(&output)
    );
    assert_eq!(t.told(), [wake_key("letters", "letters")]);
}

#[test]
fn mail_that_cannot_be_read_skips_the_cases_of_the_mail() {
    let mut t = SweepTest::new();
    t.replaced.push((OPEN_MAIL.to_vec(), unavailable()));
    let (output, declared) = run_declaring(&mut t, None);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    let declared = declared.unwrap();
    let scopes = scopes_of(&declared);
    assert!(
        scopes.contains(&"letters") && scopes.contains(&"holder-owed"),
        "{scopes:?}"
    );
}

#[test]
fn waits_that_name_nothing_are_told_as_one_mail() {
    let mut t = SweepTest::new();
    let old = "2026-11-10T05:00:00Z";
    t.city_beads = vec![
        json!({"id":"wf-iced", "status":"deferred", "issue_type":"task",
            "title":"a private title", "updated_at":old, "due_at":"2027-01-01T00:00:00Z"}),
    ];
    t.beads = vec![
        json!({"id":"wm-bare", "status":"blocked", "issue_type":"task", "updated_at":old}),
        json!({"id":"wm-unheld", "status":"in_progress", "issue_type":"task",
            "updated_at":old}),
        json!({"id":"wm-named", "status":"blocked", "issue_type":"task", "updated_at":old,
            "due_at":"2026-11-12T00:00:00Z"}),
    ];
    t.answer_tell("open-waits", "open-waits");
    // The read of three statuses is answered too, so that a sweep that makes it
    // fails here for the mail it does not send.
    let rows = json!(t.beads).to_string();
    for (args, rows) in [(&CITY_BEADS[..], "[]"), (&RIG_BEADS[..], &rows)] {
        let mut args = args.to_vec();
        *args.last_mut().unwrap() = "open,in_progress,blocked";
        t.replaced.push((args, json!({"stdout": rows})));
    }
    success(&t.run(None));
    assert_eq!(t.told(), [wake_key("open-waits", "open-waits")]);
    let send = t.sends().remove(0);
    let body = &send[send.iter().position(|arg| arg == "-m").unwrap() + 1];
    assert!(body.contains(": 3, "), "{body}");
    assert!(body.contains("the city, weforge-method"), "{body}");
    for private in ["wf-iced", "wm-", "private title"] {
        assert!(!send.iter().any(|arg| arg.contains(private)), "{send:?}");
    }
}

#[test]
fn a_deferred_bead_reaches_no_other_case() {
    // Past its due date, and assigned to a hand that has no session: in any
    // other status the dated and the hands' cases would each tell of it.
    let mut t = SweepTest::new();
    t.charge("deferred");
    t.beads[0]["due_at"] = json!("2026-11-11T05:30:00Z");
    t.beads[0]["defer_until"] = json!("2026-11-12T00:00:00Z");
    success(&t.run(None));
    assert!(t.sends().is_empty(), "{:?}", t.sends());
}

/// Whether a sent mail or nudge is at `call`, by its dedup key or recipient.
fn call_is(call: &[String], key_or_nudge: &str) -> bool {
    let sent = call.iter().any(|arg| arg == key_or_nudge);
    let nudge = key_or_nudge == "nudge" && call[0] == "session" && call[1] == "nudge";
    sent || nudge
}

#[test]
fn a_worker_that_holds_only_a_wisp_is_told_of_and_no_other_case_sees_the_wisp() {
    let mut t = SweepTest::new();
    t.sessions = vec![
        json!({"id":"wf-wisp-w1", "session_name":"implementer-wf-wisp-w1",
        "template":"weforge-method/superpowers.implementer", "rig":"weforge-method",
        "closed":false, "state":"active", "last_active":"2026-11-11T05:50:00Z",
        "created_at":"2026-11-11T05:00:00Z"}),
    ];
    // One wisp the worker holds, and one that any other case would tell of
    // were it a bead: past its due date and blocked on nothing.
    t.beads = vec![
        json!({"id":"wm-wisp-step", "status":"in_progress", "assignee":"wf-wisp-w1",
            "issue_type":"task", "no_history":true, "labels":[], "metadata":{}}),
        json!({"id":"wm-wisp-due", "status":"blocked", "issue_type":"task",
            "ephemeral":true, "updated_at":"2026-11-10T05:00:00Z",
            "due_at":"2026-11-11T05:30:00Z"}),
    ];
    t.mail_for("wf-mail-1", "wf-wisp-w1", "2026-11-11T05:40:00Z");
    t.answer_tell("holder-owed", "wf-wisp-w1 wf-mail-1");
    success(&t.run(None));
    assert_eq!(t.told(), [wake_key("holder-owed", "wf-wisp-w1 wf-mail-1")]);
}

#[test]
fn a_person_s_record_on_any_bead_keeps_the_hand_s_mail_for_them() {
    // The first bead the hand holds has no record of a charge.
    let mut t = SweepTest::new();
    t.beads
        .push(json!({"id":"wm-bare", "status":"open", "assignee":HAND,
        "labels":["loop-in-city"], "comment_count":0, "metadata":{}}));
    t.hand_with_mail("with a person");
    t.uncharged = HAND;
    success(&t.run(Some("hand-uncharged")));
    let holder = wake_key("holder-owed", &format!("{HAND} wf-mail-1"));
    assert!(!t.told().contains(&holder), "{:?}", t.told());
}

#[test]
fn a_charge_read_for_mail_left_is_not_made_again_because_a_later_one_failed() {
    // Both hands wait on a proposal, so the hands' case reads neither record.
    // The second's cannot be read.
    let mut t = SweepTest::new();
    t.charge("in_progress");
    t.beads[0]["metadata"]["weforge.wait.proposal"] = json!("p-1");
    t.beads
        .push(json!({"id":"wm-late", "status":"in_progress", "labels":[],
        "assignee":"weforge-method.late-hand", "comment_count":1,
        "metadata":{"weforge.wait.proposal":"p-2"}}));
    t.session("active", "2026-11-11T05:50:00Z");
    t.sessions
        .push(json!({"id":"s-late", "alias":"weforge-method.late-hand",
        "closed":false, "state":"asleep", "created_at":"2026-11-11T05:00:00Z"}));
    t.mail_for("wf-mail-1", HAND, "2026-11-11T05:40:00Z");
    t.mail_for(
        "wf-mail-2",
        "weforge-method.late-hand",
        "2026-11-11T05:40:00Z",
    );
    t.answer_tell("holder-owed", &format!("{HAND} wf-mail-1"));
    for _ in 0..2 {
        let output = t.run(None);
        assert!(
            stdout(&output).contains("skipped: holder-owed: "),
            "{}",
            stdout(&output)
        );
    }
    let reads = |id: &str| {
        t.t.calls()
            .iter()
            .filter(|call| {
                call.iter().any(|arg| arg == "comments") && call.iter().any(|arg| arg == id)
            })
            .count()
    };
    assert_eq!(reads("wm-charge"), 1);
    assert_eq!(reads("wm-late"), 2);
}

#[test]
fn the_cases_of_what_is_lost_send_after_every_other_mail_and_its_nudge() {
    let mut t = SweepTest::new();
    t.checks("down");
    t.mail_for("wf-mail-1", "wf-wisp-gone", "2026-11-11T05:00:00Z");
    t.answer_tell("letters", "letters");
    success(&t.run(Some("check-down")));
    // The check is read by another tool, so only gc's calls are compared.
    let calls: Vec<Vec<String>> =
        t.t.h
            .calls()
            .iter()
            .filter(|call| call["tool"] == "gc")
            .map(|call| {
                call["argv"].as_array().unwrap()[2..]
                    .iter()
                    .map(|arg| arg.as_str().unwrap().to_owned())
                    .collect()
            })
            .collect();
    let at = |what: &str| {
        calls
            .iter()
            .enumerate()
            .filter(|(_, call)| call_is(call, what))
            .map(|(at, _)| at)
            .collect::<Vec<_>>()
    };
    let (checks, letters, nudges) = (
        at(&wake_key("check-down", "machine")),
        at(&wake_key("letters", "letters")),
        at("nudge"),
    );
    assert_eq!((checks.len(), letters.len(), nudges.len()), (1, 1, 2));
    assert!(
        checks[0] < nudges[0] && nudges[0] < letters[0] && letters[0] < nudges[1],
        "{calls:?}"
    );
}

// The case `next`: the Mayor is offered the next piece of work, and told of one
// left a day; the liaison is told where nothing is ready.

impl SweepTest {
    /// Answer the send of the mail of case `next` called `case` with `answer`.
    fn answer_next(&mut self, case: &str, answer: Value) {
        let key: &'static str = Box::leak(wake_key(case, case).into_boxed_str());
        let to = if case == "next-empty" {
            "liaison"
        } else {
            "mayor"
        };
        self.replaced.push((
            vec![
                "mail",
                "send",
                to,
                "--from",
                "controller",
                "--dedup",
                key,
                "-s",
                "*",
                "-m",
                "*",
                "--json",
            ],
            answer,
        ));
    }

    /// The mail of case `next` called `case` stands open.
    fn next_open(&mut self, case: &str) {
        let mail = json!({"metadata":{"mail.dedup_key": wake_key(case, case)}});
        if case == "next-empty" {
            self.liaison_messages.push(mail);
        } else {
            self.messages.push(mail);
        }
    }

    /// The store calls the runs made that hold every word of `words`.
    fn reads_of(&self, words: &[&str]) -> usize {
        self.t
            .calls()
            .iter()
            .filter(|args| words.iter().all(|word| args.iter().any(|arg| arg == *word)))
            .count()
    }

    fn replace(&mut self, args: &[&'static str], answer: Value) {
        self.replaced.push((args.to_vec(), answer));
    }
}

/// A scenario about case `next`: none of its mails is open, and each is
/// answered.
fn next_test() -> SweepTest {
    let mut t = SweepTest::new();
    t.next_told = false;
    for case in ["next-offer", "next-overdue", "next-empty"] {
        t.answer_next(case, json!({}));
    }
    t
}

/// The mails of case `next` the runs sent, each by its recipient and name.
fn next_sends(t: &SweepTest) -> Vec<(String, String)> {
    t.sends()
        .iter()
        .filter_map(|send| {
            let case = dedup_of(send)
                .strip_prefix("weforge.wake.")?
                .split('.')
                .next()?;
            case.starts_with("next-")
                .then(|| (send[2].clone(), case.to_owned()))
        })
        .collect()
}

fn sent_to(to: &str, case: &str) -> (String, String) {
    (to.into(), case.into())
}

fn mail_body(send: &[String]) -> &str {
    &send[send.iter().position(|arg| arg == "-m").unwrap() + 1]
}

/// An accepted finding of the fix lane in the rig: with it the queue holds one
/// piece, the rig's fix batch.
fn fix_finding(id: &str) -> Value {
    json!({"id":id, "status":"open", "issue_type":"task", "priority":2,
        "title":"a private title", "labels":["fixes:weforge-method"],
        "created_at":"2026-11-10T00:00:00Z", "metadata":{"weforge.stage":"accepted"}})
}

/// A finding the Mayor expedites: a piece at the head of the queue.
fn expedite_finding(id: &str) -> Value {
    json!({"id":id, "status":"open", "issue_type":"task", "priority":2,
        "title":"a private title", "labels":["finding"],
        "created_at":"2026-11-10T00:00:00Z", "metadata":{"weforge.stage":"expedite"}})
}

/// A bead of the rig that waits for each entry of `waits`.
fn waiting_bead(id: &str, waits: &str) -> Value {
    json!({"id":id, "status":"open", "issue_type":"task", "priority":2,
        "title":"a private title", "labels":[], "metadata":{"weforge.wait.for":waits}})
}

/// An open epic of the city with no phase listed, which the sweep asks about.
fn bare_epic(id: &str, slug: &str) -> Value {
    json!({"id":id, "status":"open", "issue_type":"epic", "priority":2,
        "title":"a private title", "labels":[slug], "metadata":{}})
}

/// The change `slug` in its stage `phase`: its epic and that phase's bead.
fn city_change(slug: &str, phase: &str) -> Vec<Value> {
    let epic = format!("wf-{slug}");
    vec![
        bare_epic(&epic, slug),
        json!({"id":format!("{epic}.1"), "status":"open", "issue_type":"task", "priority":2,
            "title":"a private title", "labels":[format!("phase:{phase}")], "parent":epic,
            "metadata":{}}),
    ]
}

/// The one part of the change `slug` in the rig, with a task, waiting for
/// `waits`.
fn rig_part(slug: &str, waits: &str) -> Vec<Value> {
    let part = format!("wm-{slug}");
    vec![
        json!({"id":part, "status":"open", "issue_type":"epic", "priority":2,
            "title":"a private title", "labels":[slug, "member:weforge-method"],
            "metadata":{"weforge.plan.part":"1", "weforge.wait.for":waits}}),
        json!({"id":format!("{part}.1"), "status":"open", "issue_type":"task", "priority":2,
            "title":"a private title", "labels":[slug], "parent":part, "metadata":{}}),
    ]
}

/// The answer of the store for a closed bead, merged where `merged`.
fn closed_bead(id: &str, merged: bool) -> Value {
    let reason = if merged {
        "Merged as 1a2b3c4d"
    } else {
        "Withdrawn"
    };
    json!({"id":id, "status":"closed", "close_reason":reason, "metadata":{}})
}

/// The read of the children of the city's epic `id`.
fn children_of(id: &'static str) -> [&'static str; 9] {
    [
        "bd", "list", "--parent", id, "--all", "--brief", "--json", "-n", "0",
    ]
}

#[test]
fn a_ready_piece_is_offered_past_the_quiet_limit_and_again_when_its_mail_is_closed() {
    let mut t = next_test();
    t.beads.push(fix_finding("wm-fix"));
    success(&t.run(None));
    t.now = "2026-11-11T06:14:00Z".into();
    success(&t.run(None));
    assert!(next_sends(&t).is_empty(), "within the quiet limit");
    t.now = "2026-11-11T06:16:00Z".into();
    let output = t.run(None);
    success(&output);
    assert!(stdout(&output).contains("mailed: next-offer\n"));
    assert_eq!(next_sends(&t), [sent_to("mayor", "next-offer")]);
    let send = t.sends().remove(0);
    assert!(
        mail_body(&send).contains("fixes, weforge-method · fixes"),
        "{send:?}"
    );
    assert!(
        mail_body(&send).ends_with(&format!(
            "gc --city {} weforge-method capacity.",
            t.t.city.display()
        )),
        "{send:?}"
    );
    // While the mail is open, a new piece at the head of the queue sends no
    // second one.
    t.next_open("next-offer");
    t.beads.push(expedite_finding("wm-urgent"));
    t.now = "2026-11-11T06:20:00Z".into();
    success(&t.run(None));
    assert_eq!(next_sends(&t).len(), 1);
    // Once it is closed the Mayor is told again, of the new head, at once: the
    // wait is the longest standing piece's.
    t.messages.clear();
    t.now = "2026-11-11T06:21:00Z".into();
    success(&t.run(None));
    assert_eq!(next_sends(&t).len(), 2);
    let send = t.sends().remove(1);
    assert!(
        mail_body(&send).contains("an expedite finding, weforge-method · expedite"),
        "{send:?}"
    );
}

#[test]
fn a_piece_that_goes_and_comes_back_waits_the_quiet_limit_again() {
    let mut t = next_test();
    t.next_open("next-empty");
    t.beads.push(fix_finding("wm-fix"));
    success(&t.run(None));
    t.now = "2026-11-11T06:10:00Z".into();
    t.beads.clear();
    success(&t.run(None));
    assert_eq!(sweep_state(&t).get("ready"), None);
    t.now = "2026-11-11T06:20:00Z".into();
    t.beads.push(fix_finding("wm-fix"));
    success(&t.run(None));
    t.now = "2026-11-11T06:30:00Z".into();
    success(&t.run(None));
    assert!(next_sends(&t).is_empty());
    assert_eq!(
        sweep_state(&t)["ready"],
        json!({"fixes:weforge-method":"2026-11-11T06:20:00Z"})
    );
    t.now = "2026-11-11T06:36:00Z".into();
    success(&t.run(None));
    assert_eq!(next_sends(&t), [sent_to("mayor", "next-offer")]);
}

#[test]
fn a_piece_ready_for_a_day_is_told_in_a_mail_of_its_own_once_a_day() {
    let mut t = next_test();
    t.next_open("next-offer");
    t.beads.push(fix_finding("wm-fix"));
    for (now, sent) in [
        ("2026-11-11T06:00:00Z", 0),
        ("2026-11-12T05:59:00Z", 0),
        ("2026-11-12T06:00:00Z", 1),
        ("2026-11-12T12:00:00Z", 1),
        ("2026-11-12T18:00:00Z", 1),
        ("2026-11-13T05:59:00Z", 1),
        ("2026-11-13T06:00:00Z", 2),
    ] {
        t.now = now.into();
        success(&t.run(None));
        assert_eq!(next_sends(&t).len(), sent, "at {now}: {:?}", next_sends(&t));
    }
    assert_eq!(next_sends(&t)[0], sent_to("mayor", "next-overdue"));
    let send = t.sends().remove(0);
    assert!(
        mail_body(&send).starts_with("Pieces ready for a day or more: 1, the oldest for "),
        "{send:?}"
    );
}

#[test]
fn nothing_ready_is_told_to_the_liaison_once_a_day() {
    let mut t = next_test();
    for (now, sent) in [
        ("2026-11-11T06:00:00Z", 1),
        ("2026-11-11T12:00:00Z", 1),
        ("2026-11-12T05:59:00Z", 1),
        ("2026-11-12T06:00:00Z", 2),
    ] {
        t.now = now.into();
        success(&t.run(None));
        assert_eq!(next_sends(&t).len(), sent, "at {now}");
    }
    assert!(
        next_sends(&t)
            .iter()
            .all(|send| *send == sent_to("liaison", "next-empty"))
    );
}

#[test]
fn nothing_ready_is_not_told_while_a_question_is_unanswered() {
    let mut t = next_test();
    t.city_beads.push(bare_epic("wf-bare", "bare-change"));
    t.replace(&children_of("wf-bare"), unavailable());
    success(&t.run(None));
    t.now = "2026-11-11T06:30:00Z".into();
    success(&t.run(None));
    assert!(next_sends(&t).is_empty());
    // Answered that the epic has no phase, nothing is left unanswered.
    t.replace(&children_of("wf-bare"), json!({"stdout":"[]"}));
    t.now = "2026-11-11T07:00:00Z".into();
    success(&t.run(None));
    assert_eq!(next_sends(&t), [sent_to("liaison", "next-empty")]);
}

#[test]
fn a_piece_only_to_wake_a_hand_sends_no_mail_of_the_queue() {
    let mut t = next_test();
    t.beads.push(
        json!({"id":"wm-claim", "status":"in_progress", "issue_type":"task",
        "priority":2, "title":"a private title", "labels":[],
        "assignee":"weforge-method.quiet-hand", "started_at":"2026-11-11T05:00:00Z",
        "metadata":{"weforge.wait.for":"wm-off:closed"}}),
    );
    t.sessions.push(
        json!({"id":"s-hand", "alias":"weforge-method.quiet-hand", "closed":false,
        "state":"suspended", "last_active":"2026-11-11T05:00:00Z",
        "created_at":"2026-11-11T05:00:00Z"}),
    );
    t.roots.push(closed_bead("wm-off", false));
    for now in ["2026-11-11T06:00:00Z", "2026-11-12T06:30:00Z"] {
        t.now = now.into();
        let output = t.run(None);
        assert!(
            !stdout(&output).contains("skipped: next"),
            "{}",
            stdout(&output)
        );
    }
    let ready = sweep_state(&t)["ready"].clone();
    assert!(
        ready.as_object().is_some_and(|ready| ready.len() == 1),
        "the wake is a ready piece: {ready}"
    );
    assert!(next_sends(&t).is_empty(), "{:?}", next_sends(&t));
}

#[test]
fn the_first_run_after_an_old_state_answers_and_keeps_its_repeats() {
    let mut t = SweepTest::new();
    let waits_key = wake_key("open-waits", "open-waits");
    let old = json!({
        "room": {"claude": {"start": "2026-11-11T05:00:00Z", "mailed": true}},
        "last_sent": {waits_key.clone(): "2026-11-11T04:00:00Z"},
        "unnudged": [{"to":"mayor", "cases":["room"]}]
    });
    fs::write(t.t.state.join("wake-sweep.json"), old.to_string()).unwrap();
    t.beads.push(
        json!({"id":"wm-bare", "status":"blocked", "issue_type":"task",
        "updated_at":"2026-11-10T05:00:00Z"}),
    );
    t.beads.push(waiting_bead("wm-waits", "wm-off:closed"));
    t.roots.push(closed_bead("wm-off", false));
    t.answer_tell("open-waits", "open-waits");
    success(&t.run(None));
    // The nudge the old case's mail was owed is made, the mail sent two hours
    // ago is not sent again, and the run's question is answered in it.
    assert_eq!(t.t.nudges(), [json!({"to":"mayor", "by":"session"})]);
    assert!(t.sends().is_empty(), "{:?}", t.sends());
    let state = sweep_state(&t);
    assert!(state.get("unnudged").is_none(), "{state}");
    assert!(state.get("room").is_none(), "{state}");
    assert_eq!(state["known"]["closed"], json!({"wm-off": false}));
    // A surviving case's mail repeats after its six hours.
    t.now = "2026-11-11T09:59:00Z".into();
    success(&t.run(None));
    assert!(t.sends().is_empty());
    t.now = "2026-11-11T10:00:00Z".into();
    success(&t.run(None));
    assert_eq!(t.told(), [waits_key]);
}

#[test]
fn eleven_beads_are_looked_up_over_two_runs() {
    let mut t = SweepTest::new();
    let ids: Vec<String> = (10..21).map(|n| format!("wm-on{n}")).collect();
    for id in &ids {
        t.beads
            .push(waiting_bead(&format!("{id}w"), &format!("{id}:closed")));
        t.roots.push(closed_bead(id, false));
    }
    let shown = |t: &SweepTest| t.reads_of(&["show"]);
    let output = t.run(None);
    success(&output);
    assert!(
        stdout(&output).contains("next: 1 question(s) not answered yet\n"),
        "{}",
        stdout(&output)
    );
    assert_eq!(shown(&t), 10);
    t.now = "2026-11-11T06:05:00Z".into();
    let output = t.run(None);
    success(&output);
    assert!(!stdout(&output).contains("not answered yet"));
    assert_eq!(shown(&t), 11);
}

#[test]
fn a_builds_question_waits_for_a_run_with_three_calls_left() {
    let mut t = SweepTest::new();
    for n in 1..=8 {
        let id = format!("wm-on{n}");
        t.beads
            .push(waiting_bead(&format!("{id}w"), &format!("{id}:closed")));
        t.roots.push(closed_bead(&id, false));
    }
    // A build whose convoy no scope lists: the convoy, what it tracks, and its
    // first task are three reads.
    t.beads.push(
        json!({"id":"wm-root", "status":"in_progress", "issue_type":"task",
        "metadata":{"gc.kind":"workflow", "gc.input_convoy_id":"wm-convoy"}}),
    );
    t.roots
        .push(json!({"id":"wm-convoy", "status":"closed", "metadata":{"gc.plan.kind":"convoy"}}));
    t.roots
        .push(json!({"id":"wm-t1", "status":"closed", "parent":"wm-part", "metadata":{}}));
    t.replace(
        &[
            "bd",
            "--rig",
            "weforge-method",
            "dep",
            "list",
            "wm-convoy",
            "--type",
            "tracks",
            "--json",
        ],
        json!({"stdout":r#"[{"id":"wm-t1"}]"#}),
    );
    let output = t.run(None);
    success(&output);
    assert!(
        stdout(&output).contains("next: 1 question(s) not answered yet\n"),
        "{}",
        stdout(&output)
    );
    assert_eq!(t.reads_of(&["show", "wm-convoy"]), 0);
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(None));
    assert_eq!(t.reads_of(&["dep", "wm-convoy"]), 1);
    assert_eq!(
        sweep_state(&t)["known"]["builds"],
        json!({"wm-root":"wm-part"})
    );
}

#[test]
fn a_build_whose_root_is_not_listed_takes_four_reads_and_waits_for_four() {
    let mut t = SweepTest::new();
    for n in 1..=7 {
        let id = format!("wm-on{n}");
        t.beads
            .push(waiting_bead(&format!("{id}w"), &format!("{id}:closed")));
        t.roots.push(closed_bead(&id, false));
    }
    // A publish's helper is open and the build's root is not.
    t.beads.push(
        json!({"id":"wm-help", "status":"in_progress", "issue_type":"task",
        "metadata":{"gc.kind":"workflow", "weforge.publish.caller_root":"wm-root"}}),
    );
    t.roots.push(json!({"id":"wm-root", "status":"closed",
        "metadata":{"gc.kind":"workflow", "gc.input_convoy_id":"wm-convoy"}}));
    let output = t.run(None);
    success(&output);
    assert!(
        stdout(&output).contains("next: 1 question(s) not answered yet\n"),
        "{}",
        stdout(&output)
    );
    assert_eq!(t.reads_of(&["show", "wm-root"]), 0);
}

#[test]
fn a_part_that_changed_since_it_had_no_task_is_asked_about_again() {
    let mut t = SweepTest::new();
    t.city_beads = city_change("one-change", "build");
    let mut part = rig_part("one-change", "none");
    part.truncate(1);
    part[0]["updated_at"] = json!("2026-11-10T05:00:00Z");
    t.beads = part.clone();
    let asked = |t: &SweepTest| t.reads_of(&["--parent", "wm-one-change"]);
    success(&t.run(None));
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(None));
    assert_eq!(asked(&t), 1, "it has not changed");
    // A task made and closed between two runs shows only here.
    part[0]["updated_at"] = json!("2026-11-11T06:07:00Z");
    t.beads = part;
    t.now = "2026-11-11T06:10:00Z".into();
    success(&t.run(None));
    assert_eq!(asked(&t), 2);
}

#[test]
fn a_change_is_forgotten_once_its_epic_is_listed_no_more() {
    let mut t = SweepTest::new();
    t.city_beads = city_change("one-change", "build");
    success(&t.run(None));
    assert_eq!(
        sweep_state(&t)["known"]["changes"],
        json!(["wf-one-change"])
    );
    t.city_beads.clear();
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(None));
    let changes = sweep_state(&t)["known"]["changes"].clone();
    assert!(changes.as_array().is_none_or(Vec::is_empty), "{changes}");
}

#[test]
fn a_closed_bead_is_asked_about_again_once_it_has_been_open() {
    let mut t = SweepTest::new();
    t.city_beads = city_change("waits-change", "build");
    let part = rig_part("waits-change", "wm-on:merged");
    t.beads = part.clone();
    t.roots.push(closed_bead("wm-on", true));
    let asked = |t: &SweepTest| t.reads_of(&["show", "wm-on"]);
    let broken = |t: &SweepTest| {
        sweep_state(t)["faults"]
            .as_object()
            .is_some_and(|faults| faults.keys().any(|key| key.starts_with("wait-broken:")))
    };
    success(&t.run(None));
    t.now = "2026-11-11T06:05:00Z".into();
    success(&t.run(None));
    assert_eq!(asked(&t), 1, "an entry names it: the answer is kept");
    // Open again, the listing says so, and the answer is dropped.
    t.beads.push(
        json!({"id":"wm-on", "status":"open", "issue_type":"task", "labels":[],
        "metadata":{}}),
    );
    t.now = "2026-11-11T06:10:00Z".into();
    success(&t.run(None));
    assert_eq!(asked(&t), 1);
    assert_eq!(sweep_state(&t)["known"]["closed"], json!({}));
    assert!(!broken(&t));
    // Closed without a merge, it is asked about, and the wait is broken.
    t.beads = part;
    t.roots = vec![closed_bead("wm-on", false)];
    t.now = "2026-11-11T06:15:00Z".into();
    success(&t.run(None));
    assert_eq!(asked(&t), 2);
    assert!(broken(&t), "{}", sweep_state(&t));
}

#[test]
fn an_epic_with_no_phase_is_asked_about_after_a_day_and_a_failed_question_after_an_hour() {
    for (answer, again, before) in [
        (
            json!({"stdout":"[]"}),
            "2026-11-12T06:00:00Z",
            "2026-11-12T05:59:00Z",
        ),
        (
            unavailable(),
            "2026-11-11T07:00:00Z",
            "2026-11-11T06:59:00Z",
        ),
    ] {
        let mut t = SweepTest::new();
        t.city_beads.push(bare_epic("wf-bare", "bare-change"));
        t.replace(&children_of("wf-bare"), answer);
        success(&t.run(None));
        for (now, asked) in [(before, 1), (again, 2)] {
            t.now = now.into();
            success(&t.run(None));
            assert_eq!(t.reads_of(&["--parent", "wf-bare"]), asked, "at {now}");
        }
    }
}

#[test]
fn a_slow_first_question_is_the_last_of_its_run_and_the_mail_is_still_sent() {
    let mut t = next_test();
    t.beads.push(fix_finding("wm-fix"));
    success(&t.run(None));
    t.city_beads.push(bare_epic("wf-bare", "bare-change"));
    t.city_beads.push(bare_epic("wf-other", "other-change"));
    for id in ["wf-bare", "wf-other"] {
        t.replace(&children_of(id), json!({"sleep_secs":16, "stdout":"[]"}));
    }
    t.now = "2026-11-11T06:16:00Z".into();
    let output = t.run(None);
    success(&output);
    let told = stdout(&output);
    assert!(
        told.contains("next: 1 question(s) not answered yet\n"),
        "{told}"
    );
    assert!(!told.contains("skipped:"), "{told}");
    assert_eq!(t.reads_of(&["--parent"]), 1);
    assert_eq!(next_sends(&t), [sent_to("mayor", "next-offer")]);
}

#[test]
fn a_part_whose_wait_stays_unanswered_is_offered_to_no_one() {
    let mut t = next_test();
    t.city_beads = city_change("waits-change", "build");
    // No answer for the bead it names: every read of it fails.
    t.beads = rig_part("waits-change", "wm-on:merged");
    for now in [
        "2026-11-11T06:00:00Z",
        "2026-11-11T07:30:00Z",
        "2026-11-12T08:00:00Z",
    ] {
        t.now = now.into();
        let output = t.run(None);
        success(&output);
        assert!(!stdout(&output).contains("skipped:"), "{}", stdout(&output));
    }
    assert!(next_sends(&t).is_empty(), "{:?}", next_sends(&t));
    assert_eq!(sweep_state(&t).get("ready"), None);
    // Answered that it merged, the part is ready.
    t.roots.push(closed_bead("wm-on", true));
    t.now = "2026-11-12T10:00:00Z".into();
    success(&t.run(None));
    let ready = sweep_state(&t)["ready"].clone();
    assert!(
        ready.as_object().is_some_and(|ready| !ready.is_empty()),
        "{ready}"
    );
}

#[test]
fn a_failed_read_or_send_keeps_what_the_queue_remembers() {
    let mut t = next_test();
    t.beads.push(fix_finding("wm-fix"));
    t.beads.push(waiting_bead("wm-waits", "wm-off:closed"));
    t.roots.push(closed_bead("wm-off", false));
    success(&t.run(None));
    let held = |t: &SweepTest| {
        let state = sweep_state(t);
        (
            state["ready"].clone(),
            state["faults"].clone(),
            state["known"].clone(),
        )
    };
    let before = held(&t);
    t.now = "2026-11-11T06:16:00Z".into();
    t.replace(&RIG_BEADS, unavailable());
    let output = t.run(None);
    assert!(
        stdout(&output).contains("skipped: next: "),
        "{}",
        stdout(&output)
    );
    assert_eq!(held(&t), before);
    assert!(next_sends(&t).is_empty());
    t.replaced.pop();
    // The send fails: what was read is kept, and the next run sends it.
    t.answer_next("next-offer", unavailable());
    t.now = "2026-11-11T06:20:00Z".into();
    let output = t.run(None);
    assert!(
        stdout(&output).contains("skipped: next: "),
        "{}",
        stdout(&output)
    );
    assert_eq!(held(&t), before);
    t.replaced.pop();
    t.now = "2026-11-11T06:25:00Z".into();
    success(&t.run(None));
    assert_eq!(
        next_sends(&t),
        [
            sent_to("mayor", "next-offer"),
            sent_to("mayor", "next-offer")
        ]
    );
}

#[test]
fn a_skipped_next_is_declared_and_holds_back_no_complete_run() {
    let mut t = next_test();
    t.beads.push(fix_finding("wm-fix"));
    success(&t.run(None));
    t.answer_next("next-offer", unavailable());
    t.now = "2026-11-11T06:16:00Z".into();
    let (output, declared) = run_declaring(&mut t, None);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(scopes_of(&declared.unwrap()), ["next"]);
    assert_eq!(sweep_state(&t)["last_complete"], t.now);
}

#[test]
fn the_queues_mails_hold_no_store_id_title_or_figure() {
    let deploy = {
        let mut beads = city_change("ship-change", "build");
        beads.push(
            json!({"id":"wf-ship-change.2", "status":"open", "issue_type":"task",
            "priority":2, "title":"a private title", "labels":["ship-change", "deploy"],
            "parent":"wf-ship-change", "metadata":{}}),
        );
        beads
    };
    let mut stranded = city_change("lost-change", "plan");
    stranded[0]["labels"] = json!(["lost-change", "second-slug"]);
    let kinds: [(Vec<Value>, Vec<Value>); 6] = [
        (vec![], vec![expedite_finding("wm-urgent")]),
        (vec![], vec![fix_finding("wm-fix")]),
        (city_change("new-change", "brainstorm"), vec![]),
        (
            city_change("part-change", "build"),
            rig_part("part-change", "none"),
        ),
        (deploy, vec![]),
        // Every kind at once, beside a stranded change.
        (
            [city_change("new-change", "brainstorm"), stranded.clone()].concat(),
            vec![expedite_finding("wm-urgent"), fix_finding("wm-fix")],
        ),
    ];
    for (city, rig) in kinds {
        let mut t = next_test();
        t.city_beads = city;
        t.beads = rig;
        t.meter("behind", "2026-11-11T06:00:00Z");
        // Whatever the queue asks, the store answers that there is nothing.
        for id in ["wf-ship-change", "wf-part-change", "wf-new-change"] {
            t.replace(&children_of(id), json!({"stdout":"[]"}));
        }
        success(&t.run(None));
        t.meter("behind", "2026-11-12T06:00:00Z");
        t.now = "2026-11-12T06:00:00Z".into();
        success(&t.run(None));
        let city_path = t.t.city.display().to_string();
        let sends: Vec<_> = t
            .sends()
            .into_iter()
            .filter(|send| dedup_of(send).starts_with("weforge.wake.next-"))
            .collect();
        assert!(!sends.is_empty(), "{:?}", t.city_beads);
        for send in &sends {
            let subject = &send[send.iter().position(|arg| arg == "-s").unwrap() + 1];
            let body = mail_body(send).replace(&city_path, "CITY");
            for words in [subject.as_str(), body.as_str()] {
                for private in ["wf-", "wm-", "private title", "%"] {
                    assert!(!words.contains(private), "{words}");
                }
            }
        }
    }
}

// A suspended hand that names its wait is waiting, and not gone.

const WAITING_HAND: &str = "weforge-method.loop-in-city-hand";

/// A hand that works alone, holds `wm-charge` and is suspended.
fn suspended_hand(status: &str) -> SweepTest {
    let mut t = SweepTest::new();
    t.charge(status);
    t.beads[0]["started_at"] = json!("2026-11-11T05:00:00Z");
    t.session("suspended", "2026-11-11T05:30:00Z");
    t
}

/// A blocking edge of `wm-charge` to the city's `on`, made at `made`.
fn edge_to(t: &mut SweepTest, on: &str, made: &str) {
    let edge = json!({"issue_id":"wm-charge", "depends_on_id":on, "type":"blocks",
        "created_at":made, "created_by":"mayor", "metadata":"{}"});
    match t.beads[0]["dependencies"].as_array_mut() {
        Some(edges) => edges.push(edge),
        None => t.beads[0]["dependencies"] = json!([edge]),
    }
}

/// An open bead of the city, which `wm-charge` may wait for.
fn open_city_bead(t: &mut SweepTest, id: &str) {
    t.city_beads
        .push(json!({"id":id, "status":"open", "assignee":"operator"}));
}

/// The keys of the mails of the hands and the dated cases that the runs sent.
fn hand_and_date_mails(t: &SweepTest) -> Vec<String> {
    t.told()
        .into_iter()
        .filter(|key| {
            key.starts_with("weforge.wake.hand-") || key.starts_with("weforge.wake.check-due.")
        })
        .collect()
}

#[test]
fn a_suspended_hand_with_a_wait_that_is_not_met_is_told_of_by_no_case() {
    const LATER: &str = "2026-11-11T05:10:00Z";
    let edge = |t: &mut SweepTest| {
        open_city_bead(t, "wf-word");
        edge_to(t, "wf-word", LATER);
    };
    let entry = |t: &mut SweepTest| {
        t.beads[0]["metadata"]["weforge.wait.for"] = json!("wf-word:closed");
        open_city_bead(t, "wf-word");
    };
    let unknown = |t: &mut SweepTest| {
        t.beads[0]["metadata"]["weforge.wait.for"] = json!("wm-unread:closed");
    };
    let due = |t: &mut SweepTest| t.beads[0]["due_at"] = json!("2026-11-12T00:00:00Z");
    let one_of_two = |t: &mut SweepTest| {
        open_city_bead(t, "wf-word");
        edge_to(t, "wf-gone", LATER);
        edge_to(t, "wf-word", LATER);
    };
    // A second bead of the hand's that names no wait leaves it waiting: a
    // suspended hand is told of once, by one case.
    let second_bead = |t: &mut SweepTest| {
        open_city_bead(t, "wf-word");
        edge_to(t, "wf-word", LATER);
        t.beads
            .push(json!({"id":"wm-second", "status":"in_progress",
            "assignee":WAITING_HAND, "comment_count":1}));
        t.comments.push((
            "wm-second".into(),
            json!([record_comment(
                WAITING_HAND,
                "alone",
                "2026-11-11T05:00:00Z"
            )]),
        ));
    };
    type Arrange = fn(&mut SweepTest);
    let waits: [(&str, Arrange); 6] = [
        ("an edge", edge),
        ("an entry", entry),
        ("an entry not read", unknown),
        ("a date ahead", due),
        ("one of two", one_of_two),
        ("a second bead with no wait", second_bead),
    ];
    for (name, wait) in waits {
        let mut t = suspended_hand("in_progress");
        wait(&mut t);
        for now in ["2026-11-11T06:00:00Z", "2026-11-11T06:05:00Z"] {
            t.now = now.into();
            success(&t.run(None));
        }
        assert!(t.sends().is_empty(), "{name}: {:?}", t.sends());
    }
}

#[test]
fn a_suspended_hand_whose_waits_are_met_is_told_once_while_its_mail_is_open() {
    let mut t = suspended_hand("in_progress");
    edge_to(&mut t, "wf-gone", "2026-11-11T05:10:00Z");
    let output = t.run(Some("hand-waited"));
    success(&output);
    let key = wake_key("hand-waited", WAITING_HAND);
    assert_eq!(t.told(), std::slice::from_ref(&key));
    t.messages.push(json!({"metadata":{"mail.dedup_key": key}}));
    t.now = "2026-11-11T07:00:00Z".into();
    success(&t.run(None));
    assert_eq!(t.told().len(), 1);
}

#[test]
fn neither_the_offer_nor_the_overdue_mail_names_a_wake() {
    for head in [false, true] {
        let mut t = suspended_hand("in_progress");
        t.next_told = false;
        t.next_open("next-empty");
        for case in ["next-offer", "next-overdue"] {
            t.answer_next(case, json!({}));
        }
        edge_to(&mut t, "wf-gone", "2026-11-11T05:10:00Z");
        if head {
            t.beads[0]["metadata"]["weforge.stage"] = json!("expedite");
        }
        t.beads.push(fix_finding("wm-fix"));
        success(&t.run(Some("hand-waited")));
        t.messages
            .push(json!({"metadata":{"mail.dedup_key": wake_key("hand-waited", WAITING_HAND)}}));
        for now in ["2026-11-11T06:16:00Z", "2026-11-12T06:00:00Z"] {
            t.now = now.into();
            success(&t.run(None));
        }
        assert!(
            next_sends(&t).len() >= 2,
            "offered and overdue: {:?}",
            next_sends(&t)
        );
        for send in t.sends() {
            if dedup_of(&send).starts_with("weforge.wake.next-") {
                let body = mail_body(&send);
                assert!(body.contains("fixes, weforge-method · fixes"), "{body}");
                assert!(!body.contains("wake"), "{head}: {body}");
            }
        }
        let overdue = t
            .sends()
            .into_iter()
            .find(|send| dedup_of(send).starts_with("weforge.wake.next-overdue."))
            .unwrap();
        assert!(
            mail_body(&overdue).starts_with("Pieces ready for a day or more: 1,"),
            "{overdue:?}"
        );
    }
}

#[test]
fn a_date_and_an_entry_send_one_mail_when_both_are_met() {
    for status in ["blocked", "in_progress"] {
        for date_first in [true, false] {
            let mut t = suspended_hand(status);
            t.beads[0]["metadata"]["weforge.wait.for"] = json!("wm-on:closed");
            let mut on = json!({"id":"wm-on", "status":"open", "assignee":"operator"});
            t.beads[0]["due_at"] = json!(if date_first {
                "2026-11-11T06:30:00Z"
            } else {
                "2026-11-11T08:00:00Z"
            });
            t.roots.push(closed_bead("wm-on", false));
            if date_first {
                t.beads.push(on.take());
            }
            for now in ["2026-11-11T06:00:00Z", "2026-11-11T07:00:00Z"] {
                t.now = now.into();
                success(&t.run(None));
            }
            assert!(
                t.sends().is_empty(),
                "{status} {date_first}: {:?}",
                t.sends()
            );
            // The second of the two is met: the listing drops the bead, or the
            // date passes.
            t.beads.truncate(1);
            if date_first {
                // What the listing drops is read at this run and known at the
                // next.
                t.now = "2026-11-11T07:05:00Z".into();
                success(&t.run(None));
                t.now = "2026-11-11T07:10:00Z".into();
            } else {
                t.now = "2026-11-11T08:00:00Z".into();
            }
            success(&t.run(Some("hand-waited")));
            assert_eq!(
                hand_and_date_mails(&t),
                [wake_key("hand-waited", WAITING_HAND)],
                "{status} {date_first}"
            );
        }
    }
}

#[test]
fn a_date_is_called_where_the_hands_case_is_skipped_or_the_bead_is_no_suspended_hand_s() {
    let past = "2026-11-11T05:45:00Z";
    let mut t = suspended_hand("blocked");
    t.beads[0]["due_at"] = json!(past);
    t.replaced.push((
        vec![
            "bd",
            "--rig",
            "weforge-method",
            "comments",
            "wm-charge",
            "--json",
        ],
        unavailable(),
    ));
    t.answer_tell("check-due", &format!("wm-charge {past}"));
    let output = t.run(None);
    assert!(
        stdout(&output).contains("skipped: hands: "),
        "{}",
        stdout(&output)
    );
    assert_eq!(
        hand_and_date_mails(&t),
        [wake_key("check-due", &format!("wm-charge {past}"))]
    );

    let mut t = suspended_hand("blocked");
    t.beads[0]["due_at"] = json!(past);
    t.dated(false, "2026-11-11T00:00:00Z");
    t.also.push("check-due".into());
    success(&t.run(Some("hand-waited")));
    let mut told = hand_and_date_mails(&t);
    told.sort();
    assert_eq!(
        told,
        [
            wake_key("check-due", "wm-check 2026-11-11T00:00:00Z"),
            wake_key("hand-waited", WAITING_HAND),
        ]
    );
}

#[test]
fn a_suspended_hand_with_only_its_phase_s_edge_is_gone() {
    // A plan's phase has an edge to the brainstorm before it, made with the
    // phase and before any claim: no wait of the hand's.
    let mut t = suspended_hand("in_progress");
    open_city_bead(&mut t, "wf-brainstorm");
    edge_to(&mut t, "wf-brainstorm", "2026-11-11T04:00:00Z");
    success(&t.run(Some("hand-gone")));
    assert_eq!(t.told(), [wake_key("hand-gone", WAITING_HAND)]);
}

#[test]
fn a_hand_that_is_drained_or_has_no_session_is_gone_whatever_its_entry() {
    for drained in [true, false] {
        let mut t = suspended_hand("in_progress");
        if drained {
            t.session("drained", "2026-11-11T05:30:00Z");
        } else {
            t.sessions.clear();
        }
        t.beads[0]["metadata"]["weforge.wait.for"] = json!("wf-word:closed");
        open_city_bead(&mut t, "wf-word");
        success(&t.run(Some("hand-gone")));
        assert_eq!(t.told(), [wake_key("hand-gone", WAITING_HAND)], "{drained}");
    }
}

#[test]
fn a_live_hand_with_an_entry_not_met_is_not_quiet() {
    for (on, listed) in [("wf-word:closed", true), ("wm-unread:closed", false)] {
        let mut t = SweepTest::new();
        t.charge("in_progress");
        t.session("active", "2026-11-11T05:30:00Z");
        t.beads[0]["metadata"]["weforge.wait.for"] = json!(on);
        if listed {
            open_city_bead(&mut t, "wf-word");
        }
        success(&t.run(None));
        assert!(t.sends().is_empty(), "{on}: {:?}", t.sends());
    }
}

// `open-waits` tells of the beads that wait on nothing and of the findings on
// changes, in one mail.

/// The change `two-slugs`, whose epic has two plain labels: one finding.
fn mislabeled() -> Vec<Value> {
    let mut beads = city_change("two-slugs", "build");
    beads[0]["labels"] = json!(["two-slugs", "and-another"]);
    beads
}

/// The body of the `open-waits` mail one run of `t` sends, none where it
/// sends none.
fn open_waits_body(mut t: SweepTest) -> Option<String> {
    t.answer_tell("open-waits", "open-waits");
    success(&t.run(None));
    let send = t
        .sends()
        .into_iter()
        .find(|send| dedup_of(send) == wake_key("open-waits", "open-waits"))?;
    Some(mail_body(&send).to_owned())
}

#[test]
fn findings_and_waits_are_told_together_in_one_mail() {
    let bare = json!({"id":"wm-bare", "status":"blocked", "issue_type":"task",
        "updated_at":"2026-11-10T05:00:00Z"});
    let mut t = SweepTest::new();
    t.city_beads = mislabeled();
    let body = open_waits_body(t).unwrap();
    assert!(
        body.starts_with(
            "Beads that wait on nothing that can be checked: 0.\nFindings on features: 1.\nRead "
        ),
        "{body}"
    );
    assert!(!body.contains("wf-"), "{body}");

    let mut t = SweepTest::new();
    t.beads.push(bare.clone());
    let body = open_waits_body(t).unwrap();
    assert!(
        body.contains(": 1, in weforge-method, the oldest for 1d.\nFindings on features: 0.\n"),
        "{body}"
    );

    let mut t = SweepTest::new();
    t.city_beads = mislabeled();
    t.beads.push(bare);
    let body = open_waits_body(t).unwrap();
    assert!(
        body.contains(": 1, in weforge-method, the oldest for 1d.\nFindings on features: 1.\n"),
        "{body}"
    );

    assert_eq!(open_waits_body(SweepTest::new()), None);
}

#[test]
fn a_finding_that_holds_a_waiting_bead_is_counted_once() {
    // The part records no order, a finding that holds it, and it is blocked
    // with nothing named.
    let mut t = SweepTest::new();
    t.city_beads = city_change("one-change", "build");
    let mut part = rig_part("one-change", "none");
    part[0]["status"] = json!("blocked");
    part[0]["updated_at"] = json!("2026-11-10T05:00:00Z");
    part[0]["metadata"] = json!({"weforge.plan.part":"1"});
    t.beads = part;
    let body = open_waits_body(t).unwrap();
    assert!(
        body.contains(": 1, in weforge-method, the oldest for 1d.\nFindings on features: 0.\n"),
        "{body}"
    );
}

#[test]
fn a_deferred_epic_with_no_date_is_counted_once() {
    let mut t = SweepTest::new();
    t.city_beads = city_change("one-change", "build");
    t.city_beads[0]["status"] = json!("deferred");
    t.city_beads[0]["updated_at"] = json!("2026-11-10T05:00:00Z");
    let body = open_waits_body(t).unwrap();
    assert!(
        body.contains(": 1, in the city, the oldest for 1d.\nFindings on features: 0.\n"),
        "{body}"
    );
}

#[test]
fn a_blocked_bead_with_an_entry_is_told_of_once_the_entry_is_met() {
    let waiting = json!({"id":"wm-waits", "status":"blocked", "issue_type":"task",
        "updated_at":"2026-11-10T05:00:00Z", "metadata":{"weforge.wait.for":"wm-on:closed"}});
    let on = json!({"id":"wm-on", "status":"open", "issue_type":"task",
        "updated_at":"2026-11-11T05:59:00Z"});
    let mut t = SweepTest::new();
    t.beads = vec![waiting.clone(), on];
    assert_eq!(open_waits_body(t), None);
    // Closed, the bead it named is listed no more; asked about, it is met.
    let mut t = SweepTest::new();
    t.beads = vec![waiting];
    t.roots.push(closed_bead("wm-on", false));
    let body = open_waits_body(t).unwrap();
    assert!(body.contains(": 1, in weforge-method"), "{body}");
}

const WAITING_PROPOSAL: &str = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0";

impl WakeTest {
    /// What `weforge-close build <root>` answers, once.
    fn close_answers(&mut self, root: &str, answer: Value) {
        if !self.h.bin.join("weforge-close").exists() {
            self.h.link("weforge-close");
        }
        let key = json!([
            "weforge-close",
            ["--city", self.city.to_str().unwrap(), "build", root]
        ])
        .to_string();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(answer);
    }

    /// The builds `weforge-close` was run for, in order.
    fn closes(&self) -> Vec<String> {
        self.h
            .calls()
            .iter()
            .filter(|call| call["tool"] == "weforge-close")
            .map(|call| call["argv"][3].as_str().unwrap().to_string())
            .collect()
    }
}

/// A root of a build that ended at its proposal: the helper's where it names
/// its caller, else the build's.
fn proposed_root(id: &str, caller: Option<&str>) -> Value {
    let mut metadata = json!({
        "gc.kind": "workflow",
        "gc.outcome": "pass",
        "gc.build.publish_reason": "proposed",
        "weforge.forge.propose.id": WAITING_PROPOSAL,
        "weforge.publish.slug": "owner-merge",
    });
    if let Some(caller) = caller {
        metadata["weforge.publish.caller_root"] = json!(caller);
    }
    bead(id, metadata)
}

/// The Mayor's mail of a proposal, whatever its words.
fn proposed_mail(t: &mut WakeTest) {
    use std::io::Write;
    let mut hash = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    hash.stdin
        .take()
        .unwrap()
        .write_all(WAITING_PROPOSAL.as_bytes())
        .unwrap();
    let hash = String::from_utf8(hash.wait_with_output().unwrap().stdout).unwrap();
    let dedup = format!("weforge.wake.closed.proposed.{}", &hash[..12]);
    t.answer(
        &[
            "mail",
            "send",
            "mayor",
            "--notify",
            "--from",
            "controller",
            "--dedup",
            &dedup,
            "-s",
            "*",
            "-m",
            "*",
            "--json",
        ],
        mail_ok(),
    );
}

fn waits_line() -> Value {
    json!({"stdout": format!("waits: part wm-p1: proposal {WAITING_PROPOSAL}\n")})
}

/// A run over `events`, with the rigs listed.
fn proposed_run(events: &[Value]) -> WakeTest {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    closed_watch(&mut t, 10, events);
    rigs(&mut t);
    t
}

/// The one mail's subject and body.
fn mail_words(t: &WakeTest) -> (String, String) {
    let sent = sent(t);
    assert_eq!(sent.len(), 1);
    let word = |flag: &str| {
        let at = sent[0].iter().position(|arg| arg == flag).unwrap();
        sent[0][at + 1].clone()
    };
    (word("-s"), word("-m"))
}

#[test]
fn a_proposed_build_runs_the_close_and_mails_once() {
    let mut t = proposed_run(&[
        closed_event(11, proposed_root("wm-t6", Some("wm-t1")), true),
        closed_event(12, proposed_root("wm-t1", None), false),
    ]);
    t.close_answers("wm-t1", waits_line());
    t.close_answers("wm-t1", waits_line());
    proposed_mail(&mut t);
    let output = run_closed(&t);
    success(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "mailed: build-proposed weforge-method\nfolded: build-proposed weforge-method\n"
    );
    assert_eq!(t.closes(), ["wm-t1", "wm-t1"]);
    assert_eq!(sent(&t).len(), 1);
    assert_eq!(closed_state(&t)["last_seq"], 12);
}

#[test]
fn a_pointer_that_died_still_leaves_a_record() {
    // The helper's root alone closes: the build's root is not read, and the
    // close that writes the record is run for it.
    let mut t = proposed_run(&[closed_event(
        11,
        proposed_root("wm-t6", Some("wm-t1")),
        true,
    )]);
    t.close_answers("wm-t1", waits_line());
    proposed_mail(&mut t);
    success(&run_closed(&t));
    assert_eq!(t.closes(), ["wm-t1"]);
    assert_eq!(sent(&t).len(), 1);
}

#[test]
fn a_proposed_end_is_not_mailed_as_a_failure() {
    let mut t = proposed_run(&[closed_event(11, proposed_root("wm-t1", None), false)]);
    t.close_answers("wm-t1", waits_line());
    proposed_mail(&mut t);
    let output = run_closed(&t);
    success(&output);
    let printed = String::from_utf8_lossy(&output.stdout);
    assert_eq!(printed, "mailed: build-proposed weforge-method\n");
    let (subject, body) = mail_words(&t);
    assert!(subject.starts_with("owner-merge: "), "{subject}");
    assert!(!subject.contains("failed"), "{subject}");
    assert!(body.contains("--label owner-merge"), "{body}");
    assert!(!body.contains("close build"), "{body}");
}

#[test]
fn a_close_that_fails_is_told_and_holds_no_event_back() {
    let mut t = proposed_run(&[closed_event(11, proposed_root("wm-t1", None), false)]);
    t.close_answers(
        "wm-t1",
        json!({"code": 1, "stderr": "close: cannot read wm-p1\n"}),
    );
    proposed_mail(&mut t);
    let output = run_closed(&t);
    assert_eq!(output.status.code(), Some(0));
    let (_, body) = mail_words(&t);
    assert!(body.contains("gc weforge-method close build"), "{body}");
    assert!(!body.contains("wm-"), "{body}");
    assert_eq!(closed_state(&t)["last_seq"], 11);
}

#[test]
fn the_mail_of_a_proposal_carries_no_store_id() {
    let mut t = proposed_run(&[closed_event(
        11,
        proposed_root("wm-t6", Some("wm-t1")),
        true,
    )]);
    // A close that found the proposal merged already says so in its mail.
    t.close_answers("wm-t1", json!({"stdout": "closed: part wm-p1\n"}));
    proposed_mail(&mut t);
    success(&run_closed(&t));
    let (subject, body) = mail_words(&t);
    for words in [&subject, &body] {
        assert!(!words.contains("wm-"), "{words}");
    }
}

/// A hand's bead that says it waits on `on`, blocked, as a hand sets it aside.
fn waits_on(t: &mut SweepTest, on: &str) {
    t.charge("blocked");
    t.beads[0]["started_at"] = json!("2026-11-11T05:10:00Z");
    t.beads[0]["metadata"]["weforge.wait.on"] = json!(on);
}

#[test]
fn a_hand_that_waits_on_its_owner_or_the_liaison_is_told_of_by_no_case() {
    // Live and idle past the quiet limit, then with no session. The bead is
    // old enough for the case of waits that name nothing, which passes it by.
    for on in ["owner", "liaison"] {
        for live in [true, false] {
            let mut t = SweepTest::new();
            waits_on(&mut t, on);
            t.beads[0]["updated_at"] = json!("2026-11-10T05:00:00Z");
            if live {
                t.session("active", "2026-11-11T05:00:00Z");
            }
            for now in ["2026-11-11T06:00:00Z", "2026-11-12T06:00:00Z"] {
                t.now = now.into();
                success(&t.run(None));
            }
            assert_eq!(t.mails(), 0, "{on} {live}: {:?}", t.sends());
        }
    }
}

#[test]
fn a_hand_s_wait_that_cannot_be_read_leaves_the_hand_to_the_sweep() {
    let mut t = SweepTest::new();
    waits_on(&mut t, "somebody");

    success(&t.run(Some("hand-gone")));

    assert_eq!(t.mails(), 1);
}

#[test]
fn a_blocked_hand_with_a_due_time_ahead_is_told_of_by_no_case() {
    let mut t = SweepTest::new();
    t.charge("blocked");
    t.session("active", "2026-11-11T05:00:00Z");
    t.beads[0]["due_at"] = json!("2026-11-11T07:00:00Z");

    success(&t.run(None));

    assert_eq!(t.mails(), 0);
}

#[test]
fn a_blocked_hand_with_a_due_time_passed_is_called_by_its_date() {
    let due = "2026-11-11T05:45:00Z";
    let mut t = SweepTest::new();
    t.charge("blocked");
    t.session("active", "2026-11-11T05:00:00Z");
    t.beads[0]["due_at"] = json!(due);
    t.answer_tell("check-due", &format!("wm-charge {due}"));

    success(&t.run(None));

    assert_eq!(
        t.told(),
        [wake_key("check-due", &format!("wm-charge {due}"))]
    );
}

#[test]
fn the_start_s_report_names_a_hand_that_waits_on_its_owner_and_reads_clean() {
    let alias = "weforge-method.loop-in-city-hand";
    for (on, named) in [("owner", true), ("liaison", false)] {
        let mut t = SweepTest::new();
        waits_on(&mut t, on);
        standing_running(&mut t, &["mayor", "liaison"]);
        log_events(&t, &[(1, STARTED, "")]);
        t.also.push("boot".into());

        success(&t.run(None));

        assert_eq!(t.mails(), 1, "{on}");
        let sends = t.sends();
        let send = mail_for(&sends, "boot", BOOT_START);
        let subject = &send[send.iter().position(|arg| arg == "-s").unwrap() + 1];
        assert!(subject.contains("clean"), "{on}: {subject}");
        let body = boot_report(&t, BOOT_START);
        assert!(!body.contains("every hand's bead has a session,"), "{body}");
        assert_eq!(body.contains(alias), named, "{on}: {body}");
        assert_eq!(body.contains("--no-attach"), named, "{on}: {body}");
    }
}

#[test]
fn a_design_that_waits_on_its_owner_is_offered_to_no_one() {
    // A change in its brainstorm, its phase's bead held by a hand that has no
    // session and waits on its owner: no case tells the Mayor to open it.
    let mut t = next_test();
    t.city_beads = city_change("a-change", "brainstorm");
    let phase = &mut t.city_beads[1];
    phase["status"] = json!("blocked");
    phase["assignee"] = json!("weforge-method.a-change");
    phase["started_at"] = json!("2026-11-11T05:00:00Z");
    phase["updated_at"] = json!("2026-11-10T05:00:00Z");
    phase["metadata"]["weforge.wait.on"] = json!("owner");

    for now in ["2026-11-11T06:00:00Z", "2026-11-12T06:30:00Z"] {
        t.now = now.into();
        success(&t.run(None));
    }

    assert!(
        t.sends().iter().all(|send| send[2] != "mayor"),
        "{:?}",
        t.sends()
    );
}

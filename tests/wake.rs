//! loop-in-city: the wake starts at the event head and reports later stops.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use support::Harness;

struct WakeTest {
    h: Harness,
    city: PathBuf,
    state: PathBuf,
    answers: Map<String, Value>,
}

impl WakeTest {
    fn new() -> Self {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        let state = h.root.path().join("state");
        fs::create_dir(&city).unwrap();
        fs::create_dir(&state).unwrap();
        Self {
            h,
            city,
            state,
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

    fn cursor(&self, seq: u64) {
        fs::write(
            self.state.join("wake-crashed.json"),
            json!({"last_seq": seq}).to_string(),
        )
        .unwrap();
    }

    fn recorded(&self) -> Value {
        serde_json::from_slice(&fs::read(self.state.join("wake-crashed.json")).unwrap()).unwrap()
    }

    fn watch(&mut self, after: &str, events: &[Value]) {
        let lines = events
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        self.answer(
            &[
                "events",
                "--watch",
                "--type",
                "session.crashed",
                "--after",
                after,
                "--timeout",
                "5s",
            ],
            json!({"stdout": format!("{lines}\n")}),
        );
    }

    fn mail_args(&self, name: &str, rig: &str, digest: &str) -> Vec<String> {
        vec![
            "mail".into(),
            "send".into(),
            "mayor".into(),
            "--notify".into(),
            "--from".into(),
            "weforge-wake".into(),
            "--dedup".into(),
            format!("weforge.wake.crashed.{digest}"),
            "-s".into(),
            format!("wake: a session crashed in {rig}"),
            "-m".into(),
            format!(
                "{name} crashed.\nRead gc --city {} session list; Gas City restarts a pool's worker and returns its claim.",
                self.city.display()
            ),
        ]
    }

    fn mail(&mut self, name: &str, rig: &str, digest: &str, answer: Value) {
        let args = self.mail_args(name, rig, digest);
        self.answer(&args.iter().map(String::as_str).collect::<Vec<_>>(), answer);
    }

    fn command(&self) -> Command {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        env.insert("GC_CITY".into(), self.city.display().to_string());
        env.insert("GC_PACK_STATE_DIR".into(), self.state.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        let mut command = Command::new(
            Path::new(env!("CARGO_BIN_EXE_weforge-test-double")).with_file_name("weforge-wake"),
        );
        command.current_dir(&self.city).env_clear().envs(env);
        command
    }

    fn run(&self) -> Output {
        self.command().arg("crashed").output().unwrap()
    }

    fn calls(&self) -> Vec<Vec<String>> {
        self.h
            .calls()
            .iter()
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

fn crash(seq: u64, id: &str, name: &str, template: &str, nested: bool) -> Value {
    let payload = json!({"session_id": id, "template": template, "reason": "private reason"});
    json!({"seq": seq, "subject": name, "message": "private pane text",
        "payload": if nested { json!({"bead": payload}) } else { payload }})
}

fn two_crashes() -> [Value; 2] {
    [
        crash(11, "session-one", "first worker", "alpha/pool/worker", true),
        crash(12, "session-two", "second worker", "beta/worker", false),
    ]
}

fn delivery() -> WakeTest {
    let mut t = WakeTest::new();
    t.cursor(10);
    t.watch("10", &two_crashes());
    t.mail(
        "first worker",
        "alpha",
        "664d53537fde",
        json!({"stdout": "sent\n"}),
    );
    t.mail(
        "second worker",
        "beta",
        "d689428adfc2",
        json!({"stdout": "sent\n"}),
    );
    t
}

fn success(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn each_crash_after_the_last_mails_once() {
    let t = delivery();
    let output = t.run();
    success(&output);
    assert_eq!(
        output.stdout,
        b"mailed: session-crashed alpha\nmailed: session-crashed beta\n"
    );
    assert_eq!(t.recorded()["last_seq"], 12);
    let calls = t.calls();
    assert_eq!(calls.len(), 3, "{calls:?}");
    assert_eq!(
        calls[1],
        t.mail_args("first worker", "alpha", "664d53537fde")
    );
    assert_eq!(
        calls[2],
        t.mail_args("second worker", "beta", "d689428adfc2")
    );
    let mut t = t;
    t.watch("12", &[]);
    let output = t.run();
    success(&output);
    assert_eq!(output.stdout, b"quiet: nothing stopped\n");
    assert_eq!(t.calls().len(), 4, "no repeat mail");
}

#[test]
fn a_payload_reads_nested_and_flat() {
    for nested in [true, false] {
        let mut t = WakeTest::new();
        t.cursor(10);
        t.watch(
            "10",
            &[crash(11, "session-city", "city worker", "worker", nested)],
        );
        t.mail("city worker", "the city", "14252d8f7713", json!({}));
        success(&t.run());
        assert_eq!(
            t.calls()[1],
            t.mail_args("city worker", "the city", "14252d8f7713")
        );
        assert_eq!(t.recorded()["last_seq"], 11);
    }
}

#[test]
fn the_mail_carries_no_id_and_no_pane() {
    let t = delivery();
    let output = t.run();
    success(&output);
    let calls = json!(t.calls()).to_string();
    let stdout = String::from_utf8_lossy(&output.stdout);
    for secret in [
        "session-one",
        "session-two",
        "private pane text",
        "private reason",
    ] {
        assert!(!calls.contains(secret), "arguments expose {secret}");
        assert!(!stdout.contains(secret), "stdout exposes {secret}");
    }
}

#[test]
fn a_failed_send_records_nothing_past_it() {
    let mut t = WakeTest::new();
    t.cursor(10);
    t.watch("10", &two_crashes());
    t.mail("first worker", "alpha", "664d53537fde", json!({}));
    t.mail(
        "second worker",
        "beta",
        "d689428adfc2",
        json!({"code": 1, "stderr": "mail unavailable\n"}),
    );
    let output = t.run();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("mail unavailable"));
    assert_eq!(t.recorded()["last_seq"], 11);
    assert_eq!(t.calls().len(), 3);
    t.answers.clear();
    t.watch("11", &[two_crashes()[1].clone()]);
    t.mail("second worker", "beta", "d689428adfc2", json!({}));
    success(&t.run());
    assert_eq!(t.recorded()["last_seq"], 12);
    assert_eq!(t.calls().len(), 5);
}

#[test]
fn a_relative_explicit_city_resolves_from_the_callers_directory() {
    let t = delivery();
    let output = t
        .command()
        .current_dir(t.h.root.path())
        .env("GC_CITY", "missing-city")
        .args(["crashed", "--city", "./city"])
        .output()
        .unwrap();
    success(&output);
    assert_eq!(t.recorded()["last_seq"], 12);
    assert_eq!(t.calls().len(), 3);
}

#[test]
fn a_relative_gc_city_resolves_from_the_callers_directory() {
    let t = delivery();
    let output = t
        .command()
        .current_dir(t.h.root.path())
        .env("GC_CITY", "./city")
        .arg("crashed")
        .output()
        .unwrap();
    success(&output);
    assert_eq!(t.recorded()["last_seq"], 12);
    assert_eq!(t.calls().len(), 3);
}

#[test]
fn no_state_dir_is_refused_with_2() {
    let t = WakeTest::new();
    let output = t
        .command()
        .env_remove("GC_PACK_STATE_DIR")
        .arg("crashed")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("GC_PACK_STATE_DIR"));
    assert!(t.calls().is_empty());
}

#[test]
fn no_city_is_refused_with_2() {
    let t = WakeTest::new();
    let output = t
        .command()
        .env_remove("GC_CITY")
        .arg("crashed")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("GC_CITY"));
    assert!(t.calls().is_empty());
}

#[test]
fn unreadable_or_invalid_state_seeds_again() {
    for unreadable in [true, false] {
        let mut t = WakeTest::new();
        let path = t.state.join("wake-crashed.json");
        if unreadable {
            std::os::unix::fs::symlink(t.state.join("missing"), &path).unwrap();
        } else {
            fs::write(&path, "invalid JSON").unwrap();
        }
        t.answer(&["events", "--seq"], json!({"stdout": "42\n"}));
        success(&t.run());
        assert_eq!(t.recorded()["last_seq"], 42);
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
    let output = t.run();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("events unavailable"));
    assert!(!t.state.join("wake-crashed.json").exists());
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn a_failed_watch_keeps_the_cursor() {
    let mut t = WakeTest::new();
    t.cursor(10);
    t.answer(
        &[
            "events",
            "--watch",
            "--type",
            "session.crashed",
            "--after",
            "10",
            "--timeout",
            "5s",
        ],
        json!({"code": 1, "stderr": "watch unavailable\n"}),
    );
    let output = t.run();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("watch unavailable"));
    assert_eq!(t.recorded()["last_seq"], 10);
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn a_bad_later_event_keeps_progress_and_exposes_no_payload() {
    let mut t = WakeTest::new();
    t.cursor(10);
    let mut events = two_crashes();
    events[1]["payload"]
        .as_object_mut()
        .unwrap()
        .remove("session_id");
    t.watch("10", &events);
    t.mail("first worker", "alpha", "664d53537fde", json!({}));
    let output = t.run();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(t.recorded()["last_seq"], 11);
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("has no session_id"));
    for private in [
        "private pane text",
        "private reason",
        "session-one",
        "session-two",
    ] {
        assert!(!error.contains(private));
    }
    assert_eq!(t.calls().len(), 2);
}

#[test]
fn a_stalled_command_is_bounded_and_creates_no_cursor() {
    let mut t = WakeTest::new();
    t.answer(
        &["events", "--seq"],
        json!({"stdout": "42\n", "sleep_after_secs": 25}),
    );
    let started = Instant::now();
    let output = t.run();
    assert_eq!(output.status.code(), Some(1));
    assert!(started.elapsed() < Duration::from_secs(25));
    assert!(String::from_utf8_lossy(&output.stderr).contains("timed out after 20s"));
    assert!(!t.state.join("wake-crashed.json").exists());
}

#[test]
fn an_explicit_city_overrides_the_environment() {
    let mut t = WakeTest::new();
    t.answer(&["events", "--seq"], json!({"stdout": "1\n"}));
    let output = t
        .command()
        .env("GC_CITY", "/wrong-city")
        .args(["crashed", "--city", t.city.to_str().unwrap()])
        .output()
        .unwrap();
    success(&output);
    assert_eq!(t.recorded()["last_seq"], 1);
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn closed_and_sweep_are_accepted_but_not_yet_implemented() {
    let t = WakeTest::new();
    for subcommand in ["closed", "sweep"] {
        let output = t.command().arg(subcommand).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(
            format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
            .contains("not yet")
        );
    }
    assert!(t.calls().is_empty());
}

#[test]
fn a_held_lock_makes_a_second_run_busy() {
    let mut t = WakeTest::new();
    t.cursor(10);
    t.watch("10", &two_crashes());
    // Each call stays within its bound, while together they hold the lock
    // for longer than the second run's 30-second wait.
    t.mail(
        "first worker",
        "alpha",
        "664d53537fde",
        json!({"sleep_secs": 17}),
    );
    t.mail(
        "second worker",
        "beta",
        "d689428adfc2",
        json!({"sleep_secs": 17}),
    );
    let mut first = t
        .command()
        .arg("crashed")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while t.h.calls().len() < 2 {
        assert!(
            first.try_wait().unwrap().is_none(),
            "first run exited before sending mail"
        );
        assert!(
            Instant::now() < deadline,
            "first run did not reach its mail call"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let started = Instant::now();
    let second = t.run();
    success(&second);
    assert!(started.elapsed() >= Duration::from_secs(30));
    assert!(String::from_utf8_lossy(&second.stdout).starts_with("busy:"));
    assert_eq!(t.recorded()["last_seq"], 10, "busy run writes no cursor");
    let output = first.wait_with_output().unwrap();
    success(&output);
    assert_eq!(t.recorded()["last_seq"], 12);
    assert_eq!(t.calls().len(), 3, "busy run calls no command");
}

#[test]
fn a_first_run_seeds_at_the_head_and_mails_nothing() {
    let h = Harness::new();
    h.link("gc");
    let city = h.root.path().join("city");
    let state = h.root.path().join("state");
    fs::create_dir(&city).unwrap();
    fs::create_dir(&state).unwrap();
    let city = city.to_str().unwrap();
    let head = json!(["--city", city, "events", "--seq"]);
    let mut answers = Map::new();
    answers.insert(
        json!(["gc", head]).to_string(),
        json!([{"stdout": "177464\n"}]),
    );
    // Old crashes are available, but the first run must never read them.
    let old = (1..=3)
        .map(|seq| {
            json!({
                "seq": seq,
                "subject": "old worker",
                "payload": {
                    "session_id": "old-session",
                    "template": "example/worker",
                    "reason": "exited"
                },
                "message": "old pane text"
            })
            .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n");
    answers.insert(
        json!([
            "gc",
            [
                "--city",
                city,
                "events",
                "--watch",
                "--type",
                "session.crashed",
                "--after",
                "0",
                "--timeout",
                "5s"
            ]
        ])
        .to_string(),
        json!([{"stdout": format!("{old}\n")}]),
    );
    let fixture = h.root.path().join("answers.json");
    fs::write(&fixture, Value::Object(answers).to_string()).unwrap();
    let mut env = h.env();
    env.insert("GC_CITY".into(), city.into());
    env.insert("GC_PACK_STATE_DIR".into(), state.display().to_string());
    env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
    env.insert("STUB_LOG".into(), h.log.display().to_string());
    // Resolve at runtime so the missing feature fails as a test assertion.
    let wake = Path::new(env!("CARGO_BIN_EXE_weforge-test-double")).with_file_name("weforge-wake");
    let output = Command::new(&wake)
        .arg("crashed")
        .current_dir(city)
        .env_clear()
        .envs(env)
        .output()
        .unwrap_or_else(|error| panic!("weforge-wake crashed must run: {error}"));
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"seeded: session.crashed at 177464\n");
    assert!(output.stderr.is_empty());
    let recorded: Value =
        serde_json::from_slice(&fs::read(state.join("wake-crashed.json")).unwrap()).unwrap();
    assert_eq!(recorded["last_seq"], 177464);
    let calls = h.calls();
    assert_eq!(
        calls.len(),
        1,
        "no watch or mail on the first run: {calls:?}"
    );
    assert_eq!(calls[0]["tool"], "gc");
    assert_eq!(calls[0]["argv"], head);
}

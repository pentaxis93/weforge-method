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
    assert!(!t.state.join("wake-crashed.json").exists());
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
fn sweep_is_accepted_but_not_yet_implemented() {
    let t = WakeTest::new();
    let output = t.command().arg("sweep").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .contains("not yet")
    );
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

// Closed-event tests use the same strict double; all store answers name a rig.
fn closed_cursor(t: &WakeTest, seq: u64) {
    fs::write(
        t.state.join("wake-closed.json"),
        json!({"last_seq":seq}).to_string(),
    )
    .unwrap();
}

fn closed_state(t: &WakeTest) -> Value {
    serde_json::from_slice(&fs::read(t.state.join("wake-closed.json")).unwrap()).unwrap()
}

fn closed_watch(t: &mut WakeTest, after: u64, events: &[Value]) {
    t.answer(
        &[
            "events",
            "--watch",
            "--type",
            "bead.closed",
            "--after",
            &after.to_string(),
            "--timeout",
            "5s",
        ],
        json!({"stdout": events.iter().map(Value::to_string).collect::<Vec<_>>().join("\n")}),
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

fn show(t: &mut WakeTest, id: &str, value: Value) {
    let rig = if id.starts_with("wf-") {
        "weforge"
    } else {
        "weforge-method"
    };
    answer_json(
        t,
        &["bd", "--rig", rig, "show", id, "--json"],
        json!([value]),
    );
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
    let lookup_rig = if root.starts_with("wf-") {
        "weforge"
    } else {
        rig
    };
    let mut body = format!(
        "A build {case} in {rig}.\nRead gc --city {} bd --rig {lookup_rig} list",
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
        "weforge-wake".into(),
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
    json!({"stdout":json!({"schema_version":"1","ok":true,"command":"mail.send","action":"send","id":"notice-one"}).to_string()})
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
        closed_event(
            15,
            bead(
                "wm-t6",
                json!({"gc.kind":"workflow","gc.outcome":"pass","weforge.publish.caller_root":"wm-t7"}),
            ),
            true,
        ),
        closed_event(16, bead("wm-t8", json!({"gc.outcome":"fail"})), true),
    ];
    closed_watch(&mut t, 10, &events);
    success(&t.command().arg("closed").output().unwrap());
    assert!(sent(&t).is_empty());
    assert_eq!(closed_state(&t)["last_seq"], 16);
    assert_eq!(t.calls().len(), 1);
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

#[test]
fn a_failure_after_the_first_was_read_mails_again() {
    let mut t = failed_build();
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
    assert_eq!(closed_state(&t)["last_seq"], 12);
    assert_eq!(closed_state(&t)["last_mail"]["wm-t1"], "notice-one");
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
        if !merge && !failure {
            continue;
        }
        rigs(&mut t);
        let mut root = b.clone();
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
                &[
                    "bd", "--rig", "weforge", "dep", "list", "wf-t2", "--type", "tracks", "--json",
                ],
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
fn a_failed_closed_send_keeps_progress_and_retries_the_same_incident() {
    let mut t = failed_build();
    inbox(&mut t, false);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        12,
        Some("loop-in-city"),
        json!({"code":1,"stderr":"mail service unavailable"}),
    );
    let output = t.command().arg("closed").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(closed_state(&t)["last_seq"], 11);
    assert_eq!(closed_state(&t)["last_mail"]["wm-t1"], "notice-one");
    t.answers.clear();
    closed_watch(
        &mut t,
        11,
        &[closed_event(
            12,
            bead(
                "wm-t2",
                json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
            ),
            true,
        )],
    );
    rigs(&mut t);
    show(
        &mut t,
        "wm-t1",
        bead(
            "wm-t1",
            json!({"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}),
        ),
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
    assert_eq!(closed_state(&t)["last_seq"], 12);
    let mails = sent(&t);
    assert_eq!(mails.len(), 3);
    assert_eq!(mails[1], mails[2], "retry uses the same dedup key");
    assert_ne!(
        mails[0], mails[1],
        "different event has a different dedup key"
    );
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
    closed_watch(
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

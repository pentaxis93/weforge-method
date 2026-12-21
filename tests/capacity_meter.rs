//! city-capacity: readers record gauges without exposing them in order output.

mod support;

use std::collections::HashMap;
use std::fs::{self, File, FileTimes};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Map, Value, json};
use support::Harness;
use weforge_method::clock::Utc;

const TOKEN: &str = "sk-ant-oat01-made-up-for-tests";
const NOW: &str = "2026-11-12T22:00:00Z";
/// agy's stored sign-in, under the home, which the reader looks for and never reads.
const AGY_TOKEN: &str = ".gemini/antigravity-cli/antigravity-oauth-token";
const AGY_SECRET: &str = "ya29.made-up-for-tests";
const AGY_ARGS: [&str; 6] = [
    "--output-format",
    "json",
    "--log-file",
    "/dev/null",
    "-p",
    "/usage",
];
/// The time the recorded `agy` sample was read at.
const AGY_NOW: &str = "2026-12-08T04:42:02Z";
const CURL_ARGS: [&str; 12] = [
    "--silent",
    "--show-error",
    "--fail-with-body",
    "--max-time",
    "30",
    "--config",
    "-",
    "-H",
    "anthropic-beta: oauth-2025-04-20",
    "-w",
    "\\n%{http_code}",
    "http://capacity.test/api/oauth/usage",
];

/// The arguments `curl` is run with to ask the supervisor whether the city is
/// ready (the city's directory is `city`, and no supervisor.toml names another
/// address).
const HEALTH_ARGS: [&str; 7] = [
    "--silent",
    "--show-error",
    "--max-time",
    "5",
    "--write-out",
    "\n%{http_code}",
    "http://127.0.0.1:8372/v0/city/city/health",
];

struct MeterTest {
    h: Harness,
    city: PathBuf,
    home: PathBuf,
    env: HashMap<String, String>,
    answers: Map<String, Value>,
}

impl MeterTest {
    fn new(claude: &str, codex: &str) -> Self {
        Self::with_gemini(claude, codex, "none")
    }

    fn with_gemini(claude: &str, codex: &str, gemini: &str) -> Self {
        let h = Harness::new();
        h.link("curl");
        h.link("agy");
        let city = h.root.path().join("city");
        let home = h.root.path().join("home");
        fs::create_dir(&city).unwrap();
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::create_dir_all(home.join(".gemini/antigravity-cli")).unwrap();
        fs::write(home.join(AGY_TOKEN), AGY_SECRET).unwrap();
        fs::write(
            home.join(".claude/.credentials.json"),
            json!({"claudeAiOauth": {"accessToken": TOKEN}}).to_string(),
        )
        .unwrap();
        fs::write(
            city.join("capacity.toml"),
            format!(
                r#"dir = "state"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
meters = {{ "claude:Fable" = {{ within = "claude", use = "design" }} }}
brainstorm_cost = 2
classes = {{}}
groups = {{}}
[providers.claude]
reader = "{claude}"
[providers.codex]
reader = "{codex}"
[providers.gemini]
reader = "{gemini}"
"#
            ),
        )
        .unwrap();
        let mut env = h.env();
        env.remove("CODEX_HOME");
        env.insert("HOME".into(), home.display().to_string());
        env.insert("GC_CITY".into(), city.display().to_string());
        env.insert("WEFORGE_NOW".into(), NOW.into());
        env.insert(
            "WEFORGE_CAPACITY_CLAUDE_URL".into(),
            "http://capacity.test".into(),
        );
        env.insert("STUB_LOG".into(), h.log.display().to_string());
        Self {
            h,
            city,
            home,
            env,
            answers: Map::new(),
        }
    }

    /// The supervisor answers the readiness question with `status`.
    fn health(&mut self, status: u16) {
        self.answers.insert(
            json!(["curl", HEALTH_ARGS]).to_string(),
            json!([{"stdout": format!("{{}}\n{status}")}]),
        );
    }

    fn is_health(call: &Value) -> bool {
        call["argv"] == json!(HEALTH_ARGS)
    }

    /// The double's calls other than the readiness question.
    fn calls(&self) -> Vec<Value> {
        let all = self.h.calls();
        all.into_iter()
            .filter(|call| !MeterTest::is_health(call))
            .collect()
    }

    fn claude() -> Self {
        Self::new("claude-oauth-usage", "none")
    }
    fn codex() -> Self {
        Self::new("none", "codex-session-files")
    }

    /// Gemini's reader alone, at the time the recorded sample was read.
    fn gemini() -> Self {
        let mut t = Self::with_gemini("none", "none", "agy-usage");
        t.env.insert("WEFORGE_NOW".into(), AGY_NOW.into());
        t
    }

    /// A `credit-ledger` provider, `gemini-api`, whose gate listens on the
    /// socket this returns; nothing listens until a [`gate`] is started.
    fn credit(&mut self) -> PathBuf {
        let socket = self.h.root.path().join("gate.sock");
        let path = self.city.join("capacity.toml");
        let mut table = fs::read_to_string(&path).unwrap();
        table.push_str(&format!(
            "[providers.gemini-api]\nreader = \"credit-ledger\"\nsocket = \"{}\"\n",
            socket.display()
        ));
        fs::write(path, table).unwrap();
        socket
    }

    /// `agy` answers the usage reading with `answer`.
    fn agy(&mut self, answer: Value) {
        self.answers
            .insert(json!(["agy", AGY_ARGS]).to_string(), json!([answer]));
    }

    /// `agy` prints `body` and exits 0.
    fn agy_ok(&mut self, body: &Value) {
        self.agy(json!({"stdout": body.to_string()}));
    }

    fn answer(&mut self, answer: Value) {
        self.answers
            .insert(json!(["curl", CURL_ARGS]).to_string(), json!([answer]));
    }

    fn ok(&mut self, body: Value) {
        self.answer(json!({"stdout": format!("{body}\n200")}));
    }

    fn run(&self) -> Output {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        Command::new(env!("CARGO_BIN_EXE_weforge-capacity"))
            .arg("meter")
            .env_clear()
            .envs(&self.env)
            .env("STUB_FIXTURE", fixture)
            .output()
            .unwrap()
    }

    /// As [`run`](Self::run), but a meter that has not ended within `limit`
    /// is killed and reaped and the test fails, so a meter that never
    /// returns fails an ordinary run and does not hang it.
    fn run_within(&self, limit: Duration) -> Output {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_weforge-capacity"))
            .arg("meter")
            .env_clear()
            .envs(&self.env)
            .env("STUB_FIXTURE", fixture)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let expires = Instant::now() + limit;
        while child.try_wait().unwrap().is_none() {
            if Instant::now() >= expires {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("the meter had not returned within {limit:?}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        child.wait_with_output().unwrap()
    }

    fn readings(&self) -> Vec<Value> {
        fs::read_to_string(self.city.join("state/readings.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn session(&self, name: &str, lines: &[Value], modified: u64) {
        let root = self
            .env
            .get("CODEX_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| self.home.join(".codex"));
        let dir = root.join("sessions/2026/11/12");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{name}.jsonl"));
        fs::write(
            &path,
            lines
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n"),
        )
        .unwrap();
        File::open(path)
            .unwrap()
            .set_times(
                FileTimes::new()
                    .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(modified)),
            )
            .unwrap();
    }

    fn no_secret(&self, output: &Output) {
        assert!(!String::from_utf8_lossy(&output.stdout).contains(TOKEN));
        assert!(!String::from_utf8_lossy(&output.stderr).contains(TOKEN));
        assert!(
            !fs::read_to_string(self.city.join("state/readings.jsonl"))
                .unwrap()
                .contains(TOKEN)
        );
        for call in self.calls() {
            assert!(!call["argv"].to_string().contains(TOKEN));
        }
    }

    fn failure(&self, output: &Output, kind: &str) {
        assert_eq!(
            output.status.code(),
            Some(0),
            "failed readings must still be written"
        );
        assert!(output.stderr.is_empty());
        assert_eq!(
            self.readings(),
            vec![json!({"at": NOW, "provider": "claude", "failure": kind})]
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("failed: claude {kind}\n")
        );
        self.no_secret(output);
    }
}

/// A credit pool's gate on `socket`: it takes one connection, reports the
/// line it is sent, and then answers `reply` and a newline, or, with none,
/// holds the connection open and says nothing until the `Gate` is dropped.
struct Gate {
    request: mpsc::Receiver<String>,
    _hold: mpsc::Sender<()>,
}

fn gate(socket: &Path, reply: Option<String>) -> Gate {
    let listener = UnixListener::bind(socket).unwrap();
    let (sender, request) = mpsc::channel();
    let (_hold, held) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut line = String::new();
        BufReader::new(stream.try_clone().unwrap())
            .read_line(&mut line)
            .unwrap();
        sender.send(line).unwrap();
        match reply {
            Some(reply) => writeln!(stream, "{reply}").unwrap(),
            None => {
                let _ = held.recv();
            }
        }
    });
    Gate { request, _hold }
}

/// The gate's `status` answer for `basis`, with fields the reader does not
/// take, which it ignores.
fn credit_status(basis: &str) -> Value {
    let data = match basis {
        "ledger-est" => json!({
            "remaining_micros": 41_250_000u64,
            "burn_24h_micros": 1_500_000u64,
            "burn_7d_micros": 9_000_000u64,
            "daily_rate_micros": 2_500_000u64,
            "days_remaining_est": 30,
            "anchored_at": "2026-11-01T00:00:00Z",
            "basis": "ledger-est",
            "assumed_grants": 1,
            "burn_anomaly": false,
            "model_drift": ["gemini-4-carbon"],
            "catalog_version": "2026-12-18",
            "spend_10m_micros": 0,
            "latched_402": false,
        }),
        "unconfigured" => json!({
            "remaining_micros": 0,
            "burn_24h_micros": 0,
            "burn_7d_micros": 0,
            "daily_rate_micros": 0,
            "basis": "unconfigured",
            "assumed_grants": 0,
            "burn_anomaly": false,
            "model_drift": [],
        }),
        _ => json!({
            "remaining_micros": 0,
            "burn_24h_micros": 3_000_000u64,
            "burn_7d_micros": 20_000_000u64,
            "daily_rate_micros": 3_000_000u64,
            "anchored_at": "2026-11-01T00:00:00Z",
            "basis": "exhausted-402",
            "assumed_grants": 1,
            "burn_anomaly": false,
            "model_drift": [],
            "latched_402": true,
        }),
    };
    json!({"ok": true, "data": data})
}

/// The meter run against a gate that answers `reply`.
fn credit_run(reply: Value) -> (MeterTest, Output, Gate) {
    let mut t = MeterTest::new("none", "none");
    let socket = t.credit();
    let gate = gate(&socket, Some(reply.to_string()));
    let output = t.run();
    (t, output, gate)
}

fn claude_body() -> Value {
    json!({
        "limits": [
            {"kind": "weekly_all", "percent": 86, "resets_at": "2026-11-13T14:00:01.481725+00:00"},
            {"kind": "weekly_scoped", "percent": 90, "resets_at": "2026-11-13T14:00:01.481872+00:00",
             "scope": {"model": {"id": null, "display_name": "Fable"}}}
        ],
        "seven_day_breakdown": {
            "window_started_at": "2026-11-06T14:00:01.481725+00:00",
            "as_of": "2026-11-12T21:53:13.513655+00:00"
        }
    })
}

/// A reading of `agy -p /usage --output-format json` recorded on the city's
/// host; it holds no account data.
fn agy_sample() -> Value {
    serde_json::from_str(include_str!("fixtures/capacity/agy-usage.json")).unwrap()
}

/// The sample's Gemini bucket `id`, to change in a test.
fn gemini_bucket<'a>(body: &'a mut Value, id: &str) -> &'a mut Value {
    body["command"]["data"]["groups"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .flat_map(|group| group["buckets"].as_array_mut().unwrap().iter_mut())
        .find(|bucket| bucket["id"] == id)
        .unwrap()
}

fn codex_event(percent: f64) -> Value {
    json!({"timestamp": "2026-11-12T21:59:00.123Z", "type": "event_msg", "payload": {
        "type": "token_count", "rate_limits": {
            "primary": {"used_percent": percent, "resets_at": Utc::parse("2026-11-13T22:00:00Z").unwrap().0, "window_minutes": 10080},
            "secondary": {"used_percent": 12.6, "resets_at": Utc::parse("2026-11-12T23:00:00Z").unwrap().0, "window_minutes": 300}
        }
    }})
}

#[test]
fn claude_s_two_limits_are_two_meters() {
    let mut t = MeterTest::claude();
    let mut body = claude_body();
    // Both breakdown timestamps take precedence over the fallbacks.
    body["seven_day_breakdown"]["window_started_at"] = json!("2026-11-06T15:00:01Z");
    body["as_of"] = json!("2026-11-12T21:59:00Z");
    t.ok(body);
    let output = t.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the meter must record the response"
    );
    assert_eq!(output.stdout, b"recorded: claude\nrecorded: claude:Fable\n");
    assert!(output.stderr.is_empty());
    let readings = t.readings();
    assert_eq!(readings.len(), 2);
    for (reading, (meter, percent)) in readings.iter().zip([("claude", 86), ("claude:Fable", 90)]) {
        assert_eq!(
            reading,
            &json!({
                "at": NOW, "provider": "claude", "meter": meter,
                "percent": percent, "resets_at": "2026-11-13T14:00:01Z",
                "window_seconds": 601200, "gauge_at": "2026-11-12T21:53:13Z"
            })
        );
    }
}

#[test]
fn claude_null_breakdown_reads_limits_with_response_time_or_now() {
    for response_time in [None, Some("2026-11-12T21:59:00.123+00:00")] {
        let mut t = MeterTest::claude();
        let mut body = claude_body();
        body["seven_day_breakdown"] = Value::Null;
        body["limits"][0]["percent"] = json!(0);
        body["limits"][1]["percent"] = json!(12);
        // A banked reset can give each limit a different window.
        body["limits"][1]["resets_at"] = json!("2026-11-19T21:30:00Z");
        if let Some(at) = response_time {
            body["as_of"] = json!(at);
        }
        t.ok(body);
        let output = t.run();
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(output.stdout, b"recorded: claude\nrecorded: claude:Fable\n");
        assert_eq!(
            t.readings(),
            vec![
                json!({"at": NOW, "provider": "claude", "meter": "claude", "percent": 0,
                    "resets_at": "2026-11-13T14:00:01Z", "window_seconds": 604800,
                    "gauge_at": if response_time.is_some() { "2026-11-12T21:59:00Z" } else { NOW }}),
                json!({"at": NOW, "provider": "claude", "meter": "claude:Fable", "percent": 12,
                    "resets_at": "2026-11-19T21:30:00Z", "window_seconds": 604800,
                    "gauge_at": if response_time.is_some() { "2026-11-12T21:59:00Z" } else { NOW }})
            ]
        );
    }
}

#[test]
fn claude_missing_breakdown_fields_use_independent_fallbacks() {
    for field in ["window_started_at", "as_of"] {
        for null in [false, true] {
            let mut t = MeterTest::claude();
            let mut body = claude_body();
            if null {
                body["seven_day_breakdown"][field] = Value::Null;
            } else {
                body["seven_day_breakdown"]
                    .as_object_mut()
                    .unwrap()
                    .remove(field);
            }
            t.ok(body);
            assert_eq!(t.run().status.code(), Some(0));
            let readings = t.readings();
            assert_eq!(readings.len(), 2);
            for (reading, percent) in readings.iter().zip([86, 90]) {
                assert_eq!(reading["percent"], percent);
                assert_eq!(reading["window_seconds"], 604800);
                assert_eq!(
                    reading["gauge_at"],
                    if field == "as_of" {
                        NOW
                    } else {
                        "2026-11-12T21:53:13Z"
                    }
                );
            }
        }
    }
}

#[test]
fn the_token_is_on_curl_s_stdin_alone() {
    let mut t = MeterTest::claude();
    t.ok(claude_body());
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    let calls = t.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["argv"], json!(CURL_ARGS));
    assert_eq!(
        calls[0]["stdin"],
        format!("header = \"Authorization: Bearer {TOKEN}\"\n")
    );
    t.no_secret(&output);
}

#[test]
fn a_401_is_unauthorized() {
    let mut t = MeterTest::claude();
    t.answer(json!({"stdout": "refused\n401", "code": 22}));
    t.failure(&t.run(), "unauthorized");
}

#[test]
fn a_403_is_unauthorized_and_other_http_statuses_are_named() {
    for (status, kind) in [(403, "unauthorized"), (429, "http-429"), (503, "http-503")] {
        let mut t = MeterTest::claude();
        t.answer(json!({"stdout": format!("refused\n{status}"), "code": 22}));
        t.failure(&t.run(), kind);
    }
}

#[test]
fn a_body_without_limits_is_shape() {
    for body in [json!({}), json!({"seven_day_breakdown": null})] {
        let mut t = MeterTest::claude();
        t.ok(body);
        t.failure(&t.run(), "shape");
    }
}

#[test]
fn incomplete_or_wrongly_typed_limits_are_shape() {
    let mut cases = vec![json!({"limits": []}), json!({"limits": {}})];
    for pointer in [
        "/limits/0/percent",
        "/limits/1/scope/model/display_name",
        "/limits/0/resets_at",
    ] {
        let mut body = claude_body();
        *body.pointer_mut(pointer).unwrap() = Value::Null;
        cases.push(body);
    }
    let mut body = claude_body();
    body["limits"][0]["percent"] = json!("86");
    cases.push(body);
    for body in cases {
        for null_breakdown in [false, true] {
            let mut body = body.clone();
            if null_breakdown {
                body["seven_day_breakdown"] = Value::Null;
            }
            let mut t = MeterTest::claude();
            t.ok(body);
            t.failure(&t.run(), "shape");
        }
    }
}

#[test]
fn curl_failing_is_unreachable() {
    let mut t = MeterTest::claude();
    t.answer(json!({"stderr": "connection failed", "code": 7}));
    t.failure(&t.run(), "unreachable");
}

#[test]
fn curl_stopped_at_its_own_time_is_a_timeout() {
    let mut t = MeterTest::claude();
    t.answer(json!({"stderr": "operation timed out", "code": 28}));
    t.failure(&t.run(), "timeout");
}

#[test]
fn a_city_not_yet_ready_ends_skipped() {
    let mut t = MeterTest::claude();
    t.health(404);
    t.ok(claude_body());
    let outcome = t.h.root.path().join("outcome.json");
    t.env.insert(
        "GC_ORDER_OUTCOME_FILE".into(),
        outcome.display().to_string(),
    );
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    let declared: Value = serde_json::from_str(&fs::read_to_string(&outcome).unwrap()).unwrap();
    assert_eq!(declared["outcome"], "skipped", "{declared}");
    assert!(
        declared["reason"]
            .as_str()
            .is_some_and(|why| !why.is_empty())
    );
    assert_eq!(declared["scopes"], json!([]));
    // Only the readiness question was asked; nothing was read or recorded.
    assert!(t.calls().is_empty());
    assert_eq!(t.h.calls().len(), 1);
    assert!(!t.city.join("state/readings.jsonl").exists());
}

#[test]
fn no_answer_is_not_a_city_starting() {
    // The double has no answer for the readiness question and fails it, as a
    // refused connection does: the run goes on as it always has.
    let mut t = MeterTest::claude();
    t.ok(claude_body());
    let outcome = t.h.root.path().join("outcome.json");
    t.env.insert(
        "GC_ORDER_OUTCOME_FILE".into(),
        outcome.display().to_string(),
    );
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    assert!(!outcome.exists());
    assert_eq!(t.calls().len(), 1);
    assert!(!t.readings().is_empty());
}

#[test]
fn no_credentials_file_is_no_credentials() {
    let t = MeterTest::claude();
    fs::remove_file(t.home.join(".claude/.credentials.json")).unwrap();
    t.failure(&t.run(), "no-credentials");
    assert!(t.calls().is_empty());
}

#[test]
fn unreadable_token_shapes_are_no_credentials() {
    for body in [
        "not json".to_string(),
        json!({"claudeAiOauth": {"accessToken": ""}}).to_string(),
        json!({"claudeAiOauth": {"accessToken": "bad\r\nheader"}}).to_string(),
    ] {
        let t = MeterTest::claude();
        fs::write(t.home.join(".claude/.credentials.json"), body).unwrap();
        t.failure(&t.run(), "no-credentials");
        assert!(t.calls().is_empty());
    }
}

#[test]
fn the_token_is_in_no_text_on_any_path() {
    for answer in [
        json!({"stdout": format!("{}\n200", claude_body())}),
        json!({"stdout": format!("{TOKEN}\n401"), "stderr": TOKEN, "code": 22}),
        json!({"stdout": format!("{{\"error\":\"{TOKEN}\"}}\n200")}),
        json!({"stdout": TOKEN, "stderr": TOKEN, "code": 28}),
    ] {
        let mut t = MeterTest::claude();
        t.answer(answer);
        let output = t.run();
        assert_eq!(output.status.code(), Some(0));
        t.no_secret(&output);
    }
}

#[test]
fn what_curl_echoes_reaches_no_text() {
    for slow in [false, true] {
        let mut t = MeterTest::claude();
        t.env
            .insert("WEFORGE_CAPACITY_CLAUDE_TIMEOUT_MS".into(), "40".into());
        if slow {
            // Emit before the delay, so the timeout discards already-written output.
            let double_dir = t.h.root.path().join("double");
            fs::create_dir(&double_dir).unwrap();
            symlink(
                env!("CARGO_BIN_EXE_weforge-test-double"),
                double_dir.join("curl"),
            )
            .unwrap();
            let wrapper = t.h.bin.join("curl");
            fs::remove_file(&wrapper).unwrap();
            let double = double_dir.join("curl");
            support::stand_in(
                &wrapper,
                &format!(
                    "#!/bin/sh\nprintf '%s\\n' '{TOKEN} 73%'\nprintf '%s\\n' '{TOKEN} 73%' >&2\nexec '{}' \"$@\"\n",
                    double.display()
                ),
            );
        }
        t.answer(
            json!({"stdout": format!("{TOKEN} 73%"), "stderr": format!("{TOKEN} 73%"),
            "code": if slow { 28 } else { 22 }, "sleep_secs": if slow { 2 } else { 0 }}),
        );
        let started = Instant::now();
        let output = t.run();
        if slow {
            assert!(
                started.elapsed() < Duration::from_secs(2),
                "the bound must stop curl before its answer"
            );
        }
        t.failure(&output, if slow { "timeout" } else { "unreachable" });
        assert!(!String::from_utf8_lossy(&output.stdout).contains("73"));
        assert!(!String::from_utf8_lossy(&output.stderr).contains("73"));
        assert!(!json!(t.readings()).to_string().contains("73"));
    }
}

#[test]
fn codex_s_newest_rate_limits_are_read() {
    let t = MeterTest::codex();
    t.session("old", &[codex_event(18.0)], 100);
    t.session(
        "new",
        &[
            codex_event(41.2),
            codex_event(62.6),
            json!({"not": "a gauge"}),
        ],
        200,
    );
    t.session("newest-without-gauge", &[json!({"rate_limits": null})], 300);
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        output.stdout,
        b"recorded: codex\nrecorded: codex:secondary\n"
    );
    let readings = t.readings();
    assert_eq!(
        readings,
        vec![
            json!({"at": NOW, "provider": "codex", "meter": "codex", "percent": 63,
            "resets_at": "2026-11-13T22:00:00Z", "window_seconds": 604800, "gauge_at": "2026-11-12T21:59:00Z"}),
            json!({"at": NOW, "provider": "codex", "meter": "codex:secondary", "percent": 13,
            "resets_at": "2026-11-12T23:00:00Z", "window_seconds": 18000, "gauge_at": "2026-11-12T21:59:00Z"})
        ]
    );
}

#[test]
fn codex_selects_the_newest_gauge_across_files_despite_a_later_non_gauge_write() {
    let t = MeterTest::codex();
    let older = codex_event(18.0);
    let mut newer = codex_event(62.6);
    newer["timestamp"] = json!("2026-11-12T21:59:30Z");
    newer["payload"]["rate_limits"]["secondary"]["used_percent"] = json!(28.0);
    t.session("newer-gauge", &[newer], 100);
    t.session("resumed", &[older, json!({"type": "non-gauge"})], 200);

    assert_eq!(t.run().status.code(), Some(0));
    let readings = t.readings();
    assert_eq!(readings.len(), 2);
    assert_eq!(readings[0]["percent"], 63);
    assert_eq!(readings[1]["percent"], 28);
    for reading in readings {
        assert_eq!(reading["gauge_at"], "2026-11-12T21:59:30Z");
    }
}

#[test]
fn codex_compares_fractional_gauge_timestamps_before_truncating_the_reading() {
    let t = MeterTest::codex();
    let mut older = codex_event(18.0);
    older["timestamp"] = json!("2026-11-12T21:59:00.10+00:00");
    let mut newer = codex_event(62.6);
    newer["timestamp"] = json!("2026-11-12T21:59:00.9Z");
    t.session("newer-gauge", &[newer], 100);
    t.session("resumed", &[older], 200);
    assert_eq!(t.run().status.code(), Some(0));
    assert_eq!(t.readings()[0]["percent"], 63);
    assert_eq!(t.readings()[0]["gauge_at"], "2026-11-12T21:59:00Z");
}

#[test]
fn a_passed_codex_reset_is_an_empty_window() {
    let t = MeterTest::codex();
    let mut event = codex_event(99.0);
    event["payload"]["rate_limits"]["primary"]["resets_at"] = json!(Utc::parse(NOW).unwrap().0);
    event["payload"]["rate_limits"]
        .as_object_mut()
        .unwrap()
        .remove("secondary");
    t.session("passed", &[event], 100);
    assert_eq!(t.run().status.code(), Some(0));
    assert_eq!(
        t.readings(),
        vec![
            json!({"at": NOW, "provider": "codex", "meter": "codex", "percent": 0,
        "window_seconds": 604800, "gauge_at": NOW})
        ]
    );
    // Its zero is from the reset, not from the report of 99 before it.
}

#[test]
fn no_codex_gauge_is_no_gauge() {
    let t = MeterTest::codex();
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"failed: codex no-gauge\n");
    assert_eq!(
        t.readings(),
        vec![json!({"at": NOW, "provider": "codex", "failure": "no-gauge"})]
    );
}

#[test]
fn codex_home_is_honored_and_only_the_ten_newest_files_are_searched() {
    let mut t = MeterTest::codex();
    t.env.insert(
        "CODEX_HOME".into(),
        t.h.root.path().join("codex").display().to_string(),
    );
    t.session("old-gauge", &[codex_event(10.0)], 1);
    for i in 2..=11 {
        t.session(&format!("empty-{i}"), &[json!({})], i);
    }
    assert_eq!(t.run().status.code(), Some(0));
    assert_eq!(t.readings()[0]["failure"], "no-gauge");
    t.session("current", &[codex_event(40.0)], 12);
    assert_eq!(t.run().status.code(), Some(0));
    assert_eq!(t.readings()[1]["meter"], "codex");
}

#[test]
fn the_meter_prints_no_figure() {
    let mut t = MeterTest::claude();
    t.ok(claude_body());
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    assert!(!output.stdout.iter().any(u8::is_ascii_digit));
    assert!(!output.stdout.contains(&b'%'));
    t.no_secret(&output);
}

#[test]
fn a_failed_reader_does_not_stop_the_other() {
    let mut t = MeterTest::new("claude-oauth-usage", "codex-session-files");
    t.answer(json!({"stdout": "refused\n401", "code": 22}));
    t.session("current", &[codex_event(40.0)], 100);
    // The credit pool's gate is not running, which fails it too.
    t.credit();
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    let readings = t.readings();
    assert_eq!(readings.len(), 4);
    assert_eq!(readings[0]["failure"], "unauthorized");
    assert_eq!(readings[1]["meter"], "codex");
    assert_eq!(readings[3]["failure"], "unreachable");
    assert!(readings.iter().all(|r| r["at"] == NOW));
    assert_eq!(
        output.stdout,
        b"failed: claude unauthorized\nrecorded: codex\nrecorded: codex:secondary\nfailed: gemini-api unreachable\n"
    );
}

#[test]
fn a_credit_gate_s_estimate_is_recorded_as_a_credit_reading() {
    let (t, output, _gate) = credit_run(credit_status("ledger-est"));
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, b"recorded: gemini-api\n");
    assert_eq!(
        t.readings(),
        vec![json!({
            "at": NOW,
            "provider": "gemini-api",
            "meter": "gemini-api",
            "remaining_micros": 41_250_000u64,
            "burn_24h_micros": 1_500_000u64,
            "burn_7d_micros": 9_000_000u64,
            "daily_rate_micros": 2_500_000u64,
            "days_remaining_est": 30,
            "anchored_at": "2026-11-01T00:00:00Z",
            "basis": "ledger-est",
            "assumed_grants": 1,
            "burn_anomaly": false,
            "model_drift": ["gemini-4-carbon"],
            "gauge_at": NOW,
        })]
    );
}

#[test]
fn an_unconfigured_credit_gate_is_recorded_with_no_anchor() {
    let (t, output, _gate) = credit_run(credit_status("unconfigured"));
    assert_eq!(output.stdout, b"recorded: gemini-api\n");
    assert_eq!(
        t.readings(),
        vec![json!({
            "at": NOW,
            "provider": "gemini-api",
            "meter": "gemini-api",
            "remaining_micros": 0,
            "burn_24h_micros": 0,
            "burn_7d_micros": 0,
            "daily_rate_micros": 0,
            "basis": "unconfigured",
            "assumed_grants": 0,
            "burn_anomaly": false,
            "model_drift": [],
            "gauge_at": NOW,
        })]
    );
}

#[test]
fn an_exhausted_credit_gate_is_recorded_as_exhausted_402() {
    let (t, output, _gate) = credit_run(credit_status("exhausted-402"));
    assert_eq!(output.stdout, b"recorded: gemini-api\n");
    let readings = t.readings();
    assert_eq!(readings.len(), 1);
    assert_eq!(readings[0]["basis"], "exhausted-402");
    assert_eq!(readings[0]["remaining_micros"], 0);
    assert_eq!(readings[0]["burn_24h_micros"], 3_000_000u64);
    assert_eq!(readings[0]["gauge_at"], NOW);
}

#[test]
fn the_credit_request_is_the_status_line_alone() {
    let (_t, output, gate) = credit_run(credit_status("ledger-est"));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(gate.request.try_recv().unwrap(), "{\"op\":\"status\"}\n");
}

#[test]
fn no_credit_socket_is_unreachable() {
    let mut t = MeterTest::new("none", "none");
    t.credit();
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"failed: gemini-api unreachable\n");
    assert_eq!(
        t.readings(),
        vec![json!({"at": NOW, "provider": "gemini-api", "failure": "unreachable"})]
    );
}

#[test]
fn a_credit_gate_that_never_answers_is_a_timeout_within_the_bound() {
    let mut t = MeterTest::new("none", "none");
    let socket = t.credit();
    let _gate = gate(&socket, None);
    let started = std::time::Instant::now();
    let output = t.run();
    let took = started.elapsed();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"failed: gemini-api timeout\n");
    assert_eq!(
        t.readings(),
        vec![json!({"at": NOW, "provider": "gemini-api", "failure": "timeout"})]
    );
    assert!(took >= Duration::from_secs(2), "{took:?}");
    assert!(took < Duration::from_secs(6), "{took:?}");
}

/// A gate whose queue of waiting connections is full and which never takes
/// one: the connections held in the queue come back with the listener. The
/// listener's backlog is lowered to zero so that one connection fills it.
fn full_gate(socket: &Path) -> (UnixListener, Vec<std::os::fd::OwnedFd>) {
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    let listener = UnixListener::bind(socket).unwrap();
    // SAFETY: the descriptor is the listener's own, which stays open.
    assert_eq!(unsafe { libc::listen(listener.as_raw_fd(), 0) }, 0);
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (slot, byte) in address
        .sun_path
        .iter_mut()
        .zip(socket.as_os_str().as_encoded_bytes())
    {
        *slot = *byte as libc::c_char;
    }
    let mut fillers = Vec::new();
    loop {
        // SAFETY: plain socket calls; the descriptor is owned at once.
        let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_NONBLOCK, 0) };
        assert!(fd >= 0);
        let fd = unsafe { OwnedFd::from_raw_fd(fd) };
        let connected = unsafe {
            libc::connect(
                fd.as_raw_fd(),
                (&raw const address).cast(),
                std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t,
            )
        };
        if connected != 0 {
            // The queue is full: this connection would have to wait.
            return (listener, fillers);
        }
        fillers.push(fd);
        assert!(fillers.len() < 1024, "the queue never filled");
    }
}

#[test]
fn a_credit_gate_that_cannot_take_a_connection_is_a_timeout_within_the_bound() {
    let mut t = MeterTest::new("none", "none");
    let socket = t.credit();
    let _full = full_gate(&socket);
    let started = Instant::now();
    let output = t.run_within(Duration::from_secs(10));
    let took = started.elapsed();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"failed: gemini-api timeout\n");
    assert_eq!(
        t.readings(),
        vec![json!({"at": NOW, "provider": "gemini-api", "failure": "timeout"})]
    );
    assert!(took >= Duration::from_secs(2), "{took:?}");
    assert!(took < Duration::from_secs(6), "{took:?}");
}

#[test]
fn a_credit_answer_that_is_not_a_status_is_shape() {
    let status = credit_status("ledger-est");
    let mut wrong_type = status.clone();
    wrong_type["data"]["remaining_micros"] = json!("41.25");
    let mut no_basis = status.clone();
    no_basis["data"].as_object_mut().unwrap().remove("basis");
    let mut no_ok = status.clone();
    no_ok.as_object_mut().unwrap().remove("ok");
    // The fields that drive the wake's transitions are the gate's to give: a
    // reply without one is not a status, and no default stands in for it.
    let without = |field: &str| {
        let mut reply = status.clone();
        reply["data"].as_object_mut().unwrap().remove(field);
        reply
    };
    let with_basis = |basis: &str| {
        let mut reply = status.clone();
        reply["data"]["basis"] = json!(basis);
        reply
    };
    for reply in [
        json!("this is not json"),
        json!({"ok": false, "error": {"code": "no-key"}}),
        no_ok,
        wrong_type,
        no_basis,
        without("assumed_grants"),
        without("burn_anomaly"),
        without("model_drift"),
        // A basis the gate's contract does not name is not a status: the card
        // and the wake would take it for an ordinary balance.
        with_basis("exhausted-420"),
        with_basis("Ledger-Est"),
        with_basis(""),
        json!({"ok": true}),
    ] {
        let text = match &reply {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        let mut t = MeterTest::new("none", "none");
        let socket = t.credit();
        let _gate = gate(&socket, Some(text.clone()));
        let output = t.run();
        assert_eq!(output.status.code(), Some(0), "{text}");
        assert_eq!(output.stdout, b"failed: gemini-api shape\n", "{text}");
        assert_eq!(
            t.readings(),
            vec![json!({"at": NOW, "provider": "gemini-api", "failure": "shape"})],
            "{text}"
        );
    }
}

#[test]
fn a_none_reader_records_nothing() {
    let t = MeterTest::new("none", "none");
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    assert!(t.readings().is_empty());
    assert!(t.calls().is_empty());
}

#[test]
fn a_readings_write_failure_exits_one_without_recorded_lines() {
    let mut t = MeterTest::claude();
    t.ok(claude_body());
    fs::write(t.city.join("state"), "a file blocks the directory").unwrap();
    let output = t.run();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&output.stderr).contains(TOKEN));
}

#[test]
fn gemini_s_weekly_and_five_hour_windows_are_two_meters() {
    let mut t = MeterTest::gemini();
    t.agy_ok(&agy_sample());
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(
        output.stdout,
        b"recorded: gemini\nrecorded: gemini:Five-hour\n"
    );
    // The Claude and GPT group is not read: the city runs no work on it.
    assert_eq!(
        t.readings(),
        vec![
            json!({"at": AGY_NOW, "provider": "gemini", "meter": "gemini", "percent": 1,
                "resets_at": "2026-12-15T04:42:02Z", "window_seconds": 604800,
                "gauge_at": AGY_NOW}),
            json!({"at": AGY_NOW, "provider": "gemini", "meter": "gemini:Five-hour",
                "percent": 1, "resets_at": "2026-12-08T09:42:02Z", "window_seconds": 18000,
                "gauge_at": AGY_NOW}),
        ]
    );
}

#[test]
fn gemini_s_used_share_is_what_remains_taken_from_the_whole() {
    let mut t = MeterTest::gemini();
    let mut body = agy_sample();
    gemini_bucket(&mut body, "gemini-weekly")["remaining_fraction"] = json!(0);
    gemini_bucket(&mut body, "gemini-5h")["remaining_fraction"] = json!(0.375);
    t.agy_ok(&body);
    assert_eq!(t.run().status.code(), Some(0));
    let readings = t.readings();
    assert_eq!(readings[0]["percent"], 100);
    assert_eq!(readings[1]["percent"], 63);
}

#[test]
fn agy_is_run_with_file_storage_from_the_root_and_its_log_sent_nowhere() {
    let mut t = MeterTest::gemini();
    t.agy_ok(&agy_sample());
    let output = t.run();
    assert_eq!(output.status.code(), Some(0));
    let calls = t.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["tool"], "agy");
    assert_eq!(calls[0]["argv"], json!(AGY_ARGS));
    assert_eq!(calls[0]["cwd"], "/");
    assert_eq!(calls[0]["stdin"], "");
    assert_eq!(
        calls[0]["agy_env"]["AGY_CLI_FORCE_FILE_TOKEN_STORAGE"],
        "true"
    );
}

#[test]
fn a_passed_or_unset_gemini_reset_is_no_reset() {
    // An unused window reads as a reset at the epoch.
    for reset in ["1970-01-01T00:00:00Z", AGY_NOW] {
        let mut t = MeterTest::gemini();
        let mut body = agy_sample();
        gemini_bucket(&mut body, "gemini-5h")["reset_time"] = json!(reset);
        t.agy_ok(&body);
        assert_eq!(t.run().status.code(), Some(0));
        let five = &t.readings()[1];
        assert_eq!(five["meter"], "gemini:Five-hour");
        assert_eq!(five["percent"], 1);
        assert!(five.get("resets_at").is_none(), "{five}");
    }
}

#[test]
fn a_five_hour_window_that_cannot_be_read_leaves_the_weekly() {
    // agy has shown the five-hour window as disabled while the weekly is
    // spent, in a shape not yet recorded; the weekly is the line.
    for change in ["remove", "null"] {
        let mut t = MeterTest::gemini();
        let mut body = agy_sample();
        let bucket = gemini_bucket(&mut body, "gemini-5h");
        match change {
            "remove" => *bucket = json!({"id": "gemini-other"}),
            _ => bucket["remaining_fraction"] = Value::Null,
        }
        t.agy_ok(&body);
        let output = t.run();
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(output.stdout, b"recorded: gemini\n");
        assert_eq!(t.readings().len(), 1);
    }
}

fn gemini_failure(t: &MeterTest, output: &Output, kind: &str) {
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(
        t.readings(),
        vec![json!({"at": AGY_NOW, "provider": "gemini", "failure": kind})]
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("failed: gemini {kind}\n")
    );
}

#[test]
fn an_unreadable_weekly_window_is_shape() {
    let mut cases = Vec::new();
    for (field, value) in [
        ("remaining_fraction", Value::Null),
        ("remaining_fraction", json!("0.5")),
        ("remaining_fraction", json!(1.5)),
        ("remaining_fraction", json!(-0.1)),
        ("reset_time", Value::Null),
        ("reset_time", json!("next week")),
        ("window", json!("fortnightly")),
    ] {
        let mut body = agy_sample();
        gemini_bucket(&mut body, "gemini-weekly")[field] = value;
        cases.push(body);
    }
    let mut body = agy_sample();
    gemini_bucket(&mut body, "gemini-weekly")["id"] = json!("gemini-monthly");
    cases.push(body);
    cases.push(json!({"status": "SUCCESS", "command": {"name": "usage"}}));
    for body in cases {
        let mut t = MeterTest::gemini();
        t.agy_ok(&body);
        gemini_failure(&t, &t.run(), "shape");
    }
    let mut t = MeterTest::gemini();
    t.agy(json!({"stdout": "not json"}));
    gemini_failure(&t, &t.run(), "shape");
}

#[test]
fn agy_s_failures_have_safe_kinds() {
    for (answer, kind) in [
        (
            json!({"stdout": json!({"status": "ERROR", "error": "authentication failed or timed out"}).to_string()}),
            "unauthorized",
        ),
        (
            json!({"stdout": json!({"status": "ERROR", "error": "quota service unavailable"}).to_string()}),
            "unreachable",
        ),
        (json!({"stderr": "agy: crashed", "code": 3}), "unreachable"),
        // Its answer is not taken from a run that failed.
        (
            json!({"stdout": agy_sample().to_string(), "code": 1}),
            "unreachable",
        ),
    ] {
        let mut t = MeterTest::gemini();
        t.agy(answer);
        gemini_failure(&t, &t.run(), kind);
    }
}

#[test]
fn no_stored_sign_in_is_no_credentials_and_agy_is_not_run() {
    // Without one, agy waits for a sign-in until it is killed.
    let t = MeterTest::gemini();
    fs::remove_file(t.home.join(AGY_TOKEN)).unwrap();
    gemini_failure(&t, &t.run(), "no-credentials");
    assert!(t.calls().is_empty());
}

#[test]
fn a_slow_agy_is_stopped_at_its_bound() {
    let mut t = MeterTest::gemini();
    t.env
        .insert("WEFORGE_CAPACITY_AGY_TIMEOUT_MS".into(), "40".into());
    t.agy(json!({"stdout": agy_sample().to_string(), "sleep_secs": 2}));
    let started = Instant::now();
    let output = t.run();
    assert!(started.elapsed() < Duration::from_secs(2));
    gemini_failure(&t, &output, "timeout");
}

#[test]
fn what_agy_prints_reaches_no_text() {
    let mut t = MeterTest::gemini();
    t.agy(json!({"stdout": format!("{AGY_SECRET} 73%"), "stderr": format!("{AGY_SECRET} 73%")}));
    let output = t.run();
    gemini_failure(&t, &output, "shape");
    for text in [
        String::from_utf8_lossy(&output.stdout).into_owned(),
        fs::read_to_string(t.city.join("state/readings.jsonl")).unwrap(),
    ] {
        assert!(!text.contains(AGY_SECRET) && !text.contains("73"));
    }
}

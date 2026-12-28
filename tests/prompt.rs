//! `gc weforge-method prompt` lists the sessions that wait on a prompt and
//! answers one. Each scenario runs the program, `weforge-prompt`, with
//! the test double linked as `gc`, the supervisor's stand-in for the city's
//! API, and a temporary city, so that nothing reaches the city of the machine
//! the tests run on.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::{Harness, Supervisor};

/// What the double's pending prompt shows in its dialog.
const PROMPT_MARKER: &str = "synthetic-prompt-marker-4f2a";

struct PromptTest {
    h: Harness,
    city: PathBuf,
    /// The supervisor's API, serving the city's pending list.
    supervisor: Supervisor,
    answers: Map<String, Value>,
}

impl PromptTest {
    fn new() -> Self {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        let supervisor = Supervisor::new(h.root.path());
        supervisor.pending("city", &[], PROMPT_MARKER);
        Self {
            h,
            city,
            supervisor,
            answers: Map::new(),
        }
    }

    /// The double's answer to one `gc` call, by its arguments after
    /// `--city <city>`.
    fn answer(&mut self, args: &[&str], stdout: &str) {
        let mut full = vec!["--city", self.city.to_str().unwrap()];
        full.extend_from_slice(args);
        let key = json!(["gc", full]).to_string();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": stdout}));
    }

    /// The city's open sessions, as `gc session list --json` gives them.
    fn sessions(&mut self, rows: &[Value]) {
        self.answer(
            &["session", "list", "--json"],
            &json!({"sessions": rows}).to_string(),
        );
    }

    /// What `gc session peek <alias> --lines 40` shows of a session's pane.
    fn pane(&mut self, alias: &str, text: &str) {
        self.answer(&["session", "peek", alias, "--lines", "40"], text);
    }

    /// Run `weforge-prompt <args>` in the city.
    fn run(&self, args: &[&str]) -> Output {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        env.insert("GC_CITY".into(), self.city.display().to_string());
        env.insert("GC_HOME".into(), self.supervisor.home.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        // A `curl` double reaches the supervisor's stand-in as the real one.
        env.insert(
            "STUB_CURL_LOOPBACK".into(),
            self.supervisor.endpoint.port.to_string(),
        );
        Command::new(env!("CARGO_BIN_EXE_weforge-prompt"))
            .args(args)
            .current_dir(&self.city)
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }
}

/// A session row that is running, as the session list gives it.
fn session(id: &str, alias: &str, template: &str) -> Value {
    json!({"id": id, "alias": alias, "template": template, "closed": false,
        "state": "active", "last_active": "2026-11-11T05:59:00Z",
        "created_at": "2026-11-11T05:00:00Z"})
}

fn success(output: &Output) -> String {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn the_list_shows_each_waiting_session_s_pane() {
    let pool_worker = "weforge-method/superpowers.implementer-1";
    let mut t = PromptTest::new();
    // Two sessions wait: a pool worker, then the Mayor. Neither is a hand, so
    // the list reads no bead.
    t.supervisor.pending(
        "city",
        &[("s-pool", "req-1"), ("s-mayor", "req-2")],
        PROMPT_MARKER,
    );
    t.sessions(&[
        session(
            "s-pool",
            pool_worker,
            "weforge-method/superpowers.implementer",
        ),
        session("s-mayor", "mayor", "mayor"),
    ]);
    t.pane(
        pool_worker,
        "pane-of-the-pool-worker\nDo you want to proceed?",
    );
    t.pane("mayor", "pane-of-the-mayor\nDo you want to proceed?");

    let out = success(&t.run(&["list"]));

    // Each session has a line that names its alias, its kind of session and
    // the prompt's request ID, and its pane's text follows it, before the next
    // session's line.
    let header = |request: &str, alias: &str, kind: &str| {
        let (at, line) = out
            .lines()
            .enumerate()
            .find(|(_, line)| line.contains(request))
            .unwrap_or_else(|| panic!("no line names {request}:\n{out}"));
        assert!(line.contains(alias), "{line:?} does not name {alias}");
        assert!(line.contains(kind), "{line:?} does not name {kind}");
        at
    };
    let pool = header("req-1", pool_worker, "pool-worker");
    let mayor = header("req-2", "mayor", "mayor");
    let lines: Vec<&str> = out.lines().collect();
    let between = |from: usize, to: usize, text: &str| {
        assert!(
            lines[from + 1..to].iter().any(|line| line.contains(text)),
            "{text:?} is not between lines {from} and {to}:\n{out}"
        );
    };
    between(pool, mayor, "pane-of-the-pool-worker");
    between(mayor, lines.len(), "pane-of-the-mayor");

    // The sessions are read from the city's own store, whose rows say which are
    // closed.
    let calls = t.h.calls();
    let listed = calls.iter().find(|call| call["argv"][2] == "session");
    assert_eq!(listed.unwrap()["gc_env"]["GC_NO_API"], "1");

    // Listing reads and changes nothing: it asks the API by GET alone and
    // mails no one.
    assert!(
        t.supervisor
            .asked()
            .iter()
            .all(|(method, _)| method == "GET"),
        "{:?}",
        t.supervisor.asked()
    );
    assert!(
        t.h.calls().iter().all(|call| call["argv"][2] != "mail"),
        "{:?}",
        t.h.calls()
    );
}

/// Two sessions wait, a pool worker then the Mayor, as the first test has them.
fn two_waiting() -> PromptTest {
    let pool_worker = "weforge-method/superpowers.implementer-1";
    let mut t = PromptTest::new();
    t.supervisor.pending(
        "city",
        &[("s-pool", "req-1"), ("s-mayor", "req-2")],
        PROMPT_MARKER,
    );
    t.sessions(&[
        session(
            "s-pool",
            pool_worker,
            "weforge-method/superpowers.implementer",
        ),
        session("s-mayor", "mayor", "mayor"),
    ]);
    t.pane(pool_worker, "pane-of-the-pool-worker");
    t.pane("mayor", "pane-of-the-mayor");
    t
}

#[test]
fn the_list_is_json_with_its_flag() {
    let t = two_waiting();
    let out = success(&t.run(&["list", "--json"]));
    let list: Value = serde_json::from_str(&out).unwrap_or_else(|_| panic!("not JSON:\n{out}"));
    assert_eq!(
        list,
        json!([
            {"alias": "weforge-method/superpowers.implementer-1", "kind": "pool-worker",
             "request_id": "req-1", "options": ["Yes", "No"],
             "pane": "pane-of-the-pool-worker"},
            {"alias": "mayor", "kind": "mayor", "request_id": "req-2",
             "options": ["Yes", "No"], "pane": "pane-of-the-mayor"},
        ])
    );
}

#[test]
fn a_hand_is_shown_by_its_charge_s_record() {
    let alias = "weforge-method.loop-in-city-hand";
    let mut t = PromptTest::new();
    t.supervisor
        .pending("city", &[("s-hand", "req-1")], PROMPT_MARKER);
    t.sessions(&[session("s-hand", alias, "weforge-method/hand")]);
    t.pane(alias, "pane-of-the-hand");
    // The rigs, and the open beads of each scope, read for the one hand.
    t.answer(
        &["rig", "list", "--json"],
        &json!({"rigs": [{"name": "weforge-method", "prefix": "wm", "hq": false}]}).to_string(),
    );
    let open = [
        "--json",
        "-n",
        "0",
        "--include-ephemeral",
        "--exclude-type",
        "session,message",
        "--status",
        "open,in_progress,blocked,deferred",
    ];
    let mut city = vec!["bd", "list"];
    city.extend(open);
    t.answer(&city, "[]");
    let mut rig = vec!["bd", "--rig", "weforge-method", "list"];
    rig.extend(open);
    t.answer(
        &rig,
        &json!([{"id": "wm-charge", "status": "in_progress", "assignee": alias,
            "comment_count": 1}])
        .to_string(),
    );
    t.answer(
        &["bd", "--rig", "weforge-method", "comments", "wm-charge", "--json"],
        &json!([{"id": "c-1", "author": "mayor", "created_at": "2026-11-11T05:00:00Z",
            "text": format!("Charge for {alias}\nWorks: with a person\nCharge: below\nDo the work.")}])
        .to_string(),
    );
    let out = success(&t.run(&["list"]));
    let header = out
        .lines()
        .find(|line| line.contains("req-1"))
        .unwrap_or_else(|| panic!("no line names req-1:\n{out}"));
    assert!(header.contains("hand-with-person"), "{header:?}");
}

#[test]
fn a_list_that_is_not_whole_is_shown_and_fails() {
    for (items, shown) in [
        (json!([]), ""),
        (
            json!([{"session_id": "s-mayor", "request_id": "req-2"}]),
            "req-2",
        ),
    ] {
        let mut t = two_waiting();
        t.supervisor.pending_body(
            "city",
            &json!({"items": items, "partial": true}).to_string(),
        );
        t.pane("mayor", "pane-of-the-mayor");

        let output = t.run(&["list"]);

        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let out = String::from_utf8_lossy(&output.stdout);
        assert!(
            out.contains(shown) && !out.contains("no session waits"),
            "{out}"
        );
        assert_eq!(out.is_empty(), shown.is_empty(), "{out}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("could not ask every session"), "{stderr}");
    }
}

/// The path the API answers a session's prompt at.
const RESPOND: &str = "/v0/city/city/session/s-pool/respond";

#[test]
fn an_answer_posts_the_action_and_request() {
    let alias = "weforge-method/superpowers.implementer-1";
    let mut t = PromptTest::new();
    t.sessions(&[session(
        "s-pool",
        alias,
        "weforge-method/superpowers.implementer",
    )]);
    t.supervisor
        .endpoint
        .serve_body(RESPOND, "{\"status\":\"accepted\"}");
    let out = success(&t.run(&["answer", alias, "deny", "--request", "req-1"]));
    // Upstream's answer is printed.
    assert!(out.contains("accepted"), "{out}");
    let posts: Vec<_> = t
        .supervisor
        .endpoint
        .requests()
        .into_iter()
        .filter(|request| request.method == "POST")
        .collect();
    assert_eq!(posts.len(), 1, "{posts:?}");
    assert_eq!(posts[0].path, RESPOND);
    let body: Value = serde_json::from_str(&posts[0].body).unwrap();
    assert_eq!(body, json!({"action": "deny", "request_id": "req-1"}));
}

#[test]
fn a_refused_answer_exits_1() {
    let alias = "weforge-method/superpowers.implementer-1";
    let mut t = PromptTest::new();
    t.sessions(&[session(
        "s-pool",
        alias,
        "weforge-method/superpowers.implementer",
    )]);
    // The API answers 409 to a request that is not the session's present one.
    t.supervisor.endpoint.answer(&[409]);
    let output = t.run(&["answer", alias, "approve", "--request", "req-0"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("refused"), "{stderr}");
}

#[test]
fn an_unknown_action_is_refused_before_any_call() {
    let t = PromptTest::new();
    let output = t.run(&["answer", "mayor", "approve_always", "--request", "req-1"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(t.h.calls().is_empty(), "{:?}", t.h.calls());
    assert!(
        t.supervisor.asked().is_empty(),
        "{:?}",
        t.supervisor.asked()
    );
}

#[test]
fn a_help_file_exists_for_each_form() {
    // The command has a help file and a launcher that runs the program, and
    // the program has help for each form it parses.
    let command = Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/prompt");
    let help = fs::read_to_string(command.join("help.md")).expect("commands/prompt/help.md");
    assert!(!help.trim().is_empty());
    let launcher = fs::read_to_string(command.join("run.sh")).expect("commands/prompt/run.sh");
    assert!(launcher.contains("weforge-prompt"), "{launcher}");
    let t = PromptTest::new();
    for form in ["list", "answer"] {
        let output = t.run(&[form, "--help"]);
        assert_eq!(output.status.code(), Some(0), "prompt {form} --help");
    }
}

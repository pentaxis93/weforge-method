//! model-policy: `weforge-policy audit` reads the city's sessions and the
//! harnesses' records of what ran, and reports what nothing let through.
//!
//! The city is a temporary directory. Gas City is a stand-in `gc` that answers
//! `session list` from a file. Claude's records are under `$HOME/.claude/projects/`
//! and Codex's under `$CODEX_HOME/sessions/`, in the fields facts 10 and 14 of
//! the plan's readings record. The resolver's file is written by the test, line by line.
//!
//! The `applied` line is the fragment as `apply` wrote it: for each agent of the
//! configuration, its provider, model and effort.
mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};
use support::{Harness, stand_in};

const NOW: &str = "2026-11-26T12:00:00Z";
const APPLIED: &str = "2026-11-26T08:00:00Z";
const STARTED: &str = "2026-11-26T09:00:00Z";
const AGENT: &str = "weforge-method/superpowers.implementer";
const ALIAS: &str = "weforge-method/superpowers.implementer-1";

const POLICY: &str = r#"dir = "state"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2
[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"
[classes.heavyweight]
claude = { id = "claude-opus-test", name = "Opus", effort = "xhigh" }
codex = { id = "gpt-heavy-test", name = "Heavy", effort = "xhigh" }
[classes.middleweight]
claude = { id = "claude-sonnet-test", name = "Sonnet", effort = "high" }
codex = { id = "gpt-middle-test", name = "Middle", effort = "high" }
[classes.lightweight]
claude = { id = "claude-haiku-test", name = "Haiku", effort = "medium" }
codex = { id = "gpt-light-test", name = "Light", effort = "medium" }
[policy]
speed = "standard"
second = "none"
[kinds.implement]
tier = "middleweight"
why = "After a detailed plan, a middleweight model is plenty."
roles = ["superpowers.implementer"]
[kinds.research]
tier = "lightweight"
why = "Reading and searching need little."
"#;

struct City {
    h: Harness,
    sessions: Vec<Value>,
    now: String,
}

impl City {
    fn new() -> Self {
        let h = Harness::new();
        let root = h.root.path();
        fs::write(root.join("capacity.toml"), POLICY).unwrap();
        fs::write(
            root.join("city.toml"),
            "[workspace]\nname = \"test\"\nprovider = \"claude\"\n",
        )
        .unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        fs::create_dir_all(root.join("home/.claude/projects/-work")).unwrap();
        fs::create_dir_all(root.join("codex/sessions/2026/11/26")).unwrap();
        stand_in(
            &h.bin.join("gc"),
            r#"#!/bin/sh
case "$*" in
  *"session list"*) cat "$SESSIONS" ;;
  *"mail send"*)
    # One argument to a line, a `--` after each call; the mail fails while
    # `$MAIL_LOG.fail` exists.
    { for arg in "$@"; do printf '%s\n' "$arg"; done; echo --; } >> "$MAIL_LOG"
    if [ -e "$MAIL_LOG.fail" ]; then echo "gc: mail send failed" >&2; exit 1; fi
    echo '{"id":"mail-1","notified":true}' ;;
  *) echo "unexpected gc call: $*" >&2; exit 1 ;;
esac
"#,
        );
        let city = Self {
            h,
            sessions: Vec::new(),
            now: NOW.to_owned(),
        };
        // The configuration's one agent, written by the last `apply`.
        city.policy(&[applied(
            APPLIED,
            AGENT,
            "claude",
            "claude-sonnet-test",
            "high",
        )]);
        city
    }

    fn root(&self) -> &Path {
        self.h.root.path()
    }

    /// Replace the resolver's file with `lines`.
    fn policy(&self, lines: &[Value]) {
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        fs::write(self.root().join("state/policy.jsonl"), text).unwrap();
    }

    /// Add lines to the resolver's file.
    fn also(&self, lines: &[Value]) {
        let path = self.root().join("state/policy.jsonl");
        let mut text = fs::read_to_string(&path).unwrap_or_default();
        for line in lines {
            text.push_str(&format!("{line}\n"));
        }
        fs::write(path, text).unwrap();
    }

    /// A session Gas City lists, as `gc session list --json --state all` shows it.
    fn lists(&mut self, key: &str, template: &str, alias: &str, provider: &str, created: &str) {
        self.sessions.push(json!({
            "id": format!("wf-{key}"), "template": template, "provider": provider,
            "agent_name": alias, "work_dir": "/work", "session_key": key,
            "created_at": created, "closed": false, "state": "active",
        }));
    }

    /// Claude's record of a session: the lines of `<key>.jsonl`.
    fn claude(&self, key: &str, lines: &[Value]) {
        write_lines(
            &self
                .root()
                .join("home/.claude/projects/-work")
                .join(format!("{key}.jsonl")),
            lines,
        );
    }

    /// One subagent of a Claude session, its file and its `.meta.json`.
    fn claude_subagent(&self, key: &str, id: &str, tool_use_id: &str, lines: &[Value]) {
        let dir = self
            .root()
            .join("home/.claude/projects/-work")
            .join(key)
            .join("subagents");
        fs::create_dir_all(&dir).unwrap();
        write_lines(&dir.join(format!("agent-{id}.jsonl")), lines);
        fs::write(
            dir.join(format!("agent-{id}.meta.json")),
            json!({"toolUseId": tool_use_id, "agentType": "weforge-method-review"}).to_string(),
        )
        .unwrap();
    }

    /// One agent of a workflow a Claude session ran.
    fn claude_workflow_agent(&self, key: &str, id: &str, lines: &[Value]) {
        let dir = self
            .root()
            .join("home/.claude/projects/-work")
            .join(key)
            .join("subagents/workflows/run-1");
        fs::create_dir_all(&dir).unwrap();
        write_lines(&dir.join(format!("agent-{id}.jsonl")), lines);
    }

    /// Codex's rollout of a thread, named as Codex names it.
    fn rollout(&self, thread: &str, lines: &[Value]) -> PathBuf {
        let path = self.root().join(format!(
            "codex/sessions/2026/11/26/rollout-2026-11-26T09-00-00-{thread}.jsonl"
        ));
        write_lines(&path, lines);
        path
    }

    fn audit(&self, extra: &[&str]) -> Output {
        fs::write(
            self.root().join("sessions.json"),
            json!({"ok": true, "sessions": self.sessions}).to_string(),
        )
        .unwrap();
        Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
            .arg("--city")
            .arg(self.root())
            .arg("audit")
            .args(extra)
            .current_dir(self.root())
            .env_clear()
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    self.h.bin.display(),
                    std::env::var("PATH").unwrap_or_default()
                ),
            )
            .env("HOME", self.root().join("home"))
            .env("CODEX_HOME", self.root().join("codex"))
            .env("SESSIONS", self.root().join("sessions.json"))
            .env("MAIL_LOG", self.root().join("mail.log"))
            .env("WEFORGE_NOW", &self.now)
            .output()
            .unwrap()
    }

    /// The audit's output lines, after it exited 0.
    fn report(&self) -> Vec<String> {
        self.report_of(&[])
    }

    fn report_of(&self, extra: &[&str]) -> Vec<String> {
        let output = self.audit(extra);
        assert_eq!(output.status.code(), Some(0), "{}", text(&output));
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

fn text(output: &Output) -> String {
    format!(
        "status {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn write_lines(path: &Path, lines: &[Value]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    fs::write(path, text).unwrap();
}

fn applied(at: &str, agent: &str, provider: &str, model: &str, effort: &str) -> Value {
    let mut agents =
        vec![json!({"agent": agent, "provider": provider, "model": model, "effort": effort})];
    agents.push(
        json!({"agent": "weforge-method/gc.claude-scout", "provider": "claude",
                       "model": "claude-haiku-test", "effort": "medium"}),
    );
    agents.push(
        json!({"agent": "weforge-method/gc.codex-scout", "provider": "codex",
                       "model": "gpt-light-test", "effort": "medium"}),
    );
    json!({"at": at, "door": "applied", "agents": agents})
}

fn session_line(key: &str, alias: &str, template: &str, provider: &str) -> Value {
    json!({"at": STARTED, "door": "session", "session": key, "alias": alias,
           "template": template, "provider": provider, "work_dir": "/work"})
}

/// A Claude assistant line.
fn assistant(at: &str, model: &str, effort: &str) -> Value {
    json!({"type": "assistant", "timestamp": at, "effort": effort,
           "message": {"model": model, "usage": {"speed": "standard"}}})
}

fn agent_line(session: &str, call: &str, kind: &str, model: &str, effort: &str) -> Value {
    json!({"at": STARTED, "door": "agent", "session": session, "call": call,
           "alias": ALIAS, "kind": kind, "tier": "middleweight", "provider": "claude",
           "model": model, "effort": effort})
}

/// The last line, which counts findings, person changes and unread sessions.
fn counts(report: &[String]) -> &str {
    report.last().expect("a last line")
}

#[test]
fn work_that_matches_is_in_order() {
    let mut city = City::new();
    city.lists("key-1", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "key-1",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    let report = city.report();
    assert_eq!(report, ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_model_above_and_an_effort_above_are_findings() {
    let mut city = City::new();
    city.lists("model-above", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "model-above",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-opus-test",
            "high",
        )],
    );
    city.lists(
        "effort-above",
        AGENT,
        "weforge-method/superpowers.implementer-2",
        "claude",
        STARTED,
    );
    city.claude(
        "effort-above",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-sonnet-test",
            "xhigh",
        )],
    );
    let report = city.report();
    assert_eq!(
        report,
        [
            format!("finding: {ALIAS} above its model let through as implement ran claude-opus-test@high"),
            "finding: weforge-method/superpowers.implementer-2 above its effort let through as implement ran claude-sonnet-test@xhigh".to_owned(),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn an_advisor_line_is_a_second_model_and_a_faster_tier_is_a_finding() {
    let mut city = City::new();
    city.lists("advisor", AGENT, ALIAS, "claude", STARTED);
    let mut with_advisor = assistant("2026-11-26T09:05:00Z", "claude-sonnet-test", "high");
    with_advisor["advisorModel"] = "claude-opus-test".into();
    let mut fast = assistant("2026-11-26T09:06:00Z", "claude-sonnet-test", "high");
    fast["message"]["usage"]["speed"] = "fast".into();
    city.claude("advisor", &[with_advisor, fast]);
    let report = city.report();
    assert!(
        report.contains(&format!(
            "finding: {ALIAS} a second model let through as implement ran claude-opus-test@high"
        )),
        "{report:?}"
    );
    assert!(
        report.contains(&format!(
            "finding: {ALIAS} a faster tier let through as implement ran claude-sonnet-test@high"
        )),
        "{report:?}"
    );
    assert_eq!(counts(&report), "audit: 2 findings, 0 person, 0 unread");
}

#[test]
fn a_subagent_is_compared_with_the_agent_line_its_call_joins_and_nothing_else_is_a_finding() {
    let mut city = City::new();
    city.lists("parent", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "parent",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    city.also(&[agent_line(
        "parent",
        "call-1",
        "review",
        "claude-sonnet-test",
        "high",
    )]);
    // Within its admitted line.
    city.claude_subagent(
        "parent",
        "a1",
        "call-1",
        &[assistant(
            "2026-11-26T09:06:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    // Above it.
    city.claude_subagent(
        "parent",
        "a2",
        "call-1",
        &[assistant(
            "2026-11-26T09:07:00Z",
            "claude-opus-test",
            "high",
        )],
    );
    // A call no line admitted.
    city.claude_subagent(
        "parent",
        "a3",
        "call-9",
        &[assistant(
            "2026-11-26T09:08:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    let report = city.report();
    assert_eq!(
        report,
        [
            format!(
                "finding: {ALIAS} above its model let through as review ran claude-opus-test@high"
            ),
            format!("finding: {ALIAS} nothing let through as none ran claude-sonnet-test@high"),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_workflow_agent_above_research_is_a_finding() {
    let mut city = City::new();
    city.lists("flow", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "flow",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    city.claude_workflow_agent(
        "flow",
        "w1",
        &[assistant(
            "2026-11-26T09:06:00Z",
            "claude-haiku-test",
            "medium",
        )],
    );
    city.claude_workflow_agent(
        "flow",
        "w2",
        &[assistant(
            "2026-11-26T09:07:00Z",
            "claude-sonnet-test",
            "medium",
        )],
    );
    let report = city.report();
    assert_eq!(
        report,
        [
            format!(
                "finding: {ALIAS} above its model let through as research ran claude-sonnet-test@medium"
            ),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_session_gas_city_does_not_list_is_never_opened() {
    let mut city = City::new();
    city.lists("ours", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "ours",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    // Another session of the machine: no listing, no `session` line.
    city.claude(
        "strangers",
        &[assistant("2026-11-26T09:05:00Z", "claude-opus-test", "max")],
    );
    let stranger = city
        .root()
        .join("home/.claude/projects/-work/strangers.jsonl");
    fs::set_permissions(&stranger, fs::Permissions::from_mode(0o000)).unwrap();
    let output = city.audit(&[]);
    fs::set_permissions(&stranger, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "audit: 0 findings, 0 person, 0 unread\n"
    );
    assert!(output.stderr.is_empty(), "{}", text(&output));
}

#[test]
fn a_record_not_found_is_unread_and_not_a_finding() {
    let mut city = City::new();
    city.lists("no-record", AGENT, ALIAS, "claude", STARTED);
    let report = city.report();
    assert_eq!(
        report,
        [
            format!("unread: {ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned()
        ]
    );
}

#[test]
fn a_session_gas_city_no_longer_lists_is_read_from_its_session_line() {
    let city = City::new();
    city.also(&[session_line("closed-1", ALIAS, AGENT, "claude")]);
    city.claude(
        "closed-1",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-opus-test",
            "high",
        )],
    );
    let report = city.report();
    assert_eq!(
        report,
        [
            format!(
                "finding: {ALIAS} above its model let through as implement ran claude-opus-test@high"
            ),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_persons_switch_makes_the_later_lines_theirs_and_the_agents_after_it_keep_their_kind() {
    let mut city = City::new();
    city.lists("switched", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "switched",
        &[
            assistant("2026-11-26T09:05:00Z", "claude-sonnet-test", "high"),
            assistant("2026-11-26T09:20:00Z", "claude-opus-test", "high"),
        ],
    );
    city.also(&[
        json!({"at": "2026-11-26T09:10:00Z", "door": "switch", "session": "switched",
               "from_model": "claude-sonnet-test", "to_model": "claude-opus-test"}),
        // The agent the session started after the switch is still its kind's.
        json!({"at": "2026-11-26T09:30:00Z", "door": "agent", "session": "switched",
               "call": "call-2", "alias": ALIAS, "kind": "review", "tier": "middleweight",
               "provider": "claude", "model": "claude-sonnet-test", "effort": "high"}),
    ]);
    city.claude_subagent(
        "switched",
        "a1",
        "call-2",
        &[assistant(
            "2026-11-26T09:31:00Z",
            "claude-opus-test",
            "high",
        )],
    );
    let report = city.report();
    assert_eq!(
        report,
        [
            format!("person: {ALIAS} changed to claude-opus-test"),
            format!(
                "finding: {ALIAS} above its model let through as review ran claude-opus-test@high"
            ),
            "audit: 1 findings, 1 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_change_of_model_with_no_switch_line_is_reported_as_made_inside_the_session() {
    let mut city = City::new();
    city.lists("inside", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "inside",
        &[
            assistant("2026-11-26T09:05:00Z", "claude-sonnet-test", "high"),
            assistant("2026-11-26T09:20:00Z", "claude-opus-test", "high"),
        ],
    );
    let report = city.report();
    assert_eq!(
        report,
        [
            format!(
                "finding: {ALIAS} a change inside the session let through as implement ran claude-opus-test@high"
            ),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_session_started_before_the_first_applied_line_is_not_audited() {
    let mut city = City::new();
    city.lists("early", AGENT, ALIAS, "claude", "2026-11-26T07:00:00Z");
    city.claude(
        "early",
        &[assistant("2026-11-26T07:05:00Z", "claude-opus-test", "max")],
    );
    let report = city.report();
    assert_eq!(report, ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_session_is_compared_with_the_applied_line_before_its_start_and_not_a_later_one() {
    let mut city = City::new();
    city.lists("held", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "held",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    // The table moved implement up after the session began; it still holds
    // the policy it was started under.
    city.also(&[applied(
        "2026-11-26T10:00:00Z",
        AGENT,
        "claude",
        "claude-opus-test",
        "xhigh",
    )]);
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn since_bounds_the_sessions_read_and_a_codex_agent_is_joined_by_its_path() {
    let mut city = City::new();
    city.policy(&[applied(APPLIED, AGENT, "codex", "gpt-middle-test", "high")]);
    city.lists("thread-1", AGENT, ALIAS, "codex", STARTED);
    city.rollout(
        "thread-1",
        &[
            json!({"type": "session_meta", "payload": {"id": "thread-1"}}),
            json!({"type": "turn_context", "timestamp": "2026-11-26T09:05:00Z", "payload": {"model": "gpt-middle-test", "effort": "high"}}),
        ],
    );
    city.also(&[
        json!({"at": STARTED, "door": "agent", "session": "thread-1",
        "call": "call-1", "task_name": "reviewer", "alias": ALIAS, "kind": "review",
        "tier": "middleweight", "provider": "codex", "model": "gpt-middle-test",
        "effort": "high"}),
    ]);
    city.also(&[
        json!({"at": STARTED, "door": "ran", "session": "thread-1", "provider": "codex",
        "model": "gpt-heavy-test", "child": "child-1", "agent_path": "/root/reviewer"}),
    ]);
    city.rollout(
        "child-1",
        &[
            json!({"type": "session_meta", "payload": {"id": "child-1",
                "parent_thread_id": "thread-1", "agent_path": "/root/reviewer"}}),
            json!({"type": "turn_context", "timestamp": "2026-11-26T09:05:00Z", "payload": {"model": "gpt-heavy-test", "effort": "high"}}),
        ],
    );
    // Another thread of the machine, which the resolver recorded no child
    // for: its rollout is never opened, and a child of this session that the
    // resolver did not record is not found.
    let stranger = city.rollout(
        "stranger",
        &[json!({"type": "session_meta", "payload": {"id": "stranger",
            "parent_thread_id": "thread-1", "agent_path": "/root/reviewer"}})],
    );
    fs::set_permissions(&stranger, fs::Permissions::from_mode(0o000)).unwrap();
    let report = city.report();
    fs::set_permissions(&stranger, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(
        report,
        [
            format!(
                "finding: {ALIAS} above its model let through as review ran gpt-heavy-test@high"
            ),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
    // A window that ends before the session's start leaves it out.
    assert_eq!(
        city.report_of(&["--since", "1h"]),
        ["audit: 0 findings, 0 person, 0 unread"]
    );
}

#[test]
fn a_codex_rollout_of_another_thread_is_never_opened_and_does_not_unread_the_city_s() {
    let mut city = City::new();
    city.policy(&[applied(APPLIED, AGENT, "codex", "gpt-middle-test", "high")]);
    city.lists("thread-1", AGENT, ALIAS, "codex", STARTED);
    city.rollout(
        "thread-1",
        &[
            json!({"type": "session_meta", "payload": {"id": "thread-1"}}),
            json!({"type": "turn_context", "timestamp": "2026-11-26T09:05:00Z", "payload": {"model": "gpt-middle-test", "effort": "high"}}),
        ],
    );
    let stranger = city.rollout(
        "stranger",
        &[json!({"type": "session_meta", "payload": {"id": "stranger"}})],
    );
    fs::set_permissions(&stranger, fs::Permissions::from_mode(0o000)).unwrap();
    let output = city.audit(&[]);
    fs::set_permissions(&stranger, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "audit: 0 findings, 0 person, 0 unread\n"
    );
    assert!(output.stderr.is_empty(), "{}", text(&output));
}

#[test]
fn a_codex_service_tier_other_than_standard_is_a_finding() {
    let mut city = City::new();
    city.policy(&[applied(APPLIED, AGENT, "codex", "gpt-middle-test", "high")]);
    city.lists("thread-1", AGENT, ALIAS, "codex", STARTED);
    city.rollout(
        "thread-1",
        &[
            json!({"type": "session_meta", "payload": {"id": "thread-1"}}),
            json!({"type": "thread_settings_applied", "payload": {"service_tier": "fast"}}),
            json!({"type": "turn_context", "timestamp": "2026-11-26T09:05:00Z", "payload": {"model": "gpt-middle-test", "effort": "high"}}),
        ],
    );
    assert_eq!(
        city.report(),
        [
            format!(
                "finding: {ALIAS} a faster tier let through as implement ran gpt-middle-test@high"
            ),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn the_applied_line_before_the_start_decides_where_the_two_lines_give_different_verdicts() {
    let mut city = City::new();
    city.lists("held", AGENT, ALIAS, "claude", STARTED);
    // Opus ran: the later line would let it through, the earlier does not.
    city.claude(
        "held",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-opus-test",
            "xhigh",
        )],
    );
    city.also(&[applied(
        "2026-11-26T10:00:00Z",
        AGENT,
        "claude",
        "claude-opus-test",
        "xhigh",
    )]);
    assert_eq!(
        city.report(),
        [
            format!(
                "finding: {ALIAS} above its model let through as implement ran claude-opus-test@xhigh"
            ),
            format!(
                "finding: {ALIAS} above its effort let through as implement ran claude-opus-test@xhigh"
            ),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

const HAND: &str = "weforge-method/hand";
const HAND_ALIAS: &str = "weforge-method/hand-1";

/// A city whose only hand is on the `implement` kind, started at `STARTED`
/// under an `applied` line giving implement Sonnet at high, and whose table
/// has since been rewritten so that implement takes `now_tier`.
fn hand_city(now_tier: &str, ran: &str, effort: &str, moved: Option<&str>) -> City {
    let mut city = City::new();
    city.lists("hand", HAND, HAND_ALIAS, "claude", STARTED);
    city.claude("hand", &[assistant("2026-11-26T09:05:00Z", ran, effort)]);
    let entry = json!({HAND_ALIAS: {
        "kind": "implement", "provider": "claude", "move": moved,
        "at": "2026-11-26T08:59:00Z"}});
    fs::write(city.root().join("state/hands.json"), entry.to_string()).unwrap();
    let table = POLICY.replace(
        "tier = \"middleweight\"\nwhy = \"After",
        &format!("tier = \"{now_tier}\"\nwhy = \"After"),
    );
    fs::write(city.root().join("capacity.toml"), table).unwrap();
    city
}

#[test]
fn a_hand_is_held_to_the_kind_s_policy_at_its_start_when_the_table_later_raises_it() {
    // The table now lets implement run Opus; the hand started under Sonnet.
    let city = hand_city("heavyweight", "claude-opus-test", "xhigh", None);
    assert_eq!(
        city.report(),
        [
            format!(
                "finding: {HAND_ALIAS} above its model let through as implement ran claude-opus-test@xhigh"
            ),
            format!(
                "finding: {HAND_ALIAS} above its effort let through as implement ran claude-opus-test@xhigh"
            ),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_hand_is_not_found_above_a_policy_the_table_later_lowers() {
    // The table now gives implement Haiku; the hand ran what it started under.
    let city = hand_city("lightweight", "claude-sonnet-test", "high", None);
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_hand_the_mayor_moved_is_unread_whatever_the_ladder_is_now_and_never_a_finding() {
    // Each table below steps `implement` differently, and the hand ran Opus
    // above the Sonnet it started under: its allowance is a step on a ladder
    // the records do not keep, so the verdict cannot change with the table.
    for (now_tier, way) in [
        ("lightweight", "up"),
        ("middleweight", "up"),
        ("heavyweight", "up"),
        ("heavyweight", "down"),
    ] {
        let city = hand_city(now_tier, "claude-opus-test", "xhigh", Some(way));
        assert_eq!(
            city.report(),
            [
                format!("unread: {HAND_ALIAS}"),
                "audit: 0 findings, 0 person, 1 unread".to_owned(),
            ],
            "table now {now_tier}, hand moved {way}"
        );
    }
}

#[test]
fn a_hand_whose_kind_the_applied_line_does_not_show_is_unread_and_not_a_finding() {
    let city = hand_city("middleweight", "claude-opus-test", "xhigh", None);
    city.policy(&[json!({"at": APPLIED, "door": "applied", "agents": []})]);
    assert_eq!(
        city.report(),
        [
            format!("unread: {HAND_ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
}

/// The `run` line the launcher wrote for a hand: Gas City lists the session
/// before the launcher runs, so its time is after the session's `created_at`.
fn run_line(session: &str, kind: &str, tier: &str, model: &str, effort: &str) -> Value {
    json!({"at": "2026-11-26T09:00:30Z", "door": "run", "session": session,
           "alias": HAND_ALIAS, "template": HAND, "kind": kind, "tier": tier,
           "provider": "claude", "model": model, "effort": effort})
}

fn hand_report(run: Value, ran: &str, effort: &str, child: Option<(&str, Value)>) -> Vec<String> {
    let city = hand_city("middleweight", ran, effort, None);
    city.also(&[run]);
    if let Some((call, agent)) = child {
        city.claude_subagent(
            "hand",
            "a1",
            call,
            &[assistant(
                "2026-11-26T09:06:00Z",
                "claude-opus-test",
                "xhigh",
            )],
        );
        city.also(&[agent]);
    }
    city.report()
}

#[test]
fn a_hand_the_mayor_moved_is_held_to_the_class_its_launch_line_records() {
    let mut up = run_line(
        "wf-hand",
        "implement",
        "heavyweight",
        "claude-opus-test",
        "xhigh",
    );
    up["moved"] = "up".into();
    // Opus within the heavyweight tier the move reached: nothing is found.
    assert_eq!(
        hand_report(up, "claude-opus-test", "xhigh", None),
        ["audit: 0 findings, 0 person, 0 unread"]
    );
    // Moved down to Haiku: Sonnet is above it, in model and in effort.
    let mut down = run_line(
        "wf-hand",
        "implement",
        "lightweight",
        "claude-haiku-test",
        "medium",
    );
    down["moved"] = "down".into();
    assert_eq!(
        hand_report(down, "claude-sonnet-test", "high", None),
        [
            format!(
                "finding: {HAND_ALIAS} above its model let through as implement ran claude-sonnet-test@high"
            ),
            format!(
                "finding: {HAND_ALIAS} above its effort let through as implement ran claude-sonnet-test@high"
            ),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_hand_of_a_kind_no_role_lists_is_held_to_its_launch_line() {
    // `design` is not a kind of the table, and the `applied` line lists no
    // agent for it; the launcher's line says what it was let run.
    let run = run_line(
        "wf-hand",
        "design",
        "middleweight",
        "claude-sonnet-test",
        "high",
    );
    assert_eq!(
        hand_report(run.clone(), "claude-sonnet-test", "high", None),
        ["audit: 0 findings, 0 person, 0 unread"]
    );
    assert_eq!(
        hand_report(run, "claude-opus-test", "xhigh", None),
        [
            format!(
                "finding: {HAND_ALIAS} above its model let through as design ran claude-opus-test@xhigh"
            ),
            format!(
                "finding: {HAND_ALIAS} above its effort let through as design ran claude-opus-test@xhigh"
            ),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_hand_s_agents_are_compared_with_their_agent_lines_whatever_the_hand_was_moved_to() {
    let mut run = run_line(
        "wf-hand",
        "implement",
        "heavyweight",
        "claude-opus-test",
        "xhigh",
    );
    run["moved"] = "up".into();
    let admitted = agent_line("hand", "call-h", "review", "claude-sonnet-test", "high");
    // The hand itself is within its moved allowance; its subagent ran Opus
    // where its agent line let it Sonnet.
    assert_eq!(
        hand_report(run, "claude-opus-test", "xhigh", Some(("call-h", admitted))),
        [
            format!(
                "finding: {HAND_ALIAS} above its model let through as review ran claude-opus-test@xhigh"
            ),
            format!(
                "finding: {HAND_ALIAS} above its effort let through as review ran claude-opus-test@xhigh"
            ),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_hand_is_found_by_its_alias_before_its_session_line_when_gas_city_gave_no_id() {
    let mut city = hand_city("middleweight", "claude-opus-test", "xhigh", None);
    city.sessions.clear();
    let at = |mut line: Value, when: &str| {
        line["at"] = when.into();
        line
    };
    city.also(&[
        session_line("hand", HAND_ALIAS, HAND, "claude"),
        // An earlier start of the alias (Sonnet) and a later one (Haiku) are
        // not the line the session began under (Opus); the `applied` line
        // gives Sonnet, so only the right line leaves nothing to find.
        at(
            run_line(
                "x",
                "implement",
                "middleweight",
                "claude-sonnet-test",
                "high",
            ),
            "2026-11-26T07:00:00Z",
        ),
        at(
            run_line("y", "implement", "heavyweight", "claude-opus-test", "xhigh"),
            "2026-11-26T08:59:30Z",
        ),
        at(
            run_line(
                "z",
                "implement",
                "lightweight",
                "claude-haiku-test",
                "medium",
            ),
            "2026-11-26T09:30:00Z",
        ),
    ]);
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

/// A Codex session whose rollout names `child` among the agents it started
/// and whose child's rollout is over its tier.
fn codex_child_city(named_by_parent: bool) -> City {
    let mut city = City::new();
    city.policy(&[applied(APPLIED, AGENT, "codex", "gpt-middle-test", "high")]);
    city.lists("thread-1", AGENT, ALIAS, "codex", STARTED);
    let mut parent = vec![
        json!({"type": "session_meta", "payload": {"id": "thread-1"}}),
        json!({"type": "turn_context", "timestamp": "2026-11-26T09:05:00Z", "payload": {"model": "gpt-middle-test", "effort": "high"}}),
    ];
    if named_by_parent {
        parent.push(
            json!({"type": "event_msg", "payload": {"type": "item_completed",
            "item": {"type": "SubAgentActivity", "id": "i-1", "kind": "spawn",
                     "agent_thread_id": "child-1", "agent_path": "/root/reviewer",
                     "model": "gpt-heavy-test", "reasoning_effort": "high"}}}),
        );
    }
    city.rollout("thread-1", &parent);
    city.rollout(
        "child-1",
        &[
            json!({"type": "session_meta", "payload": {"id": "child-1",
                "parent_thread_id": "thread-1", "agent_path": "/root/reviewer"}}),
            json!({"type": "turn_context", "timestamp": "2026-11-26T09:05:00Z", "payload": {"model": "gpt-heavy-test", "effort": "high"}}),
        ],
    );
    city
}

fn codex_agent_line() -> Value {
    json!({"at": STARTED, "door": "agent", "session": "thread-1",
           "call": "call-1", "task_name": "reviewer", "alias": ALIAS, "kind": "review",
           "tier": "middleweight", "provider": "codex", "model": "gpt-middle-test",
           "effort": "high"})
}

#[test]
fn a_codex_child_the_parent_rollout_names_is_audited_with_no_ran_line() {
    // No `ran` line and no `agent` line: the child ran with nothing to let it.
    let city = codex_child_city(true);
    assert_eq!(
        city.report(),
        [
            format!("finding: {ALIAS} nothing let through as none ran gpt-heavy-test@high"),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
    // With an `agent` line and still no `ran` line, it is compared with it.
    city.also(&[codex_agent_line()]);
    assert_eq!(
        city.report(),
        [
            format!(
                "finding: {ALIAS} above its model let through as review ran gpt-heavy-test@high"
            ),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_codex_rollout_no_record_of_the_city_names_is_not_opened_even_if_it_claims_the_parent() {
    let city = codex_child_city(false);
    let child = city
        .root()
        .join("codex/sessions/2026/11/26/rollout-2026-11-26T09-00-00-child-1.jsonl");
    fs::set_permissions(&child, fs::Permissions::from_mode(0o000)).unwrap();
    let output = city.audit(&[]);
    fs::set_permissions(&child, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "audit: 0 findings, 0 person, 0 unread\n"
    );
    assert!(output.stderr.is_empty(), "{}", text(&output));
}

#[test]
fn a_codex_child_the_parent_names_whose_rollout_is_missing_leaves_the_session_unread() {
    let city = codex_child_city(true);
    let child = city
        .root()
        .join("codex/sessions/2026/11/26/rollout-2026-11-26T09-00-00-child-1.jsonl");
    fs::remove_file(child).unwrap();
    assert_eq!(city.report(), unread_report());
}

#[test]
fn a_codex_child_the_parent_names_whose_metadata_cannot_be_read_leaves_the_session_unread() {
    // Its first line is not session metadata; then it names another parent.
    let unreadable: [&[Value]; 2] = [
        &[
            json!({"type": "turn_context", "payload": {"model": "gpt-heavy-test", "effort": "high"}}),
        ],
        &[json!({"type": "session_meta", "payload": {"id": "child-1",
            "parent_thread_id": "thread-2", "agent_path": "/root/reviewer"}})],
    ];
    for lines in unreadable {
        let city = codex_child_city(true);
        city.rollout("child-1", lines);
        assert_eq!(city.report(), unread_report());
    }
    // A child that does not parse at all.
    let city = codex_child_city(true);
    let child = city.rollout("child-1", &[]);
    fs::write(child, "not json\n").unwrap();
    assert_eq!(city.report(), unread_report());
}

/// Runs the audit with `blocked` unreadable, restoring its mode after.
fn audit_with_unreadable(city: &City, blocked: &Path) -> Vec<String> {
    fs::set_permissions(blocked, fs::Permissions::from_mode(0o000)).unwrap();
    let output = city.audit(&[]);
    fs::set_permissions(blocked, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn unread_report() -> Vec<String> {
    vec![
        format!("unread: {ALIAS}"),
        "audit: 0 findings, 0 person, 1 unread".to_owned(),
    ]
}

#[test]
fn a_claude_subagents_directory_that_cannot_be_listed_leaves_the_session_unread() {
    let mut city = City::new();
    city.lists("ours", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "ours",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    // No subagents directory at all: nothing was started, the read is whole.
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
    city.claude_subagent(
        "ours",
        "a1",
        "toolu_1",
        &[assistant("2026-11-26T09:06:00Z", "claude-opus-test", "max")],
    );
    let subagents = city
        .root()
        .join("home/.claude/projects/-work/ours/subagents");
    assert_eq!(audit_with_unreadable(&city, &subagents), unread_report());
}

#[test]
fn a_claude_workflows_directory_that_cannot_be_listed_leaves_the_session_unread() {
    let mut city = City::new();
    city.lists("ours", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "ours",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    city.claude_workflow_agent(
        "ours",
        "w1",
        &[assistant("2026-11-26T09:06:00Z", "claude-opus-test", "max")],
    );
    let workflows = city
        .root()
        .join("home/.claude/projects/-work/ours/subagents/workflows");
    assert_eq!(audit_with_unreadable(&city, &workflows), unread_report());
}

#[test]
fn a_codex_sessions_directory_that_cannot_be_listed_leaves_the_session_unread() {
    let mut city = City::new();
    city.policy(&[applied(APPLIED, AGENT, "codex", "gpt-middle-test", "high")]);
    city.lists("thread-1", AGENT, ALIAS, "codex", STARTED);
    city.rollout(
        "thread-1",
        &[
            json!({"type": "session_meta", "payload": {"id": "thread-1"}}),
            json!({"type": "turn_context", "timestamp": "2026-11-26T09:05:00Z", "payload": {"model": "gpt-middle-test", "effort": "high"}}),
        ],
    );
    // A child's rollout may lie below a directory the audit cannot list.
    let other = city.root().join("codex/sessions/2026/11/27");
    fs::create_dir_all(&other).unwrap();
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
    assert_eq!(audit_with_unreadable(&city, &other), unread_report());
}

// A second harness a session started, and the research tier as it stood.

const SCOUT: &str = "weforge-method/gc.scout";
const SCOUT_ALIAS: &str = "weforge-method/gc.scout-1";

/// Set the table's research tier to `tier` and say so in the table.
fn research_now(city: &City, tier: &str) {
    let table = POLICY.replace(
        "[kinds.research]\ntier = \"lightweight\"",
        &format!("[kinds.research]\ntier = \"{tier}\""),
    );
    assert_ne!(table, POLICY);
    fs::write(city.root().join("capacity.toml"), table).unwrap();
}

/// An `applied` line whose research-kind agents were written at `model` and `effort`.
fn applied_research(at: &str, model: &str, effort: &str) -> Value {
    json!({"at": at, "door": "applied", "agents": [
        {"agent": AGENT, "provider": "claude",
         "model": "claude-sonnet-test", "effort": "high"},
        {"agent": SCOUT, "provider": "claude", "model": model, "effort": effort}]})
}

/// What `policy run` wrote for a second harness a session of `ALIAS` started:
/// the alias, template and Gas City id are the parent's.
fn second_run(at: &str, model: &str, effort: &str) -> Value {
    json!({"at": at, "door": "run", "session": "wf-key-1", "alias": ALIAS,
           "template": AGENT, "kind": "research", "tier": "lightweight",
           "provider": "claude", "model": model, "effort": effort})
}

fn second_session(key: &str, at: &str) -> Value {
    let mut line = session_line(key, ALIAS, AGENT, "claude");
    line["at"] = at.into();
    line
}

fn parent_and_second_harness(second_ran: &str, effort: &str) -> City {
    let mut city = City::new();
    city.lists("key-1", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "key-1",
        &[assistant(
            "2026-11-26T09:03:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    city.claude(
        "key-2",
        &[assistant("2026-11-26T09:06:00Z", second_ran, effort)],
    );
    city.also(&[
        second_session("key-1", "2026-11-26T09:00:05Z"),
        second_run("2026-11-26T09:04:30Z", "claude-haiku-test", "medium"),
        second_session("key-2", "2026-11-26T09:05:00Z"),
    ]);
    city
}

#[test]
fn a_second_harness_is_held_to_the_run_line_it_started_under_and_its_parent_is_not() {
    // The parent runs Sonnet@high, its configuration entry, and is not held
    // to the research line its second harness began under; the harness ran
    // what its line let through.
    let city = parent_and_second_harness("claude-haiku-test", "medium");
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_second_harness_above_the_run_line_it_started_under_is_a_finding() {
    let city = parent_and_second_harness("claude-sonnet-test", "high");
    assert_eq!(
        city.report(),
        [
            format!(
                "finding: {ALIAS} above its model let through as research ran claude-sonnet-test@high"
            ),
            format!(
                "finding: {ALIAS} above its effort let through as research ran claude-sonnet-test@high"
            ),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_later_session_of_the_alias_is_not_held_to_an_earlier_second_harness_s_line() {
    // A later start of the alias that nothing launched takes its entry, not
    // the newest research `run` line the alias has.
    let mut city = parent_and_second_harness("claude-haiku-test", "medium");
    city.lists("key-3", AGENT, ALIAS, "claude", "2026-11-26T10:00:00Z");
    city.claude(
        "key-3",
        &[assistant(
            "2026-11-26T10:05:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    city.also(&[second_session("key-3", "2026-11-26T10:00:05Z")]);
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_hand_is_not_held_to_the_line_of_a_second_harness_it_started_later() {
    // The hand's own line gives Sonnet; its second harness (research, Haiku)
    // carries the hand's Gas City id and began after the hand did.
    let mut city = hand_city("middleweight", "claude-sonnet-test", "high", None);
    city.sessions.clear();
    city.lists("hand", HAND, HAND_ALIAS, "claude", STARTED);
    city.claude(
        "hand-2",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-haiku-test",
            "medium",
        )],
    );
    let at = |mut line: Value, when: &str| {
        line["at"] = when.into();
        line
    };
    let mut hand_session = session_line("hand", HAND_ALIAS, HAND, "claude");
    hand_session["at"] = "2026-11-26T09:00:40Z".into();
    let mut second_session = session_line("hand-2", HAND_ALIAS, HAND, "claude");
    second_session["at"] = "2026-11-26T09:04:00Z".into();
    city.also(&[
        at(
            run_line(
                "wf-hand",
                "implement",
                "middleweight",
                "claude-sonnet-test",
                "high",
            ),
            "2026-11-26T09:00:30Z",
        ),
        hand_session,
        at(
            run_line(
                "wf-hand",
                "research",
                "lightweight",
                "claude-haiku-test",
                "medium",
            ),
            "2026-11-26T09:03:30Z",
        ),
        second_session,
    ]);
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

fn flow_city(applied_lines: &[Value], workflow_model: &str, effort: &str) -> City {
    let mut city = City::new();
    city.policy(applied_lines);
    city.lists("flow", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "flow",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-sonnet-test",
            "high",
        )],
    );
    city.claude_workflow_agent(
        "flow",
        "w1",
        &[assistant("2026-11-26T09:06:00Z", workflow_model, effort)],
    );
    city
}

fn above_research_report(model: &str, effort: &str) -> Vec<String> {
    vec![
        format!("finding: {ALIAS} above its model let through as research ran {model}@{effort}"),
        format!("finding: {ALIAS} above its effort let through as research ran {model}@{effort}"),
        "audit: 2 findings, 0 person, 0 unread".to_owned(),
    ]
}

#[test]
fn a_workflow_agent_is_held_to_the_research_tier_that_stood_at_its_session_s_start_when_it_is_raised_later()
 {
    let city = flow_city(
        &[
            applied_research(APPLIED, "claude-haiku-test", "medium"),
            applied_research("2026-11-26T10:00:00Z", "claude-sonnet-test", "high"),
        ],
        "claude-sonnet-test",
        "high",
    );
    research_now(&city, "middleweight");
    assert_eq!(
        city.report(),
        above_research_report("claude-sonnet-test", "high")
    );
}

#[test]
fn a_workflow_agent_is_not_found_above_a_research_tier_the_table_later_lowers() {
    let city = flow_city(
        &[
            applied_research(APPLIED, "claude-sonnet-test", "high"),
            applied_research("2026-11-26T10:00:00Z", "claude-haiku-test", "medium"),
        ],
        "claude-sonnet-test",
        "high",
    );
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_session_that_falls_back_to_research_is_held_to_the_research_tier_at_its_start() {
    let scout = |city: &mut City, model: &str, effort: &str| {
        city.lists("scout", SCOUT, SCOUT_ALIAS, "claude", STARTED);
        city.claude("scout", &[assistant("2026-11-26T09:05:00Z", model, effort)]);
    };
    // Raised later: the session ran above what stood when it started.
    let mut city = City::new();
    city.policy(&[
        applied_research(APPLIED, "claude-haiku-test", "medium"),
        applied_research("2026-11-26T10:00:00Z", "claude-sonnet-test", "high"),
    ]);
    scout(&mut city, "claude-sonnet-test", "high");
    research_now(&city, "middleweight");
    assert_eq!(
        city.report(),
        [
            format!(
                "finding: {SCOUT_ALIAS} above its model let through as research ran claude-sonnet-test@high"
            ),
            format!(
                "finding: {SCOUT_ALIAS} above its effort let through as research ran claude-sonnet-test@high"
            ),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
    // Lowered later: it ran what stood when it started.
    let mut city = City::new();
    city.policy(&[
        applied_research(APPLIED, "claude-sonnet-test", "high"),
        applied_research("2026-11-26T10:00:00Z", "claude-haiku-test", "medium"),
    ]);
    scout(&mut city, "claude-sonnet-test", "high");
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_line_that_does_not_show_the_research_tier_leaves_what_needs_it_unread() {
    // No agent of the research kind in the line: workflow agents are not
    // compared with today's table, and the session that falls back to
    // research is unread.
    let line = json!({"at": APPLIED, "door": "applied", "agents": [
        {"agent": AGENT, "provider": "claude",
         "model": "claude-sonnet-test", "effort": "high"}]});
    let city = flow_city(std::slice::from_ref(&line), "claude-opus-test", "xhigh");
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
    let mut city = City::new();
    city.policy(&[line]);
    city.lists("scout", SCOUT, SCOUT_ALIAS, "claude", STARTED);
    city.claude(
        "scout",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-opus-test",
            "xhigh",
        )],
    );
    assert_eq!(
        city.report(),
        [
            format!("unread: {SCOUT_ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
}

#[test]
fn research_agents_that_disagree_in_the_line_leave_the_research_tier_unread() {
    let mut line = applied_research(APPLIED, "claude-haiku-test", "medium");
    line["agents"].as_array_mut().unwrap().push(json!({
        "agent": "weforge-method/gc.other", "provider": "claude",
        "model": "claude-sonnet-test", "effort": "high"}));
    let city = flow_city(&[line], "claude-opus-test", "xhigh");
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
}

// `audit --mail`: the Mayor is mailed once for each finding, as Decision 28
// has it, and what was mailed is kept in `audit-mailed.jsonl` beside the file
// of moves, in the table's directory.

const OPUS_FINDING: &str = "finding: weforge-method/superpowers.implementer-1 above its model let through as implement ran claude-opus-test@high";
const EFFORT_FINDING: &str = "finding: weforge-method/superpowers.implementer-2 above its effort let through as implement ran claude-sonnet-test@xhigh";

impl City {
    /// The mails sent through `gc mail send`, each as its arguments, in order.
    fn mails(&self) -> Vec<Vec<String>> {
        let text = fs::read_to_string(self.root().join("mail.log")).unwrap_or_default();
        let mut mails = vec![Vec::new()];
        for line in text.lines() {
            if line == "--" {
                mails.push(Vec::new());
            } else {
                mails.last_mut().unwrap().push(line.to_owned());
            }
        }
        mails.pop();
        mails
    }

    /// The findings recorded as mailed, in the order they were recorded.
    fn mailed(&self) -> Vec<String> {
        let text =
            fs::read_to_string(self.root().join("state/audit-mailed.jsonl")).unwrap_or_default();
        text.lines()
            .map(|line| {
                let record: Value = serde_json::from_str(line).expect("a JSON line");
                record["finding"].as_str().expect("a finding").to_owned()
            })
            .collect()
    }

    fn forget_mails(&self) {
        let _ = fs::remove_file(self.root().join("mail.log"));
    }

    /// A session that ran Opus where its kind allows Sonnet.
    fn opus_session(&mut self) {
        self.lists("model-above", AGENT, ALIAS, "claude", STARTED);
        self.claude(
            "model-above",
            &[assistant(
                "2026-11-26T09:05:00Z",
                "claude-opus-test",
                "high",
            )],
        );
    }

    /// A session that ran Sonnet at an effort above its kind's.
    fn effort_session(&mut self) {
        self.lists(
            "effort-above",
            AGENT,
            "weforge-method/superpowers.implementer-2",
            "claude",
            STARTED,
        );
        self.claude(
            "effort-above",
            &[assistant(
                "2026-11-26T09:05:00Z",
                "claude-sonnet-test",
                "xhigh",
            )],
        );
    }
}

#[test]
fn mail_sends_one_mail_for_a_finding_and_records_it_as_mailed() {
    let mut city = City::new();
    city.opus_session();
    // The report is what `audit` prints without the flag.
    assert_eq!(
        city.report_of(&["--mail"]),
        [
            OPUS_FINDING.to_owned(),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
    let mails = city.mails();
    assert_eq!(mails.len(), 1, "{mails:?}");
    let mail = &mails[0];
    // `gc --city <city> mail send mayor ...`: the words are in a row.
    assert!(
        mail.windows(3)
            .any(|words| words == ["mail", "send", "mayor"]),
        "{mail:?}"
    );
    assert!(mail.contains(&"--notify".to_owned()), "{mail:?}");
    let from = mail.iter().position(|arg| arg == "--from").expect("--from");
    assert_eq!(mail[from + 1], "controller");
    // The mail names the session, the kind it was let through as and the model.
    let said = mail.join("\n");
    for part in [ALIAS, "implement", "claude-opus-test"] {
        assert!(said.contains(part), "{part}: {said}");
    }
    assert_eq!(city.mailed(), [OPUS_FINDING]);
}

#[test]
fn mail_sends_none_for_a_finding_mailed_before_and_one_for_a_new_finding() {
    let mut city = City::new();
    city.opus_session();
    city.report_of(&["--mail"]);
    city.forget_mails();
    // The same finding again: nothing is sent and the record is as it was.
    city.report_of(&["--mail"]);
    assert!(city.mails().is_empty(), "{:?}", city.mails());
    assert_eq!(city.mailed(), [OPUS_FINDING]);
    // A second finding beside it: one mail, for the new one only.
    city.effort_session();
    city.report_of(&["--mail"]);
    let mails = city.mails();
    assert_eq!(mails.len(), 1, "{mails:?}");
    let said = mails[0].join("\n");
    assert!(said.contains("implementer-2") && said.contains("claude-sonnet-test"));
    assert!(!said.contains("claude-opus-test"), "{said}");
    assert_eq!(city.mailed(), [OPUS_FINDING, EFFORT_FINDING]);
}

#[test]
fn a_failed_send_records_nothing_and_the_next_run_sends_it() {
    let mut city = City::new();
    city.opus_session();
    fs::write(city.root().join("mail.log.fail"), "").unwrap();
    let output = city.audit(&["--mail"]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("mail"),
        "{}",
        text(&output)
    );
    assert!(city.mailed().is_empty());
    fs::remove_file(city.root().join("mail.log.fail")).unwrap();
    city.forget_mails();
    city.report_of(&["--mail"]);
    assert_eq!(city.mails().len(), 1);
    assert_eq!(city.mailed(), [OPUS_FINDING]);
}

#[test]
fn mail_is_for_findings_only_and_audit_alone_sends_and_records_nothing() {
    let mut city = City::new();
    // A person's change and an unread session beside one finding.
    city.lists("switched", AGENT, ALIAS, "claude", STARTED);
    city.claude(
        "switched",
        &[
            assistant("2026-11-26T09:05:00Z", "claude-sonnet-test", "high"),
            assistant("2026-11-26T09:20:00Z", "claude-opus-test", "high"),
        ],
    );
    city.also(&[
        json!({"at": "2026-11-26T09:10:00Z", "door": "switch", "session": "switched",
               "from_model": "claude-sonnet-test", "to_model": "claude-opus-test"}),
        json!({"at": "2026-11-26T09:30:00Z", "door": "agent", "session": "switched",
               "call": "call-2", "alias": ALIAS, "kind": "review", "tier": "middleweight",
               "provider": "claude", "model": "claude-sonnet-test", "effort": "high"}),
    ]);
    city.claude_subagent(
        "switched",
        "a1",
        "call-2",
        &[assistant(
            "2026-11-26T09:31:00Z",
            "claude-opus-test",
            "high",
        )],
    );
    city.lists(
        "no-record",
        AGENT,
        "weforge-method/superpowers.implementer-3",
        "claude",
        STARTED,
    );
    let report = city.report();
    assert_eq!(
        counts(&report),
        "audit: 1 findings, 1 person, 1 unread",
        "{report:?}"
    );
    assert!(
        city.mails().is_empty(),
        "audit without --mail sends nothing"
    );
    assert!(!city.root().join("state/audit-mailed.jsonl").exists());
    city.report_of(&["--mail"]);
    let mails = city.mails();
    assert_eq!(mails.len(), 1, "{mails:?}");
    assert_eq!(city.mailed().len(), 1);
    assert!(city.mailed()[0].starts_with("finding: "));
}

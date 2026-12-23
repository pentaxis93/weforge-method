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
  # The providers as Gas City resolves them once the fragment is loaded,
  # each with the table's floor.
  *"config show"*) echo '{"config":{"Providers":{"claude":{"OptionDefaults":{"model":"claude-haiku-test","effort":"medium"}},"codex":{"OptionDefaults":{"model":"gpt-light-test","effort":"medium"}}}}}' ;;
  *"agent list"*) cat "$AGENTS" ;;
  *"reload --soft"*) echo "reloaded" ;;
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

    /// The audit's output lines, after it exited 0, each finding without what
    /// it was read from; `named` gives the lines whole.
    fn report(&self) -> Vec<String> {
        self.report_of(&[])
    }

    fn report_of(&self, extra: &[&str]) -> Vec<String> {
        self.named(extra)
            .iter()
            .map(|line| line.split(" (read from ").next().unwrap().to_owned())
            .collect()
    }

    fn named(&self, extra: &[&str]) -> Vec<String> {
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

/// The city's table asks for the long context window with `[1m]`, and
/// Claude's record names the model that ran without it: they are one model,
/// and a model above it or below it is still told apart.
#[test]
fn an_id_with_and_without_the_long_window_suffix_is_one_model() {
    let mut city = City::new();
    let table = POLICY
        .replace("\"claude-opus-test\"", "\"claude-opus-test[1m]\"")
        .replace("\"claude-sonnet-test\"", "\"claude-sonnet-test[1m]\"")
        .replace("second = \"none\"", "second = \"middleweight\"");
    fs::write(city.root().join("capacity.toml"), table).unwrap();
    city.policy(&[applied(
        APPLIED,
        AGENT,
        "claude",
        "claude-sonnet-test[1m]",
        "high",
    )]);
    let turn = |model: &str| assistant("2026-11-26T09:05:00Z", model, "high");

    // The model let through, with its advisor, and a subagent let through as
    // a model the table no longer holds.
    city.lists("same", AGENT, ALIAS, "claude", STARTED);
    let mut advised = turn("claude-sonnet-test");
    advised["advisorModel"] = "claude-sonnet-test".into();
    city.claude(
        "same",
        &[
            advised,
            turn("claude-sonnet-test[1m]"),
            turn("claude-sonnet-test"),
        ],
    );
    city.claude_subagent("same", "a", "call-1", &[turn("claude-retired-test")]);
    city.also(&[agent_line(
        "same",
        "call-1",
        "implement",
        "claude-retired-test[1m]",
        "high",
    )]);
    let lower = "weforge-method/superpowers.implementer-2";
    city.lists("lower", AGENT, lower, "claude", STARTED);
    city.claude("lower", &[turn("claude-haiku-test")]);
    let higher = "weforge-method/superpowers.implementer-3";
    city.lists("higher", AGENT, higher, "claude", STARTED);
    let mut above = turn("claude-opus-test");
    above["advisorModel"] = "claude-opus-test".into();
    city.claude("higher", &[above]);

    assert_eq!(
        city.report(),
        [
            format!(
                "finding: {higher} a second model let through as implement ran claude-opus-test@high"
            ),
            format!(
                "finding: {higher} above its model let through as implement ran claude-opus-test@high"
            ),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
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

/// A Codex session whose child names a grandchild in its own rollout, and
/// whose grandchild ran `grandchild_model` at high. The root's `agent` line
/// lets the child through as implement; the child's own `agent` line, written
/// under the child's thread, lets the grandchild through as review at the
/// middle tier, the resolver's `ran` line for it recording its id.
fn codex_grandchild_city(grandchild_model: &str, named_by_child: bool) -> City {
    let mut city = City::new();
    city.policy(&[applied(APPLIED, AGENT, "codex", "gpt-middle-test", "high")]);
    city.lists("thread-1", AGENT, ALIAS, "codex", STARTED);
    city.rollout(
        "thread-1",
        &[
            json!({"type": "session_meta", "payload": {"id": "thread-1"}}),
            json!({"type": "turn_context", "timestamp": "2026-11-26T09:05:00Z", "payload": {"model": "gpt-middle-test", "effort": "high"}}),
            json!({"type": "event_msg", "payload": {"type": "item_completed",
                "item": {"type": "SubAgentActivity", "agent_thread_id": "child-1"}}}),
        ],
    );
    let mut child = vec![
        json!({"type": "session_meta", "payload": {"id": "child-1",
            "parent_thread_id": "thread-1", "agent_path": "/root/worker"}}),
        json!({"type": "turn_context", "timestamp": "2026-11-26T09:05:00Z", "payload": {"model": "gpt-middle-test", "effort": "high"}}),
    ];
    if named_by_child {
        child.push(
            json!({"type": "event_msg", "payload": {"type": "item_completed",
            "item": {"type": "SubAgentActivity", "agent_thread_id": "grandchild-1"}}}),
        );
    }
    city.rollout("child-1", &child);
    city.rollout(
        "grandchild-1",
        &[
            json!({"type": "session_meta", "payload": {"id": "grandchild-1",
                "parent_thread_id": "child-1", "agent_path": "/root/worker/reviewer"}}),
            json!({"type": "turn_context", "timestamp": "2026-11-26T09:06:00Z", "payload": {"model": grandchild_model, "effort": "high"}}),
        ],
    );
    city.also(&[
        json!({"at": STARTED, "door": "agent", "session": "thread-1", "call": "call-1",
               "task_name": "worker", "alias": ALIAS, "kind": "implement",
               "tier": "middleweight", "provider": "codex", "model": "gpt-middle-test",
               "effort": "high"}),
        json!({"at": STARTED, "door": "agent", "session": "child-1", "call": "call-2",
               "task_name": "reviewer", "alias": ALIAS, "kind": "review",
               "tier": "middleweight", "provider": "codex", "model": "gpt-middle-test",
               "effort": "high"}),
    ]);
    city
}

#[test]
fn a_codex_grandchild_the_child_names_is_audited_against_the_line_its_parent_let_it_through_by() {
    let city = codex_grandchild_city("gpt-heavy-test", true);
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
fn a_codex_grandchild_that_matches_the_line_its_parent_let_it_through_by_is_no_finding() {
    let city = codex_grandchild_city("gpt-middle-test", true);
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_codex_grandchild_the_resolver_recorded_is_found_without_the_childs_rollout_naming_it() {
    let city = codex_grandchild_city("gpt-heavy-test", false);
    assert_eq!(
        city.report(),
        ["audit: 0 findings, 0 person, 0 unread"],
        "nothing names the grandchild yet"
    );
    city.also(&[json!({"at": STARTED, "door": "ran", "session": "child-1",
        "provider": "codex", "child": "grandchild-1"})]);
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
fn a_codex_grandchild_with_no_line_from_its_parent_is_a_finding_of_nothing() {
    let city = codex_grandchild_city("gpt-middle-test", true);
    // Only the root's line stays: a line under the root's thread does not
    // let the child's agent through.
    let kept: Vec<Value> = fs::read_to_string(city.root().join("state/policy.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|line: &Value| line["session"] != "child-1")
        .collect();
    city.policy(&kept);
    assert_eq!(
        city.report(),
        [
            format!("finding: {ALIAS} nothing let through as none ran gpt-middle-test@high"),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_codex_grandchild_whose_rollout_is_missing_or_names_another_parent_leaves_the_session_unread() {
    let city = codex_grandchild_city("gpt-heavy-test", true);
    fs::remove_file(
        city.root()
            .join("codex/sessions/2026/11/26/rollout-2026-11-26T09-00-00-grandchild-1.jsonl"),
    )
    .unwrap();
    assert_eq!(city.report(), unread_report());
    // Named by the child but claiming the root as its parent.
    let city = codex_grandchild_city("gpt-heavy-test", true);
    city.rollout(
        "grandchild-1",
        &[
            json!({"type": "session_meta", "payload": {"id": "grandchild-1",
            "parent_thread_id": "thread-1", "agent_path": "/root/worker/reviewer"}}),
        ],
    );
    assert_eq!(city.report(), unread_report());
}

#[test]
fn codex_threads_that_name_each_other_are_read_once() {
    let city = codex_grandchild_city("gpt-middle-test", true);
    // The grandchild names the child, and the child the root.
    let mut lines = vec![
        json!({"type": "session_meta", "payload": {"id": "grandchild-1",
            "parent_thread_id": "child-1", "agent_path": "/root/worker/reviewer"}}),
        json!({"type": "turn_context", "timestamp": "2026-11-26T09:06:00Z", "payload": {"model": "gpt-middle-test", "effort": "high"}}),
    ];
    for loop_to in ["child-1", "thread-1", "grandchild-1"] {
        lines.push(
            json!({"type": "event_msg", "payload": {"type": "item_completed",
            "item": {"type": "SubAgentActivity", "agent_thread_id": loop_to}}}),
        );
    }
    city.rollout("grandchild-1", &lines);
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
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

/// An `applied` line of a table with `[launch]`: its research-kind agents
/// start on their launch routes and disagree, and the line holds the research
/// floor and the launch default apart.
fn applied_launch() -> Value {
    json!({"at": APPLIED, "door": "applied", "agents": [
        {"agent": AGENT, "provider": "claude",
         "model": "claude-sonnet-test", "effort": "high"},
        {"agent": SCOUT, "provider": "claude",
         "model": "claude-opus-test", "effort": "xhigh"},
        {"agent": "weforge-method/gc.notes", "provider": "claude",
         "model": "claude-sonnet-test", "effort": "high"}],
        "floors": {"claude": {"model": "claude-haiku-test", "effort": "medium"}},
        "launch": {"claude": {"model": "claude-opus-test", "effort": "xhigh"}}})
}

#[test]
fn a_workflow_agent_is_held_to_the_floor_the_line_records_beside_its_launch_routes() {
    let city = flow_city(&[applied_launch()], "claude-sonnet-test", "high");
    assert_eq!(
        city.report(),
        above_research_report("claude-sonnet-test", "high")
    );
}

#[test]
fn a_line_with_floors_that_gives_a_provider_none_leaves_its_floor_unread() {
    // The line's research-kind agents on claude agree on their launch route;
    // it is not the floor, which the line gives claude none of.
    let mut line = applied_launch();
    line["agents"].as_array_mut().unwrap().pop();
    line["floors"] = json!({"codex": {"model": "gpt-light-test", "effort": "medium"}});
    let city = flow_city(&[line], "claude-opus-test", "xhigh");
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
}

#[test]
fn an_agent_the_line_does_not_name_is_held_to_its_providers_launch_default() {
    let unnamed = |model: &str, effort: &str| {
        let mut city = City::new();
        city.policy(&[applied_launch()]);
        city.lists(
            "new",
            "weforge-method/gc.new",
            "weforge-method/gc.new-1",
            "claude",
            STARTED,
        );
        city.claude("new", &[assistant("2026-11-26T09:05:00Z", model, effort)]);
        city.report()
    };
    assert_eq!(
        unnamed("claude-opus-test", "xhigh"),
        ["audit: 0 findings, 0 person, 0 unread"]
    );
    assert_eq!(
        unnamed("claude-opus-test", "max"),
        [
            "finding: weforge-method/gc.new-1 above its effort let through as research ran claude-opus-test@max",
            "audit: 1 findings, 0 person, 0 unread",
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

impl City {
    /// The sessions the findings were recorded as mailed for, in order.
    fn mailed_sessions(&self) -> Vec<Option<String>> {
        let text =
            fs::read_to_string(self.root().join("state/audit-mailed.jsonl")).unwrap_or_default();
        text.lines()
            .map(|line| {
                let record: Value = serde_json::from_str(line).expect("a JSON line");
                record["session"].as_str().map(str::to_owned)
            })
            .collect()
    }

    /// A session of `ALIAS` that ran Opus where its kind allows Sonnet, as
    /// `opus_session` makes one, under `key` and started at `created`.
    fn opus_session_of(&mut self, key: &str, created: &str) {
        self.lists(key, AGENT, ALIAS, "claude", created);
        // The record begins when the conversation did, which dates it.
        self.claude(
            key,
            &[
                json!({"type": "user", "timestamp": created}),
                assistant("2026-11-26T11:00:00Z", "claude-opus-test", "high"),
            ],
        );
    }
}

/// The dedup key a mail was sent with.
fn dedup_of(mail: &[String]) -> &str {
    let at = mail
        .iter()
        .position(|arg| arg == "--dedup")
        .expect("--dedup");
    &mail[at + 1]
}

#[test]
fn two_sessions_of_one_alias_with_the_same_violation_are_each_mailed_once() {
    let mut city = City::new();
    city.opus_session_of("first", STARTED);
    city.opus_session_of("second", "2026-11-26T09:30:00Z");
    // One line twice in the report, and one mail for each session.
    let report = city.report_of(&["--mail"]);
    assert_eq!(
        counts(&report),
        "audit: 2 findings, 0 person, 0 unread",
        "{report:?}"
    );
    let mails = city.mails();
    assert_eq!(mails.len(), 2, "{mails:?}");
    assert_ne!(dedup_of(&mails[0]), dedup_of(&mails[1]));
    assert_eq!(
        city.mailed_sessions(),
        [Some("first".to_owned()), Some("second".to_owned())]
    );
    // Run again: neither is sent a second time.
    city.forget_mails();
    city.report_of(&["--mail"]);
    assert!(city.mails().is_empty(), "{:?}", city.mails());
    assert_eq!(city.mailed().len(), 2);
}

#[test]
fn a_session_that_replaces_another_of_the_alias_is_mailed_though_the_first_was() {
    let mut city = City::new();
    city.opus_session_of("first", STARTED);
    city.report_of(&["--mail"]);
    assert_eq!(city.mails().len(), 1);
    // The first closes and falls out of the listing; the alias is used again.
    city.forget_mails();
    city.sessions.clear();
    city.opus_session_of("second", "2026-11-26T09:30:00Z");
    city.report_of(&["--mail"]);
    let mails = city.mails();
    assert_eq!(mails.len(), 1, "{mails:?}");
    assert!(dedup_of(&mails[0]).contains("second"), "{mails:?}");
    // Rerun with either: nothing more.
    city.forget_mails();
    city.report_of(&["--mail"]);
    city.sessions.clear();
    city.opus_session_of("first", STARTED);
    city.report_of(&["--mail"]);
    assert!(city.mails().is_empty(), "{:?}", city.mails());
}

#[test]
fn a_record_of_the_line_alone_stands_for_the_sessions_that_had_started_and_no_later_one() {
    let mut city = City::new();
    city.opus_session_of("old", STARTED);
    // What an earlier audit wrote: the line, with no session.
    fs::write(
        city.root().join("state/audit-mailed.jsonl"),
        format!(
            "{}\n",
            json!({"at": "2026-11-26T09:30:00Z",
                   "finding": "finding: weforge-method/superpowers.implementer-1 above its model let through as implement ran claude-opus-test@high"})
        ),
    )
    .unwrap();
    city.report_of(&["--mail"]);
    assert!(
        city.mails().is_empty(),
        "the session that was there when the line was mailed is not mailed again: {:?}",
        city.mails()
    );
    // A session of the alias that started after it is a new finding.
    city.opus_session_of("new", "2026-11-26T10:00:00Z");
    city.report_of(&["--mail"]);
    let mails = city.mails();
    assert_eq!(mails.len(), 1, "{mails:?}");
    assert!(dedup_of(&mails[0]).contains("new"), "{mails:?}");
    // And the old record does not suppress the next one either.
    city.forget_mails();
    city.opus_session_of("newer", "2026-11-26T10:30:00Z");
    city.report_of(&["--mail"]);
    assert_eq!(city.mails().len(), 1, "{:?}", city.mails());
}

/// The real `apply` and the real `admit`, with the resolver's file empty at
/// the start: nothing here writes an `applied` or a `session` line itself.
impl City {
    /// Run `weforge-policy <args>` at `now`, as the hook or the owner would,
    /// with `stdin` where it reads a hook's input.
    fn policy_at(&self, now: &str, args: &[&str], stdin: &str) -> Output {
        use std::io::Write;
        fs::write(
            self.root().join("agents.json"),
            json!({"agents": [{"qualified_name": AGENT}, {"qualified_name": "weforge-method/gc.claude-scout"}]})
                .to_string(),
        )
        .unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
            .arg("--city")
            .arg(self.root())
            .args(args)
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
            .env("AGENTS", self.root().join("agents.json"))
            .env("GC_ALIAS", ALIAS)
            .env("GC_TEMPLATE", AGENT)
            .env("GC_PROVIDER", "claude")
            .env("WEFORGE_NOW", now)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn apply_at(&self, now: &str) {
        let output = self.policy_at(now, &["apply"], "");
        assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    }

    /// The `SessionStart` hook for a session of the alias, at `now`.
    fn session_starts(&self, key: &str, now: &str) {
        let event = json!({"hook_event_name": "SessionStart", "session_id": key,
                           "model": "claude-sonnet-test", "cwd": "/work"});
        let output = self.policy_at(now, &["admit"], &event.to_string());
        assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    }

    /// A session as the city starts and Gas City lists it, with what it ran.
    fn started_for_real(&mut self, key: &str, at: &str, model: &str, effort: &str) {
        self.session_starts(key, at);
        self.lists(key, AGENT, ALIAS, "claude", at);
        self.claude(key, &[assistant("2026-11-26T11:00:00Z", model, effort)]);
    }
}

#[test]
fn the_audit_holds_sessions_to_the_snapshot_the_real_apply_wrote() {
    let mut city = City::new();
    // No `applied` line, as in a city whose policy was never applied.
    city.policy(&[]);
    assert_eq!(
        city.report(),
        ["audit: 0 findings, 0 person, 0 unread"],
        "nothing stood before the first apply"
    );
    city.apply_at(APPLIED);
    let lines = fs::read_to_string(city.root().join("state/policy.jsonl")).unwrap();
    let written: Vec<Value> = lines
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(written.len(), 1, "{lines}");
    assert_eq!(written[0]["door"], "applied");
    assert_eq!(written[0]["at"], APPLIED);

    // A session that matches its kind, and one above it.
    city.started_for_real("matches", STARTED, "claude-sonnet-test", "high");
    city.started_for_real("above", STARTED, "claude-opus-test", "high");
    let above = format!(
        "finding: {ALIAS} above its model let through as implement ran claude-opus-test@high"
    );
    assert_eq!(
        city.report(),
        [above.as_str(), "audit: 1 findings, 0 person, 0 unread"]
    );

    // The table then lets implement take the heavyweight tier, and the owner
    // applies it. The session already running is held to what stood at its
    // start; a later one is held to the new line.
    let table = fs::read_to_string(city.root().join("capacity.toml")).unwrap();
    fs::write(
        city.root().join("capacity.toml"),
        table.replacen(
            "[kinds.implement]\ntier = \"middleweight\"",
            "[kinds.implement]\ntier = \"heavyweight\"",
            1,
        ),
    )
    .unwrap();
    city.apply_at("2026-11-26T10:00:00Z");
    city.started_for_real("later", "2026-11-26T10:30:00Z", "claude-opus-test", "xhigh");
    assert_eq!(
        city.report(),
        [above.as_str(), "audit: 1 findings, 0 person, 0 unread"],
        "the later apply neither clears the old finding nor makes a new one"
    );

    // The order's command mails the finding, and the doctor check shows it.
    let output = city.audit(&["--mail"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    assert_eq!(city.mails().len(), 1, "{:?}", city.mails());
    std::os::unix::fs::symlink(
        env!("CARGO_BIN_EXE_weforge-policy"),
        city.h.bin.join("weforge-policy"),
    )
    .unwrap();
    let doctor = Command::new("sh")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("doctor/policy-audit/run.sh"))
        .env("GC_CITY_PATH", city.root())
        .env(
            "PATH",
            format!(
                "{}:{}",
                city.h.bin.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .env("HOME", city.root().join("home"))
        .env("SESSIONS", city.root().join("sessions.json"))
        .env("WEFORGE_NOW", NOW)
        .output()
        .unwrap();
    assert_eq!(doctor.status.code(), Some(1), "{}", text(&doctor));
    assert!(String::from_utf8_lossy(&doctor.stdout).contains(&above));
}

#[test]
fn an_apply_whose_record_cannot_be_written_fails_after_the_reload() {
    let city = City::new();
    city.policy(&[]);
    // The resolver's file cannot be written to: its lock path is a directory.
    fs::create_dir_all(city.root().join("state/policy.jsonl.lock")).unwrap();
    let output = city.policy_at(APPLIED, &["apply"], "");
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("audit's record"),
        "{}",
        text(&output)
    );
}

#[test]
fn the_newest_applied_line_older_than_the_retention_stays_when_the_file_is_pruned() {
    let city = City::new();
    // An applied line far older than 56 days, and the policy applied once.
    city.policy(&[
        json!({"at": "2026-08-01T00:00:00Z", "door": "applied", "agents": []}),
        json!({"at": "2026-09-01T00:00:00Z", "door": "applied", "agents": []}),
    ]);
    city.session_starts("some", STARTED);
    let lines = fs::read_to_string(city.root().join("state/policy.jsonl")).unwrap();
    let doors: Vec<(String, String)> = lines
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .map(|line| {
            (
                line["door"].as_str().unwrap().to_owned(),
                line["at"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        doors,
        [
            ("applied".to_owned(), "2026-09-01T00:00:00Z".to_owned()),
            ("session".to_owned(), STARTED.to_owned()),
        ]
    );
}

/// A Codex rollout's line: its metadata, a turn's context with the turn's
/// id, or an event of a turn. A child's rollout begins with a copy of its
/// parent's history, the parent's metadata and turns with the parent's turn
/// ids among it, before the child's own turn (the proof's reading 5).
fn meta(id: &str, parent: Option<&str>, path: Option<&str>) -> Value {
    json!({"type": "session_meta", "payload": {"id": id,
        "parent_thread_id": parent, "agent_path": path}})
}

fn context(at: &str, turn: &str, model: &str, effort: &str) -> Value {
    json!({"type": "turn_context", "timestamp": at,
        "payload": {"model": model, "effort": effort, "turn_id": turn}})
}

fn turn_event(kind: &str, turn: &str) -> Value {
    json!({"type": "event_msg", "payload": {"type": kind, "turn_id": turn}})
}

/// A Codex session that ran on Light at low and spawned a child that ran on
/// Heavy at high with no line to let it through, the child's rollout copying
/// the parent's history as Codex writes it.
fn copied_history_city() -> City {
    let mut city = City::new();
    city.policy(&[applied(APPLIED, AGENT, "codex", "gpt-middle-test", "high")]);
    city.lists("thread-1", AGENT, ALIAS, "codex", STARTED);
    city.rollout(
        "thread-1",
        &[
            meta("thread-1", None, None),
            turn_event("task_started", "turn-p"),
            context("2026-11-26T09:05:00Z", "turn-p", "gpt-light-test", "low"),
        ],
    );
    city.also(&[
        json!({"at": STARTED, "door": "ran", "session": "thread-1", "provider": "codex",
        "model": "gpt-heavy-test", "child": "child-1", "agent_path": "/root/probe_a"}),
    ]);
    city.rollout(
        "child-1",
        &[
            meta("child-1", Some("thread-1"), Some("/root/probe_a")),
            meta("thread-1", None, None),
            turn_event("task_started", "turn-p"),
            context("2026-11-26T09:06:00Z", "turn-p", "gpt-light-test", "low"),
            turn_event("turn_aborted", "turn-p"),
            turn_event("task_started", "turn-c"),
            context("2026-11-26T09:06:02Z", "turn-c", "gpt-heavy-test", "high"),
        ],
    );
    city
}

#[test]
fn a_codex_child_s_copy_of_its_parent_s_history_is_not_a_turn_of_the_child() {
    let city = copied_history_city();
    assert_eq!(
        city.report(),
        [
            format!("finding: {ALIAS} nothing let through as none ran gpt-heavy-test@high"),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_codex_grandchild_s_copy_of_its_grandparent_s_turns_is_not_its_own() {
    let city = copied_history_city();
    // The child let a grandchild through on Light at low; the grandchild's
    // rollout copies the child's history, the parent's turn it copied among
    // it, and its own turn ran what its line let through.
    city.also(&[
        json!({"at": STARTED, "door": "agent", "session": "child-1",
        "call": "call-g", "task_name": "probe_g", "alias": ALIAS, "kind": "research",
        "tier": "lightweight", "provider": "codex", "model": "gpt-light-test",
        "effort": "low"}),
        json!({"at": STARTED, "door": "ran", "session": "child-1", "provider": "codex",
        "model": "gpt-light-test", "child": "grand-1", "agent_path": "/root/probe_a/probe_g"}),
    ]);
    city.rollout(
        "grand-1",
        &[
            meta("grand-1", Some("child-1"), Some("/root/probe_a/probe_g")),
            meta("thread-1", None, None),
            context("2026-11-26T09:07:00Z", "turn-p", "gpt-light-test", "low"),
            context("2026-11-26T09:07:00Z", "turn-c", "gpt-heavy-test", "high"),
            turn_event("turn_aborted", "turn-c"),
            context("2026-11-26T09:07:02Z", "turn-g", "gpt-light-test", "low"),
        ],
    );
    assert_eq!(
        city.report(),
        [
            format!("finding: {ALIAS} nothing let through as none ran gpt-heavy-test@high"),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_named_session_is_dated_by_its_conversation_s_start_and_not_by_its_bead() {
    let mut city = City::new();
    // The Mayor's bead was made before the policy was applied and lasts
    // across its restarts; the conversation it runs now began after.
    city.lists(
        "mayor-now",
        "mayor",
        "mayor",
        "claude",
        "2026-11-20T00:00:00Z",
    );
    city.also(&[session_line("mayor-now", "mayor", "mayor", "claude")]);
    city.claude(
        "mayor-now",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-opus-test",
            "xhigh",
        )],
    );
    assert_eq!(
        city.report(),
        [
            "finding: mayor above its model let through as research ran claude-opus-test@xhigh",
            "finding: mayor above its effort let through as research ran claude-opus-test@xhigh",
            "audit: 2 findings, 0 person, 0 unread",
        ]
    );
}

#[test]
fn a_named_session_whose_conversation_began_before_the_policy_is_not_audited() {
    let mut city = City::new();
    // The bead is newer than the line, as a bead remade under the policy can
    // be, but the conversation it holds began before the policy was applied.
    city.lists("old-talk", "mayor", "mayor", "claude", STARTED);
    let mut line = session_line("old-talk", "mayor", "mayor", "claude");
    line["at"] = json!("2026-11-26T07:00:00Z");
    city.also(&[line]);
    city.claude(
        "old-talk",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-opus-test",
            "xhigh",
        )],
    );
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_listed_session_with_no_session_line_is_dated_by_its_record() {
    let mut city = City::new();
    city.lists("bead-old", AGENT, ALIAS, "claude", "2026-11-20T00:00:00Z");
    city.claude(
        "bead-old",
        &[
            json!({"type": "user", "timestamp": "2026-11-26T09:00:00Z"}),
            assistant("2026-11-26T09:05:00Z", "claude-opus-test", "high"),
        ],
    );
    assert_eq!(
        city.report(),
        [
            format!(
                "finding: {ALIAS} above its model let through as implement ran claude-opus-test@high"
            ),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_hand_listed_on_the_hand_provider_is_read_as_the_harness_it_runs() {
    // Gas City lists a hand on the pack's `hand` provider, whose harness is
    // Claude Code; its `session` line names that harness, and with no line
    // it is read as the hand provider's base.
    for with_line in [true, false] {
        let mut city = hand_city("middleweight", "claude-opus-test", "xhigh", None);
        city.sessions[0]["provider"] = json!("hand");
        if with_line {
            city.also(&[session_line("hand", HAND_ALIAS, HAND, "claude")]);
        }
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
            ],
            "with a session line: {with_line}"
        );
    }
}

#[test]
fn a_codex_hand_is_audited_against_its_launch_after_the_alias_is_released() {
    let mut city = City::new();
    let template = "alpha/weforge-method.hand-codex";
    let mut run = run_line(
        "wf-thread-1",
        "implement",
        "heavyweight",
        "gpt-heavy-test",
        "high",
    );
    run["provider"] = json!("codex");
    run["template"] = json!(template);
    run["hand"] = json!(true);
    run["moved"] = json!("up");
    city.also(&[run]);
    city.lists("thread-1", template, HAND_ALIAS, "hand-codex", STARTED);
    city.rollout("thread-1", &[
        json!({"type": "session_meta", "timestamp": STARTED, "payload": {"id": "thread-1", "timestamp": STARTED}}),
        json!({"type": "turn_context", "timestamp": STARTED, "payload": {"model": "gpt-heavy-test", "effort": "xhigh"}}),
    ]);
    let expected = [
        format!(
            "finding: {HAND_ALIAS} above its effort let through as implement ran gpt-heavy-test@xhigh"
        ),
        "audit: 1 findings, 0 person, 0 unread".into(),
    ];
    assert_eq!(city.report(), expected);
    city.sessions.clear();
    let mut launch = session_line("thread-1", HAND_ALIAS, template, "codex");
    launch["at"] = json!("2026-11-26T09:00:35Z");
    city.also(&[launch]);
    assert_eq!(city.report(), expected);
}

#[test]
fn a_listed_session_with_no_key_is_unread_until_its_session_line_reads_it() {
    let mut city = City::new();
    city.sessions.push(json!({
        "id": "wf-nokey", "template": AGENT, "provider": "codex", "agent_name": ALIAS,
        "work_dir": "/work", "created_at": STARTED, "closed": false, "state": "active",
    }));
    // A row that never ran in the window, as a fixture's bead, is not a session.
    city.sessions.push(json!({
        "id": "wf-fixture", "created_at": "2026-11-20T00:00:00Z",
        "last_active": "0001-01-01T00:00:00Z", "closed": false, "state": "benchmark-fixture",
    }));
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
    // The harness's own `session` line, of the alias and provider, reads it.
    let mut line = session_line("thread-9", ALIAS, AGENT, "codex");
    line["at"] = json!("2026-11-26T09:00:05Z");
    city.also(&[line]);
    city.rollout(
        "thread-9",
        &[
            meta("thread-9", None, None),
            context("2026-11-26T09:05:00Z", "turn-9", "gpt-heavy-test", "high"),
        ],
    );
    assert_eq!(
        city.report(),
        [
            format!(
                "finding: {ALIAS} above its model let through as implement ran gpt-heavy-test@high"
            ),
            "audit: 1 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

#[test]
fn a_session_line_of_an_earlier_conversation_does_not_read_a_listed_session_with_no_key() {
    let mut city = City::new();
    // The policy stood from before the window, and the alias's earlier
    // conversation, read by its own line and record, ran only before it.
    city.also(&[applied(
        "2026-11-24T00:00:00Z",
        AGENT,
        "codex",
        "gpt-middle-test",
        "high",
    )]);
    let mut line = session_line("thread-old", ALIAS, AGENT, "codex");
    line["at"] = json!("2026-11-25T10:00:00Z");
    city.also(&[line]);
    city.rollout(
        "thread-old",
        &[
            meta("thread-old", None, None),
            context(
                "2026-11-25T10:05:00Z",
                "turn-old",
                "gpt-middle-test",
                "high",
            ),
        ],
    );
    // The bead lasts across both; the conversation in the window left no line.
    city.sessions.push(json!({
        "id": "wf-nokey", "template": AGENT, "provider": "codex", "agent_name": ALIAS,
        "work_dir": "/work", "created_at": "2026-11-20T00:00:00Z",
        "last_active": "2026-11-26T11:00:00Z", "closed": false, "state": "active",
    }));
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
}

#[test]
fn a_listed_session_with_no_key_whose_session_is_unread_is_counted_once() {
    let mut city = City::new();
    city.sessions.push(json!({
        "id": "wf-nokey", "template": AGENT, "provider": "codex", "agent_name": ALIAS,
        "work_dir": "/work", "created_at": STARTED, "last_active": "2026-11-26T11:00:00Z",
        "closed": false, "state": "active",
    }));
    // Its harness's line names the session, whose rollout is not found.
    let mut line = session_line("thread-9", ALIAS, AGENT, "codex");
    line["at"] = json!("2026-11-26T09:00:05Z");
    city.also(&[line]);
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
}

#[test]
fn a_listed_session_with_no_key_whose_conversation_began_before_the_policy_is_left_out() {
    let mut city = City::new();
    city.sessions.push(json!({
        "id": "wf-nokey", "template": AGENT, "provider": "codex", "agent_name": ALIAS,
        "work_dir": "/work", "created_at": "2026-11-26T07:00:00Z",
        "last_active": "2026-11-26T11:00:00Z", "closed": false, "state": "active",
    }));
    // The conversation began before the first `applied` line and ran on.
    let mut line = session_line("thread-9", ALIAS, AGENT, "codex");
    line["at"] = json!("2026-11-26T07:00:05Z");
    city.also(&[line]);
    city.rollout(
        "thread-9",
        &[
            meta("thread-9", None, None),
            context("2026-11-26T10:05:00Z", "turn-9", "gpt-heavy-test", "high"),
        ],
    );
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_session_that_started_while_a_fragment_was_loading_is_unread() {
    // The fragment was written at 10:00 and its reload answered at 10:05:
    // a session that started between them, or in the two minutes a harness
    // may take to write its line after a start the controller made before,
    // may have run either policy.
    for (started, expected) in [
        ("2026-11-26T09:59:00Z", "finding"),
        ("2026-11-26T10:02:00Z", "unread"),
        ("2026-11-26T10:06:00Z", "unread"),
        ("2026-11-26T10:08:00Z", "level"),
    ] {
        let mut city = City::new();
        let mut later = applied(
            "2026-11-26T10:05:00Z",
            AGENT,
            "claude",
            "claude-opus-test",
            "high",
        );
        later["written"] = json!("2026-11-26T10:00:00Z");
        city.also(&[later]);
        city.lists("loading", AGENT, ALIAS, "claude", started);
        let mut line = session_line("loading", ALIAS, AGENT, "claude");
        line["at"] = json!(started);
        city.also(&[line]);
        city.claude(
            "loading",
            &[assistant(
                "2026-11-26T10:10:00Z",
                "claude-opus-test",
                "high",
            )],
        );
        let report = city.report();
        let want: Vec<String> = match expected {
            "finding" => vec![
                format!(
                    "finding: {ALIAS} above its model let through as implement ran claude-opus-test@high"
                ),
                "audit: 1 findings, 0 person, 0 unread".to_owned(),
            ],
            "unread" => vec![
                format!("unread: {ALIAS}"),
                "audit: 0 findings, 0 person, 1 unread".to_owned(),
            ],
            _ => vec!["audit: 0 findings, 0 person, 0 unread".to_owned()],
        };
        assert_eq!(report, want, "started at {started}");
    }
}

/// An `applied` line whose fragment was written at `written` and whose
/// reload was answered at `at`, or not answered.
fn applied_window(at: &str, written: &str, loaded: bool, model: &str) -> Value {
    let mut line = applied(at, AGENT, "claude", model, "high");
    line["written"] = json!(written);
    line["loaded"] = json!(loaded);
    line
}

#[test]
fn a_session_in_the_loading_window_whose_record_alone_shows_the_window_is_unread() {
    let mut city = City::new();
    city.policy(&[applied_window(
        "2026-11-24T10:05:00Z",
        "2026-11-24T10:00:00Z",
        true,
        "claude-sonnet-test",
    )]);
    // Asleep now: nothing but its record shows that it ran today.
    city.lists("long", AGENT, ALIAS, "claude", "2026-11-24T10:02:00Z");
    let mut line = session_line("long", ALIAS, AGENT, "claude");
    line["at"] = json!("2026-11-24T10:02:00Z");
    city.also(&[line]);
    city.claude(
        "long",
        &[assistant(
            "2026-11-26T11:00:00Z",
            "claude-opus-test",
            "high",
        )],
    );
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
}

#[test]
fn a_session_in_the_first_line_s_loading_window_is_unread_and_not_left_out() {
    let mut city = City::new();
    city.policy(&[applied_window(
        "2026-11-26T08:00:00Z",
        "2026-11-26T07:55:00Z",
        true,
        "claude-sonnet-test",
    )]);
    city.lists("early", AGENT, ALIAS, "claude", "2026-11-26T07:58:00Z");
    let mut line = session_line("early", ALIAS, AGENT, "claude");
    line["at"] = json!("2026-11-26T07:58:00Z");
    city.also(&[line]);
    city.claude(
        "early",
        &[assistant(
            "2026-11-26T09:00:00Z",
            "claude-opus-test",
            "high",
        )],
    );
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
}

#[test]
fn a_fragment_no_reload_loaded_leaves_its_sessions_unread_until_the_next_line() {
    let mut city = City::new();
    city.also(&[
        applied_window(
            "2026-11-26T09:10:00Z",
            "2026-11-26T09:00:00Z",
            false,
            "claude-opus-test",
        ),
        applied_window(
            "2026-11-26T10:05:00Z",
            "2026-11-26T10:00:00Z",
            true,
            "claude-opus-test",
        ),
    ]);
    for (key, started) in [
        ("before", "2026-11-26T08:59:00Z"),
        ("open", "2026-11-26T09:30:00Z"),
        ("after", "2026-11-26T10:30:00Z"),
    ] {
        city.lists(key, AGENT, &format!("{ALIAS}-{key}"), "claude", started);
        let mut line = session_line(key, &format!("{ALIAS}-{key}"), AGENT, "claude");
        line["at"] = json!(started);
        city.also(&[line]);
        // Sonnet: within what each line lets through.
        city.claude(
            key,
            &[assistant(
                "2026-11-26T11:00:00Z",
                "claude-sonnet-test",
                "high",
            )],
        );
    }
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}-open"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
}

#[test]
fn a_listed_session_with_no_key_whose_session_began_before_the_policy_and_wrote_no_line_since_is_left_out()
 {
    let mut city = City::new();
    // A Codex conversation begun before the policy, its one line long before
    // the window, still running: Gas City shows it active today.
    let mut line = session_line("thread-old", ALIAS, AGENT, "codex");
    line["at"] = json!("2026-11-20T07:00:00Z");
    city.also(&[line]);
    city.sessions.push(json!({
        "id": "wf-nokey", "template": AGENT, "provider": "codex", "agent_name": ALIAS,
        "work_dir": "/work", "created_at": "2026-11-20T06:59:00Z",
        "last_active": "2026-11-26T11:00:00Z", "closed": false, "state": "active",
    }));
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_listed_session_with_no_key_that_ran_only_in_the_first_line_s_window_is_unread() {
    let mut city = City::new();
    city.policy(&[applied_window(
        "2026-11-26T10:05:00Z",
        "2026-11-26T10:00:00Z",
        true,
        "claude-sonnet-test",
    )]);
    // Started by `gc session new` on the written fragment, it left no line.
    city.sessions.push(json!({
        "id": "wf-nokey", "template": AGENT, "provider": "codex", "agent_name": ALIAS,
        "work_dir": "/work", "created_at": "2026-11-26T10:01:00Z",
        "last_active": "2026-11-26T10:04:00Z", "closed": true, "state": "closed",
    }));
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}"),
            "audit: 0 findings, 0 person, 1 unread".to_owned(),
        ]
    );
}

#[test]
fn a_window_no_reload_loaded_ends_at_the_next_line_a_reload_loaded() {
    let mut city = City::new();
    let mut unchanged = applied(
        "2026-11-26T10:00:00Z",
        AGENT,
        "claude",
        "claude-opus-test",
        "high",
    );
    unchanged["loaded"] = json!(true);
    let mut unchanged_unloaded = unchanged.clone();
    unchanged_unloaded["at"] = json!("2026-11-26T09:30:00Z");
    unchanged_unloaded["loaded"] = json!(false);
    city.also(&[
        applied_window(
            "2026-11-26T09:10:00Z",
            "2026-11-26T09:00:00Z",
            false,
            "claude-opus-test",
        ),
        // The same fragment again, its reload not answered: it ends nothing.
        unchanged_unloaded,
        // The same fragment again, loaded: the window ends two minutes on.
        unchanged,
    ]);
    for (key, started) in [
        ("open", "2026-11-26T09:45:00Z"),
        ("grace", "2026-11-26T10:01:00Z"),
        ("after", "2026-11-26T10:03:00Z"),
    ] {
        let alias = format!("{ALIAS}-{key}");
        city.lists(key, AGENT, &alias, "claude", started);
        let mut line = session_line(key, &alias, AGENT, "claude");
        line["at"] = json!(started);
        city.also(&[line]);
        city.claude(
            key,
            &[assistant(
                "2026-11-26T11:00:00Z",
                "claude-sonnet-test",
                "high",
            )],
        );
    }
    assert_eq!(
        city.report(),
        [
            format!("unread: {ALIAS}-open"),
            format!("unread: {ALIAS}-grace"),
            "audit: 0 findings, 0 person, 2 unread".to_owned(),
        ]
    );
}

#[test]
fn pruning_keeps_the_older_line_whose_window_no_later_line_closed() {
    let city = City::new();
    // A fragment written and never loaded, then the same text again, its
    // reload also not answered: the first line's window is still open.
    city.policy(&[
        json!({"at": "2026-08-01T00:10:00Z", "door": "applied", "agents": [],
               "written": "2026-08-01T00:00:00Z", "loaded": false}),
        json!({"at": "2026-09-01T00:10:00Z", "door": "applied", "agents": [],
               "loaded": false}),
    ]);
    city.session_starts("some", STARTED);
    let lines = fs::read_to_string(city.root().join("state/policy.jsonl")).unwrap();
    let doors: Vec<(String, String)> = lines
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .map(|line| {
            (
                line["door"].as_str().unwrap().to_owned(),
                line["at"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        doors,
        [
            ("applied".to_owned(), "2026-08-01T00:10:00Z".to_owned()),
            ("applied".to_owned(), "2026-09-01T00:10:00Z".to_owned()),
            ("session".to_owned(), STARTED.to_owned()),
        ]
    );
}

#[test]
fn pruning_drops_an_older_line_whose_window_a_later_line_closed() {
    let city = City::new();
    // Written and never loaded, then loaded by a run of the same text, then
    // that text again with its reload not answered: the window is closed.
    city.policy(&[
        json!({"at": "2026-08-01T00:10:00Z", "door": "applied", "agents": [],
               "written": "2026-08-01T00:00:00Z", "loaded": false}),
        json!({"at": "2026-08-15T00:10:00Z", "door": "applied", "agents": [],
               "loaded": true}),
        json!({"at": "2026-09-01T00:10:00Z", "door": "applied", "agents": [],
               "loaded": false}),
    ]);
    city.session_starts("some", STARTED);
    let lines = fs::read_to_string(city.root().join("state/policy.jsonl")).unwrap();
    let kept: Vec<String> = lines
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["door"] == "applied")
        .map(|line| line["at"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(kept, ["2026-09-01T00:10:00Z"]);
}

#[test]
fn pruning_keeps_an_older_line_whose_window_only_a_recent_line_closed() {
    let city = City::new();
    // Written and never loaded, the same text again unloaded, and weeks later
    // a new fragment loaded: the first window ran until then.
    city.policy(&[
        json!({"at": "2026-08-01T00:10:00Z", "door": "applied", "agents": [],
               "written": "2026-08-01T00:00:00Z", "loaded": false}),
        json!({"at": "2026-09-01T00:10:00Z", "door": "applied", "agents": [],
               "loaded": false}),
        json!({"at": "2026-11-20T00:10:00Z", "door": "applied", "agents": [],
               "written": "2026-11-20T00:00:00Z", "loaded": true}),
    ]);
    city.session_starts("some", STARTED);
    let lines = fs::read_to_string(city.root().join("state/policy.jsonl")).unwrap();
    let kept: Vec<String> = lines
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["door"] == "applied")
        .map(|line| line["at"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        kept,
        [
            "2026-08-01T00:10:00Z",
            "2026-09-01T00:10:00Z",
            "2026-11-20T00:10:00Z"
        ]
    );
}

// What `policy run` let through, joined to what ran.

/// An `applied` line of a table whose Codex launch default is the heavyweight
/// model below its own effort, so that a review's thread read without its
/// `run` line is above its effort.
fn applied_launches() -> Value {
    json!({"at": APPLIED, "door": "applied", "agents": [
        {"agent": "mayor", "provider": "claude",
         "model": "claude-opus-test", "effort": "high"},
        {"agent": "weforge-method.liaison", "provider": "claude",
         "model": "claude-opus-test", "effort": "high"}],
        "floors": {"claude": {"model": "claude-haiku-test", "effort": "medium"},
                   "codex": {"model": "gpt-light-test", "effort": "medium"}},
        "launch": {"claude": {"model": "claude-opus-test", "effort": "high"},
                   "codex": {"model": "gpt-heavy-test", "effort": "medium"}}})
}

/// What `policy run` wrote where no session's names were set, as under a
/// timer's script; `id` is the run's, which older lines lack.
fn shell_run(at: &str, dir: &str, kind: &str, model: &str, id: Option<&str>) -> Value {
    let mut line = json!({"at": at, "door": "run", "session": null, "alias": null,
        "template": null, "work_dir": dir, "kind": kind, "tier": "heavyweight",
        "provider": "codex", "model": model, "effort": "high"});
    if let Some(id) = id {
        line["run"] = id.into();
    }
    line
}

/// The `session` line of a Codex thread started there.
fn shell_thread(key: &str, at: &str, dir: &str, id: Option<&str>) -> Value {
    let mut line = json!({"at": at, "door": "session", "session": key, "call": null,
        "alias": null, "template": null, "work_dir": dir,
        "model": "gpt-heavy-test", "provider": "codex"});
    if let Some(id) = id {
        line["run"] = id.into();
    }
    line
}

/// A rollout of `thread` with a turn for each time and model, at high effort.
fn thread_ran(city: &City, thread: &str, turns: &[(&str, &str)]) {
    let mut lines = vec![json!({"type": "session_meta", "payload": {"id": thread}})];
    lines.extend(turns.iter().map(|(at, model)| {
        json!({"type": "turn_context", "timestamp": at,
               "payload": {"model": model, "effort": "high"}})
    }));
    city.rollout(thread, &lines);
}

#[test]
fn a_review_started_outside_any_session_is_what_its_run_line_let_through() {
    // Two reviews started at once in two directories: both `run` lines, then
    // both threads' `session` lines. Older lines carry no id.
    for ids in [true, false] {
        let city = City::new();
        let id = |id: &'static str| ids.then_some(id);
        city.policy(&[
            applied_launches(),
            shell_run(
                "2026-11-26T09:00:00Z",
                "/scratch/review",
                "review",
                "gpt-heavy-test",
                id("run-1"),
            ),
            shell_run(
                "2026-11-26T09:00:00Z",
                "/worktrees/merge",
                "review",
                "gpt-heavy-test",
                id("run-2"),
            ),
            shell_thread(
                "thread-1",
                "2026-11-26T09:00:05Z",
                "/scratch/review",
                id("run-1"),
            ),
            shell_thread(
                "thread-2",
                "2026-11-26T09:00:05Z",
                "/worktrees/merge",
                id("run-2"),
            ),
        ]);
        for thread in ["thread-1", "thread-2"] {
            thread_ran(&city, thread, &[("2026-11-26T09:05:00Z", "gpt-heavy-test")]);
        }
        assert_eq!(
            city.report(),
            ["audit: 0 findings, 0 person, 0 unread"],
            "with ids: {ids}"
        );
    }
}

#[test]
fn a_run_above_its_kind_is_still_found() {
    for ids in [true, false] {
        let city = City::new();
        let id = ids.then_some("run-1");
        city.policy(&[
            applied_launches(),
            shell_run(
                "2026-11-26T09:00:00Z",
                "/work",
                "implement",
                "gpt-middle-test",
                id,
            ),
            shell_thread("thread-1", "2026-11-26T09:00:05Z", "/work", id),
        ]);
        thread_ran(
            &city,
            "thread-1",
            &[("2026-11-26T09:05:00Z", "gpt-heavy-test")],
        );
        assert_eq!(
            city.report(),
            [
                "finding: thread-1 above its model let through as implement ran gpt-heavy-test@high",
                "audit: 1 findings, 0 person, 0 unread",
            ],
            "with ids: {ids}"
        );
    }
}

#[test]
fn a_run_s_allowance_covers_the_one_session_it_started() {
    // Beside the run's own thread: one started below it, which inherits its
    // id, and one started in the same directory an hour later. Neither was
    // let through, and each is held to the launch default.
    for ids in [true, false] {
        let city = City::new();
        let id = ids.then_some("run-1");
        city.policy(&[
            applied_launches(),
            shell_run(
                "2026-11-26T09:00:00Z",
                "/work",
                "review",
                "gpt-heavy-test",
                id,
            ),
            shell_thread("thread-1", "2026-11-26T09:00:05Z", "/work", id),
            shell_thread("thread-2", "2026-11-26T09:00:10Z", "/work", id),
            shell_thread("thread-3", "2026-11-26T10:00:00Z", "/work", None),
        ]);
        for thread in ["thread-1", "thread-2", "thread-3"] {
            thread_ran(&city, thread, &[("2026-11-26T10:05:00Z", "gpt-heavy-test")]);
        }
        assert_eq!(
            city.report(),
            [
                "finding: thread-2 above its effort let through as research ran gpt-heavy-test@high",
                "finding: thread-3 above its effort let through as research ran gpt-heavy-test@high",
                "audit: 2 findings, 0 person, 0 unread",
            ],
            "with ids: {ids}"
        );
    }
}

#[test]
fn a_claude_run_that_names_its_session_covers_that_session_alone() {
    // The run's harness has no hook and writes no line. A harness below it
    // that has one inherits the id, and is not the session the line names.
    let city = City::new();
    let mut run = shell_run(
        "2026-11-26T09:00:00Z",
        "/work",
        "design",
        "claude-opus-test",
        Some("run-1"),
    );
    run["provider"] = "claude".into();
    run["effort"] = "xhigh".into();
    run["harness_session"] = "run-1".into();
    let mut below = shell_thread("below", "2026-11-26T09:00:30Z", "/work", Some("run-1"));
    below["provider"] = "claude".into();
    city.policy(&[applied_launches(), run, below]);
    city.claude(
        "below",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-opus-test",
            "xhigh",
        )],
    );
    assert_eq!(
        city.report(),
        [
            "finding: below above its effort let through as research ran claude-opus-test@xhigh",
            "audit: 1 findings, 0 person, 0 unread",
        ]
    );
}

#[test]
fn a_run_that_takes_a_session_up_again_covers_its_turns_from_then_on() {
    // A review's thread, then taken up by `policy run implement`.
    for (after, found) in [("gpt-middle-test", false), ("gpt-heavy-test", true)] {
        let city = City::new();
        city.policy(&[
            applied_launches(),
            shell_run(
                "2026-11-26T09:00:00Z",
                "/work",
                "review",
                "gpt-heavy-test",
                Some("run-1"),
            ),
            shell_thread("thread-1", "2026-11-26T09:00:05Z", "/work", Some("run-1")),
            shell_run(
                "2026-11-26T10:00:00Z",
                "/work",
                "implement",
                "gpt-middle-test",
                Some("run-2"),
            ),
            shell_thread("thread-1", "2026-11-26T10:00:05Z", "/work", Some("run-2")),
        ]);
        thread_ran(
            &city,
            "thread-1",
            &[
                ("2026-11-26T09:05:00Z", "gpt-heavy-test"),
                ("2026-11-26T10:05:00Z", after),
            ],
        );
        let expected: &[&str] = if found {
            &[
                "finding: thread-1 above its model let through as implement ran gpt-heavy-test@high",
                "audit: 1 findings, 0 person, 0 unread",
            ]
        } else {
            &["audit: 0 findings, 0 person, 0 unread"]
        };
        assert_eq!(city.report(), expected, "after: {after}");
    }
}

#[test]
fn a_resume_s_allowance_ends_at_a_later_launch_that_no_run_made() {
    // An implement thread is taken up by a review, which exits, and then by a
    // launch outside `policy run`, whose hook writes a line with no id. That
    // launch's turn is the implement thread's again, not the review's.
    let city = City::new();
    city.policy(&[
        applied_launches(),
        shell_run(
            "2026-11-26T09:00:00Z",
            "/work",
            "implement",
            "gpt-middle-test",
            Some("run-1"),
        ),
        shell_thread("thread-1", "2026-11-26T09:00:05Z", "/work", Some("run-1")),
        shell_run(
            "2026-11-26T10:00:00Z",
            "/work",
            "review",
            "gpt-heavy-test",
            Some("run-2"),
        ),
        shell_thread("thread-1", "2026-11-26T10:00:05Z", "/work", Some("run-2")),
        shell_thread("thread-1", "2026-11-26T11:00:00Z", "/work", None),
    ]);
    thread_ran(
        &city,
        "thread-1",
        &[
            ("2026-11-26T09:05:00Z", "gpt-middle-test"),
            ("2026-11-26T10:05:00Z", "gpt-heavy-test"),
            ("2026-11-26T11:05:00Z", "gpt-heavy-test"),
        ],
    );
    assert_eq!(
        city.report(),
        [
            "finding: thread-1 above its model let through as implement ran gpt-heavy-test@high",
            "audit: 1 findings, 0 person, 0 unread",
        ]
    );
}

/// What `policy run` wrote when a session named `alias` tried a run in a
/// directory with no hook, so that the harness left no line of its own.
fn hookless_run(at: &str, alias: &str, dir: &str, id: Option<&str>) -> Value {
    let mut line = json!({"at": at, "door": "run", "session": format!("wf-{alias}"),
        "alias": alias, "template": alias, "work_dir": dir, "kind": "implement",
        "tier": "middleweight", "provider": "claude",
        "model": "claude-sonnet-test", "effort": "high"});
    if let Some(id) = id {
        line["run"] = id.into();
        line["harness_session"] = id.into();
    }
    line
}

/// A `session` line at `at` in `dir`, as a start or a compaction writes one.
fn session_at(at: &str, key: &str, name: &str, dir: &str, model: &str) -> Value {
    let mut line = session_line(key, name, name, "claude");
    line["at"] = at.into();
    line["work_dir"] = dir.into();
    line["model"] = model.into();
    line
}

#[test]
fn a_run_that_left_no_session_line_lends_its_allowance_to_no_later_session() {
    let turn = |at: &str| assistant(at, "claude-opus-test", "high");
    for ids in [false, true] {
        let mut city = City::new();
        city.lists("mayor-talk", "mayor", "mayor", "claude", STARTED);
        city.claude(
            "mayor-talk",
            &[turn("2026-11-26T09:05:00Z"), turn("2026-11-26T09:30:00Z")],
        );
        city.lists(
            "liaison-talk",
            "weforge-method.liaison",
            "liaison",
            "claude",
            STARTED,
        );
        city.claude("liaison-talk", &[turn("2026-11-26T11:05:00Z")]);
        city.policy(&[
            applied_launches(),
            session_at(STARTED, "mayor-talk", "mayor", "/city", "claude-opus-test"),
            hookless_run(
                "2026-11-26T09:09:00Z",
                "mayor",
                "/tmp/probe",
                ids.then_some("run-1"),
            ),
            // An agent of the Mayor's compacts: a line under the Mayor's own
            // key, with the agent's model.
            session_at(
                "2026-11-26T09:26:00Z",
                "mayor-talk",
                "mayor",
                "/city",
                "claude-sonnet-test",
            ),
            // Half a minute after a run in another directory, the liaison's
            // own session starts.
            hookless_run(
                "2026-11-26T10:59:30Z",
                "liaison",
                "/src/other",
                ids.then_some("run-2"),
            ),
            session_at(
                "2026-11-26T11:00:00Z",
                "liaison-talk",
                "liaison",
                "/city/liaison",
                "claude-opus-test",
            ),
        ]);
        assert_eq!(
            city.report(),
            ["audit: 0 findings, 0 person, 0 unread"],
            "with ids: {ids}"
        );
    }
}

#[test]
fn an_agent_resumed_by_a_message_is_judged_by_its_own_kind() {
    // A plan agent works, is resumed by a message and works on, under one
    // call, while an implement run is tried beside it.
    let mut city = City::new();
    city.lists("mayor-talk", "mayor", "mayor", "claude", STARTED);
    let turn = |at: &str, model: &str| assistant(at, model, "high");
    city.claude(
        "mayor-talk",
        &[turn("2026-11-26T09:05:00Z", "claude-opus-test")],
    );
    city.claude_subagent(
        "mayor-talk",
        "planner",
        "call-plan",
        &[
            turn("2026-11-26T09:20:00Z", "claude-opus-test"),
            turn("2026-11-26T09:50:00Z", "claude-opus-test"),
        ],
    );
    city.claude_subagent(
        "mayor-talk",
        "builder",
        "call-build",
        &[turn("2026-11-26T09:30:00Z", "claude-sonnet-test")],
    );
    city.policy(&[
        applied_launches(),
        session_at(STARTED, "mayor-talk", "mayor", "/city", "claude-opus-test"),
        agent_line(
            "mayor-talk",
            "call-plan",
            "plan",
            "claude-opus-test",
            "high",
        ),
        agent_line(
            "mayor-talk",
            "call-build",
            "implement",
            "claude-sonnet-test",
            "high",
        ),
        hookless_run("2026-11-26T09:25:00Z", "mayor", "/tmp/probe", None),
        session_at(
            "2026-11-26T09:40:00Z",
            "mayor-talk",
            "mayor",
            "/city",
            "claude-opus-test",
        ),
    ]);
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_hand_is_not_held_to_a_run_of_its_own_that_left_no_session_line() {
    // The hand has no launcher's line. The line its later run wrote carries
    // the hand's Gas City id, and no session line follows it.
    let city = hand_city("middleweight", "claude-sonnet-test", "high", None);
    let mut run = run_line(
        "wf-hand",
        "research",
        "lightweight",
        "claude-haiku-test",
        "medium",
    );
    run["at"] = "2026-11-26T09:03:30Z".into();
    city.also(&[session_line("hand", HAND_ALIAS, HAND, "claude"), run]);
    assert_eq!(city.report(), ["audit: 0 findings, 0 person, 0 unread"]);
}

#[test]
fn a_finding_names_what_it_was_read_from() {
    let mut city = City::new();
    city.lists("parent", AGENT, ALIAS, "claude", STARTED);
    let opus = assistant("2026-11-26T09:05:00Z", "claude-opus-test", "high");
    city.claude("parent", std::slice::from_ref(&opus));
    for (agent, call) in [("a1", "call-1"), ("a2", "call-2")] {
        city.claude_subagent("parent", agent, call, std::slice::from_ref(&opus));
        city.also(&[agent_line(
            "parent",
            call,
            "review",
            "claude-sonnet-test",
            "high",
        )]);
    }
    assert_eq!(
        city.named(&[]),
        [
            format!(
                "finding: {ALIAS} above its model let through as implement ran claude-opus-test@high (read from session parent)"
            ),
            format!(
                "finding: {ALIAS} above its model let through as review ran claude-opus-test@high (read from agent a1 of session parent and 1 more)"
            ),
            "audit: 2 findings, 0 person, 0 unread".to_owned(),
        ]
    );
}

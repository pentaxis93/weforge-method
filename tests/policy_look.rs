//! model-policy: `weforge-policy look` reads one named session's record and
//! reports what it and its agents ran, and what of that nothing let through.
//!
//! The city is a temporary directory. Claude's records are under
//! `$HOME/.claude/projects/` and Codex's under `$CODEX_HOME/sessions/`. The
//! resolver's file is written by the test, line by line. Gas City is a stand-in
//! `gc`, which only `apply` calls.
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

const APPLIED: &str = "2026-11-26T08:00:00Z";
const STARTED: &str = "2026-11-26T09:00:00Z";
const AGENT: &str = "weforge-method/superpowers.implementer";
const ALIAS: &str = "weforge-method/superpowers.implementer-1";

const POLICY: &str = r#"dir = "state"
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
  # The providers as Gas City resolves them once the fragment is loaded,
  # each with the table's floor.
  *"config show"*) echo '{"config":{"Providers":{"claude":{"OptionDefaults":{"model":"claude-haiku-test","effort":"medium"}},"codex":{"OptionDefaults":{"model":"gpt-light-test","effort":"medium"}}}}}' ;;
  *"agent list"*) cat "$AGENTS" ;;
  *"reload --soft"*) echo "reloaded" ;;
  *) echo "unexpected gc call: $*" >&2; exit 1 ;;
esac
"#,
        );
        let city = Self { h };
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

    /// The `session` line of a conversation that began at `STARTED`.
    fn starts(&self, key: &str, template: &str, alias: &str, provider: &str) {
        self.also(&[session_line(key, alias, template, provider)]);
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

    fn look(&self, name: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
            .arg("--city")
            .arg(self.root())
            .args(["look", name])
            .current_dir(self.root())
            .env_clear()
            .env("HOME", self.root().join("home"))
            .env("CODEX_HOME", self.root().join("codex"))
            .output()
            .unwrap()
    }

    /// The look's output lines, after it exited 0.
    fn lines(&self, name: &str) -> Vec<String> {
        let output = self.look(name);
        assert_eq!(output.status.code(), Some(0), "{}", text(&output));
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// What the look found or could not tell: its `finding:`, `person:` and
    /// `unread:` lines, each finding without what it was read from.
    fn found(&self, name: &str) -> Vec<String> {
        self.lines(name)
            .iter()
            .filter(|line| {
                ["finding: ", "person: ", "unread: "]
                    .iter()
                    .any(|kind| line.starts_with(kind))
            })
            .map(|line| line.split(" (read from ").next().unwrap().to_owned())
            .collect()
    }
}

/// The city's own `apply` and hook write the lines a look reads.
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
    let agents = [json!({"agent": agent, "provider": provider, "model": model, "effort": effort})];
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

/// A Claude session of the implement agent that began at `STARTED`, with the
/// turns it ran.
fn claude_city(turns: &[Value]) -> City {
    let city = City::new();
    city.starts("key-1", AGENT, ALIAS, "claude");
    city.claude("key-1", turns);
    city
}

fn above(alias: &str, what: &str, kind: &str, ran: &str) -> String {
    format!("finding: {alias} {what} let through as {kind} ran {ran}")
}

#[test]
fn a_look_says_what_the_session_ran_and_finds_nothing_where_it_matches() {
    let turn = assistant("2026-11-26T09:05:00Z", "claude-sonnet-test", "high");
    let city = claude_city(&[turn.clone(), turn]);
    let want = [
        format!("session: {ALIAS} claude key-1"),
        "ran: claude-sonnet-test@high".to_owned(),
        "look: 0 findings".to_owned(),
    ];
    assert_eq!(city.lines(ALIAS), want);
    assert_eq!(city.lines("key-1"), want);
}

#[test]
fn a_model_above_and_an_effort_above_are_findings_that_name_what_they_were_read_from() {
    let city = claude_city(&[assistant(
        "2026-11-26T09:05:00Z",
        "claude-opus-test",
        "xhigh",
    )]);
    assert_eq!(
        city.lines(ALIAS),
        [
            format!("session: {ALIAS} claude key-1"),
            "ran: claude-opus-test@xhigh".to_owned(),
            format!(
                "{} (read from session key-1)",
                above(
                    ALIAS,
                    "above its model",
                    "implement",
                    "claude-opus-test@xhigh"
                )
            ),
            format!(
                "{} (read from session key-1)",
                above(
                    ALIAS,
                    "above its effort",
                    "implement",
                    "claude-opus-test@xhigh"
                )
            ),
            "look: 2 findings".to_owned(),
        ]
    );
}

#[test]
fn an_alias_names_its_newest_conversation_that_no_policy_run_started() {
    let city = City::new();
    let mut older = session_line("older", ALIAS, AGENT, "claude");
    older["at"] = "2026-11-26T08:30:00Z".into();
    let mut run = session_line("run-below", ALIAS, AGENT, "claude");
    run["at"] = "2026-11-26T10:00:00Z".into();
    run["run"] = "run-1".into();
    city.also(&[older, session_line("newer", ALIAS, AGENT, "claude"), run]);
    assert_eq!(
        city.lines(ALIAS)[0],
        format!("session: {ALIAS} claude newer")
    );
}

/// The city's table asks for the long context window with `[1m]`, and
/// Claude's record names the model that ran without it: they are one model,
/// and a model above it is still told apart.
#[test]
fn an_id_with_and_without_the_long_window_suffix_is_one_model() {
    let city = City::new();
    city.policy(&[applied(
        APPLIED,
        AGENT,
        "claude",
        "claude-sonnet-test[1m]",
        "high",
    )]);
    let table = POLICY
        .replace("\"claude-opus-test\"", "\"claude-opus-test[1m]\"")
        .replace("\"claude-sonnet-test\"", "\"claude-sonnet-test[1m]\"");
    fs::write(city.root().join("capacity.toml"), table).unwrap();
    city.starts("same", AGENT, ALIAS, "claude");
    let turn = |model: &str| assistant("2026-11-26T09:05:00Z", model, "high");
    city.claude(
        "same",
        &[turn("claude-sonnet-test"), turn("claude-sonnet-test[1m]")],
    );
    assert_eq!(city.found(ALIAS), [""; 0]);
    city.claude("same", &[turn("claude-opus-test")]);
    assert_eq!(
        city.found(ALIAS),
        [above(
            ALIAS,
            "above its model",
            "implement",
            "claude-opus-test@high"
        )]
    );
}

#[test]
fn an_advisor_line_is_a_second_model_and_a_faster_tier_is_a_finding() {
    let mut with_advisor = assistant("2026-11-26T09:05:00Z", "claude-sonnet-test", "high");
    with_advisor["advisorModel"] = "claude-opus-test".into();
    let mut fast = assistant("2026-11-26T09:06:00Z", "claude-sonnet-test", "high");
    fast["message"]["usage"]["speed"] = "fast".into();
    let city = claude_city(&[with_advisor, fast]);
    assert_eq!(
        city.found(ALIAS),
        [
            above(
                ALIAS,
                "a second model",
                "implement",
                "claude-opus-test@high"
            ),
            above(
                ALIAS,
                "a faster tier",
                "implement",
                "claude-sonnet-test@high"
            ),
        ]
    );
}

#[test]
fn a_subagent_is_compared_with_the_agent_line_its_call_joins_and_nothing_else_is_a_finding() {
    let turn = |model: &str| assistant("2026-11-26T09:06:00Z", model, "high");
    let city = claude_city(&[turn("claude-sonnet-test")]);
    city.also(&[agent_line(
        "key-1",
        "call-1",
        "review",
        "claude-sonnet-test",
        "high",
    )]);
    // Within its admitted line, above it, and a call no line admitted.
    city.claude_subagent("key-1", "a1", "call-1", &[turn("claude-sonnet-test")]);
    city.claude_subagent("key-1", "a2", "call-1", &[turn("claude-opus-test")]);
    city.claude_subagent("key-1", "a3", "call-9", &[turn("claude-sonnet-test")]);
    assert_eq!(
        city.lines(ALIAS),
        [
            format!("session: {ALIAS} claude key-1"),
            "ran: claude-sonnet-test@high".to_owned(),
            "ran: claude-sonnet-test@high (agent a1)".to_owned(),
            "ran: claude-opus-test@high (agent a2)".to_owned(),
            "ran: claude-sonnet-test@high (agent a3)".to_owned(),
            format!(
                "{} (read from agent a2 of session key-1)",
                above(ALIAS, "above its model", "review", "claude-opus-test@high")
            ),
            format!(
                "{} (read from agent a3 of session key-1)",
                above(ALIAS, "nothing", "none", "claude-sonnet-test@high")
            ),
            "look: 2 findings".to_owned(),
        ]
    );
}

#[test]
fn a_persons_switch_makes_the_later_lines_theirs_and_the_agents_after_it_keep_their_kind() {
    let city = claude_city(&[
        assistant("2026-11-26T09:05:00Z", "claude-sonnet-test", "high"),
        assistant("2026-11-26T09:20:00Z", "claude-opus-test", "high"),
    ]);
    city.also(&[
        json!({"at": "2026-11-26T09:10:00Z", "door": "switch", "session": "key-1",
               "from_model": "claude-sonnet-test", "to_model": "claude-opus-test"}),
        // The agent the session started after the switch is still its kind's.
        agent_line("key-1", "call-2", "review", "claude-sonnet-test", "high"),
    ]);
    city.claude_subagent(
        "key-1",
        "a1",
        "call-2",
        &[assistant(
            "2026-11-26T09:31:00Z",
            "claude-opus-test",
            "high",
        )],
    );
    assert_eq!(
        city.found(ALIAS),
        [
            above(ALIAS, "above its model", "review", "claude-opus-test@high"),
            format!("person: {ALIAS} changed to claude-opus-test"),
        ]
    );
}

// What a session was let through as.

#[test]
fn a_session_is_compared_with_the_applied_line_before_its_start_and_not_a_later_one() {
    let turn = assistant("2026-11-26T09:05:00Z", "claude-sonnet-test", "high");
    let city = claude_city(&[turn]);
    // The table moved implement down and then up after the session began; it
    // still holds the policy it was started under.
    city.also(&[applied(
        "2026-11-26T10:00:00Z",
        AGENT,
        "claude",
        "claude-haiku-test",
        "medium",
    )]);
    assert_eq!(city.found(ALIAS), [""; 0]);
    let city = claude_city(&[assistant(
        "2026-11-26T09:05:00Z",
        "claude-opus-test",
        "high",
    )]);
    city.also(&[applied(
        "2026-11-26T10:00:00Z",
        AGENT,
        "claude",
        "claude-opus-test",
        "xhigh",
    )]);
    assert_eq!(
        city.found(ALIAS),
        [above(
            ALIAS,
            "above its model",
            "implement",
            "claude-opus-test@high"
        )]
    );
}

fn unread(why: &str) -> Vec<String> {
    vec![format!("unread: {ALIAS}: {why}")]
}

#[test]
fn a_record_not_found_is_unread_and_not_a_finding() {
    let city = City::new();
    city.starts("key-1", AGENT, ALIAS, "claude");
    assert_eq!(
        city.lines(ALIAS),
        [
            format!("session: {ALIAS} claude key-1"),
            format!("unread: {ALIAS}: claude's record of session key-1 is not found"),
        ]
    );
}

#[test]
fn a_name_no_session_line_holds_is_unread() {
    let city = City::new();
    assert_eq!(
        city.lines("nobody"),
        ["unread: nobody: no session line of the resolver's file names it"]
    );
}

#[test]
fn a_session_started_before_the_first_applied_line_is_unread_and_shows_what_it_ran() {
    let city = claude_city(&[assistant("2026-11-26T09:05:00Z", "claude-opus-test", "max")]);
    city.policy(&[session_line("key-1", ALIAS, AGENT, "claude")]);
    assert_eq!(
        city.lines(ALIAS),
        [
            format!("session: {ALIAS} claude key-1"),
            "ran: claude-opus-test@max".to_owned(),
            format!("unread: {ALIAS}: it started before the first routes fragment on record"),
            "look: 0 findings".to_owned(),
        ]
    );
}

#[test]
fn turns_from_before_the_first_session_line_are_unread_and_the_rest_are_judged() {
    // A conversation taken up again: its record begins weeks before the first
    // line that names it. A first turn stamped a moment before that line is
    // the line's own.
    let city = claude_city(&[
        assistant("2026-11-10T09:00:00Z", "claude-opus-test", "xhigh"),
        assistant("2026-11-26T08:59:59Z", "claude-opus-test", "high"),
    ]);
    city.claude_subagent(
        "key-1",
        "a1",
        "call-9",
        &[assistant(
            "2026-11-10T09:01:00Z",
            "claude-opus-test",
            "xhigh",
        )],
    );
    assert_eq!(
        city.found(ALIAS),
        [
            above(
                ALIAS,
                "above its model",
                "implement",
                "claude-opus-test@high"
            ),
            format!("unread: {ALIAS}: it ran turns before its first session line on record"),
        ]
    );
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
fn a_session_that_started_while_a_fragment_was_loading_is_unread() {
    let turn = assistant("2026-11-26T11:00:00Z", "claude-sonnet-test", "high");
    let loading = unread("it started while a routes fragment was loading");
    // The session starts at 09:00:00.
    for (written, answered, loaded, unreadable) in [
        // Written before it and answered after.
        ("2026-11-26T08:59:00Z", "2026-11-26T09:03:00Z", true, true),
        // Answered before it, within the harness's boot.
        ("2026-11-26T08:58:00Z", "2026-11-26T08:59:00Z", true, true),
        // Answered well before it.
        ("2026-11-26T08:30:00Z", "2026-11-26T08:31:00Z", true, false),
        // Written after it.
        ("2026-11-26T09:01:00Z", "2026-11-26T09:03:00Z", true, false),
        // Written well before it, and no reload ever loaded it.
        ("2026-11-26T08:30:00Z", "2026-11-26T08:31:00Z", false, true),
    ] {
        let city = claude_city(std::slice::from_ref(&turn));
        city.also(&[applied_window(
            answered,
            written,
            loaded,
            "claude-sonnet-test",
        )]);
        let want = if unreadable { loading.clone() } else { vec![] };
        assert_eq!(city.found(ALIAS), want, "written {written}, {answered}");
    }
    // A later line that a reload loaded ends the window of one none did.
    let city = claude_city(&[turn]);
    let mut again = applied(
        "2026-11-26T08:50:00Z",
        AGENT,
        "claude",
        "claude-sonnet-test",
        "high",
    );
    again["loaded"] = json!(true);
    city.also(&[
        applied_window(
            "2026-11-26T08:31:00Z",
            "2026-11-26T08:30:00Z",
            false,
            "claude-sonnet-test",
        ),
        again,
    ]);
    assert_eq!(city.found(ALIAS), [""; 0]);
    // Within a harness's boot of that reload, the start may still be on what
    // came before.
    let mut late = applied(
        "2026-11-26T08:59:00Z",
        AGENT,
        "claude",
        "claude-sonnet-test",
        "high",
    );
    late["loaded"] = json!(true);
    city.policy(&[
        applied_window(
            "2026-11-26T08:31:00Z",
            "2026-11-26T08:30:00Z",
            false,
            "claude-sonnet-test",
        ),
        late,
        session_line("key-1", ALIAS, AGENT, "claude"),
    ]);
    assert_eq!(city.found(ALIAS), loading);
}

/// An `applied` line of a table whose Codex launch default is the heavyweight
/// model below its own effort, so that a review's thread read without its
/// `run` line is above its effort.
fn applied_launches() -> Value {
    json!({"at": APPLIED, "door": "applied", "agents": [
        {"agent": "mayor", "provider": "claude",
         "model": "claude-opus-test", "effort": "high"}],
        "floors": {"claude": {"model": "claude-haiku-test", "effort": "medium"},
                   "codex": {"model": "gpt-light-test", "effort": "medium"}},
        "launch": {"claude": {"model": "claude-opus-test", "effort": "high"},
                   "codex": {"model": "gpt-heavy-test", "effort": "medium"}}})
}

#[test]
fn an_agent_the_line_does_not_name_is_held_to_its_providers_launch_default() {
    let city = City::new();
    city.policy(&[applied_launches()]);
    city.starts("key-1", "my.field-notes", "notes", "claude");
    city.claude(
        "key-1",
        &[assistant(
            "2026-11-26T09:05:00Z",
            "claude-opus-test",
            "xhigh",
        )],
    );
    assert_eq!(
        city.found("notes"),
        [above(
            "notes",
            "above its effort",
            "research",
            "claude-opus-test@xhigh"
        )]
    );
    // A line that records no launch default for its provider says so.
    city.policy(&[
        json!({"at": APPLIED, "door": "applied", "agents": []}),
        session_line("key-1", "notes", "my.field-notes", "claude"),
    ]);
    assert_eq!(
        city.found("notes"),
        ["unread: notes: the fragment on record gives its provider no model"]
    );
}

#[test]
fn a_workflow_agent_is_held_to_the_floor_the_line_records() {
    let turn = |model: &str| assistant("2026-11-26T09:06:00Z", model, "medium");
    let mut floored = applied(APPLIED, AGENT, "claude", "claude-sonnet-test", "high");
    floored["floors"] = json!({"claude": {"model": "claude-haiku-test", "effort": "medium"}});
    let city = claude_city(&[assistant(
        "2026-11-26T09:05:00Z",
        "claude-sonnet-test",
        "high",
    )]);
    city.policy(&[floored, session_line("key-1", ALIAS, AGENT, "claude")]);
    city.claude_workflow_agent("key-1", "w1", &[turn("claude-haiku-test")]);
    city.claude_workflow_agent("key-1", "w2", &[turn("claude-sonnet-test")]);
    assert_eq!(
        city.found(ALIAS),
        [above(
            ALIAS,
            "above its model",
            "research",
            "claude-sonnet-test@medium"
        )]
    );
    city.policy(&[
        applied(APPLIED, AGENT, "claude", "claude-sonnet-test", "high"),
        session_line("key-1", ALIAS, AGENT, "claude"),
    ]);
    assert_eq!(
        city.found(ALIAS),
        unread("no research tier is on record for its workflow's agents")
    );
}

const HAND: &str = "weforge-method/hand";
const HAND_ALIAS: &str = "weforge-method/hand-1";

fn run_line(at: &str, kind: &str, model: &str, effort: &str) -> Value {
    json!({"at": at, "door": "run", "session": "wf-hand", "alias": HAND_ALIAS,
           "template": HAND, "kind": kind, "provider": "claude",
           "model": model, "effort": effort, "hand": true})
}

#[test]
fn a_hand_is_held_to_its_launch_line_and_unread_without_one() {
    let turn = assistant("2026-11-26T09:05:00Z", "claude-opus-test", "xhigh");
    let city = City::new();
    city.starts("hand", HAND, HAND_ALIAS, "claude");
    city.claude("hand", &[turn]);
    assert_eq!(
        city.found(HAND_ALIAS),
        [format!(
            "unread: {HAND_ALIAS}: no launch line of this hand is on record"
        )]
    );
    // The line the launcher wrote for this start, whatever the Mayor moved.
    city.also(&[run_line(
        "2026-11-26T08:59:00Z",
        "design",
        "claude-opus-test",
        "xhigh",
    )]);
    assert_eq!(city.found(HAND_ALIAS), [""; 0]);
    // A later start of the alias has its own line, and lends nothing back.
    let mut next = session_line("next", HAND_ALIAS, HAND, "claude");
    next["at"] = "2026-11-26T10:00:05Z".into();
    city.also(&[
        run_line(
            "2026-11-26T10:00:00Z",
            "implement",
            "claude-sonnet-test",
            "high",
        ),
        next,
    ]);
    city.claude(
        "next",
        &[assistant(
            "2026-11-26T10:05:00Z",
            "claude-opus-test",
            "xhigh",
        )],
    );
    assert_eq!(city.found("hand"), [""; 0]);
    assert_eq!(
        city.found(HAND_ALIAS),
        [
            above(
                HAND_ALIAS,
                "above its model",
                "implement",
                "claude-opus-test@xhigh"
            ),
            above(
                HAND_ALIAS,
                "above its effort",
                "implement",
                "claude-opus-test@xhigh"
            ),
        ]
    );
}

#[test]
fn a_hand_started_again_is_held_at_each_turn_to_the_launch_in_force_then() {
    // One conversation, launched as design and launched again as implement.
    let city = City::new();
    city.starts("hand", HAND, HAND_ALIAS, "claude");
    let mut again = session_line("hand", HAND_ALIAS, HAND, "claude");
    again["at"] = "2026-11-26T10:00:05Z".into();
    city.also(&[
        run_line(
            "2026-11-26T08:59:00Z",
            "design",
            "claude-opus-test",
            "xhigh",
        ),
        run_line(
            "2026-11-26T10:00:00Z",
            "implement",
            "claude-sonnet-test",
            "high",
        ),
        again,
    ]);
    let before = assistant("2026-11-26T09:05:00Z", "claude-opus-test", "xhigh");
    let after = assistant("2026-11-26T10:05:00Z", "claude-sonnet-test", "high");
    city.claude("hand", &[before.clone(), after]);
    assert_eq!(city.found(HAND_ALIAS), [""; 0]);
    let above_it = assistant("2026-11-26T10:05:00Z", "claude-opus-test", "high");
    city.claude("hand", &[before, above_it]);
    assert_eq!(
        city.found(HAND_ALIAS),
        [above(
            HAND_ALIAS,
            "above its model",
            "implement",
            "claude-opus-test@high"
        )]
    );
}

/// What `policy run` wrote where no session's names were set, as under a
/// timer's script.
fn shell_run(at: &str, kind: &str, model: &str, id: &str) -> Value {
    json!({"at": at, "door": "run", "session": null, "alias": null,
        "template": null, "kind": kind, "provider": "codex",
        "model": model, "effort": "high", "run": id})
}

/// The `session` line of a Codex thread.
fn shell_thread(key: &str, at: &str, id: Option<&str>) -> Value {
    let mut line = json!({"at": at, "door": "session", "session": key, "alias": null,
        "template": null, "provider": "codex"});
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
fn a_run_s_allowance_covers_the_one_session_it_started() {
    // Beside the run's own thread, one started below it, which inherits its
    // id: it was not let through, and is held to the launch default.
    let city = City::new();
    city.policy(&[
        applied_launches(),
        shell_run("2026-11-26T09:00:00Z", "review", "gpt-heavy-test", "run-1"),
        shell_thread("thread-1", "2026-11-26T09:00:05Z", Some("run-1")),
        shell_thread("thread-2", "2026-11-26T09:00:10Z", Some("run-1")),
    ]);
    for thread in ["thread-1", "thread-2"] {
        thread_ran(&city, thread, &[("2026-11-26T09:05:00Z", "gpt-heavy-test")]);
    }
    assert_eq!(city.found("thread-1"), [""; 0]);
    assert_eq!(
        city.found("thread-2"),
        [above(
            "thread-2",
            "above its effort",
            "research",
            "gpt-heavy-test@high"
        )]
    );
}

#[test]
fn an_earlier_run_that_named_the_session_does_not_stand_for_the_run_that_began_it() {
    let city = City::new();
    let mut failed = shell_run(
        "2026-11-26T08:50:00Z",
        "design",
        "claude-opus-test",
        "run-0",
    );
    failed["provider"] = "claude".into();
    failed["harness_session"] = "key-1".into();
    let mut began = shell_run(
        "2026-11-26T09:00:00Z",
        "implement",
        "claude-sonnet-test",
        "run-1",
    );
    began["provider"] = "claude".into();
    began["harness_session"] = "key-1".into();
    let mut first = shell_thread("key-1", "2026-11-26T09:00:05Z", Some("run-1"));
    first["provider"] = "claude".into();
    let mut later = shell_thread("key-1", "2026-11-26T10:00:00Z", None);
    later["provider"] = "claude".into();
    city.policy(&[applied_launches(), failed, began, first, later]);
    city.claude(
        "key-1",
        &[assistant(
            "2026-11-26T10:05:00Z",
            "claude-opus-test",
            "high",
        )],
    );
    assert_eq!(
        city.found("key-1"),
        [above(
            "key-1",
            "above its model",
            "implement",
            "claude-opus-test@high"
        )]
    );
}

#[test]
fn a_claude_run_that_names_its_session_covers_that_session_alone() {
    let city = City::new();
    let mut run = shell_run(
        "2026-11-26T09:00:00Z",
        "design",
        "claude-opus-test",
        "run-1",
    );
    run["provider"] = "claude".into();
    run["effort"] = "xhigh".into();
    run["harness_session"] = "named".into();
    let line = |key: &str| {
        let mut line = shell_thread(key, "2026-11-26T09:00:30Z", Some("run-1"));
        line["provider"] = "claude".into();
        line
    };
    city.policy(&[applied_launches(), run, line("named"), line("below")]);
    for key in ["named", "below"] {
        city.claude(
            key,
            &[assistant(
                "2026-11-26T09:05:00Z",
                "claude-opus-test",
                "xhigh",
            )],
        );
    }
    assert_eq!(city.found("named"), [""; 0]);
    assert_eq!(
        city.found("below"),
        [above(
            "below",
            "above its effort",
            "research",
            "claude-opus-test@xhigh"
        )]
    );
}

#[test]
fn a_resume_s_allowance_covers_its_turns_and_ends_at_a_launch_no_run_made() {
    // An implement thread is taken up by a review, and then by a launch
    // outside `policy run`, whose turn is the implement thread's again.
    let city = City::new();
    city.policy(&[
        applied_launches(),
        shell_run(
            "2026-11-26T09:00:00Z",
            "implement",
            "gpt-middle-test",
            "run-1",
        ),
        shell_thread("thread-1", "2026-11-26T09:00:05Z", Some("run-1")),
        shell_run("2026-11-26T10:00:00Z", "review", "gpt-heavy-test", "run-2"),
        shell_thread("thread-1", "2026-11-26T10:00:05Z", Some("run-2")),
        shell_thread("thread-1", "2026-11-26T11:00:00Z", None),
    ]);
    thread_ran(
        &city,
        "thread-1",
        &[
            ("2026-11-26T09:05:00Z", "gpt-middle-test"),
            ("2026-11-26T10:05:00Z", "gpt-heavy-test"),
        ],
    );
    assert_eq!(city.found("thread-1"), [""; 0]);
    thread_ran(
        &city,
        "thread-1",
        &[("2026-11-26T11:05:00Z", "gpt-heavy-test")],
    );
    assert_eq!(
        city.found("thread-1"),
        [above(
            "thread-1",
            "above its model",
            "implement",
            "gpt-heavy-test@high"
        )]
    );
}

// What is opened, and what a record that cannot be read leaves.

#[test]
fn another_session_of_the_machine_is_never_opened() {
    let city = claude_city(&[assistant(
        "2026-11-26T09:05:00Z",
        "claude-sonnet-test",
        "high",
    )]);
    city.claude(
        "strangers",
        &[assistant("2026-11-26T09:05:00Z", "claude-opus-test", "max")],
    );
    let stranger = city
        .root()
        .join("home/.claude/projects/-work/strangers.jsonl");
    fs::set_permissions(&stranger, fs::Permissions::from_mode(0o000)).unwrap();
    let output = city.look(ALIAS);
    fs::set_permissions(&stranger, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    assert!(String::from_utf8_lossy(&output.stdout).ends_with("look: 0 findings\n"));
    assert!(output.stderr.is_empty(), "{}", text(&output));
}

/// A Codex session of the implement agent, on its middle tier.
fn codex_city() -> City {
    let city = City::new();
    city.policy(&[applied(APPLIED, AGENT, "codex", "gpt-middle-test", "high")]);
    city.starts("thread-1", AGENT, ALIAS, "codex");
    city
}

#[test]
fn a_codex_rollout_of_another_thread_is_never_opened_and_does_not_unread_the_city_s() {
    let city = codex_city();
    thread_ran(
        &city,
        "thread-1",
        &[("2026-11-26T09:05:00Z", "gpt-middle-test")],
    );
    let stranger = city.rollout("stranger", &[meta("stranger", Some("thread-1"), None)]);
    fs::set_permissions(&stranger, fs::Permissions::from_mode(0o000)).unwrap();
    let found = city.found(ALIAS);
    fs::set_permissions(&stranger, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(found, [""; 0]);
}

#[test]
fn a_codex_service_tier_other_than_standard_is_a_finding() {
    let city = codex_city();
    city.rollout(
        "thread-1",
        &[
            meta("thread-1", None, None),
            json!({"type": "thread_settings_applied", "payload": {"service_tier": "fast"}}),
            context("2026-11-26T09:05:00Z", "turn-p", "gpt-middle-test", "high"),
        ],
    );
    assert_eq!(
        city.found(ALIAS),
        [above(
            ALIAS,
            "a faster tier",
            "implement",
            "gpt-middle-test@high"
        )]
    );
}

/// A Codex session whose rollout names the child it started, which ran on
/// Heavy.
fn codex_child_city() -> City {
    let city = codex_city();
    city.rollout(
        "thread-1",
        &[
            meta("thread-1", None, None),
            context("2026-11-26T09:05:00Z", "turn-p", "gpt-middle-test", "high"),
            json!({"type": "event_msg", "payload": {"type": "item_completed",
                "item": {"type": "SubAgentActivity", "agent_thread_id": "child-1"}}}),
        ],
    );
    city.rollout(
        "child-1",
        &[
            meta("child-1", Some("thread-1"), Some("/root/reviewer")),
            context("2026-11-26T09:05:00Z", "turn-c", "gpt-heavy-test", "high"),
        ],
    );
    city
}

#[test]
fn a_codex_child_is_compared_with_the_agent_line_of_its_task() {
    let city = codex_child_city();
    assert_eq!(
        city.found(ALIAS),
        [above(ALIAS, "nothing", "none", "gpt-heavy-test@high")]
    );
    city.also(&[
        json!({"at": STARTED, "door": "agent", "session": "thread-1",
           "call": "call-1", "task_name": "reviewer", "kind": "review",
           "provider": "codex", "model": "gpt-middle-test", "effort": "high"}),
    ]);
    assert_eq!(
        city.found(ALIAS),
        [above(
            ALIAS,
            "above its model",
            "review",
            "gpt-heavy-test@high"
        )]
    );
}

#[test]
fn a_codex_child_the_parent_names_whose_record_cannot_be_read_leaves_the_session_unread() {
    let city = codex_child_city();
    city.rollout("child-1", &[meta("child-1", Some("thread-2"), None)]);
    assert_eq!(
        city.found(ALIAS),
        unread(
            "codex agent child-1 cannot be read: its rollout does not name the thread that \
             started it as its parent"
        )
    );
    fs::remove_file(
        city.root()
            .join("codex/sessions/2026/11/26/rollout-2026-11-26T09-00-00-child-1.jsonl"),
    )
    .unwrap();
    assert_eq!(
        city.found(ALIAS),
        unread("codex agent child-1 cannot be read: its rollout is absent")
    );
}

#[test]
fn a_codex_grandchild_is_compared_with_the_line_its_parent_let_it_through_by() {
    let city = codex_child_city();
    city.rollout(
        "child-1",
        &[
            meta("child-1", Some("thread-1"), Some("/root/reviewer")),
            context("2026-11-26T09:05:00Z", "turn-c", "gpt-middle-test", "high"),
        ],
    );
    // Found by the resolver's `ran` line, under the child's thread.
    city.also(&[
        json!({"at": STARTED, "door": "agent", "session": "thread-1", "call": "call-1",
           "task_name": "reviewer", "kind": "implement", "provider": "codex",
           "model": "gpt-middle-test", "effort": "high"}),
        json!({"at": STARTED, "door": "agent", "session": "child-1", "call": "call-g",
           "task_name": "probe", "kind": "research", "provider": "codex",
           "model": "gpt-light-test", "effort": "high"}),
        json!({"at": STARTED, "door": "ran", "session": "child-1", "provider": "codex",
           "child": "grand-1"}),
    ]);
    city.rollout(
        "grand-1",
        &[
            meta("grand-1", Some("child-1"), Some("/root/reviewer/probe")),
            context("2026-11-26T09:06:00Z", "turn-g", "gpt-heavy-test", "high"),
        ],
    );
    assert_eq!(
        city.found(ALIAS),
        [above(
            ALIAS,
            "above its model",
            "research",
            "gpt-heavy-test@high"
        )]
    );
}

#[test]
fn codex_threads_that_name_each_other_are_read_once() {
    // The grandchild names the root, its parent and itself.
    let city = codex_child_city();
    let spawned = |id: &str| {
        json!({"type": "event_msg", "payload": {"type": "item_completed",
            "item": {"type": "SubAgentActivity", "agent_thread_id": id}}})
    };
    city.rollout(
        "child-1",
        &[
            meta("child-1", Some("thread-1"), Some("/root/reviewer")),
            context("2026-11-26T09:05:00Z", "turn-c", "gpt-middle-test", "high"),
            spawned("grand-1"),
        ],
    );
    city.rollout(
        "grand-1",
        &[
            meta("grand-1", Some("child-1"), Some("/root/reviewer/probe")),
            context("2026-11-26T09:06:00Z", "turn-g", "gpt-light-test", "low"),
            spawned("thread-1"),
            spawned("child-1"),
            spawned("grand-1"),
        ],
    );
    assert_eq!(
        city.lines(ALIAS)[1..4],
        [
            "ran: gpt-middle-test@high".to_owned(),
            "ran: gpt-middle-test@high (agent child-1)".to_owned(),
            "ran: gpt-light-test@low (agent grand-1)".to_owned(),
        ]
    );
}

#[test]
fn a_codex_child_s_copy_of_its_parent_s_history_is_not_a_turn_of_the_child() {
    let city = codex_child_city();
    city.rollout(
        "thread-1",
        &[
            meta("thread-1", None, None),
            turn_event("task_started", "turn-p"),
            context("2026-11-26T09:05:00Z", "turn-p", "gpt-middle-test", "high"),
            json!({"type": "event_msg", "payload": {"type": "item_completed",
                "item": {"type": "SubAgentActivity", "agent_thread_id": "child-1"}}}),
        ],
    );
    city.rollout(
        "child-1",
        &[
            meta("child-1", Some("thread-1"), Some("/root/probe_a")),
            meta("thread-1", None, None),
            turn_event("task_started", "turn-p"),
            context("2026-11-26T09:06:00Z", "turn-p", "gpt-middle-test", "high"),
            turn_event("task_started", "turn-c"),
            context("2026-11-26T09:06:02Z", "turn-c", "gpt-light-test", "low"),
        ],
    );
    assert_eq!(
        city.lines(ALIAS)[1..3],
        [
            "ran: gpt-middle-test@high".to_owned(),
            "ran: gpt-light-test@low (agent child-1)".to_owned(),
        ]
    );
}

#[test]
fn a_directory_that_cannot_be_listed_leaves_the_session_unread() {
    let turn = assistant("2026-11-26T09:05:00Z", "claude-sonnet-test", "high");
    let city = claude_city(std::slice::from_ref(&turn));
    city.claude_subagent("key-1", "a1", "call-1", std::slice::from_ref(&turn));
    city.claude_workflow_agent("key-1", "w1", std::slice::from_ref(&turn));
    let subagents = city
        .root()
        .join("home/.claude/projects/-work/key-1/subagents");
    let codex = codex_city();
    thread_ran(
        &codex,
        "thread-1",
        &[("2026-11-26T09:05:00Z", "gpt-middle-test")],
    );
    for (city, blocked) in [
        (&city, subagents.clone()),
        (&city, subagents.join("workflows")),
        (&codex, codex.root().join("codex/sessions/2026")),
    ] {
        fs::set_permissions(&blocked, fs::Permissions::from_mode(0o000)).unwrap();
        let found = city.found(ALIAS);
        fs::set_permissions(&blocked, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(found.len(), 1, "{blocked:?}: {found:?}");
        assert!(
            found[0].starts_with(&format!("unread: {ALIAS}: ")),
            "{found:?}"
        );
    }
}

// The lines the city's own `apply` and hook write, and what they keep.

#[test]
fn a_look_holds_a_session_to_the_snapshot_the_real_apply_wrote() {
    let city = City::new();
    city.policy(&[]);
    city.apply_at(APPLIED);
    city.session_starts("real", STARTED);
    city.claude(
        "real",
        &[assistant(
            "2026-11-26T11:00:00Z",
            "claude-opus-test",
            "high",
        )],
    );
    let found = [above(
        ALIAS,
        "above its model",
        "implement",
        "claude-opus-test@high",
    )];
    assert_eq!(city.found(ALIAS), found);
    // The table then lets implement take the heavyweight tier, and the owner
    // applies it. The session is still held to what stood at its start.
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
    assert_eq!(city.found(ALIAS), found);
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

#[test]
fn an_apply_whose_record_cannot_be_written_fails_after_the_reload() {
    let city = City::new();
    city.policy(&[]);
    // The resolver's file cannot be written to: its lock path is a directory.
    fs::create_dir_all(city.root().join("state/policy.jsonl.lock")).unwrap();
    let output = city.policy_at(APPLIED, &["apply"], "");
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("the record of it"),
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

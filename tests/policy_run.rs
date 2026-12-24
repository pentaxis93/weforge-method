//! Launch a second harness through the real policy command and temporary doubles.
mod support;

use serde_json::Value;
use std::fs;
use std::process::{Command, Output};
use support::{Harness, stand_in};
use weforge_method::{
    capacity::table,
    clock::Utc,
    policy::{record, resolve::Move},
};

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
"#;

struct City {
    h: Harness,
}
impl City {
    fn new() -> Self {
        let h = Harness::new();
        fs::write(h.root.path().join("capacity.toml"), POLICY).unwrap();
        fs::write(
            h.root.path().join("city.toml"),
            "[workspace]\nprovider = \"claude\"\n",
        )
        .unwrap();
        table::load(h.root.path()).unwrap();
        for provider in ["claude", "codex"] {
            stand_in(
                &h.bin.join(provider),
                r#"
printf '%s\n' "$@" > "$RUN_ARGV"
printf '%s' "${WEFORGE_POLICY_RUN-}" > "$RUN_ID"
printf '%s\n' "${CLAUDE_CODE_SUBAGENT_MODEL-}" "${CLAUDE_CODE_SUBAGENT_EFFORT-}" "${ANTHROPIC_DEFAULT_SONNET_MODEL-}" "${ANTHROPIC_DEFAULT_OPUS_MODEL-}" "${CLAUDE_CODE_DISABLE_FAST_MODE-}" "${CLAUDE_CODE_DISABLE_ADVISOR_TOOL-}" > "$RUN_ENV"
exit 7
"#,
            );
        }
        Self { h }
    }
    fn run(&self, kind: &str, provider: &str, alias: Option<&str>, args: &[&str]) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_weforge-policy"));
        cmd.arg("--city")
            .arg(self.h.root.path())
            .args(["run", kind, "--provider", provider, "--"])
            .args(args)
            .current_dir(self.h.root.path())
            .env_clear()
            .env("PATH", &self.h.bin)
            .env("GC_SESSION_ID", "run-session")
            .env("WEFORGE_NOW", "2026-11-22T20:00:00Z")
            .env("RUN_ARGV", self.h.root.path().join("argv"))
            .env("RUN_ENV", self.h.root.path().join("env"))
            .env("RUN_ID", self.h.root.path().join("run-id"));
        if let Some(alias) = alias {
            cmd.env("GC_ALIAS", alias);
        }
        cmd.output().unwrap()
    }
    fn argv(&self) -> Vec<String> {
        fs::read_to_string(self.h.root.path().join("argv"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }
    fn run_id(&self) -> String {
        fs::read_to_string(self.h.root.path().join("run-id")).unwrap()
    }
    fn records(&self) -> Vec<Value> {
        fs::read_to_string(self.h.root.path().join("state/policy.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
}

#[test]
fn claude_run_sets_model_effort_environment_and_records_before_exec() {
    let city = City::new();
    let output = city.run(
        "implement",
        "claude",
        Some("liaison"),
        &["-c", "-p", "hello world"],
    );
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert!(
        output.stdout.is_empty() && output.stderr.is_empty(),
        "{output:?}"
    );
    assert_eq!(
        city.argv(),
        [
            "--model",
            "claude-sonnet-test",
            "--effort",
            "high",
            "-c",
            "-p",
            "hello world"
        ]
    );
    assert_eq!(
        fs::read_to_string(city.h.root.path().join("env")).unwrap(),
        "claude-sonnet-test\nhigh\nclaude-sonnet-test\nclaude-opus-test\n1\n1\n"
    );
    let lines = city.records();
    assert_eq!(lines.len(), 1);
    for (key, value) in [
        ("door", "run"),
        ("session", "run-session"),
        ("alias", "liaison"),
        ("kind", "implement"),
        ("provider", "claude"),
        ("tier", "middleweight"),
        ("model", "claude-sonnet-test"),
        ("effort", "high"),
    ] {
        assert_eq!(lines[0][key], value);
    }
}

#[test]
fn a_city_named_from_a_plain_shell_reaches_the_harness_s_hook() {
    for provider in ["claude", "codex"] {
        let city = City::new();
        stand_in(
            &city.h.bin.join(provider),
            r#"
printf '{"hook_event_name":"SessionStart","session_id":"thread-1"}' | "$HOOK" admit
"#,
        );
        // No `GC_` name is set, and the city is named relative to the shell.
        let output = Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
            .args(["--city", ".", "run", "review", "--provider", provider])
            .current_dir(city.h.root.path())
            .env_clear()
            .env("PATH", &city.h.bin)
            .env("HOOK", env!("CARGO_BIN_EXE_weforge-policy"))
            .env("WEFORGE_NOW", "2026-11-22T20:00:00Z")
            .output()
            .unwrap();
        assert!(output.status.success(), "{provider}: {output:?}");
        let lines = city.records();
        assert_eq!(lines.len(), 2, "{provider}: {output:?}");
        assert_eq!(lines[1]["door"], "session", "{provider}");
        assert_eq!(lines[1]["run"], lines[0]["run"], "{provider}");
    }
}

#[test]
fn codex_run_places_policy_options_before_exec_and_stages_hooks_and_agent_types() {
    let city = City::new();
    let output = city.run("implement", "codex", Some("liaison"), &["exec", "hi"]);
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    let args = city.argv();
    assert_eq!(&args[args.len() - 2..], ["exec", "hi"]);
    let model = args.iter().position(|arg| arg == "--model").unwrap();
    assert_eq!(args[model + 1], "gpt-middle-test");
    assert!(args.contains(&"--dangerously-bypass-hook-trust".into()));
    let mut settings = Vec::new();
    for pair in args.windows(2).filter(|pair| pair[0] == "-c") {
        let value: toml::Table = toml::from_str(&pair[1]).expect("each Codex setting is TOML");
        settings.push(value);
    }
    let has = |text: &str| args.iter().any(|arg| arg == text);
    assert!(has("model_reasoning_effort=\"high\"") || has("model_reasoning_effort=high"));
    assert!(
        has("agents.default_subagent_model=\"gpt-middle-test\"")
            || has("agents.default_subagent_model=gpt-middle-test")
    );
    assert!(
        has("agents.default_subagent_reasoning_effort=\"high\"")
            || has("agents.default_subagent_reasoning_effort=high")
    );
    assert!(has("features.fast_mode=false"));
    for event in ["SessionStart", "PreToolUse", "SubagentStart"] {
        let hooks = settings
            .iter()
            .find_map(|value| value.get("hooks").and_then(|hooks| hooks.get(event)))
            .expect("required hook event");
        for entry in hooks.as_array().unwrap() {
            let hook = &entry["hooks"][0];
            assert_eq!(hook["command"].as_str(), Some("weforge-policy admit"));
            assert_eq!(hook["timeout"].as_integer(), Some(10));
        }
    }
    for kind in weforge_method::policy::KINDS {
        assert!(
            settings.iter().any(|value| value
                .get("agents")
                .and_then(|agents| agents.get(format!("weforge-method-{kind}")))
                .and_then(|agent| agent.get("description"))
                .is_some()),
            "{kind}"
        );
    }
    assert_eq!(city.records()[0]["door"], "run");
}

#[test]
fn run_refuses_model_effort_and_settings_overrides_without_starting_a_child() {
    for provider in ["claude", "codex"] {
        let mut cases = vec![
            vec!["--model", "x"],
            vec!["--model=x"],
            vec!["-m", "x"],
            vec!["-mx"],
            vec!["--effort", "max"],
            vec!["--effort=max"],
        ];
        if provider == "claude" {
            cases.extend([
                vec!["--fallback-model", "x"],
                vec!["--fallback-model=x"],
                vec!["--settings", "{}"],
                vec!["--agents", "{}"],
            ]);
        } else {
            cases.extend([
                vec!["-c", "model='x'"],
                vec!["-cmodel='x'"],
                vec!["--config", "model='x'"],
                vec!["--config=model='x'"],
                vec!["-c", "model_reasoning_effort='max'"],
                vec!["-c", "review_model='x'"],
                vec!["--profile", "x"],
                vec!["--profile=x"],
                vec!["-p", "x"],
                vec!["-px"],
            ]);
        }
        for args in cases {
            let city = City::new();
            let output = city.run("implement", provider, Some("mayor"), &args);
            assert_eq!(
                output.status.code(),
                Some(1),
                "{provider} {args:?}: {output:?}"
            );
            assert!(!output.stderr.is_empty(), "{args:?}");
            assert!(!city.h.root.path().join("argv").exists(), "{args:?}");
        }
    }
}

#[test]
fn claude_continue_does_not_hide_model_effort_or_settings_overrides() {
    for args in [
        ["-c", "--model", "x"],
        ["-c", "--effort", "max"],
        ["-c", "--fallback-model", "x"],
        ["-c", "--settings", "{}"],
        ["-c", "--agents", "{}"],
    ] {
        let city = City::new();
        let output = city.run("implement", "claude", Some("liaison"), &args);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("policy run refuses"),
            "{args:?}: {output:?}"
        );
        assert!(!city.h.root.path().join("argv").exists(), "{args:?}");
        assert!(!city.h.root.path().join("state/policy.jsonl").exists());
    }
}

#[test]
fn run_kind_authorization_covers_every_kind_and_caller_in_both_harnesses() {
    for provider in ["claude", "codex"] {
        for (kind, ordinary_allowed) in [
            ("research", true),
            ("implement", true),
            ("review", true),
            ("critique", true),
            ("design", false),
            ("plan", false),
            ("orchestrate", false),
            ("upkeep", false),
            ("deploy", false),
        ] {
            for alias in [
                Some("liaison"),
                Some(""),
                Some("rig/mayor"),
                Some("mayor"),
                None,
            ] {
                let city = City::new();
                let output = city.run(kind, provider, alias, &[]);
                let allowed = ordinary_allowed || matches!(alias, Some("mayor") | None);
                assert_eq!(
                    output.status.code(),
                    Some(if allowed { 7 } else { 1 }),
                    "{provider}, {kind}, {alias:?}: {output:?}"
                );
                if allowed {
                    assert_eq!(city.records()[0]["kind"], kind);
                } else {
                    assert!(!city.h.root.path().join("argv").exists());
                    assert!(!city.h.root.path().join("state/policy.jsonl").exists());
                }
            }
        }
    }
}

#[test]
fn run_limits_kinds_and_rejects_missing_provider_model_and_legacy_policy() {
    let city = City::new();
    let output = city.run("design", "claude", Some("liaison"), &[]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    for alias in [Some("mayor"), None] {
        let output = city.run("design", "claude", alias, &[]);
        assert_eq!(output.status.code(), Some(7), "{output:?}");
        assert_eq!(city.argv()[1], "claude-opus-test");
    }
    let city = City::new();
    let output = city.run("implement", "absent", Some("liaison"), &[]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(!city.h.root.path().join("argv").exists());
    fs::write(
        city.h.root.path().join("capacity.toml"),
        POLICY.split("[policy]").next().unwrap(),
    )
    .unwrap();
    let output = city.run("implement", "claude", Some("liaison"), &[]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(!city.h.root.path().join("argv").exists());
}

#[test]
fn run_uses_the_mayors_move_once_and_keeps_it_on_refusal() {
    let city = City::new();
    record::make(
        &city.h.root.path().join("state"),
        "implement",
        Move::Up,
        "hard work",
        "claude",
        Utc::parse("2026-11-22T20:00:00Z").unwrap(),
    )
    .unwrap();
    let refused = city.run("implement", "claude", Some("mayor"), &["--model", "x"]);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let first = city.run("implement", "claude", Some("mayor"), &["-p", "hi"]);
    assert_eq!(first.status.code(), Some(7), "{first:?}");
    assert_eq!(city.argv()[1], "claude-opus-test");
    assert_eq!(city.records()[0]["moved"], "up");
    let second = city.run("implement", "claude", Some("mayor"), &["-p", "hi"]);
    assert_eq!(second.status.code(), Some(7), "{second:?}");
    assert_eq!(city.argv()[1], "claude-sonnet-test");
}

#[test]
fn run_refuses_a_provider_missing_the_kinds_tier() {
    let city = City::new();
    fs::write(
        city.h.root.path().join("capacity.toml"),
        POLICY.replace(
            "codex = { id = \"gpt-middle-test\", name = \"Middle\", effort = \"high\" }",
            "",
        ),
    )
    .unwrap();
    codex_answers(&city, "");
    let output = city.run("implement", "codex", Some("liaison"), &[]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("no model on codex"));
    assert!(!city.h.root.path().join("argv").exists());
}

#[test]
fn run_ignores_a_lapsed_move() {
    let city = City::new();
    record::make(
        &city.h.root.path().join("state"),
        "implement",
        Move::Up,
        "hard work",
        "claude",
        Utc::parse("2026-11-22T19:49:00Z").unwrap(),
    )
    .unwrap();
    let output = city.run("implement", "claude", Some("mayor"), &[]);
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert_eq!(city.argv()[1], "claude-sonnet-test");
    assert!(
        fs::read_to_string(city.h.root.path().join("state/moves.jsonl"))
            .unwrap()
            .contains("lapsed")
    );
}

#[test]
fn each_run_has_an_id_that_its_line_and_its_harness_are_given() {
    let mut ids = Vec::new();
    for provider in ["claude", "claude", "codex"] {
        let city = City::new();
        let output = city.run("implement", provider, None, &["-c", "x=1"]);
        assert_eq!(output.status.code(), Some(7), "{provider}: {output:?}");
        let line = city.records().remove(0);
        let id = line["run"].as_str().expect("the line holds the run's id");
        assert_eq!(city.run_id(), id, "{provider}: the harness inherits it");
        ids.push(id.to_owned());
    }
    assert_eq!(ids.len(), 3);
    assert!(
        ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2],
        "{ids:?}"
    );
}

#[test]
fn a_claude_print_run_is_told_the_session_id_its_line_names() {
    let city = City::new();
    let output = city.run("review", "claude", None, &["-p", "hello"]);
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    let line = city.records().remove(0);
    let id = line["run"].as_str().unwrap();
    assert_eq!(line["harness_session"], id);
    assert_eq!(
        &city.argv()[4..],
        ["--session-id", id, "-p", "hello"],
        "after the policy's options and before the caller's arguments"
    );
    // Claude takes a UUID.
    assert_eq!(
        id.split('-').map(str::len).collect::<Vec<_>>(),
        [8, 4, 4, 4, 12]
    );
}

#[test]
fn a_session_id_is_given_only_to_a_claude_print_run_that_begins_one() {
    const OWN: &str = "11111111-2222-4333-8444-555555555555";
    let joined = format!("--session-id={OWN}");
    for (provider, arguments, named) in [
        ("claude", vec!["-p", "hi", "--resume", "abc"], None),
        ("claude", vec!["-p", "hi", "--continue"], None),
        ("claude", vec!["-pc", "hi"], None),
        ("claude", vec!["hi"], None),
        ("claude", vec!["-p", "--session-id", OWN], Some(OWN)),
        ("claude", vec!["-p", joined.as_str()], Some(OWN)),
        ("codex", vec!["exec", "hi"], None),
    ] {
        let city = City::new();
        let output = city.run("review", provider, None, &arguments);
        assert_eq!(output.status.code(), Some(7), "{arguments:?}: {output:?}");
        let line = city.records().remove(0);
        assert_eq!(
            line.get("harness_session").and_then(Value::as_str),
            named,
            "{provider} {arguments:?}"
        );
        // Nothing is added: the caller's arguments end the harness's.
        let argv = city.argv();
        assert_eq!(&argv[argv.len() - arguments.len()..], arguments);
        assert_eq!(
            argv.iter()
                .filter(|argument| argument.starts_with("--session-id"))
                .count(),
            usize::from(named.is_some()),
            "{argv:?}"
        );
    }
}

/// `codex` as a stand-in whose app-server gives `answer`, and whose any other
/// start leaves `argv`.
fn codex_answers(city: &City, answer: &str) {
    stand_in(
        &city.h.bin.join("codex"),
        &format!(
            r#"
if [ "$1" != app-server ]; then printf '%s\n' "$@" > "$RUN_ARGV"; exit 7; fi
while read -r line; do case "$line" in *rateLimits/read*) printf '%s\n' '{{"method":"notice"}}' '{answer}' ;; esac; done
"#
        ),
    );
}

#[test]
fn a_codex_run_is_refused_while_its_account_allows_no_ordinary_use() {
    let limits =
        r#""rateLimits":{"primary":{"usedPercent":100,"resetsAt":1798322246},"secondary":null}"#;
    let city = City::new();
    codex_answers(
        &city,
        &format!(r#"{{"id":2,"result":{{"ordinaryUsageAllowed":false,{limits}}}}}"#),
    );
    let output = city.run("review", "codex", Some("liaison"), &["exec", "p"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("codex is used up until Sat 21:57Z, and a run would be paid"),
        "{stderr}"
    );
    assert!(!city.h.root.path().join("argv").exists());
    assert!(!city.h.root.path().join("state/policy.jsonl").exists());
    // Another harness is not held by it, and where Codex allows the run or
    // gives no answer the run goes on.
    let output = city.run("review", "claude", Some("liaison"), &["-p", "p"]);
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    for answer in [
        format!(r#"{{"id":2,"result":{{"ordinaryUsageAllowed":true,{limits}}}}}"#),
        format!(r#"{{"id":2,"result":{{"ordinaryUsageAllowed":null,{limits}}}}}"#),
        r#"{"id":2,"error":{"code":-32600,"message":"authentication required"}}"#.to_owned(),
    ] {
        codex_answers(&city, &answer);
        let output = city.run("review", "codex", Some("liaison"), &["exec", "p"]);
        assert_eq!(output.status.code(), Some(7), "{answer}: {output:?}");
    }
}

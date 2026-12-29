//! Admission at the harnesses' agent tools, through the installed program.

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use weforge_method::capacity::table;

const POLICY_TABLE: &str = r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"

[classes.premium]
claude = { id = "claude-fable-5-2", name = "Fable", effort = "max" }
codex = { id = "gpt-6-astra", name = "Astra", effort = "max" }

[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "xhigh" }
codex = { id = "gpt-6.1-sol", name = "Sol", effort = "xhigh" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }
codex = { id = "gpt-6.1-terra", name = "Terra", effort = "high" }
[classes.lightweight]
claude = { id = "claude-haiku-5-5", name = "Haiku", effort = "medium" }
codex = { id = "gpt-6-luna", name = "Luna", effort = "medium" }

[policy]
speed = "standard"
second = "none"
"#;

#[test]
fn claude_agent_without_model_gets_its_kinds_model_effort_and_record() {
    let city = tempfile::tempdir().unwrap();
    fs::write(
        city.path().join("city.toml"),
        "[workspace]\nprovider = \"claude\"\n",
    )
    .unwrap();
    fs::write(city.path().join("capacity.toml"), POLICY_TABLE).unwrap();
    let table = table::load(city.path()).expect("the temporary city has a valid policy");
    let event: Value =
        serde_json::from_str(include_str!("fixtures/policy/claude-agent.json")).unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
        .arg("--city")
        .arg(city.path())
        .arg("admit")
        .current_dir(city.path())
        .env_clear()
        .env("GC_ALIAS", "liaison")
        .env("GC_PROVIDER", "claude")
        .env("WEFORGE_NOW", "2026-11-22T20:00:00Z")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(serde_json::to_string(&event).unwrap().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "an agent with no requested model must be admitted: status={} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty(), "{output:?}");
    let answer: Value =
        serde_json::from_slice(&output.stdout).expect("admission returns a hook decision as JSON");
    let decision = &answer["hookSpecificOutput"];
    assert_eq!(decision["hookEventName"], "PreToolUse");
    assert_eq!(decision["permissionDecision"], "allow");
    let mut expected_input = event["tool_input"].clone();
    expected_input["model"] = "sonnet".into();
    expected_input["effort"] = "high".into();
    assert_eq!(decision["updatedInput"], expected_input);

    let records: Vec<Value> = fs::read_to_string(table.dir(city.path()).join("policy.jsonl"))
        .expect("admission persists its record")
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line of the log is JSON"))
        .collect();
    assert_eq!(records.len(), 1);
    let record = &records[0];
    assert_eq!(record["door"], "agent");
    assert_eq!(record["session"], event["session_id"]);
    assert_eq!(record["call"], event["tool_use_id"]);
    assert_eq!(record["alias"], "liaison");
    assert_eq!(record["kind"], "implement");
    assert_eq!(record["provider"], "claude");
    assert_eq!(record["model"], "claude-sonnet-5-5");
    assert_eq!(record["effort"], "high");
}

struct City(tempfile::TempDir);

impl City {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("capacity.toml"), POLICY_TABLE).unwrap();
        fs::write(
            root.path().join("city.toml"),
            "[workspace]\nprovider = \"claude\"\n",
        )
        .unwrap();
        table::load(root.path()).expect("valid policy fixture");
        Self(root)
    }

    fn event(&self, provider: &str) -> Value {
        let fixture = if provider == "claude" {
            include_str!("fixtures/policy/claude-agent.json")
        } else {
            include_str!("fixtures/policy/codex-spawn-agent.json")
        };
        let mut event: Value = serde_json::from_str(fixture).unwrap();
        event["cwd"] = self.0.path().to_str().unwrap().into();
        event
    }

    fn command(&self, provider: &str, alias: Option<&str>) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-policy"));
        command
            .arg("--city")
            .arg(self.0.path())
            .arg("admit")
            .current_dir(self.0.path())
            .env_clear()
            .env("GC_PROVIDER", provider)
            .env("CODEX_HOME", self.0.path().join("codex-home"))
            .env("WEFORGE_NOW", "2026-11-22T20:00:00Z");
        if let Some(alias) = alias {
            command.env("GC_ALIAS", alias);
        }
        command
    }

    fn run(&self, provider: &str, alias: Option<&str>, event: &Value) -> std::process::Output {
        let mut child = self
            .command(provider, alias)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // A command that answers without reading its input may have exited
        // before this write: the broken pipe is then its answer, not a failure.
        match child
            .stdin
            .take()
            .unwrap()
            .write_all(serde_json::to_string(event).unwrap().as_bytes())
        {
            Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {}
            other => other.unwrap(),
        }
        child.wait_with_output().unwrap()
    }

    fn answer(&self, provider: &str, alias: Option<&str>, event: &Value) -> Value {
        let output = self.run(provider, alias, event);
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        serde_json::from_slice::<Value>(&output.stdout).expect("hook decision")["hookSpecificOutput"].clone()
    }

    fn records(&self) -> Vec<Value> {
        let path = self.0.path().join("state/policy.jsonl");
        if !path.exists() {
            return Vec::new();
        }
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn make_move(&self, provider: &str, at: &str) {
        weforge_method::policy::record::make(
            &self.0.path().join("state"),
            "implement",
            weforge_method::policy::resolve::Move::Up,
            "extra complexity",
            provider,
            weforge_method::clock::Utc::parse(at).unwrap(),
        )
        .unwrap();
    }
}

fn input_keys(provider: &str) -> (&str, &str) {
    if provider == "claude" {
        ("subagent_type", "effort")
    } else {
        ("agent_type", "reasoning_effort")
    }
}

#[test]
fn bash_direct_harness_launch_is_denied_with_policy_run_guidance() {
    for provider in ["claude", "codex"] {
        let city = City::new();
        let mut event = city.event(provider);
        event["tool_name"] = "Bash".into();
        event["tool_input"] = json!({"command": "codex exec hi"});

        let output = city.run(provider, Some("liaison"), &event);
        assert!(output.status.success(), "{provider}: {output:?}");
        assert!(output.stderr.is_empty(), "{provider}: {output:?}");
        assert!(
            !output.stdout.is_empty(),
            "{provider}: a direct harness launch must receive a denial, not silent admission"
        );
        let answer: Value = serde_json::from_slice(&output.stdout).expect("hook decision JSON");
        let decision = &answer["hookSpecificOutput"];
        assert_eq!(decision["hookEventName"], "PreToolUse");
        assert_eq!(decision["permissionDecision"], "deny");
        assert!(
            decision["permissionDecisionReason"]
                .as_str()
                .expect("denial reason")
                .contains(
                    "gc weforge-method policy run <kind> --provider <provider> -- <arguments>"
                ),
            "{provider}: {answer}"
        );
    }
}

#[test]
fn both_harnesses_default_and_keep_equal_or_lower_models_and_efforts() {
    for provider in ["claude", "codex"] {
        let (_, effort_key) = input_keys(provider);
        let middle = if provider == "claude" {
            "sonnet"
        } else {
            "gpt-6.1-terra"
        };
        let lower = if provider == "claude" {
            "haiku"
        } else {
            "gpt-6-luna"
        };
        for (requested, requested_effort, model, effort) in [
            (None, None, middle, "high"),
            (Some(middle), None, middle, "high"),
            (Some(lower), None, lower, "medium"),
            (None, Some("low"), middle, "low"),
            (Some(lower), Some("low"), lower, "low"),
        ] {
            let city = City::new();
            let mut event = city.event(provider);
            if let Some(model) = requested {
                event["tool_input"]["model"] = model.into();
            }
            if let Some(effort) = requested_effort {
                event["tool_input"][effort_key] = effort.into();
            }
            let answer = city.answer(provider, Some("liaison"), &event);
            assert_eq!(
                answer["permissionDecision"], "allow",
                "{provider}: {answer}"
            );
            let mut expected = event["tool_input"].clone();
            expected["model"] = model.into();
            expected[effort_key] = effort.into();
            assert_eq!(answer["updatedInput"], expected);
            let records = city.records();
            assert_eq!(records.len(), 1);
            assert_eq!(records[0]["door"], "agent");
            assert_eq!(records[0]["session"], event["session_id"]);
            assert_eq!(records[0]["call"], event["tool_use_id"]);
            assert_eq!(records[0]["effort"], effort);
            assert_eq!(records[0]["provider"], provider);
            if provider == "codex" {
                assert_eq!(records[0]["task_name"], event["tool_input"]["task_name"]);
            }
        }
    }
}

#[test]
fn both_harnesses_refuse_higher_or_unknown_models_and_efforts_and_record_why() {
    for provider in ["claude", "codex"] {
        let higher = if provider == "claude" {
            "opus"
        } else {
            "gpt-6.1-sol"
        };
        let lower = if provider == "claude" {
            "haiku"
        } else {
            "gpt-6-luna"
        };
        let (_, effort_key) = input_keys(provider);
        for (model, effort) in [
            (Some(higher), None),
            (Some("not-in-table"), None),
            (None, Some("xhigh")),
            (Some(lower), Some("high")),
            (None, Some("unknown-effort")),
        ] {
            let city = City::new();
            let mut event = city.event(provider);
            if let Some(model) = model {
                event["tool_input"]["model"] = model.into();
            }
            if let Some(effort) = effort {
                event["tool_input"][effort_key] = effort.into();
            }
            let answer = city.answer(provider, Some("liaison"), &event);
            assert_eq!(answer["permissionDecision"], "deny", "{provider}: {answer}");
            let reason = answer["permissionDecisionReason"]
                .as_str()
                .expect("refusal reason");
            for fact in [
                "implement",
                "middleweight",
                city.0.path().join("capacity.toml").to_str().unwrap(),
            ] {
                assert!(reason.contains(fact), "{reason}");
            }
            assert!(answer.get("updatedInput").is_none());
            let records = city.records();
            assert_eq!(records.len(), 1);
            assert_eq!(records[0]["door"], "refused");
            assert_eq!(records[0]["kind"], "implement");
            assert_eq!(records[0]["tier"], "middleweight");
            assert_eq!(records[0]["alias"], "liaison");
        }
    }
}

#[test]
fn judgement_uses_its_claude_definition_after_the_writer_changes() {
    let city = City::new();
    let fragment = weforge_method::models::in_force::path(city.0.path());
    fs::create_dir_all(fragment.parent().unwrap()).unwrap();
    fs::write(
        city.0.path().join("city.toml"),
        "include = [\".gc/weforge-models/in-force.toml\"]\n",
    )
    .unwrap();
    fs::write(
        &fragment,
        "# weforge-policy apply writes this file; city.toml includes it.\n",
    )
    .unwrap();
    let mut event = city.event("claude");
    event["tool_input"]["subagent_type"] = "weforge-method-judgement".into();
    assert_eq!(
        city.answer("claude", Some("liaison"), &event)["updatedInput"]["model"],
        "sonnet"
    );

    fs::write(
        &fragment,
        "# weforge-models refresh writes this file; city.toml includes it.\n",
    )
    .unwrap();
    let output = city.run("claude", Some("liaison"), &event);
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{output:?}"
    );
    assert!(output.stdout.is_empty(), "{output:?}");
    event["tool_input"]["model"] = "sonnet".into();
    assert_eq!(
        city.answer("claude", Some("liaison"), &event)["permissionDecision"],
        "deny"
    );
}

#[test]
fn both_harnesses_admit_unknown_types_as_research_and_limit_privileged_kinds() {
    for provider in ["claude", "codex"] {
        let (kind_key, _) = input_keys(provider);
        for (kind, alias, allowed) in [
            ("unknown", Some("liaison"), true),
            ("weforge-method-design", Some("mayor"), true),
            ("weforge-method-design", None, true),
            ("weforge-method-design", Some("liaison"), false),
        ] {
            let city = City::new();
            let mut event = city.event(provider);
            event["tool_input"][kind_key] = kind.into();
            let answer = city.answer(provider, alias, &event);
            assert_eq!(
                answer["permissionDecision"],
                if allowed { "allow" } else { "deny" }
            );
            assert_eq!(
                city.records()[0]["kind"],
                if kind == "unknown" {
                    "research"
                } else {
                    "design"
                }
            );
        }
    }
}

#[test]
fn agent_kind_authorization_covers_every_kind_and_caller_in_both_harnesses() {
    for provider in ["claude", "codex"] {
        let (kind_key, _) = input_keys(provider);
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
                let mut event = city.event(provider);
                event["tool_input"][kind_key] = format!("weforge-method-{kind}").into();
                let answer = city.answer(provider, alias, &event);
                let allowed = ordinary_allowed || matches!(alias, Some("mayor") | None);
                assert_eq!(
                    answer["permissionDecision"],
                    if allowed { "allow" } else { "deny" },
                    "{provider}, {kind}, {alias:?}"
                );
                assert_eq!(city.records()[0]["kind"], kind);
            }
        }
    }
}

#[test]
fn codex_admits_none_and_minimal_efforts_from_calls_and_agent_files() {
    for effort in ["none", "minimal"] {
        for source in ["call", "agent-file"] {
            let city = City::new();
            let mut event = city.event("codex");
            if source == "call" {
                event["tool_input"]["reasoning_effort"] = effort.into();
            } else {
                let agents = city.0.path().join("codex-home/agents");
                fs::create_dir_all(&agents).unwrap();
                fs::write(
                    agents.join("custom.toml"),
                    format!("model = \"gpt-6-luna\"\nmodel_reasoning_effort = \"{effort}\"\n"),
                )
                .unwrap();
                event["tool_input"]["agent_type"] = "custom".into();
            }
            let answer = city.answer("codex", Some("liaison"), &event);
            assert_eq!(
                answer["permissionDecision"], "allow",
                "{effort} from {source}"
            );
            let mut expected = event["tool_input"].clone();
            expected["model"] = if source == "call" {
                "gpt-6.1-terra"
            } else {
                "gpt-6-luna"
            }
            .into();
            expected["reasoning_effort"] = effort.into();
            assert_eq!(answer["updatedInput"], expected);
            assert_eq!(city.records()[0]["door"], "agent");
            assert_eq!(city.records()[0]["effort"], effort);
        }
    }
}

#[test]
fn claude_refuses_codex_only_efforts() {
    for effort in ["none", "minimal"] {
        let city = City::new();
        let mut event = city.event("claude");
        event["tool_input"]["effort"] = effort.into();
        assert_eq!(
            city.answer("claude", Some("liaison"), &event)["permissionDecision"],
            "deny"
        );
        assert_eq!(city.records()[0]["door"], "refused");
    }
}

#[test]
fn mayors_move_is_used_once_and_expired_moves_lapse_in_both_harnesses() {
    for provider in ["claude", "codex"] {
        let city = City::new();
        city.make_move(provider, "2026-11-22T19:51:00Z");
        let event = city.event(provider);
        let first = city.answer(provider, Some("mayor"), &event);
        let second = city.answer(provider, Some("mayor"), &event);
        assert_eq!(
            first["updatedInput"]["model"],
            if provider == "claude" {
                "opus"
            } else {
                "gpt-6.1-sol"
            }
        );
        assert_eq!(
            second["updatedInput"]["model"],
            if provider == "claude" {
                "sonnet"
            } else {
                "gpt-6.1-terra"
            }
        );
        assert_eq!(city.records()[0]["moved"], "up");
        let moves = fs::read_to_string(city.0.path().join("state/moves.jsonl")).unwrap();
        let used: Value = serde_json::from_str(moves.lines().nth(1).unwrap()).unwrap();
        assert_eq!(used["event"], "used");
        assert_eq!(used["call"], event["tool_use_id"]);

        let city = City::new();
        city.make_move(provider, "2026-11-22T19:49:00Z");
        let answer = city.answer(provider, Some("mayor"), &city.event(provider));
        assert_eq!(
            answer["updatedInput"]["model"],
            if provider == "claude" {
                "sonnet"
            } else {
                "gpt-6.1-terra"
            }
        );
        let moves = fs::read_to_string(city.0.path().join("state/moves.jsonl")).unwrap();
        let lapsed: Value = serde_json::from_str(moves.lines().nth(1).unwrap()).unwrap();
        assert_eq!(lapsed["event"], "lapsed");
    }
}

#[test]
fn refused_mayor_calls_leave_the_move_for_the_next_admitted_call() {
    for provider in ["claude", "codex"] {
        for refusal in ["model", "effort"] {
            let city = City::new();
            city.make_move(provider, "2026-11-22T20:00:00Z");
            let mut event = city.event(provider);
            event["tool_use_id"] = "refused-call".into();
            if refusal == "model" {
                event["tool_input"]["model"] = if provider == "claude" {
                    "fable"
                } else {
                    "gpt-6-astra"
                }
                .into();
            } else {
                event["tool_input"][input_keys(provider).1] = "max".into();
            }
            let answer = city.answer(provider, Some("mayor"), &event);
            assert_eq!(answer["permissionDecision"], "deny");
            assert_eq!(city.records()[0]["door"], "refused");
            assert_eq!(
                fs::read_to_string(city.0.path().join("state/moves.jsonl"))
                    .unwrap()
                    .lines()
                    .count(),
                1,
                "a refused {provider} {refusal} must not consume the move"
            );

            let mut retry = city.event(provider);
            retry["tool_use_id"] = "admitted-retry".into();
            let answer = city.answer(provider, Some("mayor"), &retry);
            assert_eq!(answer["permissionDecision"], "allow");
            assert_eq!(city.records()[1]["moved"], "up");
            let moves = fs::read_to_string(city.0.path().join("state/moves.jsonl")).unwrap();
            let used: Value = serde_json::from_str(moves.lines().nth(1).unwrap()).unwrap();
            assert_eq!(used["event"], "used");
            assert_eq!(used["call"], "admitted-retry");
        }
    }
}

#[test]
fn failed_open_mayor_calls_leave_the_move_pending() {
    for provider in ["claude", "codex"] {
        for failure in ["evaluation", "record"] {
            let city = City::new();
            city.make_move(provider, "2026-11-22T20:00:00Z");
            let mut event = city.event(provider);
            if failure == "evaluation" {
                event["tool_input"]["model"] = true.into();
            } else {
                fs::create_dir(city.0.path().join("state/policy.jsonl")).unwrap();
            }
            let output = city.run(provider, Some("mayor"), &event);
            assert!(output.status.success(), "{output:?}");
            assert!(output.stdout.is_empty(), "{output:?}");
            assert!(!output.stderr.is_empty());
            assert_eq!(
                fs::read_to_string(city.0.path().join("state/moves.jsonl"))
                    .unwrap()
                    .lines()
                    .count(),
                1,
                "a failed-open {provider} {failure} must not consume the move"
            );
            if failure == "record" {
                fs::remove_dir(city.0.path().join("state/policy.jsonl")).unwrap();
            } else {
                assert_eq!(city.records()[0]["door"], "failure");
            }
            let answer = city.answer(provider, Some("mayor"), &city.event(provider));
            assert_eq!(answer["permissionDecision"], "allow");
            assert_eq!(city.records().last().unwrap()["moved"], "up");
        }
    }
}

#[test]
fn concurrent_mayor_calls_admit_only_one_agent_with_the_move() {
    for provider in ["claude", "codex"] {
        let city = City::new();
        city.make_move(provider, "2026-11-22T20:00:00Z");
        std::thread::scope(|scope| {
            let calls: Vec<_> = (0..2)
                .map(|index| {
                    let city = &city;
                    scope.spawn(move || {
                        let mut event = city.event(provider);
                        event["tool_use_id"] = format!("call-{index}").into();
                        city.answer(provider, Some("mayor"), &event)
                    })
                })
                .collect();
            for call in calls {
                assert_eq!(call.join().unwrap()["permissionDecision"], "allow");
            }
        });
        let records = city.records();
        assert_eq!(records.len(), 2);
        assert_eq!(
            records.iter().filter(|line| line["moved"] == "up").count(),
            1
        );
        let moves = fs::read_to_string(city.0.path().join("state/moves.jsonl")).unwrap();
        assert_eq!(moves.lines().count(), 2);
        let used: Value = serde_json::from_str(moves.lines().nth(1).unwrap()).unwrap();
        assert_eq!(
            used["call"],
            records.iter().find(|line| line["moved"] == "up").unwrap()["call"]
        );
    }
}

#[test]
fn other_sessions_do_not_consume_the_mayors_move() {
    let city = City::new();
    city.make_move("claude", "2026-11-22T20:00:00Z");
    let answer = city.answer("claude", Some("liaison"), &city.event("claude"));
    assert_eq!(answer["updatedInput"]["model"], "sonnet");
    assert_eq!(
        fs::read_to_string(city.0.path().join("state/moves.jsonl"))
            .unwrap()
            .lines()
            .count(),
        1
    );
}

#[test]
fn codex_agent_files_override_the_calls_model_in_all_three_locations() {
    for location in ["home", "project", "config"] {
        let city = City::new();
        let home = city.0.path().join("codex-home");
        fs::create_dir_all(home.join("agents")).unwrap();
        let path = match location {
            "home" => home.join("agents/custom.toml"),
            "project" => city.0.path().join(".codex/agents/custom.toml"),
            _ => home.join("custom-settings.toml"),
        };
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            "model = \"gpt-6-astra\"\nmodel_reasoning_effort = \"max\"\n",
        )
        .unwrap();
        if location == "config" {
            fs::write(
                home.join("config.toml"),
                "[agents.custom]\nconfig_file = \"custom-settings.toml\"\n",
            )
            .unwrap();
        }
        let mut event = city.event("codex");
        event["tool_input"]["agent_type"] = "custom".into();
        event["tool_input"]["model"] = "gpt-6-luna".into();
        assert_eq!(
            city.answer("codex", Some("liaison"), &event)["permissionDecision"],
            "deny",
            "{location}"
        );
    }
}

#[test]
fn codex_agent_file_effort_and_lower_model_are_read_as_the_calls_own() {
    let city = City::new();
    let agents = city.0.path().join("codex-home/agents");
    fs::create_dir_all(&agents).unwrap();
    let mut event = city.event("codex");
    event["tool_input"]["agent_type"] = "custom".into();
    fs::write(
        agents.join("custom.toml"),
        "model = \"gpt-6-luna\"\nmodel_reasoning_effort = \"low\"\n",
    )
    .unwrap();
    let answer = city.answer("codex", Some("liaison"), &event);
    assert_eq!(answer["updatedInput"]["model"], "gpt-6-luna");
    assert_eq!(answer["updatedInput"]["reasoning_effort"], "low");
    fs::write(
        agents.join("custom.toml"),
        "model_reasoning_effort = \"max\"\n",
    )
    .unwrap();
    assert_eq!(
        city.answer("codex", Some("liaison"), &event)["permissionDecision"],
        "deny"
    );
}

#[test]
fn missing_tables_are_completely_silent_in_both_harnesses() {
    for provider in ["claude", "codex"] {
        let city = City::new();
        fs::remove_file(city.0.path().join("capacity.toml")).unwrap();
        let output = city.run(provider, Some("liaison"), &city.event(provider));
        assert!(output.status.success(), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        assert!(!city.0.path().join("state/policy.jsonl").exists());
    }
}

#[test]
fn invalid_tables_fail_open_with_a_failure_record() {
    for provider in ["claude", "codex"] {
        let city = City::new();
        fs::write(
            city.0.path().join("capacity.toml"),
            POLICY_TABLE.replace("speed = \"standard\"", "speed = \"invalid\""),
        )
        .unwrap();
        let output = city.run(provider, Some("liaison"), &city.event(provider));
        assert!(output.status.success(), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        assert!(!output.stderr.is_empty());
        assert_eq!(city.records()[0]["door"], "failure");
    }
}

#[test]
fn unreadable_tables_fail_open() {
    let city = City::new();
    fs::remove_file(city.0.path().join("capacity.toml")).unwrap();
    fs::create_dir(city.0.path().join("capacity.toml")).unwrap();
    let output = city.run("claude", Some("liaison"), &city.event("claude"));
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}

#[test]
fn record_only_events_write_joinable_ran_and_session_records_without_output() {
    for (provider, event) in [
        (
            "claude",
            json!({"hook_event_name":"PostToolUse", "session_id":"parent", "tool_use_id":"call", "tool_name":"Agent", "tool_response":{"resolvedModel":"claude-sonnet-5-5"}}),
        ),
        (
            "codex",
            json!({"hook_event_name":"SubagentStart", "session_id":"parent", "agent_id":"child-thread", "agent_path":"/root/test_implementation", "model":"gpt-6.1-terra"}),
        ),
        (
            "claude",
            json!({"hook_event_name":"SessionStart", "session_id":"parent", "model":"claude-sonnet-5-5", "cwd":"/test/project"}),
        ),
        (
            "codex",
            json!({"hook_event_name":"SessionStart", "session_id":"parent", "model":"gpt-6.1-terra", "cwd":"/test/project"}),
        ),
    ] {
        let city = City::new();
        let output = city.run(provider, Some("liaison"), &event);
        assert!(output.status.success(), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        let records = city.records();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["session"], "parent");
        assert_eq!(
            records[0]["model"],
            event["model"].as_str().unwrap_or("claude-sonnet-5-5")
        );
        if event["hook_event_name"] == "SessionStart" {
            assert_eq!(records[0]["door"], "session");
            assert_eq!(records[0]["work_dir"], event["cwd"]);
        } else {
            assert_eq!(records[0]["door"], "ran");
            if provider == "claude" {
                assert_eq!(records[0]["call"], "call");
            } else {
                assert_eq!(records[0]["child"], "child-thread");
                assert_eq!(records[0]["agent_path"], event["agent_path"]);
            }
        }
    }
}

#[test]
fn fork_uses_the_newest_assistant_model_rather_than_the_requested_model() {
    for (newest, allowed) in [("claude-fable-5-2", false), ("claude-sonnet-5-5", true)] {
        let city = City::new();
        let transcript = city.0.path().join("transcript.jsonl");
        fs::write(
            &transcript,
            format!(
                "{}\n{}\n{}\n",
                json!({"type":"assistant", "message":{"model":"claude-fable-5-2"}}),
                json!({"type":"assistant", "message":{"model":newest}}),
                json!({"type":"user", "message":{"content":"next"}})
            ),
        )
        .unwrap();
        let mut event = city.event("claude");
        event["transcript_path"] = transcript.to_str().unwrap().into();
        event["tool_input"]["subagent_type"] = "fork".into();
        event["tool_input"]["model"] = "haiku".into();
        let answer = city.answer("claude", Some("liaison"), &event);
        assert_eq!(
            answer["permissionDecision"],
            if allowed { "allow" } else { "deny" }
        );
        assert_eq!(city.records()[0]["kind"], "research");
        if allowed {
            assert_eq!(answer["updatedInput"]["model"], "sonnet");
        }
    }
}

#[test]
fn unknown_events_are_ignored() {
    let city = City::new();
    let output = city.run(
        "claude",
        Some("liaison"),
        &json!({"hook_event_name":"Other"}),
    );
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
    assert!(city.records().is_empty());
}

#[test]
fn hook_bounds_a_stalled_input_and_fails_open() {
    let city = City::new();
    let start = std::time::Instant::now();
    let mut child = city
        .command("claude", Some("liaison"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Keep the writer open so stdin never reaches EOF, then require a bounded exit.
    let writer = child.stdin.take().unwrap();
    let deadline = start + std::time::Duration::from_secs(8);
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("the hook did not bound its input read");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    drop(writer);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
    assert!(start.elapsed() < std::time::Duration::from_secs(6));
    assert_eq!(city.records()[0]["door"], "failure");
}

#[test]
fn codex_custom_type_with_a_pack_prefix_still_reads_its_agent_file() {
    let city = City::new();
    let agents = city.0.path().join("codex-home/agents");
    fs::create_dir_all(&agents).unwrap();
    fs::write(
        agents.join("weforge-method-custom.toml"),
        "model = \"gpt-6-astra\"\n",
    )
    .unwrap();
    let mut event = city.event("codex");
    event["tool_input"]["agent_type"] = "weforge-method-custom".into();
    let answer = city.answer("codex", Some("liaison"), &event);
    assert_eq!(answer["permissionDecision"], "deny");
    assert_eq!(city.records()[0]["kind"], "research");
}

#[test]
fn unreadable_agent_settings_and_fork_transcripts_fail_open_with_records() {
    for provider in ["claude", "codex"] {
        let city = City::new();
        let mut event = city.event(provider);
        if provider == "claude" {
            event["tool_input"]["subagent_type"] = "fork".into();
        } else {
            let home = city.0.path().join("codex-home");
            fs::create_dir_all(&home).unwrap();
            fs::write(home.join("config.toml"), "invalid toml [").unwrap();
            event["tool_input"]["agent_type"] = "custom".into();
        }
        let output = city.run(provider, Some("liaison"), &event);
        assert!(output.status.success());
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
        assert_eq!(city.records()[0]["door"], "failure");
        assert_eq!(city.records()[0]["session"], event["session_id"]);
    }
}

#[test]
fn malformed_json_and_unwritable_logs_fail_open() {
    let city = City::new();
    let output = city
        .command("claude", Some("liaison"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
    assert_eq!(city.records()[0]["door"], "failure");

    let city = City::new();
    fs::create_dir_all(city.0.path().join("state/policy.jsonl")).unwrap();
    let output = city.run("claude", Some("liaison"), &city.event("claude"));
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}

#[test]
fn bash_checks_only_direct_programs_and_unquoted_separators() {
    for provider in ["claude", "codex"] {
        for command in [
            "claude -p x",
            "cd /tmp && codex",
            "FOO=1 claude",
            "echo ok; /opt/bin/codex exec hi",
            "false || codex",
            "echo ok | codex",
            "echo ok & codex",
            "echo ok\ncodex",
            "A='x y' B=2 /bin/claude",
        ] {
            let city = City::new();
            let mut event = city.event(provider);
            event["tool_name"] = "Bash".into();
            event["tool_input"] = json!({"command": command});
            let answer = city.answer(provider, Some("liaison"), &event);
            assert_eq!(answer["permissionDecision"], "deny", "{command}");
        }
        for command in [
            "codex --version",
            "claude --help",
            "codex login status",
            "claude auth status",
            "claude -v",
            "codex -V",
            "codex -h",
            "grep codex notes.md",
            "echo claude",
            "bash -c 'codex exec hi'",
            "echo 'x; codex'",
            "echo \"x && claude\"",
            "echo codex --model foo",
            "echo a\\;codex",
            "echo 'a\ncodex'",
        ] {
            let city = City::new();
            let mut event = city.event(provider);
            event["tool_name"] = "Bash".into();
            event["tool_input"] = json!({"command": command});
            let output = city.run(provider, Some("liaison"), &event);
            assert!(output.status.success(), "{command}: {output:?}");
            assert!(output.stdout.is_empty(), "{command}: {output:?}");
            assert!(output.stderr.is_empty(), "{command}: {output:?}");
            assert!(city.records().is_empty(), "{command}");
        }
    }
}

/// A fork's transcript and a workflow's script name a model without the
/// `[1m]` the table asks for the long window with: the same model.
#[test]
fn the_doors_read_an_id_without_the_long_window_suffix_as_the_tables_model() {
    let table = POLICY_TABLE
        .replace("\"claude-opus-5-5\"", "\"claude-opus-5-5[1m]\"")
        .replace("\"claude-sonnet-5-5\"", "\"claude-sonnet-5-5[1m]\"");
    let city = City::new();
    fs::write(city.0.path().join("capacity.toml"), table).unwrap();
    for (newest, decision) in [("claude-sonnet-5-5", "allow"), ("claude-opus-5-5", "deny")] {
        let transcript = city.0.path().join("transcript.jsonl");
        fs::write(
            &transcript,
            format!(
                "{}\n",
                json!({"type":"assistant", "message":{"model":newest}})
            ),
        )
        .unwrap();
        let mut event = city.event("claude");
        event["transcript_path"] = transcript.to_str().unwrap().into();
        event["tool_input"]["subagent_type"] = "fork".into();
        let answer = city.answer("claude", Some("liaison"), &event);
        assert_eq!(answer["permissionDecision"], decision, "{newest}");

        let mut event = city.event("claude");
        event["tool_name"] = "Workflow".into();
        event["tool_input"] = json!({"script": format!("agent({{model: '{newest}'}})")});
        if decision == "allow" {
            let output = city.run("claude", Some("liaison"), &event);
            assert!(
                output.status.success() && output.stdout.is_empty(),
                "{output:?}"
            );
        } else {
            let answer = city.answer("claude", Some("liaison"), &event);
            assert_eq!(answer["permissionDecision"], decision, "{newest}");
        }
    }
}

#[test]
fn workflow_bounds_quoted_literals_and_respects_privileged_callers() {
    for script in ["agent({model: 'opus'})", "agent({effort: \"max\"})"] {
        let city = City::new();
        let mut event = city.event("claude");
        event["tool_name"] = "Workflow".into();
        event["tool_input"] = json!({"script": script});
        let answer = city.answer("claude", Some("liaison"), &event);
        assert_eq!(answer["permissionDecision"], "deny", "{script}");
        assert!(
            answer["permissionDecisionReason"]
                .as_str()
                .unwrap()
                .contains("Agent")
        );
        assert_eq!(city.records()[0]["door"], "refused");
    }
    for script in [
        "agent({model: 'sonnet', effort: 'high'})",
        "agent({})",
        "agent({model: variable})",
    ] {
        let city = City::new();
        let mut event = city.event("claude");
        event["tool_name"] = "Workflow".into();
        event["tool_input"] = json!({"script": script});
        let output = city.run("claude", Some("liaison"), &event);
        assert!(
            output.status.success() && output.stdout.is_empty() && output.stderr.is_empty(),
            "{output:?}"
        );
    }
    for alias in [Some("mayor"), None] {
        let city = City::new();
        let mut event = city.event("claude");
        event["tool_name"] = "Workflow".into();
        event["tool_input"] = json!({"script": "agent({model: 'opus', effort: 'max'})"});
        let output = city.run("claude", alias, &event);
        assert!(
            output.status.success() && output.stdout.is_empty() && output.stderr.is_empty(),
            "{output:?}"
        );
        let lines = city.records();
        assert_eq!(lines[0]["door"], "workflow");
        assert_eq!(lines[0]["models"], json!(["opus"]));
    }
}

#[test]
fn model_switch_records_both_models_without_a_decision() {
    let city = City::new();
    let event = json!({"hook_event_name": "PreModelSwitch", "session_id": "switch-session", "from_model": "sonnet", "to_model": "opus"});
    let output = city.run("claude", Some("liaison"), &event);
    assert!(
        output.status.success() && output.stdout.is_empty() && output.stderr.is_empty(),
        "{output:?}"
    );
    let lines = city.records();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["door"], "switch");
    assert_eq!(lines[0]["session"], "switch-session");
    assert_eq!(lines[0]["from_model"], "sonnet");
    assert_eq!(lines[0]["to_model"], "opus");
}

#[test]
fn bash_denies_direct_harness_even_without_its_research_model() {
    let city = City::new();
    fs::write(
        city.0.path().join("capacity.toml"),
        POLICY_TABLE.replace(
            "codex = { id = \"gpt-6.1-terra\", name = \"Terra\", effort = \"high\" }",
            "",
        ),
    )
    .unwrap();
    let mut event = city.event("claude");
    event["tool_name"] = "Bash".into();
    event["tool_input"] = json!({"command": "codex exec hi"});
    let answer = city.answer("claude", Some("liaison"), &event);
    assert_eq!(answer["permissionDecision"], "deny");
}

/// Hold the policy log's lock, as a slow record or another hook's does, until
/// the returned file is dropped.
fn hold_policy_lock(city: &City) -> fs::File {
    hold_lock(city, "policy.jsonl.lock")
}

/// Hold one of the state's locks until the returned file is dropped. The wait
/// is a blocking one: a child another test forks just as this lock was last
/// let go holds it until that child execs.
fn hold_lock(city: &City, name: &str) -> fs::File {
    use std::os::fd::AsRawFd;
    let dir = city.0.path().join("state");
    fs::create_dir_all(&dir).unwrap();
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(name))
        .unwrap();
    // SAFETY: lock owns a live descriptor for the duration of the call.
    assert_eq!(
        unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) },
        0,
        "{}",
        std::io::Error::last_os_error()
    );
    lock
}

#[test]
fn a_refusal_is_answered_even_when_its_record_outlasts_the_bound() {
    // The proof's Codex run: the refusal was decided and its line appended,
    // the record's rewrite passed the bound, nothing was printed, and the
    // harness let the refused call through. Every refusal, at each door and
    // for the Mayor as for any session, must be answered whatever the record
    // takes, and within the bound.
    let cases: Vec<(&str, &str, Value)> = ["claude", "codex"]
        .into_iter()
        .flat_map(|provider| {
            let higher = if provider == "claude" {
                "fable"
            } else {
                "gpt-6-astra"
            };
            let event = City::new().event(provider);
            let mut spawn = event.clone();
            spawn["tool_input"]["model"] = higher.into();
            let mut shell = event.clone();
            shell["tool_name"] = "Bash".into();
            shell["tool_input"] = json!({"command": "codex exec hi"});
            [
                (provider, "liaison", spawn.clone()),
                (provider, "mayor", spawn),
                (provider, "liaison", shell),
            ]
        })
        .chain([("claude", "liaison", {
            let mut event = City::new().event("claude");
            event["tool_name"] = "Workflow".into();
            event["tool_input"] = json!({"script": "agent({model: 'opus'})"});
            event
        })])
        .collect();
    let runs: Vec<_> = cases
        .into_iter()
        .map(|(provider, alias, event)| {
            std::thread::spawn(move || {
                let city = City::new();
                let mut event = event;
                event["cwd"] = city.0.path().to_str().unwrap().into();
                let lock = hold_policy_lock(&city);
                let start = std::time::Instant::now();
                let output = city.run(provider, Some(alias), &event);
                let elapsed = start.elapsed();
                drop(lock);
                (provider, alias, event["tool_name"].clone(), output, elapsed)
            })
        })
        .collect();
    for run in runs {
        let (provider, alias, tool, output, elapsed) = run.join().unwrap();
        let case = format!("{provider} {alias} {tool}");
        assert!(output.status.success(), "{case}: {output:?}");
        assert!(
            elapsed < std::time::Duration::from_secs(6),
            "{case}: the hook must keep its bound: {elapsed:?}"
        );
        let answer: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
            panic!("{case}: a refusal must be answered though its record waits: {output:?}")
        });
        assert_eq!(
            answer["hookSpecificOutput"]["permissionDecision"], "deny",
            "{case}: {answer}"
        );
        assert!(
            String::from_utf8_lossy(&output.stderr)
                .contains("the refusal's record did not finish within the bound"),
            "{case}: the session is told the record did not finish in time: {output:?}"
        );
    }
}

#[test]
fn an_admission_whose_record_outlasts_the_bound_goes_through_unanswered() {
    // An admission is published only once its line is written, so `look`
    // holds every call the hook let through; one that cannot be written goes
    // through as the session made it, on the harness's floor.
    let city = City::new();
    let lock = hold_policy_lock(&city);
    let output = city.run("codex", Some("liaison"), &city.event("codex"));
    drop(lock);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(!output.stderr.is_empty(), "{output:?}");
}

#[test]
fn an_answer_that_cannot_reach_the_harness_is_recorded_as_a_failure() {
    // A refusal on record whose answer never reached the harness would say a
    // call was refused that may have run; the log must say it was not answered.
    let city = City::new();
    let mut event = city.event("codex");
    event["tool_input"]["model"] = "gpt-6-astra".into();
    let mut child = city
        .command("codex", Some("liaison"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    child
        .stdin
        .take()
        .unwrap()
        .write_all(serde_json::to_string(&event).unwrap().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("could not be answered"),
        "{output:?}"
    );
    let records = city.records();
    assert_eq!(records[0]["door"], "refused");
    assert_eq!(records.last().unwrap()["door"], "failure", "{records:?}");
}

#[test]
fn a_mayors_refusal_does_not_wait_behind_another_mayor_hooks_record() {
    // The Mayor's calls are decided under the moves lock. A hook that held it
    // while its own line waited would keep the next Mayor's call undecided
    // past the bound, and the harness would let a refusal through. Only an
    // admission that uses a move writes its line under that lock.
    use std::io::BufRead;
    for provider in ["claude", "codex"] {
        let city = City::new();
        let higher = if provider == "claude" {
            "fable"
        } else {
            "gpt-6-astra"
        };
        let mut event = city.event(provider);
        event["tool_input"]["model"] = higher.into();
        let lock = hold_policy_lock(&city);
        let first_answer = |city: &City| {
            let mut child = city
                .command(provider, Some("mayor"))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(serde_json::to_string(&event).unwrap().as_bytes())
                .unwrap();
            let start = std::time::Instant::now();
            let mut line = String::new();
            std::io::BufReader::new(child.stdout.take().unwrap())
                .read_line(&mut line)
                .unwrap();
            (child, start.elapsed(), line)
        };
        let (mut first, _, line) = first_answer(&city);
        assert!(line.contains("\"deny\""), "{provider}: {line}");
        let (mut second, elapsed, line) = first_answer(&city);
        assert!(line.contains("\"deny\""), "{provider}: {line}");
        assert!(
            elapsed < std::time::Duration::from_secs(2),
            "{provider}: the second refusal waited {elapsed:?} on the first's record"
        );
        first.wait().unwrap();
        second.wait().unwrap();
        drop(lock);
    }
}

#[test]
fn a_mayors_refusal_does_not_wait_behind_a_move_whose_line_waits() {
    // An admission that uses a move writes its line under the moves lock, so
    // that no move is used by a call without a line. It must not wait there
    // for the log, or the next Mayor's refusal stays undecided past its bound.
    for provider in ["claude", "codex"] {
        let city = City::new();
        city.make_move(provider, "2026-11-22T20:00:00Z");
        let lock = hold_policy_lock(&city);
        let using = city.event(provider);
        let mut first = city
            .command(provider, Some("mayor"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        first
            .stdin
            .take()
            .unwrap()
            .write_all(serde_json::to_string(&using).unwrap().as_bytes())
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));
        let mut refused = city.event(provider);
        refused["tool_use_id"] = "refused-call".into();
        refused["tool_input"]["model"] = "not-in-the-table".into();
        let start = std::time::Instant::now();
        let mut second = city
            .command(provider, Some("mayor"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        second
            .stdin
            .take()
            .unwrap()
            .write_all(serde_json::to_string(&refused).unwrap().as_bytes())
            .unwrap();
        let mut line = String::new();
        std::io::BufRead::read_line(
            &mut std::io::BufReader::new(second.stdout.take().unwrap()),
            &mut line,
        )
        .unwrap();
        let elapsed = start.elapsed();
        assert!(line.contains("\"deny\""), "{provider}: {line}");
        assert!(
            elapsed < std::time::Duration::from_secs(2),
            "{provider}: the refusal waited {elapsed:?} behind the move's line"
        );
        let output = first.wait_with_output().unwrap();
        second.wait().unwrap();
        drop(lock);
        assert!(output.stdout.is_empty(), "{provider}: {output:?}");
        assert_eq!(
            fs::read_to_string(city.0.path().join("state/moves.jsonl"))
                .unwrap()
                .lines()
                .count(),
            1,
            "{provider}: a move whose line was not written stays pending"
        );
    }
}

#[test]
fn a_move_whose_log_frees_within_the_bound_is_used_and_answered() {
    for provider in ["claude", "codex"] {
        let city = City::new();
        city.make_move(provider, "2026-11-22T20:00:00Z");
        let lock = hold_policy_lock(&city);
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            drop(lock);
        });
        let answer = city.answer(provider, Some("mayor"), &city.event(provider));
        release.join().unwrap();
        assert_eq!(
            answer["permissionDecision"], "allow",
            "{provider}: {answer}"
        );
        assert_eq!(city.records().last().unwrap()["moved"], "up");
        let moves = fs::read_to_string(city.0.path().join("state/moves.jsonl")).unwrap();
        assert_eq!(
            moves.lines().count(),
            2,
            "{provider}: the move is used once"
        );
    }
}

#[test]
fn a_move_that_lapses_while_its_log_is_busy_is_not_used() {
    // A move made exactly ten minutes before the call is still pending at its
    // start; a second later, when the log frees, it has lapsed.
    for provider in ["claude", "codex"] {
        let city = City::new();
        city.make_move(provider, "2026-11-22T19:50:00Z");
        let lock = hold_policy_lock(&city);
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            drop(lock);
        });
        let answer = city.answer(provider, Some("mayor"), &city.event(provider));
        release.join().unwrap();
        assert_eq!(
            answer["updatedInput"]["model"],
            if provider == "claude" {
                "sonnet"
            } else {
                "gpt-6.1-terra"
            },
            "{provider}: {answer}"
        );
        let moves = fs::read_to_string(city.0.path().join("state/moves.jsonl")).unwrap();
        let last: Value = serde_json::from_str(moves.lines().last().unwrap()).unwrap();
        assert_eq!(last["event"], "lapsed", "{provider}: {moves}");
    }
}

#[test]
fn a_move_that_lapses_while_the_moves_lock_is_held_is_not_used() {
    for provider in ["claude", "codex"] {
        let city = City::new();
        city.make_move(provider, "2026-11-22T19:50:00Z");
        let lock = hold_lock(&city, "moves.jsonl.lock");
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            drop(lock);
        });
        let answer = city.answer(provider, Some("mayor"), &city.event(provider));
        release.join().unwrap();
        assert_eq!(
            answer["updatedInput"]["model"],
            if provider == "claude" {
                "sonnet"
            } else {
                "gpt-6.1-terra"
            },
            "{provider}: {answer}"
        );
    }
}

#[test]
fn a_move_is_not_used_once_the_hook_has_stopped_waiting() {
    // The log frees after the hook's bound, while it records its failure: a
    // worker still trying would then use the move for a call that went
    // through unanswered.
    for provider in ["claude", "codex"] {
        let city = City::new();
        city.make_move(provider, "2026-11-22T20:00:00Z");
        let lock = hold_policy_lock(&city);
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(4930));
            drop(lock);
        });
        let output = city.run(provider, Some("mayor"), &city.event(provider));
        release.join().unwrap();
        assert!(output.stdout.is_empty(), "{provider}: {output:?}");
        let moves = fs::read_to_string(city.0.path().join("state/moves.jsonl")).unwrap();
        assert_eq!(
            moves.lines().count(),
            1,
            "{provider}: a call that went through unanswered must not use the move: {moves}"
        );
    }
}

#[test]
fn a_move_is_not_used_once_the_hook_has_stopped_waiting_for_the_moves_lock() {
    for provider in ["claude", "codex"] {
        let city = City::new();
        city.make_move(provider, "2026-11-22T20:00:00Z");
        let lock = hold_lock(&city, "moves.jsonl.lock");
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(4930));
            drop(lock);
        });
        let output = city.run(provider, Some("mayor"), &city.event(provider));
        release.join().unwrap();
        assert!(output.stdout.is_empty(), "{provider}: {output:?}");
        let moves = fs::read_to_string(city.0.path().join("state/moves.jsonl")).unwrap();
        assert_eq!(
            moves.lines().count(),
            1,
            "{provider}: a call that went through unanswered must not use the move: {moves}"
        );
    }
}

#[test]
fn a_line_written_under_the_moves_lock_is_appended_and_the_next_record_prunes() {
    // Under the moves lock the line is appended alone: reading and rewriting
    // the whole log there would hold back every Mayor's decision behind it.
    for provider in ["claude", "codex"] {
        let city = City::new();
        city.make_move(provider, "2026-11-22T20:00:00Z");
        let old = json!({"at": "2026-01-01T00:00:00Z", "door": "agent"});
        fs::write(city.0.path().join("state/policy.jsonl"), format!("{old}\n")).unwrap();
        let answer = city.answer(provider, Some("mayor"), &city.event(provider));
        assert_eq!(answer["permissionDecision"], "allow");
        let records = city.records();
        assert_eq!(
            records[0]["at"], "2026-01-01T00:00:00Z",
            "{provider}: {records:?}"
        );
        assert_eq!(records.last().unwrap()["moved"], "up");
        city.answer(provider, Some("liaison"), &city.event(provider));
        let records = city.records();
        assert!(
            records
                .iter()
                .all(|line| line["at"] != "2026-01-01T00:00:00Z"),
            "{provider}: {records:?}"
        );
        assert_eq!(records.len(), 2, "{provider}: {records:?}");
    }
}

#[test]
fn a_refusal_decided_after_the_bound_is_not_recorded_as_refused() {
    // The event arrives as the hook records its failure: a refusal decided
    // then is answered to nobody, and a `refused` line would say a call was
    // refused that ran.
    for provider in ["claude", "codex"] {
        let city = City::new();
        let mut event = city.event(provider);
        event["tool_input"]["model"] = "not-in-the-table".into();
        let mut child = city
            .command(provider, Some("liaison"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut writer = child.stdin.take().unwrap();
        // The log is held across the hook's last 100 ms, as a slow file
        // system holds it, so that its failure line and a late worker meet.
        std::thread::sleep(std::time::Duration::from_millis(4850));
        let lock = hold_policy_lock(&city);
        std::thread::sleep(std::time::Duration::from_millis(70));
        let _ = writer.write_all(serde_json::to_string(&event).unwrap().as_bytes());
        drop(writer);
        std::thread::sleep(std::time::Duration::from_millis(50));
        drop(lock);
        let output = child.wait_with_output().unwrap();
        // Give a worker that outlived the hook no chance to be missed.
        std::thread::sleep(std::time::Duration::from_millis(200));
        let records = city.records();
        if output.stdout.is_empty() {
            assert!(
                records.iter().all(|line| line["door"] != "refused"),
                "{provider}: an unanswered refusal is on record: {records:?}"
            );
        }
    }
}

#[test]
fn a_session_line_carries_the_run_its_harness_was_started_under() {
    let event = json!({"hook_event_name":"SessionStart", "session_id":"thread",
        "model":"gpt-6.1-terra", "cwd":"/test/project"});
    for provider in ["claude", "codex"] {
        let city = City::new();
        let mut command = city.command(provider, None);
        command.env("WEFORGE_POLICY_RUN", "run-1");
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(event.to_string().as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{output:?}");
        // A session no run started carries none.
        let output = city.run(provider, None, &event);
        assert!(output.status.success(), "{output:?}");
        let records = city.records();
        assert_eq!(records[0]["run"], "run-1", "{provider}");
        assert!(records[1].get("run").is_none(), "{provider}: {records:?}");
    }
}

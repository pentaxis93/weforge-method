//! Admission at the harnesses' agent tools, through the installed program.

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use weforge_method::capacity::table;

const POLICY_TABLE: &str = r#"dir = "state"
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
        .expect("admission persists an audit record")
        .lines()
        .map(|line| serde_json::from_str(line).expect("an audit line is JSON"))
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
fn both_harnesses_refuse_higher_or_unknown_models_and_efforts_with_audit_facts() {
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
        for failure in ["evaluation", "audit"] {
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
            if failure == "audit" {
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
fn legacy_and_missing_tables_are_completely_silent_in_both_harnesses() {
    for provider in ["claude", "codex"] {
        for missing in [false, true] {
            let city = City::new();
            if missing {
                fs::remove_file(city.0.path().join("capacity.toml")).unwrap();
            } else {
                fs::write(
                    city.0.path().join("capacity.toml"),
                    String::from("groups = {}\n")
                        + &POLICY_TABLE
                            .replace("[policy]\nspeed = \"standard\"\nsecond = \"none\"", ""),
                )
                .unwrap();
            }
            if !missing {
                table::load(city.0.path()).expect("the legacy fixture is valid");
            }
            let output = city.run(provider, Some("liaison"), &city.event(provider));
            assert!(output.status.success(), "{output:?}");
            assert!(output.stdout.is_empty(), "{output:?}");
            assert!(output.stderr.is_empty(), "{output:?}");
            assert!(!city.0.path().join("state/policy.jsonl").exists());
        }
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
fn audit_only_events_write_joinable_ran_and_session_records_without_output() {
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
fn malformed_json_and_unwritable_audit_logs_fail_open() {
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

//! A provider's harness, read from its command or a proof's record.

mod support;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;

use serde_json::{Map, Value, json};
use support::Harness;
use weforge_method::capacity::{self, Env, table};

fn fixture_env(h: &Harness, answers: &[(&str, Value)]) -> Env {
    let fixture = h.root.path().join("answers.json");
    let answers: Map<String, Value> = answers
        .iter()
        .map(|(program, answer)| (json!([program, ["--version"]]).to_string(), json!([answer])))
        .collect();
    fs::write(&fixture, Value::Object(answers).to_string()).unwrap();
    let mut env: Env = h
        .env()
        .into_iter()
        .map(|(key, value)| (OsString::from(key), OsString::from(value)))
        .collect();
    env.insert(OsString::from("STUB_FIXTURE"), fixture.into_os_string());
    env.insert(OsString::from("STUB_LOG"), h.log.clone().into_os_string());
    env
}

#[test]
fn a_builtin_base_names_the_command() {
    let h = Harness::new();
    fs::write(
        h.root.path().join("city.toml"),
        "[providers.example]\nbase = 'builtin:codex'\n",
    )
    .unwrap();
    assert_eq!(
        capacity::harness::command(h.root.path(), "example").unwrap(),
        "codex"
    );
}

#[test]
fn a_command_wins_over_the_base() {
    let h = Harness::new();
    fs::write(
        h.root.path().join("city.toml"),
        "[providers.example]\nbase = 'builtin:codex'\ncommand = 'custom-codex'\n",
    )
    .unwrap();
    assert_eq!(
        capacity::harness::command(h.root.path(), "example").unwrap(),
        "custom-codex"
    );
}

#[test]
fn no_city_toml_names_the_provider() {
    let h = Harness::new();
    assert_eq!(
        capacity::harness::command(h.root.path(), "example").unwrap(),
        "example"
    );
}

#[test]
fn a_non_builtin_base_or_missing_entry_names_the_provider() {
    let h = Harness::new();
    fs::write(
        h.root.path().join("city.toml"),
        "[providers.example]\nbase = 'another-provider'\n",
    )
    .unwrap();
    assert_eq!(
        capacity::harness::command(h.root.path(), "example").unwrap(),
        "example"
    );
    assert_eq!(
        capacity::harness::command(h.root.path(), "absent").unwrap(),
        "absent"
    );
}

#[test]
fn a_command_with_a_space_cannot_be_recorded() {
    let h = Harness::new();
    for command in [
        "codex --model example",
        "",
        "codex\tcli",
        "codex=cli",
        "codex@cli",
    ] {
        fs::write(
            h.root.path().join("city.toml"),
            format!("[providers.example]\ncommand = {command:?}\n"),
        )
        .unwrap();
        assert_eq!(
            capacity::harness::command(h.root.path(), "example").unwrap_err(),
            "example's command cannot be recorded",
            "command {command:?}"
        );
    }
}

#[test]
fn malformed_or_unreadable_city_toml_is_an_error() {
    let h = Harness::new();
    let path = h.root.path().join("city.toml");
    fs::write(&path, "[providers").unwrap();
    assert_eq!(
        capacity::harness::command(h.root.path(), "example").unwrap_err(),
        "cannot parse city.toml"
    );
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_eq!(
        capacity::harness::command(h.root.path(), "example").unwrap_err(),
        "cannot read city.toml"
    );
}

#[test]
fn the_version_is_the_first_word_that_begins_with_a_digit() {
    for (text, expected) in [
        ("codex-cli 0.167.0\n", Some("0.167.0")),
        ("2.1.322 (Claude Code)\n", Some("2.1.322")),
        (
            "notice: update available\ncodex-cli 0.167.0\n",
            Some("0.167.0"),
        ),
        ("cli 1.2.3-beta), 4.5.6\n7.8.9", Some("1.2.3-beta")),
        ("v1", None),
        ("cli ١.٢.٣", None),
        ("", None),
    ] {
        assert_eq!(
            capacity::harness::version_of(text).as_deref(),
            expected,
            "{text:?}"
        );
    }
}

#[test]
fn read_runs_the_command_with_version() {
    let h = Harness::new();
    h.link("codex");
    fs::write(
        h.root.path().join("city.toml"),
        "[providers.example]\nbase = 'builtin:codex'\n",
    )
    .unwrap();
    let env = fixture_env(&h, &[("codex", json!({"stdout": "codex-cli 0.167.0\n"}))]);
    assert_eq!(
        capacity::harness::read(h.root.path(), &env, "example").unwrap(),
        capacity::harness::Harness {
            command: "codex".into(),
            version: "0.167.0".into()
        }
    );
    let calls = h.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["tool"], "codex");
    assert_eq!(calls[0]["argv"], json!(["--version"]));
    assert_eq!(calls[0]["cwd"], h.root.path().to_str().unwrap());
}

#[test]
fn a_failed_version_call_is_an_error() {
    let h = Harness::new();
    h.link("codex");
    let env = fixture_env(
        &h,
        &[("codex", json!({"code": 1, "stdout": "codex-cli 0.167.0\n"}))],
    );
    assert_eq!(
        capacity::harness::read(h.root.path(), &env, "codex").unwrap_err(),
        "cannot read codex's harness version"
    );
}

#[test]
fn a_version_absent_from_stdout_is_an_error() {
    let h = Harness::new();
    h.link("codex");
    let env = fixture_env(
        &h,
        &[(
            "codex",
            json!({"stdout": "v1\n", "stderr": "codex-cli 0.167.0\n"}),
        )],
    );
    assert_eq!(
        capacity::harness::read(h.root.path(), &env, "codex").unwrap_err(),
        "cannot read codex's harness version"
    );
}

#[test]
fn current_collects_readable_harnesses_and_warns_for_the_rest() {
    let h = Harness::new();
    h.link("claude");
    h.link("codex");
    let table: table::Table = toml::from_str(
        r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2
[policy]
speed = "standard"
second = "none"
[providers.codex]
reader = "codex-session-files"
[providers.claude]
reader = "claude-oauth-usage"
[providers.gemini]
reader = "agy-usage"
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }
codex = { id = "gpt-6.1-sol", name = "Sol", effort = "high" }
"#,
    )
    .unwrap();
    // Gemini holds no model, so no pair is proved on it and its harness is
    // not read: the double has no answer for it and would fail the call.
    let env = fixture_env(
        &h,
        &[
            ("claude", json!({"stdout": "2.1.322 (Claude Code)\n"})),
            ("codex", json!({"code": 1})),
        ],
    );
    let (found, warnings) = capacity::harness::current(&table, h.root.path(), &env);
    assert_eq!(
        found,
        BTreeMap::from([(
            "claude".into(),
            capacity::harness::Harness {
                command: "claude".into(),
                version: "2.1.322".into()
            }
        )])
    );
    assert_eq!(
        warnings,
        ["cannot read codex's harness version; its pairs are read by effort alone"]
    );
    let calls = h.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0]["tool"], "claude");
    assert_eq!(calls[1]["tool"], "codex");
    assert!(
        calls
            .iter()
            .all(|call| call["argv"] == json!(["--version"]))
    );
}

#[test]
fn token_and_parse_are_inverse() {
    let claude = capacity::harness::Harness {
        command: "claude".into(),
        version: "2.1.322".into(),
    };
    let codex = capacity::harness::Harness {
        command: "codex-cli".into(),
        version: "0.167.0".into(),
    };
    assert_eq!(
        capacity::harness::token("codex", &codex),
        "codex=codex-cli@0.167.0"
    );
    let record = format!(
        "{} malformed {}",
        capacity::harness::token("codex", &codex),
        capacity::harness::token("claude", &claude)
    );
    assert_eq!(
        capacity::harness::parse(&record),
        BTreeMap::from([("claude".into(), claude), ("codex".into(), codex)])
    );
    for malformed in [
        "",
        "provider",
        "provider=command",
        "=command@1",
        "provider=@1",
        "provider=command@",
    ] {
        assert!(
            capacity::harness::parse(malformed).is_empty(),
            "{malformed:?}"
        );
    }
}

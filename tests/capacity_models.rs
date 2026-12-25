//! city-capacity: provider model lists and the resolved city's model defaults.

mod support;

use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use support::Harness;

const TOKEN: &str = "sk-ant-oat01-made-up-for-tests";
const NOW: &str = "2026-11-12T12:00:00Z";
const CURL: [&str; 14] = [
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
    "-H",
    "anthropic-version: 2023-06-01",
    "http://capacity.test/v1/models?limit=100",
];
const CONFIG: &str = "[providers.codex.option_defaults]\nmodel = 'gpt-6.1-sol'\n\n[[agent]]\nname = 'superpowers.implementer'\nprovider = 'claude'\noption_defaults = { model = 'claude-sonnet-5-5' }\n";
const TABLE: &str = r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
meters = { "claude:Fable" = { within = "claude", use = "design" } }
brainstorm_cost = 2
[policy]
speed = "standard"
second = "none"
[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }
[classes.heavyweight]
codex = { id = "gpt-6.1-sol", name = "Sol", effort = "high" }
"#;

struct ModelsCity {
    h: Harness,
    city: PathBuf,
    home: PathBuf,
    codex: PathBuf,
    env: HashMap<String, String>,
    answers: Map<String, Value>,
}

impl ModelsCity {
    fn new() -> Self {
        let h = Harness::new();
        h.link("curl");
        h.link("gc");
        let city = h.root.path().join("city");
        let home = h.root.path().join("home");
        let codex = h.root.path().join("codex");
        fs::create_dir(&city).unwrap();
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::create_dir(&codex).unwrap();
        fs::write(city.join("capacity.toml"), TABLE).unwrap();
        fs::write(
            home.join(".claude/.credentials.json"),
            json!({"claudeAiOauth": {"accessToken": TOKEN}}).to_string(),
        )
        .unwrap();
        let mut env = h.env();
        env.insert("HOME".into(), home.display().to_string());
        env.insert("CODEX_HOME".into(), codex.display().to_string());
        env.insert("WEFORGE_NOW".into(), NOW.into());
        env.insert(
            "WEFORGE_CAPACITY_CLAUDE_URL".into(),
            "http://capacity.test".into(),
        );
        let mut test = Self {
            h,
            city,
            home,
            codex,
            env,
            answers: Map::new(),
        };
        test.claude(json!({"data": [
            {"id": "claude-sonnet-5-5", "created_at": "2026-10-01T00:00:00Z"}
        ]}));
        test.cache(NOW, json!([{"slug": "gpt-6.1-sol", "visibility": "list"}]));
        test.config(CONFIG);
        test
    }

    fn claude(&mut self, body: Value) {
        self.curl_answer(json!({"stdout": format!("{body}\n200")}));
    }

    fn curl_answer(&mut self, answer: Value) {
        self.answers
            .insert(json!(["curl", CURL]).to_string(), json!([answer]));
    }

    fn cache(&self, fetched: &str, models: Value) {
        fs::write(
            self.codex.join("models_cache.json"),
            json!({"fetched_at": fetched, "models": models}).to_string(),
        )
        .unwrap();
    }

    fn config(&mut self, text: &str) {
        self.config_answer(json!({"stdout": text}));
    }

    fn config_answer(&mut self, answer: Value) {
        self.answers.insert(
            json!([
                "gc",
                ["--city", self.city.to_str().unwrap(), "config", "show"]
            ])
            .to_string(),
            json!([answer]),
        );
    }

    fn run(&self) -> Output {
        let answers = self.h.root.path().join("answers.json");
        fs::write(&answers, Value::Object(self.answers.clone()).to_string()).unwrap();
        Command::new(env!("CARGO_BIN_EXE_weforge-capacity"))
            .args(["models", "--city"])
            .arg(&self.city)
            .current_dir(&self.city)
            .env_clear()
            .envs(&self.env)
            .env("STUB_FIXTURE", &answers)
            .env("STUB_LOG", &self.h.log)
            .output()
            .unwrap()
    }

    fn expect(&self, status: i32, expected: &str) {
        let output = self.run();
        assert_eq!(
            output.status.code(),
            Some(status),
            "stdout: {}, stderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
        assert!(output.stderr.is_empty());
        assert!(
            !self.city.join("state").exists(),
            "model checks must not create meter or route state"
        );
    }
}

#[test]
fn a_newer_claude_model_of_a_family_is_warned() {
    let mut t = ModelsCity::new();
    t.claude(json!({"data": [
        {"id": "claude-sonnet-5-5", "created_at": "2026-10-01T00:00:00Z"},
        {"id": "claude-sonnet-5-6", "created_at": "2026-11-12T00:00:00Z"}
    ]}));
    t.expect(1, "1 newer, 0 unknown, 0 stale, 0 unreadable\nnewer: claude sonnet claude-sonnet-5-6 than claude-sonnet-5-5\n");
}

#[test]
fn a_newer_codex_version_is_warned() {
    let t = ModelsCity::new();
    t.cache(
        NOW,
        json!([
            {"slug": "gpt-6.1-sol", "visibility": "list"},
            {"slug": "gpt-6.2-sol", "visibility": "list"}
        ]),
    );
    t.expect(1, "1 newer, 0 unknown, 0 stale, 0 unreadable\nnewer: codex sol gpt-6.2-sol than gpt-6.1-sol\n");
}

#[test]
fn a_hidden_codex_model_is_not_newer() {
    let t = ModelsCity::new();
    t.cache(
        NOW,
        json!([
            {"slug": "gpt-6.1-sol", "visibility": "list"},
            {"slug": "gpt-6.2-sol", "visibility": "hide"}
        ]),
    );
    t.expect(0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n");
}

/// The model list and the configuration name a model the table holds with
/// `[1m]`: neither a newer model nor an unknown one. A newer one still is.
#[test]
fn a_model_without_the_tables_long_window_suffix_is_not_newer_or_unknown() {
    let mut t = ModelsCity::new();
    fs::write(
        t.city.join("capacity.toml"),
        TABLE.replace("\"claude-sonnet-5-5\"", "\"claude-sonnet-5-5[1m]\""),
    )
    .unwrap();
    t.expect(0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n");
    // Another id as old as the table's is not newer than it.
    t.claude(json!({"data": [
        {"id": "claude-sonnet-5-5", "created_at": "2026-10-01T00:00:00Z"},
        {"id": "claude-sonnet-5-5-20261001", "created_at": "2026-10-01T00:00:00Z"}
    ]}));
    t.expect(0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n");
    t.claude(json!({"data": [
        {"id": "claude-sonnet-5-5", "created_at": "2026-10-01T00:00:00Z"},
        {"id": "claude-sonnet-5-6", "created_at": "2026-11-12T00:00:00Z"}
    ]}));
    t.expect(1, "1 newer, 0 unknown, 0 stale, 0 unreadable\nnewer: claude sonnet claude-sonnet-5-6 than claude-sonnet-5-5[1m]\n");
}

#[test]
fn a_resolved_model_the_table_lacks_is_warned() {
    let mut t = ModelsCity::new();
    t.config(&CONFIG.replace("claude-sonnet-5-5", "claude-sonnet-5-6"));
    t.expect(1, "0 newer, 1 unknown, 0 stale, 0 unreadable\nunknown: superpowers.implementer runs claude-sonnet-5-6, which the table does not hold\n");
}

#[test]
fn provider_defaults_and_rig_agents_are_examined() {
    let mut t = ModelsCity::new();
    t.config("[providers.codex.option_defaults]\nmodel = 'gpt-6.2-sol'\n[[rigs]]\nname = 'workshop'\n[[rigs.agent]]\nname = 'reviewer'\noption_defaults = { model = 'claude-sonnet-5-6' }\n");
    let output = t.run();
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.starts_with("0 newer, 2 unknown, 0 stale, 0 unreadable\n"),
        "{text}"
    );
    assert!(text.contains("runs gpt-6.2-sol, which the table does not hold"));
    assert!(text.contains("reviewer runs claude-sonnet-5-6, which the table does not hold"));
}

#[test]
fn an_old_codex_list_is_stale() {
    let t = ModelsCity::new();
    t.cache(
        "2026-10-28T12:00:00Z",
        json!([{"slug": "gpt-6.1-sol", "visibility": "list"}]),
    );
    t.expect(1, "0 newer, 0 unknown, 1 stale, 0 unreadable\nstale: codex's model list was fetched 2026-10-28T12:00:00Z\n");
}

#[test]
fn exactly_fourteen_days_is_not_stale() {
    let t = ModelsCity::new();
    t.cache(
        "2026-10-29T12:00:00Z",
        json!([{"slug": "gpt-6.1-sol", "visibility": "list"}]),
    );
    t.expect(0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n");
}

#[test]
fn codex_versions_are_compared_numerically() {
    let t = ModelsCity::new();
    t.cache(
        NOW,
        json!([
            {"slug": "gpt-6.9-sol", "visibility": "list"},
            {"slug": "gpt-6.10-sol", "visibility": "list"}
        ]),
    );
    t.expect(1, "1 newer, 0 unknown, 0 stale, 0 unreadable\nnewer: codex sol gpt-6.10-sol than gpt-6.1-sol\n");
}

#[test]
fn claude_newest_is_by_creation_time() {
    let mut t = ModelsCity::new();
    t.claude(json!({"data": [
        {"id": "claude-sonnet-5-5", "created_at": "2026-11-12T00:00:00Z"},
        {"id": "claude-sonnet-5-6", "created_at": "2026-10-01T00:00:00Z"}
    ]}));
    t.expect(0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n");
}

#[test]
fn claude_equal_creation_times_are_not_newer() {
    let rows = vec![
        json!({"id": "claude-sonnet-5-5", "created_at": "2026-11-12T00:00:00Z"}),
        json!({"id": "claude-sonnet-5-6", "created_at": "2026-11-12T00:00:00Z"}),
    ];
    for rows in [rows.clone(), rows.into_iter().rev().collect()] {
        let mut t = ModelsCity::new();
        t.claude(json!({"data": rows}));
        t.expect(0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n");
    }
}

#[test]
fn claude_nonnumeric_suffix_is_compared_by_creation_time() {
    let mut t = ModelsCity::new();
    t.claude(json!({"data": [
        {"id": "claude-sonnet-5-5", "created_at": "2026-10-01T00:00:00Z"},
        {"id": "claude-sonnet-5-6-preview", "created_at": "2026-11-12T00:00:00Z"}
    ]}));
    t.expect(1, "1 newer, 0 unknown, 0 stale, 0 unreadable\nnewer: claude sonnet claude-sonnet-5-6-preview than claude-sonnet-5-5\n");
}

#[test]
fn claude_unsafe_suffix_does_not_enter_output() {
    for id in ["claude-sonnet-5-6\ninjected", "claude-sonnet-5-6 preview"] {
        let mut t = ModelsCity::new();
        t.claude(json!({"data": [
            {"id": "claude-sonnet-5-5", "created_at": "2026-10-01T00:00:00Z"},
            {"id": id, "created_at": "2026-11-12T00:00:00Z"}
        ]}));
        t.expect(0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n");
    }
}

#[test]
fn the_day_s_lists_are_level() {
    ModelsCity::new().expect(0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n");
}

#[test]
fn codex_home_falls_back_to_home() {
    let mut t = ModelsCity::new();
    fs::rename(&t.codex, t.home.join(".codex")).unwrap();
    t.env.remove("CODEX_HOME");
    t.expect(0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n");
}

#[test]
fn an_unreadable_list_does_not_stop_other_reads() {
    let mut t = ModelsCity::new();
    t.curl_answer(json!({"stdout": "{}\n401", "code": 22}));
    t.cache(NOW, json!([{"slug": "gpt-6.2-sol", "visibility": "list"}]));
    let output = t.run();
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.starts_with("1 newer, 0 unknown, 0 stale, 1 unreadable\n"),
        "{text}"
    );
    assert!(text.contains("unreadable: claude unauthorized"));
    assert!(text.contains("newer: codex sol gpt-6.2-sol than gpt-6.1-sol"));
    assert_eq!(t.h.calls().len(), 2);
}

#[test]
fn config_stderr_is_not_parsed() {
    let mut t = ModelsCity::new();
    t.config_answer(json!({"stdout": CONFIG, "stderr": "warning: fixture warning, not TOML"}));
    t.expect(0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n");
}

#[test]
fn nothing_readable_exits_2() {
    let mut t = ModelsCity::new();
    fs::remove_file(t.home.join(".claude/.credentials.json")).unwrap();
    fs::remove_file(t.codex.join("models_cache.json")).unwrap();
    t.config_answer(json!({"code": 1, "stderr": "synthetic config failure"}));
    t.expect(2, "0 newer, 0 unknown, 0 stale, 3 unreadable\nunreadable: claude no-credentials\nunreadable: codex unreachable\nunreadable: config unreachable\n");
}

#[test]
fn malformed_lists_are_safe_warnings() {
    let mut t = ModelsCity::new();
    t.claude(json!({"data": "wrong"}));
    fs::write(t.codex.join("models_cache.json"), "invalid JSON").unwrap();
    t.expect(1, "0 newer, 0 unknown, 0 stale, 2 unreadable\nunreadable: claude shape\nunreadable: codex shape\n");
}

#[test]
fn the_token_is_in_no_text() {
    for (answer, failure) in [
        (
            json!({"stdout": format!("{}\n200", json!({"data": [{"id": "claude-sonnet-5-5", "created_at": "2026-10-01T00:00:00Z"}], "ignored": TOKEN}))}),
            None,
        ),
        (
            json!({"stdout": format!("{TOKEN}\n401"), "stderr": TOKEN, "code": 22}),
            Some("unauthorized"),
        ),
        (json!({"stdout": format!("{TOKEN}\n200")}), Some("shape")),
        (
            json!({"stdout": TOKEN, "stderr": TOKEN, "code": 7}),
            Some("unreachable"),
        ),
        (
            json!({"stdout": TOKEN, "stderr": TOKEN, "sleep_secs": 2}),
            Some("timeout"),
        ),
    ] {
        let mut t = ModelsCity::new();
        t.curl_answer(answer.clone());
        if answer.get("sleep_secs").is_some() {
            t.env
                .insert("WEFORGE_CAPACITY_CLAUDE_TIMEOUT_MS".into(), "20".into());
        }
        let output = t.run();
        let text = String::from_utf8_lossy(&output.stdout);
        assert_eq!(
            output.status.code(),
            Some(if failure.is_some() { 1 } else { 0 }),
            "{text}"
        );
        if let Some(kind) = failure {
            assert!(
                text.contains(&format!("unreadable: claude {kind}")),
                "{text}"
            );
        }
        assert!(!text.contains(TOKEN));
        assert!(!String::from_utf8_lossy(&output.stderr).contains(TOKEN));
        for call in t.h.calls() {
            assert!(!call["argv"].to_string().contains(TOKEN));
        }
        assert!(!t.city.join("state").exists());
    }
}

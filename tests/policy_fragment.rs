//! model-policy: the fragment for every agent, and `policy apply`.
//!
//! The fragment is parsed as TOML and its values asserted, not its text. It is
//! written by `weforge-policy apply` against the test double standing in for
//! `gc`. A table of today's shape renders what `routes::render` rendered before
//! the change, held by a golden file (`tests/fixtures/capacity/routes-today.toml`).

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::process::Output;

use serde_json::{Map, Value, json};
use support::Harness;
use weforge_method::capacity::routes::{self, Assignment, Proof, Rig, State};
use weforge_method::capacity::table::{self, Table};
use weforge_method::policy::fragment::{self, Providers};
use weforge_method::policy::resolve::Move;

/// Task 1.1's table of the new shape, as `tests/policy.rs` holds it.
const POLICY_TABLE: &str = r#"dir = "state"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
meters = { "claude:Fable" = { within = "claude", use = "design" } }
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"

[classes.premium]
claude = { id = "claude-fable-5-2", name = "Fable", effort = "high" }
codex = { id = "gpt-6-astra", name = "Astra", effort = "high" }
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }
codex = { id = "gpt-6.1-sol", name = "Sol", effort = "high" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }
codex = { id = "gpt-6.1-terra", name = "Terra", effort = "high" }
[classes.lightweight]
claude = { id = "claude-haiku-5-5", name = "Haiku", effort = "high" }
codex = { id = "gpt-6-luna", name = "Luna", effort = "high" }

[policy]
speed = "standard"
second = "none"

[kinds.design]
tier = "premium"
provider = "claude"
why = "The premium model needs a strong reason, and design is it."

[kinds.orchestrate]
tier = "heavyweight"
provider = "claude"
why = "Coordination and logistics need a long context window."
roles = ["mayor", "weforge-method.liaison"]

[kinds.implement]
tier = "middleweight"
why = "After a detailed plan, a middleweight model is plenty."
roles = ["gc.run-operator", "gc.implementation-worker", "gc.publisher",
         "superpowers.implementer", "superpowers.finisher",
         "superpowers.review-fixer"]
formula = "superpowers-build-from-convoy"

[kinds.review]
tier = "middleweight"
why = "The reviewer should be no heavier than the implementer."
roles = ["gc.implementation-reviewer", "gc.design-implementation-reviewer",
         "gc.design-test-risk-reviewer", "gc.quality-judge",
         "gc.review-synthesizer", "superpowers.code-reviewer",
         "superpowers.code-quality-reviewer", "superpowers.plan-reviewer",
         "superpowers.spec-reviewer"]
formula = "superpowers-build-from-convoy"

[kinds.upkeep]
tier = "middleweight"
why = "As the janitor runs today."
roles = ["dog"]
formula = "the dog's orders"
"#;

/// A table of today's shape: groups of roles, no `[policy]`.
const TODAY_TABLE: &str = r#"dir = "state"
target = 95
ahead = 97          # a projection above it is ahead
behind = 90         # a projection below it is behind
stale_hours = 2
mayor_provider = "claude"
meters = { "claude:Fable" = { within = "claude", use = "design" } }
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"

[classes.premium]
claude = { id = "claude-fable-5-2", name = "Fable" }
codex = { id = "gpt-6-astra", name = "Astra" }
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus" }
codex = { id = "gpt-6.1-sol", name = "Sol" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet" }
codex = { id = "gpt-6.1-terra", name = "Terra" }
[classes.lightweight]
claude = { id = "claude-haiku-5-5", name = "Haiku" }
codex = { id = "gpt-6-luna", name = "Luna" }

[groups.implement]
roles = ["gc.run-operator", "gc.implementation-worker", "gc.publisher",
         "superpowers.implementer", "superpowers.finisher",
         "superpowers.review-fixer"]
min = "middleweight"
max = "heavyweight"
formula = "superpowers-build-from-convoy"
default = "gpt-6.1-sol"
standing = ["gpt-6.1-sol", "claude-sonnet-5-5"]
effort = { claude = "high", codex = "high" }

[groups.review]
roles = ["gc.implementation-reviewer", "gc.design-implementation-reviewer",
         "gc.design-test-risk-reviewer", "gc.quality-judge",
         "gc.review-synthesizer", "superpowers.code-reviewer",
         "superpowers.code-quality-reviewer", "superpowers.plan-reviewer",
         "superpowers.spec-reviewer"]
min = "heavyweight"
max = "heavyweight"
formula = "superpowers-build-from-convoy"
default = "gpt-6.1-sol"
standing = ["gpt-6.1-sol", "claude-opus-5-5"]
effort = { claude = "high", codex = "medium" }

[groups.janitor]
roles = ["dog"]
min = "lightweight"
max = "middleweight"
formula = "the dog's orders"
default = "claude-sonnet-5-5"
standing = ["claude-sonnet-5-5"]
effort = { claude = "high", codex = "high" }
"#;

/// The golden: what `routes::render` rendered for `TODAY_TABLE` and
/// `today_state()` before the change.
const TODAY_GOLDEN: &str = include_str!("fixtures/capacity/routes-today.toml");

/// What `gc agent list --json` shows: the agents of the city's configuration.
const AGENTS: [&str; 6] = [
    "mayor",
    "weforge-method.liaison",
    "weforge-method.hand",
    "bd.dog",
    "alpha/gc.implementation-worker",
    "alpha/gc.design-author",
];

fn load(capacity: &str) -> (tempfile::TempDir, Table) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("capacity.toml"), capacity).unwrap();
    let table = table::load(dir.path()).expect("the table loads");
    (dir, table)
}

/// The providers the resolved configuration has: both of the table's.
const BOTH: [&str; 2] = ["claude", "codex"];

/// The fragment `policy apply` writes for a city whose own provider is
/// `workspace`, whose configuration has `providers` and whose listing shows
/// `agents`, parsed.
fn render_in(workspace: &str, capacity: &str, agents: &[&str], providers: &[&str]) -> Value {
    let mut city = Apply::new();
    fs::write(
        city.city.join("city.toml"),
        format!("[workspace]\nname = \"test\"\nprovider = \"{workspace}\"\n"),
    )
    .unwrap();
    fs::write(city.city.join("capacity.toml"), capacity).unwrap();
    city.config(providers);
    city.listing(
        &agents
            .iter()
            .map(|agent| (*agent, "claude"))
            .collect::<Vec<_>>(),
    );
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let written: toml::Table =
        toml::from_str(&fs::read_to_string(city.routes()).unwrap()).expect("the fragment is TOML");
    serde_json::to_value(written).unwrap()
}

fn render(capacity: &str, agents: &[&str], providers: &[&str]) -> Value {
    render_in("claude", capacity, agents, providers)
}

/// The entry for an agent: a city-scoped one has no `rig`, a rig-scoped one
/// has `rig = "*"` and its name with the rig removed.
fn entry<'a>(fragment: &'a Value, name: &str, rig: Option<&str>) -> &'a Value {
    let found: Vec<&Value> = fragment["patches"]["agent"]
        .as_array()
        .expect("agent entries")
        .iter()
        .filter(|entry| entry["name"] == name && entry.get("rig").and_then(Value::as_str) == rig)
        .collect();
    assert_eq!(found.len(), 1, "one entry for {name} (rig {rig:?})");
    found[0]
}

fn model_and_effort(entry: &Value) -> (&str, &str) {
    (
        entry["option_defaults"]["model"].as_str().unwrap(),
        entry["option_defaults"]["effort"].as_str().unwrap(),
    )
}

#[test]
fn each_listed_agent_has_an_entry_and_an_unlisted_agent_has_none() {
    let fragment = render(POLICY_TABLE, &AGENTS, &BOTH);
    let written: BTreeSet<(Option<String>, String)> = fragment["patches"]["agent"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry.get("rig").and_then(Value::as_str).map(str::to_owned),
                entry["name"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let expected: BTreeSet<(Option<String>, String)> = [
        (None, "mayor"),
        (None, "weforge-method.liaison"),
        (None, "weforge-method.hand"),
        (None, "bd.dog"),
        (Some("*"), "gc.implementation-worker"),
        (Some("*"), "gc.design-author"),
    ]
    .into_iter()
    .map(|(rig, name)| (rig.map(str::to_owned), name.to_owned()))
    .collect();
    assert_eq!(written, expected);
    // The table's roles that no listed agent matches get none: the reviewers
    // are in the table and not in the listing.
    assert!(
        !written
            .iter()
            .any(|(_, name)| name == "gc.implementation-reviewer")
    );
}

#[test]
fn an_entry_holds_its_kinds_model_and_effort_and_the_provider_the_table_gives() {
    let fragment = render(POLICY_TABLE, &AGENTS, &BOTH);
    // The Mayor is of the kind orchestrate: heavyweight, tied to Claude.
    let mayor = entry(&fragment, "mayor", None);
    assert_eq!(model_and_effort(mayor), ("claude-opus-5-5", "high"));
    assert_eq!(mayor["provider"], "claude");
    // A role of implement takes middleweight, on the city's own provider.
    let worker = entry(&fragment, "gc.implementation-worker", Some("*"));
    assert_eq!(model_and_effort(worker), ("claude-sonnet-5-5", "high"));
    assert_eq!(worker["provider"], "claude");
    // An agent no kind lists runs at the research tier, middleweight by the
    // pack's default.
    let author = entry(&fragment, "gc.design-author", Some("*"));
    assert_eq!(model_and_effort(author), ("claude-sonnet-5-5", "high"));
    assert_eq!(author["provider"], "claude");
    // The janitor's agent is `bd.dog`, matched by upkeep's role `dog`.
    let dog = entry(&fragment, "bd.dog", None);
    assert_eq!(model_and_effort(dog), ("claude-sonnet-5-5", "high"));
}

#[test]
fn the_hands_agent_is_at_the_research_tier_and_names_no_provider() {
    let fragment = render(POLICY_TABLE, &AGENTS, &BOTH);
    let hand = entry(&fragment, "weforge-method.hand", None);
    // Claude's model, the `hand` provider's base, at the research tier.
    assert_eq!(model_and_effort(hand), ("claude-sonnet-5-5", "high"));
    assert!(hand.get("provider").is_none(), "{hand}");
}

#[test]
fn the_city_providers_a_kind_does_not_tie_follow_the_workspace() {
    let fragment = render_in("codex", POLICY_TABLE, &AGENTS, &BOTH);
    let worker = entry(&fragment, "gc.implementation-worker", Some("*"));
    assert_eq!(model_and_effort(worker), ("gpt-6.1-terra", "high"));
    assert_eq!(worker["provider"], "codex");
    // The orchestrate kind is tied to Claude whatever the workspace.
    assert_eq!(entry(&fragment, "mayor", None)["provider"], "claude");
}

fn claude_env(fragment: &Value) -> &Map<String, Value> {
    fragment["providers"]["claude"]["env"]
        .as_object()
        .expect("the Claude provider's env")
}

#[test]
fn the_claude_provider_holds_the_floor_the_short_names_and_the_switches() {
    let fragment = render(POLICY_TABLE, &AGENTS, &BOTH);
    let claude = &fragment["providers"]["claude"];
    assert_eq!(
        claude["option_defaults"],
        json!({"model": "claude-sonnet-5-5", "effort": "high"})
    );
    let env = claude_env(&fragment);
    let expected: BTreeMap<&str, &str> = BTreeMap::from([
        ("CLAUDE_CODE_SUBAGENT_MODEL", "claude-sonnet-5-5"),
        ("CLAUDE_CODE_SUBAGENT_EFFORT", "high"),
        ("ANTHROPIC_DEFAULT_FABLE_MODEL", "claude-fable-5-2"),
        ("ANTHROPIC_DEFAULT_OPUS_MODEL", "claude-opus-5-5"),
        ("ANTHROPIC_DEFAULT_SONNET_MODEL", "claude-sonnet-5-5"),
        ("ANTHROPIC_DEFAULT_HAIKU_MODEL", "claude-haiku-5-5"),
        // speed = "standard" and second = "none" in the table.
        ("CLAUDE_CODE_DISABLE_FAST_MODE", "1"),
        ("CLAUDE_CODE_DISABLE_ADVISOR_TOOL", "1"),
    ]);
    let written: BTreeMap<&str, &str> = env
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str().unwrap()))
        .collect();
    assert_eq!(written, expected);
}

#[test]
fn a_switch_is_written_only_where_the_policy_asks_for_it() {
    let fast = POLICY_TABLE.replace("speed = \"standard\"", "speed = \"fast\"");
    let fragment = render(&fast, &AGENTS, &BOTH);
    let env = claude_env(&fragment);
    assert!(
        !env.contains_key("CLAUDE_CODE_DISABLE_FAST_MODE"),
        "{env:?}"
    );
    assert_eq!(env["CLAUDE_CODE_DISABLE_ADVISOR_TOOL"], "1");

    // A tier named for the second model writes no switch: the check holds a
    // configuration's second models to it.
    let tier = POLICY_TABLE.replace("second = \"none\"", "second = \"heavyweight\"");
    let fragment = render(&tier, &AGENTS, &BOTH);
    let env = claude_env(&fragment);
    assert!(
        !env.contains_key("CLAUDE_CODE_DISABLE_ADVISOR_TOOL"),
        "{env:?}"
    );
    assert_eq!(env["CLAUDE_CODE_DISABLE_FAST_MODE"], "1");
}

#[test]
fn the_codex_patch_holds_the_floors_keys_and_the_fast_mode_switch() {
    let fragment = render(POLICY_TABLE, &AGENTS, &BOTH);
    assert_eq!(
        fragment["providers"]["codex"]["option_defaults"],
        json!({"model": "gpt-6.1-terra", "effort": "high"})
    );
    let patches = fragment["patches"]["providers"].as_array().unwrap();
    let codex: Vec<&Value> = patches
        .iter()
        .filter(|patch| patch["name"] == "codex")
        .collect();
    assert_eq!(codex.len(), 1, "{patches:?}");
    let args: Vec<&str> = codex[0]["args_append"]
        .as_array()
        .unwrap()
        .iter()
        .map(|arg| arg.as_str().unwrap())
        .collect();
    for pair in [
        "agents.default_subagent_model=gpt-6.1-terra",
        "agents.default_subagent_reasoning_effort=high",
        "features.fast_mode=false",
    ] {
        assert!(
            args.windows(2).any(|w| w[0] == "-c" && w[1] == pair),
            "{pair} in {args:?}"
        );
    }
    // The review model is never set.
    assert!(!args.iter().any(|arg| arg.contains("review_model")));

    let fast = POLICY_TABLE.replace("speed = \"standard\"", "speed = \"fast\"");
    let fragment = render(&fast, &AGENTS, &BOTH);
    let args = fragment["patches"]["providers"][0]["args_append"].to_string();
    assert!(!args.contains("fast_mode"), "{args}");
}

#[test]
fn the_codex_patch_enables_the_pack_hooks_without_a_project_trust_hash() {
    let fragment = render(POLICY_TABLE, &AGENTS, &BOTH);
    let patch = fragment["patches"]["providers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|patch| patch["name"] == "codex")
        .unwrap();
    let args = patch["args_append"].as_array().unwrap();
    assert_eq!(
        args.iter()
            .filter(|arg| arg.as_str() == Some("--dangerously-bypass-hook-trust"))
            .count(),
        1,
        "Codex must receive the hook trust flag exactly once: {args:?}"
    );
}

fn codex_settings(fragment: &Value) -> BTreeMap<String, toml::Value> {
    let patches = fragment["patches"]["providers"].as_array().unwrap();
    let patch = patches
        .iter()
        .find(|patch| patch["name"] == "codex")
        .unwrap();
    let args = patch["args_append"].as_array().unwrap();
    args.windows(2)
        .filter(|pair| pair[0] == "-c")
        .filter(|pair| {
            let setting = pair[1].as_str().unwrap();
            setting.starts_with("hooks.") || setting.starts_with("agents.weforge-method-")
        })
        .map(|pair| {
            let setting = pair[1].as_str().unwrap();
            let (key, _) = setting.split_once('=').unwrap();
            let parsed: toml::Value = setting.parse().expect("valid TOML setting");
            let value = key.split('.').fold(&parsed, |table, name| &table[name]);
            (key.to_owned(), value.clone())
        })
        .collect()
}

#[test]
fn the_codex_patch_registers_the_policy_doors_with_the_claude_command() {
    let fragment = render(POLICY_TABLE, &AGENTS, &BOTH);
    let settings = codex_settings(&fragment);
    let events: BTreeSet<_> = settings
        .keys()
        .filter_map(|key| key.strip_prefix("hooks."))
        .collect();
    assert_eq!(
        events,
        BTreeSet::from(["SessionStart", "PreToolUse", "SubagentStart"])
    );
    let claude: Value = serde_json::from_str(
        &fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("overlay/per-provider/claude/.claude/settings.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let command = &claude["hooks"]["SessionStart"][0]["hooks"][0]["command"];
    assert_eq!(command, "weforge-policy admit");
    for (event, matchers) in [
        ("SessionStart", vec![None]),
        ("PreToolUse", vec![Some(".*spawn_agent"), Some("Bash")]),
        ("SubagentStart", vec![None]),
    ] {
        let entries = settings[&format!("hooks.{event}")].as_array().unwrap();
        assert_eq!(entries.len(), matchers.len(), "{event}");
        for (entry, matcher) in entries.iter().zip(matchers) {
            assert_eq!(entry.get("matcher").and_then(toml::Value::as_str), matcher);
            let hooks = entry["hooks"].as_array().unwrap();
            assert_eq!(hooks.len(), 1);
            assert_eq!(hooks[0]["type"].as_str(), Some("command"));
            assert_eq!(hooks[0]["command"].as_str(), command.as_str());
            assert_eq!(hooks[0]["timeout"].as_integer(), Some(10));
        }
    }
}

#[test]
fn the_codex_patch_declares_every_kind_with_the_policy_description() {
    let fragment = render(POLICY_TABLE, &AGENTS, &BOTH);
    let settings = codex_settings(&fragment);
    let descriptions: BTreeMap<_, _> = settings
        .iter()
        .filter(|(key, _)| key.starts_with("agents.weforge-method-"))
        .collect();
    assert_eq!(
        descriptions.len(),
        weforge_method::policy::AGENT_TYPES.len()
    );
    for (name, description) in weforge_method::policy::AGENT_TYPES {
        let key = format!("agents.{name}.description");
        assert_eq!(settings[&key].as_str(), Some(description));
    }
}

#[test]
fn no_provider_section_is_written_for_a_provider_the_configuration_lacks() {
    let fragment = render(POLICY_TABLE, &AGENTS, &["claude"]);
    assert!(fragment["providers"].get("codex").is_none(), "{fragment}");
    assert!(fragment["providers"].get("claude").is_some());
    let patches = fragment["patches"]
        .get("providers")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    assert!(patches.iter().all(|patch| patch["name"] != "codex"));
}

fn today_state() -> State {
    State {
        city: BTreeMap::from([("implement".into(), "claude-sonnet-5-5".into())]),
        roles: BTreeMap::from([("dog".into(), "claude-haiku-5-5".into())]),
        rigs: BTreeMap::from([(
            "alpha".into(),
            Rig {
                groups: BTreeMap::from([("review".into(), "claude-opus-5-5".into())]),
                roles: BTreeMap::from([("gc.publisher".into(), "gpt-6.1-terra".into())]),
            },
        )]),
        proofs: BTreeMap::from([(
            "t1".into(),
            Proof {
                rig: "alpha".into(),
                pairs: BTreeMap::from([("implement".into(), "claude-sonnet-5-5".into())]),
            },
        )]),
        ..State::default()
    }
}

#[test]
fn a_table_of_todays_shape_renders_what_the_route_tool_rendered_before() {
    let (_dir, table) = load(TODAY_TABLE);
    let state = today_state();
    assert_eq!(routes::render(&table, &state), TODAY_GOLDEN);
    // The new render keeps that shape for a table of today's shape, listing
    // and providers set aside.
    let providers = Providers::new("claude", BOTH);
    assert_eq!(
        fragment::render(&table, &state, &[], &providers).unwrap(),
        TODAY_GOLDEN
    );
}

/// A city for `weforge-policy apply`, with the test double as `gc`.
struct Apply {
    h: Harness,
    city: PathBuf,
    fixture: Map<String, Value>,
}

impl Apply {
    fn new() -> Self {
        let h = Harness::new();
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        fs::write(
            city.join("city.toml"),
            "[workspace]\nname = \"test\"\nprovider = \"claude\"\n",
        )
        .unwrap();
        fs::write(city.join("capacity.toml"), POLICY_TABLE).unwrap();
        Self {
            h,
            city,
            fixture: Map::new(),
        }
    }

    fn routes(&self) -> PathBuf {
        self.city.join("state").join("routes.toml")
    }

    /// Answer `gc --city <city> <args>` once more with `answer`.
    fn answer(&mut self, args: &[&str], answer: Value) {
        let mut full = vec!["--city".to_owned(), self.city.display().to_string()];
        full.extend(args.iter().map(|arg| (*arg).to_owned()));
        let key = json!(["gc", full]).to_string();
        self.fixture
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(answer);
    }

    fn config(&mut self, providers: &[&str]) {
        let providers: Map<String, Value> = providers
            .iter()
            .map(|name| ((*name).to_owned(), json!({})))
            .collect();
        let config = json!({"config": {"Providers": providers}});
        self.answer(
            &["config", "show", "--json"],
            json!({"stdout": config.to_string()}),
        );
    }

    /// The answer of `agent list`: each agent with the provider an earlier
    /// fragment set on it, which the program must not read.
    fn listing(&mut self, rows: &[(&str, &str)]) {
        let rows: Vec<Value> = rows
            .iter()
            .map(|(qualified, provider)| {
                let own = qualified
                    .rsplit_once('/')
                    .map_or(*qualified, |(_, own)| own);
                let name = own.split_once('.').map_or(own, |(_, name)| name);
                json!({"name": name, "qualified_name": qualified, "provider": provider})
            })
            .collect();
        self.answer(
            &["agent", "list", "--json"],
            json!({"stdout": json!({"agents": rows}).to_string()}),
        );
    }

    fn reload(&mut self) {
        self.answer(&["reload", "--soft"], json!({"stdout": ""}));
    }

    /// Run `weforge-policy apply`, with the fragment copied before each gc
    /// call into `snapshots/<n>.toml` (absent when the file was).
    fn run(&self) -> Output {
        let answers = self.h.root.path().join("answers.json");
        fs::write(&answers, Value::Object(self.fixture.clone()).to_string()).unwrap();
        let snapshots = self.h.root.path().join("snapshots");
        fs::create_dir_all(&snapshots).unwrap();
        let double_dir = self.h.root.path().join("double");
        fs::create_dir_all(&double_dir).unwrap();
        let double = double_dir.join("gc");
        std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_weforge-test-double"), &double).unwrap();
        support::stand_in(
            &self.h.bin.join("gc"),
            r#"#!/bin/sh
n=$(ls "$SNAPSHOTS" | wc -l)
if [ -f "$ROUTES" ]; then cp "$ROUTES" "$SNAPSHOTS/$n.toml"; else : > "$SNAPSHOTS/$n.toml"; fi
exec "$DOUBLE" "$@"
"#,
        );
        std::process::Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
            .arg("--city")
            .arg(&self.city)
            .arg("apply")
            .current_dir(&self.city)
            .env_clear()
            .envs(self.h.env())
            .env("STUB_FIXTURE", &answers)
            .env("STUB_LOG", &self.h.log)
            .env("SNAPSHOTS", &snapshots)
            .env("ROUTES", self.routes())
            .env("DOUBLE", &double)
            .output()
            .unwrap()
    }

    /// The `gc` calls made, each as the arguments after `--city <city>`.
    fn calls(&self) -> Vec<Vec<String>> {
        self.h
            .calls()
            .into_iter()
            .filter(|call| call["tool"] == "gc")
            .map(|call| {
                call["argv"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .skip(2)
                    .map(|arg| arg.as_str().unwrap().to_owned())
                    .collect()
            })
            .collect()
    }

    fn snapshot(&self, n: usize) -> toml::Table {
        let path = self
            .h
            .root
            .path()
            .join("snapshots")
            .join(format!("{n}.toml"));
        toml::from_str(&fs::read_to_string(path).unwrap()).unwrap()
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

fn call(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).to_owned()).collect()
}

#[test]
fn apply_lists_writes_the_fragment_by_rename_and_reloads_softly() {
    let mut city = Apply::new();
    city.config(&BOTH);
    // Earlier fragments leave the providers of one role mixed: the mayor on
    // Codex and the implementation worker on Claude. No entry follows them.
    city.listing(&[
        ("mayor", "codex"),
        ("weforge-method.liaison", "claude"),
        ("weforge-method.hand", "claude"),
        ("bd.dog", "claude"),
        ("alpha/gc.implementation-worker", "codex"),
        ("alpha/gc.design-author", "claude"),
    ]);
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let lines: Vec<&str> = stdout.lines().collect();
    let wrote = format!("wrote: {}", city.routes().display());
    assert!(lines.contains(&wrote.as_str()), "{stdout}");
    assert!(lines.contains(&"reloaded: soft"), "{stdout}");
    assert!(lines.contains(&"unlisted: gc.design-author"), "{stdout}");
    assert!(!stdout.contains("mended"), "{stdout}");
    assert!(
        !stdout.contains("unlisted: weforge-method.hand"),
        "{stdout}"
    );
    assert!(
        lines.iter().position(|line| *line == wrote)
            < lines.iter().position(|line| *line == "reloaded: soft"),
        "{stdout}"
    );

    let fragment: toml::Table =
        toml::from_str(&fs::read_to_string(city.routes()).unwrap()).unwrap();
    let fragment = serde_json::to_value(fragment).unwrap();
    assert_eq!(entry(&fragment, "mayor", None)["provider"], "claude");
    assert_eq!(
        entry(&fragment, "gc.implementation-worker", Some("*"))["provider"],
        "claude"
    );
    assert!(fragment["providers"].get("claude").is_some());
    assert!(!city.routes().with_extension("tmp").exists());

    assert_eq!(
        city.calls(),
        vec![
            call(&["config", "show", "--json"]),
            call(&["agent", "list", "--json"]),
            call(&["reload", "--soft"]),
        ]
    );
}

#[test]
fn apply_mends_a_fragment_that_names_an_agent_the_configuration_lacks() {
    let mut city = Apply::new();
    // An earlier fragment names an agent a pack update has since removed.
    fs::create_dir_all(city.routes().parent().unwrap()).unwrap();
    fs::write(
        city.routes(),
        "[[patches.agent]]\nrig = \"*\"\nname = \"gc.gone\"\nprovider = \"claude\"\n",
    )
    .unwrap();
    // Gas City loads the whole city for every command, so `config show` fails
    // on the stale entry as `agent list` does, while the stale fragment stands.
    city.answer(
        &["config", "show", "--json"],
        json!({
            "code": 1,
            "stderr": "applying patches: patches.agent[0]: agent \"gc.gone\" not found in merged config\n"
        }),
    );
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        stdout.contains("mended: the fragment named an agent the configuration lacks"),
        "{stdout}"
    );

    // The header alone is written, then the configuration read again and the
    // agents listed, then the whole written, in that order of calls.
    assert_eq!(
        city.calls(),
        vec![
            call(&["config", "show", "--json"]),
            call(&["config", "show", "--json"]),
            call(&["agent", "list", "--json"]),
            call(&["reload", "--soft"]),
        ]
    );
    // Before the first call the stale fragment stands; before the second and
    // the listing it holds the header alone, no provider section and no agent
    // entry; before the reload it is whole.
    assert!(city.snapshot(0).contains_key("patches"));
    for n in [1, 2] {
        let bare = city.snapshot(n);
        assert!(bare.is_empty(), "{bare:?}");
    }
    let whole = city.snapshot(3);
    let agents = whole["patches"]["agent"].as_array().unwrap();
    assert_eq!(agents.len(), AGENTS.len());
    assert!(
        agents
            .iter()
            .all(|agent| agent["name"].as_str() != Some("gc.gone"))
    );
}

#[test]
fn apply_refuses_a_role_that_matches_two_agents_of_one_scope_and_writes_nothing() {
    let mut city = Apply::new();
    city.config(&BOTH);
    // `dog` matches both `gc.dog` and `bd.dog` of one rig.
    city.listing(&[("alpha/gc.dog", "claude"), ("alpha/bd.dog", "claude")]);
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains("matches more than one agent"), "{stderr}");
    assert!(!city.routes().exists(), "{}", text(&output));
    assert_eq!(
        city.calls(),
        vec![
            call(&["config", "show", "--json"]),
            call(&["agent", "list", "--json"]),
        ]
    );
}

#[test]
fn apply_leaves_a_seeded_fragment_unchanged_when_it_refuses() {
    let mut city = Apply::new();
    fs::create_dir_all(city.routes().parent().unwrap()).unwrap();
    let seeded = "# an earlier fragment\n";
    fs::write(city.routes(), seeded).unwrap();
    city.config(&BOTH);
    city.listing(&[("alpha/gc.dog", "claude"), ("alpha/bd.dog", "claude")]);
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert_eq!(fs::read_to_string(city.routes()).unwrap(), seeded);
}

#[test]
fn apply_in_a_table_of_todays_shape_says_so_and_changes_nothing() {
    let city = Apply::new();
    fs::write(city.city.join("capacity.toml"), TODAY_TABLE).unwrap();
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(stdout.contains("the city has no policy yet"), "{stdout}");
    assert!(!city.routes().exists(), "{}", text(&output));
    assert!(city.calls().is_empty(), "{:?}", city.calls());
}

fn entries_of(fragment: &str) -> Vec<toml::Value> {
    let parsed: toml::Value = toml::from_str(fragment).expect("the fragment is TOML");
    parsed["patches"]["agent"].as_array().unwrap().clone()
}

fn position(entries: &[toml::Value], name: &str, rig: Option<&str>, model: &str) -> usize {
    entries
        .iter()
        .position(|entry| {
            entry["name"].as_str() == Some(name)
                && entry.get("rig").and_then(toml::Value::as_str) == rig
                && entry["option_defaults"]["model"].as_str() == Some(model)
        })
        .unwrap_or_else(|| panic!("no entry for {name} in {rig:?} at {model}"))
}

#[test]
fn an_assignment_and_a_proof_write_their_entries_after_the_kinds() {
    let (_dir, table) = load(POLICY_TABLE);
    let state = State {
        assignments: BTreeMap::from([
            (
                "alpha".into(),
                Assignment {
                    implement: Some("codex".into()),
                    review: Some("claude".into()),
                    part: "part-1".into(),
                    at: "2026-11-24T12:00:00Z".into(),
                    ..Assignment::default()
                },
            ),
            (
                "city".into(),
                Assignment {
                    upkeep: Some("codex".into()),
                    ..Assignment::default()
                },
            ),
        ]),
        proofs: BTreeMap::from([(
            "t1".into(),
            Proof {
                rig: "alpha".into(),
                pairs: BTreeMap::from([("review".into(), "gpt-6.1-terra".into())]),
            },
        )]),
        ..State::default()
    };
    let agents: Vec<String> = [
        "bd.dog",
        "alpha/gc.implementation-worker",
        "alpha/gc.implementation-reviewer",
    ]
    .map(str::to_owned)
    .to_vec();
    let providers = Providers::new("claude", BOTH);
    let entries = entries_of(&fragment::render(&table, &state, &agents, &providers).unwrap());

    // The kinds' entries come first, at the tier's model on the city's provider.
    let base = position(
        &entries,
        "gc.implementation-worker",
        Some("*"),
        "claude-sonnet-5-5",
    );
    // A rig's assignment follows them: implement on Codex, review on Claude,
    // each at the kind's tier.
    let implement = position(
        &entries,
        "gc.implementation-worker",
        Some("alpha"),
        "gpt-6.1-terra",
    );
    let review = position(
        &entries,
        "gc.implementation-reviewer",
        Some("alpha"),
        "claude-sonnet-5-5",
    );
    assert!(base < implement);
    assert_eq!(entries[implement]["provider"].as_str(), Some("codex"));
    assert_eq!(
        entries[implement]["option_defaults"]["effort"].as_str(),
        Some("high")
    );
    // The city's assignment is upkeep's, in the city's own form.
    let dog_base = position(&entries, "bd.dog", None, "claude-sonnet-5-5");
    let dog = position(&entries, "bd.dog", None, "gpt-6.1-terra");
    assert!(dog_base < dog);
    // A proof's entries follow every assignment's, in its rig alone.
    let proof = position(
        &entries,
        "gc.implementation-reviewer",
        Some("alpha"),
        "gpt-6.1-terra",
    );
    assert!(implement < proof && review < proof && dog < proof);
    assert!(!entries.iter().any(|entry| entry["name"].as_str()
        == Some("gc.implementation-worker")
        && entry["option_defaults"]["model"].as_str() == Some("gpt-6.1-terra")
        && entry.get("rig").and_then(toml::Value::as_str) != Some("alpha")));
}

#[test]
fn an_assignments_move_takes_its_kinds_entry_a_tier_up_or_down() {
    let (_dir, table) = load(POLICY_TABLE);
    let state = State {
        assignments: BTreeMap::from([(
            "alpha".into(),
            Assignment {
                implement: Some("claude".into()),
                review: Some("codex".into()),
                moves: BTreeMap::from([
                    ("implement".into(), Move::Up),
                    ("review".into(), Move::Down),
                ]),
                ..Assignment::default()
            },
        )]),
        ..State::default()
    };
    let agents: Vec<String> = [
        "alpha/gc.implementation-worker",
        "alpha/gc.implementation-reviewer",
    ]
    .map(str::to_owned)
    .to_vec();
    let providers = Providers::new("claude", BOTH);
    let entries = entries_of(&fragment::render(&table, &state, &agents, &providers).unwrap());

    // The middleweight kinds' entries, moved: Opus above Sonnet, Luna below Terra.
    position(
        &entries,
        "gc.implementation-worker",
        Some("alpha"),
        "claude-opus-5-5",
    );
    position(
        &entries,
        "gc.implementation-reviewer",
        Some("alpha"),
        "gpt-6-luna",
    );
}

#[test]
fn an_assignment_to_a_provider_the_configuration_lacks_writes_no_entry() {
    let (_dir, table) = load(POLICY_TABLE);
    let state = State {
        assignments: BTreeMap::from([(
            "alpha".into(),
            Assignment {
                implement: Some("codex".into()),
                ..Assignment::default()
            },
        )]),
        ..State::default()
    };
    let agents = vec!["alpha/gc.implementation-worker".to_owned()];
    let providers = Providers::new("claude", ["claude"]);
    let entries = entries_of(&fragment::render(&table, &state, &agents, &providers).unwrap());
    assert_eq!(entries.len(), 1, "the kinds' entry alone");
}

#[test]
fn an_assignment_and_a_proof_name_only_the_agents_of_their_own_rig() {
    let (_dir, table) = load(POLICY_TABLE);
    let state = State {
        assignments: BTreeMap::from([(
            "alpha".into(),
            Assignment {
                implement: Some("codex".into()),
                review: Some("codex".into()),
                ..Assignment::default()
            },
        )]),
        proofs: BTreeMap::from([(
            "t1".into(),
            Proof {
                rig: "alpha".into(),
                pairs: BTreeMap::from([("review".into(), "gpt-6.1-terra".into())]),
            },
        )]),
        ..State::default()
    };
    // Each rig lists an agent the other lacks.
    let agents: Vec<String> = [
        "alpha/superpowers.implementer",
        "beta/gc.implementation-worker",
        "beta/gc.implementation-reviewer",
    ]
    .map(str::to_owned)
    .to_vec();
    let providers = Providers::new("claude", BOTH);
    let entries = entries_of(&fragment::render(&table, &state, &agents, &providers).unwrap());
    let in_rig = |rig: &str, name: &str| {
        entries.iter().any(|entry| {
            entry["name"].as_str() == Some(name)
                && entry.get("rig").and_then(toml::Value::as_str) == Some(rig)
        })
    };
    // Alpha's assignment reaches alpha's implementer and nothing of beta's.
    assert!(in_rig("alpha", "superpowers.implementer"));
    assert!(!in_rig("alpha", "gc.implementation-worker"));
    assert!(!in_rig("alpha", "gc.implementation-reviewer"));
    // Beta has no assignment or proof, so no entry of its own.
    assert!(
        !entries
            .iter()
            .any(|entry| entry.get("rig").and_then(toml::Value::as_str) == Some("beta"))
    );
}

/// What the snapshot records for `name`: its provider, model and effort.
fn held(applied: &[Value], name: &str) -> (String, String, String) {
    let line = applied
        .iter()
        .find(|line| line["agent"] == name)
        .unwrap_or_else(|| panic!("no snapshot of {name}: {applied:?}"));
    let text = |key: &str| line[key].as_str().expect("text").to_owned();
    (text("provider"), text("model"), text("effort"))
}

#[test]
fn the_snapshot_records_each_agents_model_after_the_assignment_and_the_proof() {
    let (_dir, table) = load(POLICY_TABLE);
    let state = State {
        assignments: BTreeMap::from([
            (
                "alpha".into(),
                Assignment {
                    implement: Some("codex".into()),
                    review: Some("claude".into()),
                    moves: BTreeMap::from([("review".into(), Move::Up)]),
                    ..Assignment::default()
                },
            ),
            (
                "city".into(),
                Assignment {
                    upkeep: Some("codex".into()),
                    ..Assignment::default()
                },
            ),
        ]),
        proofs: BTreeMap::from([(
            "t1".into(),
            Proof {
                rig: "beta".into(),
                pairs: BTreeMap::from([("implement".into(), "gpt-6.1-terra".into())]),
            },
        )]),
        ..State::default()
    };
    let agents: Vec<String> = [
        "mayor",
        "bd.dog",
        "weforge-method.hand",
        "alpha/gc.implementation-worker",
        "alpha/gc.implementation-reviewer",
        "beta/gc.implementation-worker",
        "gamma/gc.implementation-worker",
        "alpha/gc.design-author",
    ]
    .map(str::to_owned)
    .to_vec();
    let providers = Providers::new("claude", BOTH);
    let applied = fragment::applied(&table, &state, &agents, &providers).unwrap();
    let is = |provider: &str, model: &str, effort: &str| {
        (provider.to_owned(), model.to_owned(), effort.to_owned())
    };
    // One line for each agent of the listing, by its qualified name.
    assert_eq!(applied.len(), agents.len(), "{applied:?}");
    // The kind's tier where nothing stands over it.
    assert_eq!(
        held(&applied, "mayor"),
        is("claude", "claude-opus-5-5", "high")
    );
    assert_eq!(
        held(&applied, "gamma/gc.implementation-worker"),
        is("claude", "claude-sonnet-5-5", "high")
    );
    // A rig's assignment, its move included, stands over the kind's tier in
    // that rig alone; the city's assignment over the city's agent.
    assert_eq!(
        held(&applied, "alpha/gc.implementation-worker"),
        is("codex", "gpt-6.1-terra", "high")
    );
    assert_eq!(
        held(&applied, "alpha/gc.implementation-reviewer"),
        is("claude", "claude-opus-5-5", "high")
    );
    assert_eq!(
        held(&applied, "bd.dog"),
        is("codex", "gpt-6.1-terra", "high")
    );
    // A proof stands over the kind's tier, in its rig.
    assert_eq!(
        held(&applied, "beta/gc.implementation-worker"),
        is("codex", "gpt-6.1-terra", "high")
    );
    // An agent no kind lists is at the research tier.
    assert_eq!(
        held(&applied, "alpha/gc.design-author"),
        is("claude", "claude-sonnet-5-5", "high")
    );
}

#[test]
fn a_proof_stands_over_an_assignment_in_the_snapshot_as_in_the_fragment() {
    let (_dir, table) = load(POLICY_TABLE);
    let state = State {
        assignments: BTreeMap::from([(
            "alpha".into(),
            Assignment {
                implement: Some("claude".into()),
                review: Some("claude".into()),
                ..Assignment::default()
            },
        )]),
        proofs: BTreeMap::from([(
            "t1".into(),
            Proof {
                rig: "alpha".into(),
                pairs: BTreeMap::from([("implement".into(), "gpt-6.1-terra".into())]),
            },
        )]),
        ..State::default()
    };
    let agents = vec!["alpha/gc.implementation-worker".to_owned()];
    let providers = Providers::new("claude", BOTH);
    let applied = fragment::applied(&table, &state, &agents, &providers).unwrap();
    assert_eq!(
        held(&applied, "alpha/gc.implementation-worker"),
        ("codex".into(), "gpt-6.1-terra".into(), "high".into())
    );
}

#[test]
fn a_table_of_todays_shape_has_no_snapshot() {
    let (_dir, table) = load(TODAY_TABLE);
    let providers = Providers::new("claude", BOTH);
    let agents = vec!["mayor".to_owned()];
    assert!(
        fragment::applied(&table, &State::default(), &agents, &providers)
            .unwrap()
            .is_empty()
    );
}

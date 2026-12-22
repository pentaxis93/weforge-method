//! model-policy: the fragment for every agent, and `policy apply`.
//!
//! The fragment is parsed as TOML and its values asserted, not its text. It is
//! written by `weforge-policy apply` against the test double standing in for
//! `gc`. A table of today's shape renders what `routes::render` rendered before
//! the change, held by a golden file (`tests/fixtures/capacity/routes-today.toml`).

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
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

/// An earlier fragment naming an agent a pack update has since removed.
const STALE: &str = "[[patches.agent]]\nrig = \"*\"\nname = \"gc.gone\"\nprovider = \"claude\"\n";

/// What gc answers every command that loads a city whose fragment names an
/// agent the configuration lacks.
fn lacks() -> Value {
    json!({
        "code": 1,
        "stderr": "applying patches: patches.agent[0]: agent \"gc.gone\" not found in merged config\n"
    })
}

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

/// Gas City applies a patch of `mayor` to the pack's `weforge-method.mayor`
/// alone, so a city that keeps a Mayor of its own is reached by every rig's
/// form, and the pack's by its own later entry.
#[test]
fn a_city_agent_that_shares_a_pack_agent_s_name_is_patched_in_every_rig() {
    let fragment = render(
        POLICY_TABLE,
        &["mayor", "weforge-method.mayor", "bd.dog"],
        &BOTH,
    );
    let entries = fragment["patches"]["agent"].as_array().unwrap();
    let rows: Vec<(&str, Option<&str>)> = entries
        .iter()
        .map(|row| (row["name"].as_str().unwrap(), row["rig"].as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            ("bd.dog", None),
            ("mayor", Some("*")),
            ("weforge-method.mayor", None),
        ]
    );
    let alone = render(POLICY_TABLE, &["weforge-method.mayor", "mayor.dog"], &BOTH);
    let entries = alone["patches"]["agent"].as_array().unwrap();
    assert!(
        entries.iter().all(|row| row.get("rig").is_none()),
        "{alone}"
    );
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
        r#"agents.default_subagent_model="gpt-6.1-terra""#,
        r#"agents.default_subagent_reasoning_effort="high""#,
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
fn the_fragment_declares_each_provider_of_the_table_with_its_base_whatever_the_configuration_has() {
    // Gas City keeps a provider that `city.toml` declares over the fragment's
    // and drops the fragment's `option_defaults`, so the fragment declares the
    // providers itself, whether or not the configuration had them before.
    let fragment = render(POLICY_TABLE, &AGENTS, &["claude"]);
    for (name, base, model) in [
        ("claude", "builtin:claude", "claude-sonnet-5-5"),
        ("codex", "builtin:codex", "gpt-6.1-terra"),
    ] {
        let section = &fragment["providers"][name];
        assert_eq!(section["base"], base, "{fragment}");
        assert_eq!(
            section["option_defaults"],
            json!({"model": model, "effort": "high"}),
            "{fragment}"
        );
    }
    let patches = fragment["patches"]["providers"].as_array().unwrap();
    assert!(patches.iter().any(|patch| patch["name"] == "codex"));
}

#[test]
fn a_table_with_one_provider_declares_that_provider_alone() {
    let claude_only: String = POLICY_TABLE
        .lines()
        .filter(|line| !line.starts_with("codex = ") && !line.contains("codex-session-files"))
        .filter(|line| *line != "[providers.codex]")
        .map(|line| format!("{line}\n"))
        .collect();
    let fragment = render(&claude_only, &AGENTS, &BOTH);
    assert!(fragment["providers"].get("claude").is_some(), "{fragment}");
    assert!(fragment["providers"].get("codex").is_none(), "{fragment}");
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
    /// The path the program is given for the city, which may pass through a
    /// link; gc is called with it.
    given: PathBuf,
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
            given: city.clone(),
            city,
            fixture: Map::new(),
        }
    }

    fn routes(&self) -> PathBuf {
        self.city.join("state").join("routes.toml")
    }

    /// Give the city a stale fragment, which `city.toml` includes.
    fn stale(&self) {
        fs::create_dir_all(self.routes().parent().unwrap()).unwrap();
        fs::write(self.routes(), STALE).unwrap();
        fs::write(
            self.city.join("city.toml"),
            "include = [\"state/routes.toml\"]\n\n[workspace]\nname = \"test\"\nprovider = \"claude\"\n",
        )
        .unwrap();
    }

    /// The shadow city a mend reads beside the city: a directory named for
    /// it, next to it.
    fn shadow(&self) -> PathBuf {
        fs::canonicalize(&self.city)
            .unwrap()
            .parent()
            .unwrap()
            .join(".city.policy-mend")
    }

    /// Answer `gc --city <city> <args>` once more with `answer`.
    fn answer(&mut self, args: &[&str], answer: Value) {
        let city = self.given.clone();
        self.answer_at(&city, args, answer);
    }

    /// Answer `gc --city <place> <args>` once more with `answer`.
    fn answer_at(&mut self, place: &Path, args: &[&str], answer: Value) {
        let mut full = vec!["--city".to_owned(), place.display().to_string()];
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
        let city = self.city.clone();
        self.config_at(&city, providers);
    }

    fn config_at(&mut self, place: &Path, providers: &[&str]) {
        let providers: Map<String, Value> = providers
            .iter()
            .map(|name| ((*name).to_owned(), json!({})))
            .collect();
        let config = json!({"config": {"Providers": providers}});
        self.answer_at(
            place,
            &["config", "show", "--json"],
            json!({"stdout": config.to_string()}),
        );
    }

    /// The answer of `agent list`: each agent with the provider an earlier
    /// fragment set on it, which the program must not read.
    fn listing(&mut self, rows: &[(&str, &str)]) {
        let city = self.city.clone();
        self.listing_at(&city, rows);
    }

    fn listing_at(&mut self, place: &Path, rows: &[(&str, &str)]) {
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
        self.answer_at(
            place,
            &["agent", "list", "--json"],
            json!({"stdout": json!({"agents": rows}).to_string()}),
        );
    }

    /// Answer the reading of the configuration once the fragment is written,
    /// as Gas City resolves it where nothing replaces the fragment's
    /// providers: each with the floor the fragment gives it, and the soft
    /// reload. An answer a test gave before this one is taken first.
    fn reload(&mut self) {
        self.answer(
            &["config", "show", "--json"],
            json!({"stdout": self.loaded().to_string()}),
        );
        self.answer(
            &["reload", "--soft", "--timeout", "5m"],
            json!({"stdout": ""}),
        );
    }

    /// The configuration of a city whose providers have the floor of the
    /// fragment the table renders.
    fn loaded(&self) -> Value {
        let table = table::load(&self.city).expect("the table loads");
        let text = fragment::render(
            &table,
            &State::default(),
            &[],
            &Providers::new("claude", BOTH),
        )
        .unwrap();
        let fragment: toml::Table = toml::from_str(&text).unwrap();
        let providers: Map<String, Value> = fragment
            .get("providers")
            .and_then(toml::Value::as_table)
            .into_iter()
            .flatten()
            .map(|(name, section)| {
                let floor = serde_json::to_value(&section["option_defaults"]).unwrap();
                (name.clone(), json!({ "OptionDefaults": floor }))
            })
            .collect();
        json!({"config": {"Providers": providers}})
    }

    /// Run `weforge-policy apply`, with the fragment copied before each gc
    /// call into `snapshots/<n>.toml` (absent when the file was), and the
    /// shadow city, where one stands then, into `shadows/<n>`, its links
    /// kept as links.
    fn run(&self) -> Output {
        let answers = self.h.root.path().join("answers.json");
        fs::write(&answers, Value::Object(self.fixture.clone()).to_string()).unwrap();
        let snapshots = self.h.root.path().join("snapshots");
        fs::create_dir_all(&snapshots).unwrap();
        let shadows = self.h.root.path().join("shadows");
        fs::create_dir_all(&shadows).unwrap();
        let double_dir = self.h.root.path().join("double");
        fs::create_dir_all(&double_dir).unwrap();
        let double = double_dir.join("gc");
        std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_weforge-test-double"), &double).unwrap();
        support::stand_in(
            &self.h.bin.join("gc"),
            r#"#!/bin/sh
n=$(ls "$SNAPSHOTS" | wc -l)
if [ -f "$ROUTES" ]; then cp "$ROUTES" "$SNAPSHOTS/$n.toml"; else : > "$SNAPSHOTS/$n.toml"; fi
if [ -d "$SHADOW" ]; then cp -RP "$SHADOW" "$SHADOWS/$n"; fi
exec "$DOUBLE" "$@"
"#,
        );
        std::process::Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
            .arg("--city")
            .arg(&self.given)
            .arg("apply")
            .current_dir(&self.city)
            .env_clear()
            .envs(self.h.env())
            .env("STUB_FIXTURE", &answers)
            .env("STUB_LOG", &self.h.log)
            .env("SNAPSHOTS", &snapshots)
            .env("ROUTES", self.routes())
            .env("SHADOW", self.shadow())
            .env("SHADOWS", &shadows)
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

    /// The `gc` calls made, each as where it was made, `city` or `shadow`,
    /// and the arguments after `--city <place>`.
    fn placed_calls(&self) -> Vec<(String, Vec<String>)> {
        let city = self.given.display().to_string();
        let shadow = self.shadow().display().to_string();
        self.h
            .calls()
            .into_iter()
            .filter(|call| call["tool"] == "gc")
            .map(|call| {
                let argv: Vec<String> = call["argv"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|arg| arg.as_str().unwrap().to_owned())
                    .collect();
                let place = match argv.get(1) {
                    Some(place) if *place == city => "city",
                    Some(place) if *place == shadow => "shadow",
                    other => panic!("a gc call at {other:?}"),
                };
                (place.to_owned(), argv[2..].to_vec())
            })
            .collect()
    }

    /// The fragment as it stood before the `n`th gc call, as text.
    fn snapshot_text(&self, n: usize) -> String {
        fs::read_to_string(
            self.h
                .root
                .path()
                .join("snapshots")
                .join(format!("{n}.toml")),
        )
        .unwrap()
    }

    /// The shadow city as it stood before the `n`th gc call.
    fn shadow_at(&self, n: usize) -> PathBuf {
        self.h.root.path().join("shadows").join(n.to_string())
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

    // The configuration is read again once the fragment is written, for the
    // providers' floor, and the reload follows.
    assert_eq!(
        city.calls(),
        vec![
            call(&["config", "show", "--json"]),
            call(&["agent", "list", "--json"]),
            call(&["config", "show", "--json"]),
            call(&["reload", "--soft", "--timeout", "5m"]),
        ]
    );
}

/// A city made from the template includes `routes.toml` at its root, which
/// `gc init --from` copies, so apply writes that file and no other.
#[test]
fn apply_writes_the_file_city_toml_includes() {
    let mut city = Apply::new();
    fs::write(
        city.city.join("city.toml"),
        "include = [\"routes.toml\"]\n\n[workspace]\nname = \"test\"\nprovider = \"claude\"\n",
    )
    .unwrap();
    let rooted = city.city.join("routes.toml");
    fs::write(&rooted, "# the starting file\n").unwrap();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let wrote = format!("wrote: {}", rooted.display());
    assert!(stdout.lines().any(|line| line == wrote), "{stdout}");
    let fragment = fs::read_to_string(&rooted).unwrap();
    assert!(fragment.contains("[[patches.agent]]"), "{fragment}");
    assert!(!city.routes().exists());
}

#[test]
fn apply_mends_a_fragment_that_names_an_agent_the_configuration_lacks() {
    let mut city = Apply::new();
    city.stale();
    // Gas City loads the whole city for every command, so `config show` fails
    // on the stale entry as `agent list` does, while the stale fragment stands.
    city.answer(&["config", "show", "--json"], lacks());
    let shadow = city.shadow();
    city.config_at(&shadow, &BOTH);
    city.listing_at(&shadow, &AGENTS.map(|agent| (agent, "claude")));
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        stdout.contains("mended: the fragment named an agent the configuration lacks"),
        "{stdout}"
    );

    // The configuration and the agents are read from the shadow city, then
    // the whole written and the city's configuration read, in that order.
    let place = |place: &str, args: &[&str]| (place.to_owned(), call(args));
    assert_eq!(
        city.placed_calls(),
        vec![
            place("city", &["config", "show", "--json"]),
            place("shadow", &["config", "show", "--json"]),
            place("shadow", &["agent", "list", "--json"]),
            place("city", &["config", "show", "--json"]),
            place("city", &["reload", "--soft", "--timeout", "5m"]),
        ]
    );
    // One write, of the whole: the stale fragment stands until the shadow's
    // readings are done, so the city never loads a fragment that is not
    // whole.
    for n in [0, 1, 2] {
        assert_eq!(city.snapshot_text(n), STALE, "before call {n}");
    }
    let whole = city.snapshot(3);
    let agents = whole["patches"]["agent"].as_array().unwrap();
    assert_eq!(agents.len(), AGENTS.len());
    assert!(
        agents
            .iter()
            .all(|agent| agent["name"].as_str() != Some("gc.gone"))
    );

    // The shadow holds `city.toml` with the fragment's include pointed at the
    // provider sections alone, and links every other entry of the city.
    for n in [1, 2] {
        let copy = city.shadow_at(n);
        let toml: toml::Table =
            toml::from_str(&fs::read_to_string(copy.join("city.toml")).unwrap()).unwrap();
        let include = shadow.join("policy-mend-routes.toml");
        assert_eq!(
            toml["include"].as_array().unwrap(),
            &vec![toml::Value::String(include.display().to_string())],
            "{toml:?}"
        );
        assert_eq!(toml["workspace"]["provider"].as_str(), Some("claude"));
        let bare: toml::Table =
            toml::from_str(&fs::read_to_string(copy.join("policy-mend-routes.toml")).unwrap())
                .unwrap();
        let providers = bare["providers"].as_table().unwrap();
        assert!(providers.contains_key("claude") && providers.contains_key("codex"));
        assert!(
            bare.get("patches")
                .and_then(|patches| patches.get("agent"))
                .is_none(),
            "{bare:?}"
        );
        for entry in ["capacity.toml", "state"] {
            assert_eq!(
                fs::read_link(copy.join(entry)).unwrap(),
                fs::canonicalize(&city.city).unwrap().join(entry),
                "{entry}"
            );
        }
    }
    // It is gone once the mend is done.
    assert!(!shadow.exists());
}

#[test]
fn a_mend_leaves_whatever_stands_at_the_shadows_name_and_writes_nothing() {
    // Even a shadow an earlier mend left, killed before it removed it, has
    // only a shape that another directory could share, so the mend removes
    // nothing there and names it.
    for left in ["killed", "someone's"] {
        let mut city = Apply::new();
        city.stale();
        let shadow = city.shadow();
        fs::create_dir(&shadow).unwrap();
        std::os::unix::fs::symlink(&city.city, shadow.join("linked")).unwrap();
        fs::write(shadow.join("city.toml"), "# left behind\n").unwrap();
        fs::write(shadow.join("policy-mend-routes.toml"), "# left behind\n").unwrap();
        if left == "someone's" {
            fs::write(shadow.join("notes.txt"), "someone's\n").unwrap();
        }
        city.answer(&["config", "show", "--json"], lacks());
        let output = city.run();
        assert_eq!(output.status.code(), Some(1), "{left}: {}", text(&output));
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(stderr.contains(&shadow.display().to_string()), "{stderr}");
        assert!(stderr.contains("the fragment is not written"), "{stderr}");
        assert_eq!(
            fs::read_to_string(shadow.join("city.toml")).unwrap(),
            "# left behind\n"
        );
        assert!(fs::symlink_metadata(shadow.join("linked")).is_ok());
        assert_eq!(fs::read_to_string(city.routes()).unwrap(), STALE);
        assert_eq!(city.calls(), vec![call(&["config", "show", "--json"])]);
    }
}

#[test]
fn a_mend_points_every_include_of_the_fragment_at_the_provider_sections() {
    let mut city = Apply::new();
    city.stale();
    let routes = city.routes().display().to_string();
    fs::write(
        city.city.join("city.toml"),
        format!(
            "include = [\"state/routes.toml\", \"{routes}\"]\n\n[workspace]\nname = \"test\"\nprovider = \"claude\"\n"
        ),
    )
    .unwrap();
    city.answer(&["config", "show", "--json"], lacks());
    let shadow = city.shadow();
    city.config_at(&shadow, &BOTH);
    city.listing_at(&shadow, &AGENTS.map(|agent| (agent, "claude")));
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let toml: toml::Table =
        toml::from_str(&fs::read_to_string(city.shadow_at(1).join("city.toml")).unwrap()).unwrap();
    let bare = toml::Value::String(shadow.join("policy-mend-routes.toml").display().to_string());
    assert_eq!(
        toml["include"].as_array().unwrap(),
        &vec![bare.clone(), bare]
    );
}

#[test]
fn a_mend_of_a_city_reached_through_a_link_stands_its_shadow_beside_the_city_itself() {
    // gc resolves the city's path through its links, so a name relative to
    // the city's parent is read from the parent of the directory itself, and
    // the shadow stands there.
    let mut city = Apply::new();
    city.stale();
    let links = city.h.root.path().join("links");
    fs::create_dir(&links).unwrap();
    let live = links.join("live");
    std::os::unix::fs::symlink(&city.city, &live).unwrap();
    city.given = live;
    city.answer(&["config", "show", "--json"], lacks());
    let shadow = city.shadow();
    city.config_at(&shadow, &BOTH);
    city.listing_at(&shadow, &AGENTS.map(|agent| (agent, "claude")));
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    assert_eq!(
        city.placed_calls()[1],
        ("shadow".to_owned(), call(&["config", "show", "--json"]))
    );
    assert!(!links.join(".live.policy-mend").exists());
    let copy = city.shadow_at(1);
    assert_eq!(
        fs::read_link(copy.join("capacity.toml")).unwrap(),
        fs::canonicalize(&city.city).unwrap().join("capacity.toml")
    );
}

#[test]
fn apply_fails_where_city_toml_declares_a_provider_the_fragment_declares() {
    let mut city = Apply::new();
    // Gas City keeps this declaration over the fragment's and drops the
    // fragment's `option_defaults`, so the floor would not reach Claude.
    fs::write(
        city.city.join("city.toml"),
        "[workspace]\nname = \"test\"\nprovider = \"claude\"\n\n[providers.claude]\nbase = \"builtin:claude\"\n",
    )
    .unwrap();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    // As Gas City resolves it: Claude without the floor, Codex with it.
    let loaded = json!({"config": {"Providers": {
        "claude": {"OptionDefaults": {}},
        "codex": {"OptionDefaults": {"model": "gpt-6.1-terra", "effort": "high"}},
    }}});
    city.answer(
        &["config", "show", "--json"],
        json!({"stdout": loaded.to_string()}),
    );
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains("[providers.claude]"), "{stderr}");
    assert!(!stderr.contains("[providers.codex]"), "{stderr}");
    // The fragment is still written whole and loaded, so every named agent
    // runs at its entry.
    let whole = city.snapshot(2);
    assert_eq!(
        whole["patches"]["agent"].as_array().unwrap().len(),
        AGENTS.len()
    );
    assert_eq!(
        city.calls().last().unwrap(),
        &call(&["reload", "--soft", "--timeout", "5m"])
    );
}

#[test]
fn apply_names_city_toml_s_provider_though_the_reload_fails() {
    let mut city = Apply::new();
    fs::write(
        city.city.join("city.toml"),
        "[workspace]\nname = \"test\"\nprovider = \"claude\"\n\n[providers.codex]\nbase = \"builtin:codex\"\n",
    )
    .unwrap();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    let loaded = json!({"config": {"Providers": {
        "claude": {"OptionDefaults": {"model": "claude-sonnet-5-5", "effort": "high"}},
        "codex": {"OptionDefaults": {}},
    }}});
    city.answer(
        &["config", "show", "--json"],
        json!({"stdout": loaded.to_string()}),
    );
    city.answer(
        &["reload", "--soft", "--timeout", "5m"],
        json!({"code": 1, "stderr": "another reload is already in progress\n"}),
    );
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains("[providers.codex]"), "{stderr}");
}

#[test]
fn apply_fails_where_a_file_included_before_the_fragment_declares_a_provider() {
    // Gas City merges the files in their order, so a declaration in a file
    // included before the fragment is the one the fragment's is merged into,
    // and the fragment's `option_defaults` are dropped as for `city.toml`'s.
    for (order, code) in [("before", 1), ("after", 0)] {
        let mut city = Apply::new();
        let routes = city.routes().display().to_string();
        fs::write(
            city.city.join("other.toml"),
            "[providers.claude]\nready_delay_ms = 0\n",
        )
        .unwrap();
        let include = match order {
            "before" => format!("[\"other.toml\", \"{routes}\"]"),
            _ => format!("[\"{routes}\", \"other.toml\"]"),
        };
        fs::write(
            city.city.join("city.toml"),
            format!("include = {include}\n\n[workspace]\nname = \"test\"\nprovider = \"claude\"\n"),
        )
        .unwrap();
        city.config(&BOTH);
        city.listing(&AGENTS.map(|agent| (agent, "claude")));
        if order == "before" {
            // As Gas City resolves it: Claude's floor dropped.
            let loaded = json!({"config": {"Providers": {
                "claude": {"OptionDefaults": {}},
                "codex": {"OptionDefaults": {"model": "gpt-6.1-terra", "effort": "high"}},
            }}});
            city.answer(
                &["config", "show", "--json"],
                json!({"stdout": loaded.to_string()}),
            );
        }
        city.reload();
        let output = city.run();
        assert_eq!(
            output.status.code(),
            Some(code),
            "{order}: {}",
            text(&output)
        );
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(
            stderr.contains("other.toml"),
            code == 1,
            "{order}: {stderr}"
        );
    }
}

#[test]
fn apply_refuses_a_table_that_would_leave_a_provider_patch_without_its_provider() {
    // The table names Claude alone, so the fragment would no longer declare
    // Codex, and `city.toml`'s patch of Codex would stop the city loading.
    let mut city = Apply::new();
    let claude_only: String = POLICY_TABLE
        .lines()
        .filter(|line| !line.starts_with("codex = ") && !line.contains("codex-session-files"))
        .filter(|line| *line != "[providers.codex]")
        .map(|line| format!("{line}\n"))
        .collect();
    fs::write(city.city.join("capacity.toml"), &claude_only).unwrap();
    fs::write(
        city.city.join("city.toml"),
        "[workspace]\nname = \"test\"\nprovider = \"claude\"\n\n[[patches.providers]]\nname = \"codex\"\nready_delay_ms = 0\n",
    )
    .unwrap();
    fs::create_dir_all(city.routes().parent().unwrap()).unwrap();
    fs::write(city.routes(), "# an earlier fragment\n").unwrap();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains("codex"), "{stderr}");
    assert_eq!(
        fs::read_to_string(city.routes()).unwrap(),
        "# an earlier fragment\n"
    );
    assert!(city.calls().is_empty(), "{:?}", city.calls());

    // Gas City gathers the patches of every included file, so a patch of
    // Codex in another included file is refused the same way.
    let mut city = Apply::new();
    fs::write(city.city.join("capacity.toml"), &claude_only).unwrap();
    fs::write(
        city.city.join("overrides.toml"),
        "[[patches.providers]]\nname = \"codex\"\nready_delay_ms = 0\n",
    )
    .unwrap();
    fs::write(
        city.city.join("city.toml"),
        "include = [\"overrides.toml\"]\n\n[workspace]\nname = \"test\"\nprovider = \"claude\"\n",
    )
    .unwrap();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(city.calls().is_empty(), "{:?}", city.calls());
}

#[test]
fn apply_fails_where_the_loaded_configuration_lacks_the_floor() {
    // Whatever replaced it, a `_replace` provider patch or a remote include
    // among them, the configuration Gas City resolves once the fragment is
    // written is what an unnamed agent starts on.
    for (claude, code) in [
        (json!({"model": "claude-sonnet-5-5", "effort": "high"}), 0),
        (json!({}), 1),
    ] {
        let mut city = Apply::new();
        city.config(&BOTH);
        city.listing(&AGENTS.map(|agent| (agent, "claude")));
        let loaded = json!({"config": {"Providers": {
            "claude": {"OptionDefaults": claude},
            "codex": {"OptionDefaults": {"model": "gpt-6.1-terra", "effort": "high"}},
        }}});
        city.answer(
            &["config", "show", "--json"],
            json!({"stdout": loaded.to_string()}),
        );
        city.reload();
        let output = city.run();
        assert_eq!(output.status.code(), Some(code), "{}", text(&output));
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(stderr.contains("provider claude"), code == 1, "{stderr}");
        assert!(!stderr.contains("provider codex"), "{stderr}");
    }
}

#[test]
fn apply_restores_the_fragment_the_city_last_loaded_where_the_written_one_does_not_load() {
    // A patch the program cannot read, a remote include's among them, can
    // name a provider the new fragment no longer declares.
    let mut city = Apply::new();
    fs::create_dir_all(city.routes().parent().unwrap()).unwrap();
    fs::write(city.routes(), "# the fragment the city loads\n").unwrap();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    city.answer(
        &["config", "show", "--json"],
        json!({"code": 1, "stderr": "applying patches: provider \"codex\" not found\n"}),
    );
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert_eq!(
        fs::read_to_string(city.routes()).unwrap(),
        "# the fragment the city loads\n"
    );
    assert!(
        !city
            .calls()
            .contains(&call(&["reload", "--soft", "--timeout", "5m"])),
        "{:?}",
        city.calls()
    );
}

#[test]
fn apply_restores_the_fragment_and_reloads_nothing_where_an_agent_could_not_start() {
    // A patch of the city's own gives an agent Codex and the fragment, merged
    // after it, gives that agent a Claude model: Codex cannot run it.
    let mut city = Apply::new();
    fs::create_dir_all(city.routes().parent().unwrap()).unwrap();
    fs::write(city.routes(), "# the fragment the city loads\n").unwrap();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    let mut loaded = city.loaded();
    loaded["config"]["Workspace"] = json!({"Provider": "claude"});
    loaded["config"]["Agents"] = json!([
        {"Dir": "", "Name": "hand", "Provider": "codex",
         "OptionDefaults": {"model": "claude-sonnet-5-5", "effort": "high"}},
        {"Dir": "", "Name": "mayor", "Provider": "claude",
         "OptionDefaults": {"model": "claude-opus-5-5", "effort": "high"}},
    ]);
    city.answer(
        &["config", "show", "--json"],
        json!({"stdout": loaded.to_string()}),
    );
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("hand would start provider codex (codex) on model claude-sonnet-5-5"),
        "{stderr}"
    );
    assert!(!stderr.contains("mayor"), "{stderr}");
    assert_eq!(
        fs::read_to_string(city.routes()).unwrap(),
        "# the fragment the city loads\n"
    );
    assert!(
        !city
            .calls()
            .contains(&call(&["reload", "--soft", "--timeout", "5m"])),
        "{:?}",
        city.calls()
    );
}

#[test]
fn a_mend_whose_shadow_does_not_load_writes_nothing() {
    // A patch the program cannot read can name a provider the provider
    // sections no longer declare, so the city does not load with the
    // fragment's agent entries left out either.
    let mut city = Apply::new();
    city.stale();
    city.answer(&["config", "show", "--json"], lacks());
    let shadow = city.shadow();
    city.answer_at(
        &shadow,
        &["config", "show", "--json"],
        json!({"code": 1, "stderr": "applying patches: provider \"codex\" not found\n"}),
    );
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains("the fragment is not written"), "{stderr}");
    assert_eq!(
        city.placed_calls(),
        vec![
            ("city".to_owned(), call(&["config", "show", "--json"])),
            ("shadow".to_owned(), call(&["config", "show", "--json"])),
        ]
    );
    assert_eq!(fs::read_to_string(city.routes()).unwrap(), STALE);
    assert!(!shadow.exists());
}

#[test]
fn a_mend_whose_whole_fragment_does_not_load_puts_the_stale_one_back() {
    let mut city = Apply::new();
    city.stale();
    city.answer(&["config", "show", "--json"], lacks());
    let shadow = city.shadow();
    city.config_at(&shadow, &BOTH);
    city.listing_at(&shadow, &AGENTS.map(|agent| (agent, "claude")));
    city.answer(
        &["config", "show", "--json"],
        json!({"code": 1, "stderr": "applying patches: provider \"codex\" not found\n"}),
    );
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert_eq!(fs::read_to_string(city.routes()).unwrap(), STALE);
    assert!(
        !city
            .calls()
            .contains(&call(&["reload", "--soft", "--timeout", "5m"])),
        "{:?}",
        city.calls()
    );
}

#[test]
fn a_mend_refuses_a_city_toml_that_does_not_include_the_fragment() {
    // The fragment is then not what stops the city, and a shadow without it
    // would read another city.
    let mut city = Apply::new();
    city.stale();
    fs::write(
        city.city.join("city.toml"),
        "[workspace]\nname = \"test\"\nprovider = \"claude\"\n",
    )
    .unwrap();
    city.answer(&["config", "show", "--json"], lacks());
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains("does not include"), "{stderr}");
    assert_eq!(fs::read_to_string(city.routes()).unwrap(), STALE);
    assert_eq!(city.calls(), vec![call(&["config", "show", "--json"])]);
    assert!(!city.shadow().exists());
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
fn an_assignment_to_a_provider_the_fragment_declares_writes_its_entry() {
    let (_dir, table) = load(POLICY_TABLE);
    let assigned = |provider: &str| State {
        assignments: BTreeMap::from([(
            "alpha".into(),
            Assignment {
                implement: Some(provider.into()),
                ..Assignment::default()
            },
        )]),
        ..State::default()
    };
    let agents = vec!["alpha/gc.implementation-worker".to_owned()];
    // The configuration has Claude alone, and the fragment declares Codex.
    let providers = Providers::new("claude", ["claude"]);
    let entries =
        entries_of(&fragment::render(&table, &assigned("codex"), &agents, &providers).unwrap());
    assert_eq!(entries.len(), 2, "the kinds' entry and the assignment's");
    // A provider neither the configuration has nor the fragment declares gets
    // no entry, since a patch naming an absent provider is an error.
    let entries = entries_of(
        &fragment::render(&table, &assigned("antigravity"), &agents, &providers).unwrap(),
    );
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

#[test]
fn gas_city_s_agent_for_a_provider_keeps_its_provider() {
    // Gas City adds an agent named for each provider of the configuration,
    // at the city and in every rig, so that `gc session new <rig>/codex`
    // starts Codex (internal/config/config.go, InjectImplicitAgents).
    let (_dir, table) = load(POLICY_TABLE);
    let state = State {
        proofs: BTreeMap::from([(
            "t1".into(),
            Proof {
                rig: "alpha".into(),
                pairs: BTreeMap::from([("research".into(), "claude-haiku-5-5".into())]),
            },
        )]),
        ..State::default()
    };
    let agents: Vec<String> = [
        "claude",
        "codex",
        "antigravity",
        "mayor",
        "alpha/claude",
        "alpha/codex",
        "alpha/antigravity",
        "alpha/gc.design-author",
    ]
    .map(str::to_owned)
    .to_vec();
    let providers = Providers::new("claude", ["claude", "codex", "antigravity"]);
    let text = fragment::render(&table, &state, &agents, &providers).unwrap();
    let written: toml::Table = toml::from_str(&text).expect("the fragment is TOML");
    let written = serde_json::to_value(written).unwrap();
    for rig in [None, Some("*")] {
        let codex = entry(&written, "codex", rig);
        assert_eq!(codex["provider"], "codex", "{text}");
        assert_eq!(model_and_effort(codex), ("gpt-6.1-terra", "high"));
        let claude = entry(&written, "claude", rig);
        assert_eq!(claude["provider"], "claude", "{text}");
        assert_eq!(model_and_effort(claude), ("claude-sonnet-5-5", "high"));
    }
    // The table names no model on antigravity, so its agent has no entry and
    // keeps Gas City's own, rather than being written onto Claude.
    let entries = written["patches"]["agent"].as_array().unwrap();
    assert!(
        entries.iter().all(|entry| entry["name"] != "antigravity"),
        "{text}"
    );
    // A proof of research in the rig moves the rig's unlisted agents, and
    // not the agents of a provider.
    assert!(
        entries
            .iter()
            .all(|entry| !(entry["name"] == "codex" && entry["rig"] == "alpha")),
        "{text}"
    );
    let applied = fragment::applied(&table, &state, &agents, &providers).unwrap();
    let is = |provider: &str, model: &str, effort: &str| {
        (provider.to_owned(), model.to_owned(), effort.to_owned())
    };
    assert_eq!(
        held(&applied, "alpha/codex"),
        is("codex", "gpt-6.1-terra", "high")
    );
    assert_eq!(
        held(&applied, "codex"),
        is("codex", "gpt-6.1-terra", "high")
    );
    assert_eq!(
        held(&applied, "alpha/gc.design-author"),
        is("claude", "claude-haiku-5-5", "high")
    );
    assert!(
        applied
            .iter()
            .all(|line| !line["agent"].as_str().unwrap().ends_with("antigravity")),
        "{applied:?}"
    );
}

#[test]
fn apply_says_what_an_agent_of_a_provider_the_table_names_no_model_on_runs() {
    let mut city = Apply::new();
    city.config(&["claude", "codex", "antigravity"]);
    city.listing(&[
        ("mayor", "claude"),
        ("codex", "codex"),
        ("antigravity", "antigravity"),
        ("alpha/antigravity", "antigravity"),
    ]);
    city.reload();
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(lines.contains(&"unlisted: codex"), "{stdout}");
    assert!(
        lines.contains(
            &"unlisted: antigravity keeps Gas City's defaults, as capacity.toml gives antigravity no launch route and no model at the research tier"
        ),
        "{stdout}"
    );
}

/// The `applied` lines of the resolver's file of an `Apply` city.
fn applied_lines(city: &Apply) -> Vec<Value> {
    fs::read_to_string(city.city.join("state/policy.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["door"] == "applied")
        .collect()
}

#[test]
fn apply_asks_again_for_a_reload_another_holds_back_and_then_records_it_applied() {
    // Gas City's watch ignores the fragment, under the city's `.gc`, so only
    // a reload loads it: one that another reload holds back is asked for
    // again until it is taken, waited for as long as gc waits, and the line
    // the audit holds sessions to comes after.
    let refused = json!({"code": 1, "stderr": "Reload request could not be accepted because another reload is already in progress.\n"});
    let mut city = Apply::new();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    let loaded = city.loaded();
    city.answer(
        &["config", "show", "--json"],
        json!({"stdout": loaded.to_string()}),
    );
    let reload = ["reload", "--soft", "--timeout", "5m"];
    city.answer(&reload, refused.clone());
    city.answer(&reload, refused);
    // A soft reload answers at the end of the controller's tick, which can
    // take longer than gc's other calls are given.
    city.answer(&reload, json!({"stdout": "", "sleep_secs": 40}));
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(
        lines.iter().position(|line| *line == "reloaded: soft")
            < lines.iter().position(|line| *line == "recorded: applied"),
        "{stdout}"
    );
    assert!(lines.contains(&"recorded: applied"), "{stdout}");
    assert!(stderr.contains("another reload is in progress"), "{stderr}");
    let reloads = city.calls().iter().filter(|call| **call == reload).count();
    assert_eq!(reloads, 3, "{:?}", city.calls());
    let applied = applied_lines(&city);
    assert_eq!(applied.len(), 1, "{applied:?}");
    assert_eq!(applied[0]["agents"].as_array().unwrap().len(), AGENTS.len());
}

#[test]
fn apply_records_a_fragment_no_reload_loaded_and_fails() {
    // `gc session new` reads the written fragment at once, so the line is
    // written whatever the reload does, saying that no reload was answered.
    let mut city = Apply::new();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    let loaded = city.loaded();
    city.answer(
        &["config", "show", "--json"],
        json!({"stdout": loaded.to_string()}),
    );
    city.answer(
        &["reload", "--soft", "--timeout", "5m"],
        json!({"code": 1, "stderr": "gc: the city is not running\n"}),
    );
    let output = city.run();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains("no reload loaded it"), "{stderr}");
    let applied = applied_lines(&city);
    assert_eq!(applied.len(), 1, "{applied:?}");
    assert_eq!(applied[0]["loaded"], false, "{applied:?}");
    assert_eq!(
        city.calls()
            .iter()
            .filter(|call| call[0] == "reload")
            .count(),
        1
    );
}

#[test]
fn apply_asks_again_where_gc_s_own_wait_for_the_reload_ends() {
    // gc's wait ended and the reload goes on in the controller, so the next
    // ask is held back until it is done, then taken.
    let mut city = Apply::new();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    let loaded = city.loaded();
    city.answer(
        &["config", "show", "--json"],
        json!({"stdout": loaded.to_string()}),
    );
    let reload = ["reload", "--soft", "--timeout", "5m"];
    city.answer(
        &reload,
        json!({"code": 1, "stderr": "Reload did not finish before timeout; it may still complete later.\n"}),
    );
    city.answer(
        &reload,
        json!({"code": 1, "stderr": "Reload request could not be accepted because another reload is already in progress.\n"}),
    );
    city.answer(&reload, json!({"stdout": ""}));
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("did not finish within gc's wait"),
        "{stderr}"
    );
    let applied = applied_lines(&city);
    assert_eq!(applied.len(), 1, "{applied:?}");
    // The line holds when the fragment was written and when the reload was
    // answered, the controller's load falling between them.
    let written = applied[0]["written"].as_str().expect("written");
    let at = applied[0]["at"].as_str().expect("at");
    assert!(written <= at, "{applied:?}");
    assert_eq!(applied[0]["loaded"], true, "{applied:?}");
}

#[test]
fn apply_opens_no_window_where_the_fragment_s_text_did_not_change() {
    let mut city = Apply::new();
    city.config(&BOTH);
    city.listing(&AGENTS.map(|agent| (agent, "claude")));
    city.reload();
    // The fragment `apply` would write is already there.
    let table = table::load(&city.city).expect("the table loads");
    let agents: Vec<String> = AGENTS.map(str::to_owned).to_vec();
    let present = fragment::render(
        &table,
        &State::default(),
        &agents,
        &Providers::new("claude", BOTH),
    )
    .unwrap();
    fs::create_dir_all(city.routes().parent().unwrap()).unwrap();
    fs::write(city.routes(), &present).unwrap();
    let output = city.run();
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let applied = applied_lines(&city);
    assert_eq!(applied.len(), 1, "{applied:?}");
    assert!(applied[0].get("written").is_none(), "{applied:?}");
    assert_eq!(applied[0]["loaded"], true, "{applied:?}");
}

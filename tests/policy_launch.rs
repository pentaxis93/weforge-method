//! model-policy: what a session starts on before a kind gives it a model.
//!
//! A table's `[launch]` gives each provider its launch default, the provider
//! an agent no kind lists starts on, and agents whose launch route differs,
//! apart from the research tier, which stays every provider's floor for the
//! agents a session starts. The fragment is parsed as TOML and its values
//! asserted, not its text.

use std::collections::BTreeMap;
use std::fs;

use serde_json::Value;
use weforge_method::capacity::routes::{Proof, State};
use weforge_method::capacity::table::{self, Table};
use weforge_method::policy::fragment::{self, Providers};

/// A policy table with three providers, its kinds tied as a city's
/// are, and no `[launch]`: the caller appends one.
const TABLE: &str = r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"
[providers.antigravity]
reader = "none"

[classes.premium]
claude = { id = "claude-fable-5-2", name = "Fable", effort = "high" }
codex = { id = "gpt-6.3-astra", name = "Astra", effort = "high" }
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }
codex = { id = "gpt-6.2-sol", name = "Sol", effort = "high" }
antigravity = { id = "gemini-4-neon-high", name = "Neon", effort = "high" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }
codex = { id = "gpt-6.1-terra", name = "Terra", effort = "high" }
[classes.lightweight]
claude = { id = "claude-haiku-5-5", name = "Haiku", effort = "high" }
codex = { id = "gpt-6-luna", name = "Luna", effort = "high" }

[policy]
speed = "standard"
second = "none"

[kinds.orchestrate]
tier = "heavyweight"
provider = "claude"
roles = ["mayor"]

[kinds.implement]
tier = "heavyweight"
provider = "codex"
roles = ["superpowers.implementer"]

[kinds.review]
tier = "heavyweight"
provider = "antigravity"
roles = ["superpowers.code-reviewer"]

[kinds.critique]
tier = "heavyweight"
provider = "antigravity"
roles = ["antigravity"]

[kinds.research]
tier = "middleweight"
"#;

/// The launch routes a city running Opus and Sol at medium writes to keep
/// them, with its scribe on Sonnet.
const LAUNCH: &str = r#"
[launch]
provider = "claude"

[launch.providers]
claude = { tier = "heavyweight" }
codex = { tier = "heavyweight", effort = "medium" }

[launch.agents]
"studio.scribe" = { tier = "middleweight" }
"#;

/// The agents of a city and one rig, as the live listing names them.
const AGENTS: [&str; 18] = [
    "mayor",
    "claude",
    "codex",
    "antigravity",
    "core.control-dispatcher",
    "studio.clerk",
    "studio.scribe",
    "weforge-method.hand",
    "weforge-method.hand-codex",
    "alpha/claude",
    "alpha/codex",
    "alpha/antigravity",
    "alpha/core.control-dispatcher",
    "alpha/gc.design-author",
    "alpha/superpowers.implementer",
    "alpha/superpowers.code-reviewer",
    "alpha/weforge-method.hand",
    "alpha/weforge-method.hand-codex",
];

/// The providers of a city's configuration: the builtins and the pack's two
/// for a hand.
const PROVIDERS: [&str; 5] = ["claude", "codex", "antigravity", "hand", "hand-codex"];

fn load(text: &str) -> Result<Table, String> {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("capacity.toml"), text).unwrap();
    table::load(dir.path())
}

/// The fragment for `table` in a city whose own provider is `workspace`,
/// parsed, and the text it was parsed from.
fn render(table: &Table, workspace: &str) -> (Value, String) {
    let agents: Vec<String> = AGENTS.map(str::to_owned).to_vec();
    let text = fragment::render(
        table,
        &State::default(),
        &agents,
        &Providers::new(workspace, PROVIDERS),
    )
    .expect("the fragment renders");
    let parsed: toml::Table = toml::from_str(&text).expect("the fragment is TOML");
    (serde_json::to_value(parsed).unwrap(), text)
}

/// The entry for an agent named with its rig removed, in the city or, with
/// `rig`, in every rig.
fn entry<'a>(fragment: &'a Value, name: &str, rig: bool) -> &'a Value {
    let found: Vec<&Value> = fragment["patches"]["agent"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["name"] == name && entry.get("rig").is_some() == rig)
        .collect();
    assert_eq!(found.len(), 1, "one entry for {name} (in a rig: {rig})");
    found[0]
}

/// An entry's provider, model and effort, `-` for one it does not write.
fn route(entry: &Value) -> [&str; 3] {
    fn field(value: &Value) -> &str {
        value.as_str().unwrap_or("-")
    }
    [
        field(&entry["provider"]),
        field(&entry["option_defaults"]["model"]),
        field(&entry["option_defaults"]["effort"]),
    ]
}

#[test]
fn each_provider_starts_on_its_launch_default_and_its_agents_on_the_research_floor() {
    let table = load(&format!("{TABLE}{LAUNCH}")).unwrap();
    let (fragment, text) = render(&table, "codex");
    let providers = &fragment["providers"];
    assert_eq!(
        providers["claude"]["option_defaults"],
        serde_json::json!({"model": "claude-opus-5-5", "effort": "high"}),
        "{text}"
    );
    assert_eq!(
        providers["codex"]["option_defaults"],
        serde_json::json!({"model": "gpt-6.2-sol", "effort": "medium"}),
        "{text}"
    );
    // The agents a session starts stay on the research tier.
    let env = &providers["claude"]["env"];
    assert_eq!(env["CLAUDE_CODE_SUBAGENT_MODEL"], "claude-sonnet-5-5");
    assert_eq!(env["CLAUDE_CODE_SUBAGENT_EFFORT"], "high");
    let codex = fragment["patches"]["providers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|patch| patch["name"] == "codex")
        .unwrap();
    let args: Vec<&str> = codex["args_append"]
        .as_array()
        .unwrap()
        .iter()
        .map(|arg| arg.as_str().unwrap())
        .collect();
    assert!(
        args.contains(&r#"agents.default_subagent_model="gpt-6.1-terra""#),
        "{args:?}"
    );
    assert!(
        args.contains(&r#"agents.default_subagent_reasoning_effort="high""#),
        "{args:?}"
    );
}

#[test]
fn an_agent_no_kind_lists_starts_on_the_launch_provider_whatever_the_workspace() {
    let table = load(&format!("{TABLE}{LAUNCH}")).unwrap();
    for workspace in ["claude", "codex"] {
        let (fragment, text) = render(&table, workspace);
        for (name, rig) in [("studio.clerk", false), ("gc.design-author", true)] {
            assert_eq!(
                route(entry(&fragment, name, rig)),
                ["claude", "claude-opus-5-5", "high"],
                "{workspace}: {text}"
            );
        }
        // An agent `[launch.agents]` names starts on its own route.
        assert_eq!(
            route(entry(&fragment, "studio.scribe", false)),
            ["claude", "claude-sonnet-5-5", "high"],
            "{workspace}: {text}"
        );
    }
}

/// A control dispatcher runs a program and no model. Gas City keeps one alive
/// while a build has open control beads only while it names no provider; one
/// that names a provider is ended while it makes a drain's item workflows, and
/// the build stands still with no word to anyone. An entry written for it, for
/// completeness, would bring that back.
#[test]
fn no_entry_reaches_a_control_dispatcher_by_any_route() {
    let table = load(&format!("{TABLE}{LAUNCH}")).unwrap();
    // A proof of research reaches every agent of the rig no kind lists.
    let state = State {
        proofs: BTreeMap::from([(
            "t1".into(),
            Proof {
                rig: "alpha".into(),
                pairs: BTreeMap::from([("research".into(), "gpt-6.1-terra".into())]),
            },
        )]),
        ..State::default()
    };
    let agents: Vec<String> = AGENTS.map(str::to_owned).to_vec();
    let providers = Providers::new("claude", PROVIDERS);
    let text = fragment::render(&table, &state, &agents, &providers).unwrap();
    assert!(text.contains(r#"# proof "t1" research"#), "{text}");
    assert!(!text.contains("control-dispatcher"), "{text}");
    // Nor does the record of what each agent runs name one.
    let applied = fragment::applied(&table, &state, &agents, &providers).unwrap();
    assert!(
        applied.iter().all(|line| !line["agent"]
            .as_str()
            .unwrap()
            .contains("control-dispatcher")),
        "{applied:?}"
    );
}

#[test]
fn a_providers_own_agent_and_a_hands_template_start_on_their_providers_launch_default() {
    let table = load(&format!("{TABLE}{LAUNCH}")).unwrap();
    let (fragment, text) = render(&table, "codex");
    for rig in [false, true] {
        assert_eq!(
            route(entry(&fragment, "claude", rig)),
            ["claude", "claude-opus-5-5", "high"],
            "{text}"
        );
        assert_eq!(
            route(entry(&fragment, "codex", rig)),
            ["codex", "gpt-6.2-sol", "medium"],
            "{text}"
        );
        // A hand's template names the pack's provider for it, so that no
        // patch of the city's that names another leaves it on a model that
        // provider cannot run.
        assert_eq!(
            route(entry(&fragment, "weforge-method.hand", rig)),
            ["hand", "claude-opus-5-5", "high"],
            "{text}"
        );
        assert_eq!(
            route(entry(&fragment, "weforge-method.hand-codex", rig)),
            ["hand-codex", "gpt-6.2-sol", "medium"],
            "{text}"
        );
    }
}

#[test]
fn a_kinds_roles_keep_their_kinds_route_beside_the_launch_routes() {
    let table = load(&format!("{TABLE}{LAUNCH}")).unwrap();
    let (fragment, text) = render(&table, "codex");
    assert_eq!(
        route(entry(&fragment, "mayor", false)),
        ["claude", "claude-opus-5-5", "high"],
        "{text}"
    );
    assert_eq!(
        route(entry(&fragment, "superpowers.implementer", true)),
        ["codex", "gpt-6.2-sol", "high"],
        "{text}"
    );
}

#[test]
fn a_model_whose_id_names_its_effort_is_written_without_an_effort() {
    let table = load(&format!("{TABLE}{LAUNCH}")).unwrap();
    let (fragment, text) = render(&table, "codex");
    // Antigravity refuses `--effort` beside a slug that names one, and Gas
    // City passes the option as that flag.
    for (name, rig) in [("antigravity", false), ("superpowers.code-reviewer", true)] {
        assert_eq!(
            route(entry(&fragment, name, rig)),
            ["antigravity", "gemini-4-neon-high", "-"],
            "{text}"
        );
    }
    // The record of what each agent runs keeps the class's effort.
    let agents: Vec<String> = AGENTS.map(str::to_owned).to_vec();
    let applied = fragment::applied(
        &table,
        &State::default(),
        &agents,
        &Providers::new("codex", PROVIDERS),
    )
    .unwrap();
    let reviewer = applied
        .iter()
        .find(|line| line["agent"] == "alpha/superpowers.code-reviewer")
        .unwrap();
    assert_eq!(reviewer["effort"], "high");
}

#[test]
fn a_table_without_launch_starts_every_session_at_the_research_tier() {
    let table = load(TABLE).unwrap();
    let (fragment, text) = render(&table, "codex");
    assert_eq!(
        fragment["providers"]["claude"]["option_defaults"]["model"],
        "claude-sonnet-5-5"
    );
    assert_eq!(
        route(entry(&fragment, "studio.clerk", false)),
        ["codex", "gpt-6.1-terra", "high"],
        "{text}"
    );
    assert_eq!(
        route(entry(&fragment, "weforge-method.hand", true)),
        ["hand", "claude-sonnet-5-5", "high"],
        "{text}"
    );
}

#[test]
fn the_applied_line_holds_each_providers_floor_and_launch_default() {
    let table = load(&format!("{TABLE}{LAUNCH}")).unwrap();
    let starts = fragment::starts(&table, &Providers::new("codex", PROVIDERS)).unwrap();
    let pair = |key: &str, provider: &str| {
        let start = &starts[key][provider];
        (
            start["model"].as_str().unwrap().to_owned(),
            start["effort"].as_str().unwrap().to_owned(),
        )
    };
    let pair_of = |model: &str, effort: &str| (model.to_owned(), effort.to_owned());
    assert_eq!(
        pair("floors", "claude"),
        pair_of("claude-sonnet-5-5", "high")
    );
    assert_eq!(pair("floors", "codex"), pair_of("gpt-6.1-terra", "high"));
    assert_eq!(pair("launch", "claude"), pair_of("claude-opus-5-5", "high"));
    assert_eq!(pair("launch", "codex"), pair_of("gpt-6.2-sol", "medium"));
    // The table names Antigravity no model at the research tier and gives it
    // no launch route, so the line holds none for it.
    assert!(starts["launch"].get("antigravity").is_none(), "{starts}");
}

/// The line of `text` at fault in a refusal of `launch` appended to the
/// table: the first line holding `needle`.
fn refused(launch: &str, needle: &str, says: &str) {
    let text = format!("{TABLE}{launch}");
    let line = text
        .lines()
        .position(|line| line.contains(needle))
        .expect("the needle is in the table")
        + 1;
    let error = load(&text).expect_err(launch);
    assert!(
        error.contains(&format!("capacity.toml:{line}:")) && error.contains(says),
        "{launch}: {error}"
    );
}

#[test]
fn a_launch_the_renderer_could_not_write_whole_is_refused_with_its_line() {
    let cases: BTreeMap<&str, (&str, &str)> = BTreeMap::from([
        (
            "[launch]\nprovider = \"gemini\"\n",
            (
                "provider = \"gemini\"",
                "a provider the table does not name",
            ),
        ),
        (
            "[launch.providers]\nmistral = { tier = \"heavyweight\" }\n",
            ("mistral", "a provider the table does not name"),
        ),
        (
            "[launch.providers]\nantigravity = { tier = \"middleweight\" }\n",
            (
                "antigravity = { tier = \"middleweight\"",
                "has no model on antigravity",
            ),
        ),
        (
            "[launch.providers]\ncodex = { tier = \"heavyweight\", effort = \"huge\" }\n",
            ("huge", "is not one of"),
        ),
        (
            "[launch.providers]\ncodex = { provider = \"claude\", tier = \"heavyweight\" }\n",
            (
                "provider = \"claude\", tier",
                "a provider's route is on itself",
            ),
        ),
        (
            "[launch.agents]\n\"superpowers.implementer\" = { tier = \"heavyweight\" }\n",
            ("\"superpowers.implementer\" =", "of kind implement"),
        ),
        (
            "[launch.agents]\n\"weforge-method.hand\" = { provider = \"codex\", tier = \"heavyweight\" }\n",
            (
                "\"weforge-method.hand\" = { provider",
                "a hand's template keeps its own",
            ),
        ),
        (
            "[launch.agents]\n\"x.worker\" = { provider = \"antigravity\", tier = \"heavyweight\", effort = \"low\" }\n",
            ("\"low\"", "whose id names its effort"),
        ),
    ]);
    for (launch, (needle, says)) in cases {
        refused(launch, needle, says);
    }
}

#[test]
fn a_launch_that_could_name_an_agent_twice_or_start_nowhere_is_refused() {
    let cases: BTreeMap<&str, (&str, &str)> = BTreeMap::from([
        // Antigravity has no model at the research tier and no launch route.
        (
            "[launch]\nprovider = \"antigravity\" # where unlisted agents start\n",
            (
                "# where unlisted agents start",
                "neither a launch route nor a model",
            ),
        ),
        // `implementer` names the agent kind implement's role names.
        (
            "[launch.agents]\nimplementer = { tier = \"heavyweight\" }\n",
            (
                "implementer =",
                "matches role superpowers.implementer of kind implement",
            ),
        ),
        (
            "[launch.agents]\n\"scribe\" = { tier = \"lightweight\" }\n\
             \"studio.scribe\" = { tier = \"middleweight\" }\n",
            ("\"scribe\" =", "can name one agent"),
        ),
        (
            "[launch.agents]\ncodex = { tier = \"middleweight\" }\n",
            (
                "codex = { tier = \"middleweight\" }",
                "Gas City's agent for a provider",
            ),
        ),
    ]);
    for (launch, (needle, says)) in cases {
        refused(launch, needle, says);
    }
}

#[test]
fn an_agents_route_on_the_research_tie_is_checked_on_that_provider() {
    // With no `[launch] provider`, an agent's route is on the research
    // kind's tie, here Antigravity, which has no premium model.
    let text = TABLE.replace(
        "[kinds.research]\ntier = \"middleweight\"\n",
        "[kinds.research]\ntier = \"heavyweight\"\nprovider = \"antigravity\"\n",
    );
    assert_ne!(text, TABLE);
    let launch = "\n[launch.agents]\n\"x.worker\" = { tier = \"premium\" }\n";
    let error = load(&format!("{text}{launch}")).expect_err("no premium model on antigravity");
    assert!(error.contains("has no model on antigravity"), "{error}");
    let launch = "\n[launch.agents]\n\"x.worker\" = { tier = \"heavyweight\", effort = \"low\" }\n";
    let error = load(&format!("{text}{launch}")).expect_err("the slug names its effort");
    assert!(error.contains("whose id names its effort"), "{error}");
}

#[test]
fn a_route_on_the_city_s_own_provider_that_contradicts_its_slug_is_refused_at_render() {
    // The city's own provider is not the table's to know, so the route is
    // refused when it is rendered, not written without its effort.
    let text = format!(
        "{TABLE}\n[launch.agents]\n\"x.worker\" = {{ tier = \"heavyweight\", effort = \"high\" }}\n"
    );
    let table = load(&text).unwrap();
    let agents = vec!["x.worker".to_owned()];
    let error = fragment::render(
        &table,
        &State::default(),
        &agents,
        &Providers::new("antigravity", PROVIDERS),
    )
    .expect_err("the route gives an effort beside the slug's");
    assert!(error.contains("its id names its own"), "{error}");
}

#[test]
fn a_route_for_the_agent_of_a_provider_only_the_configuration_has_is_refused_at_render() {
    let text = format!("{TABLE}\n[launch.agents]\n\"my-agy\" = {{ tier = \"heavyweight\" }}\n");
    let table = load(&text).unwrap();
    let agents = vec!["my-agy".to_owned()];
    let error = fragment::render(
        &table,
        &State::default(),
        &agents,
        &Providers::new("claude", ["claude", "codex", "my-agy"]),
    )
    .expect_err("a provider's own agent keeps its provider");
    assert!(
        error.contains("Gas City's agent for provider my-agy"),
        "{error}"
    );
}

#[test]
fn a_class_whose_effort_contradicts_its_models_id_is_refused() {
    let text = TABLE.replace(
        r#"antigravity = { id = "gemini-4-neon-high", name = "Neon", effort = "high" }"#,
        r#"antigravity = { id = "gemini-4-neon-high", name = "Neon", effort = "low" }"#,
    );
    let error = load(&text).expect_err("the class contradicts its slug");
    assert!(error.contains("names another"), "{error}");
}

#[test]
fn a_launch_without_policy_is_refused() {
    let text = "dir = \"state\"\nstale_hours = 2\n\
                mayor_provider = \"claude\"\nbrainstorm_cost = 2\nclasses = {}\n\
                [providers.claude]\nreader = \"claude-oauth-usage\"\n\
                [launch]\nprovider = \"claude\"\n";
    let error = load(text).expect_err("launch needs [policy]");
    assert!(error.contains("[launch] needs [policy]"), "{error}");
}

/// A configuration as `gc config show --json` gives it: the workspace's
/// provider, the providers with their bases and defaults, and the agents.
fn config(agents: Value) -> String {
    serde_json::json!({"config": {
        "Workspace": {"Provider": "claude"},
        "Providers": {
            "claude": {"Base": "builtin:claude", "OptionDefaults": {"model": "claude-opus-5-5", "effort": "high"}},
            "codex": {"Base": "builtin:codex", "OptionDefaults": {"model": "gpt-6.2-sol", "effort": "medium"}},
            "hand": {"Base": "claude"},
            "hand-codex": {"Base": "codex"},
        },
        "Agents": agents,
    }})
    .to_string()
}

#[test]
fn an_agent_whose_provider_cannot_run_its_model_is_a_mismatch() {
    let table = load(&format!("{TABLE}{LAUNCH}")).unwrap();
    let agents = serde_json::json!([
        // A city's patch left the hand on Codex, and a fragment gave it Claude.
        {"Dir": "", "Name": "hand", "Provider": "codex", "OptionDefaults": {"model": "claude-sonnet-5-5"}},
        {"Dir": "alpha", "Name": "hand", "Provider": "hand", "OptionDefaults": {"model": "claude-opus-5-5"}},
        {"Dir": "alpha", "Name": "hand-codex", "Provider": "hand-codex", "OptionDefaults": null},
        // The workspace's provider, through the agent's own name for none.
        {"Dir": "", "Name": "control-dispatcher", "Provider": "", "OptionDefaults": {"model": "gpt-6.2-sol"}},
        // A model the table does not name is not judged.
        {"Dir": "", "Name": "odd", "Provider": "codex", "OptionDefaults": {"model": "some-other-model"}},
    ]);
    let found = fragment::mismatches(&table, &config(agents));
    let named: Vec<(String, String, String)> = found
        .iter()
        .map(|found| {
            (
                found.agent.clone(),
                found.harness.clone(),
                found.owner.clone(),
            )
        })
        .collect();
    assert_eq!(
        named,
        [
            ("hand".to_owned(), "codex".to_owned(), "claude".to_owned()),
            (
                "control-dispatcher".to_owned(),
                "claude".to_owned(),
                "codex".to_owned()
            ),
        ]
    );
    assert!(
        found[0].to_string().contains("claude-sonnet-5-5"),
        "{}",
        found[0]
    );
}

#[test]
fn a_mismatch_is_found_under_either_form_of_an_id() {
    for (held, set) in [
        ("claude-sonnet-5-5", "claude-sonnet-5-5[1m]"),
        ("claude-sonnet-5-5[1m]", "claude-sonnet-5-5"),
    ] {
        let text =
            format!("{TABLE}{LAUNCH}").replace("\"claude-sonnet-5-5\"", &format!("\"{held}\""));
        let table = load(&text).unwrap();
        let agents = serde_json::json!([
            {"Dir": "", "Name": "hand", "Provider": "codex", "OptionDefaults": {"model": set}},
        ]);
        let found = fragment::mismatches(&table, &config(agents));
        assert_eq!(found.len(), 1, "{set}: {found:?}");
        assert_eq!(found[0].owner, "claude");
    }
}

#[test]
fn a_provider_based_on_a_builtin_the_configuration_does_not_list_rests_on_that_builtin() {
    let table = load(&format!("{TABLE}{LAUNCH}")).unwrap();
    let mut config: Value = serde_json::from_str(&config(serde_json::json!([
        {"Dir": "", "Name": "reviewer", "Provider": "my-agy",
         "OptionDefaults": {"model": "gemini-4-neon-high"}},
        {"Dir": "", "Name": "odd", "Provider": "my-agy",
         "OptionDefaults": {"model": "claude-opus-5-5"}},
    ])))
    .unwrap();
    config["config"]["Providers"]["my-agy"] = serde_json::json!({"Base": "antigravity"});
    let found = fragment::mismatches(&table, &config.to_string());
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].agent, "odd");
    assert_eq!(found[0].harness, "antigravity");
}

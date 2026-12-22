//! model-policy: the resolver, `policy show` and `policy resolve`.
//!
//! A temporary city holds `city.toml` and a `capacity.toml`; the test double
//! stands in for `gc` and answers `gc --city <city> agent list --json`.

mod support;

use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::process::Output;
use std::time::{Duration, SystemTime};
use support::Harness;
use weforge_method::capacity::routes::State;
use weforge_method::capacity::table::{self, Class};
use weforge_method::policy::fragment::{self, Providers};
use weforge_method::policy::resolve::{Move, resolve};

/// Task 1.1's table of the new shape (`tests/capacity_table.rs`).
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

/// A table of today's shape, as `tests/capacity_models.rs` writes it.
const TODAY_TABLE: &str = r#"dir = "state"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2
groups = {}
[providers.claude]
reader = "claude-oauth-usage"
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet" }
"#;

/// A city that keeps its own `mayor` beside the pack's `weforge-method.mayor`
/// has one Mayor to name: the agent named exactly as the role.
#[test]
fn an_agent_named_as_the_role_takes_it_over_a_pack_s_of_the_same_name() {
    let city = tempfile::tempdir().unwrap();
    fs::write(city.path().join("capacity.toml"), POLICY_TABLE).unwrap();
    let table = table::load(city.path()).unwrap();
    let agents = |names: &[&str]| {
        names
            .iter()
            .map(|name| name.to_string())
            .collect::<Vec<_>>()
    };
    let found = |names: &[&str]| weforge_method::policy::ambiguous_roles(&table, &agents(names));
    assert_eq!(found(&["mayor", "weforge-method.mayor"]), []);
    assert_eq!(found(&["weforge-method.mayor"]), []);
    // Two packs' agents of one name are still two, and so is the role where
    // neither is named exactly as it.
    assert_eq!(found(&["a.mayor", "weforge-method.mayor"]).len(), 1);
}

const DESIGN_KIND: &str = r#"[kinds.design]
tier = "premium"
provider = "claude"
why = "The premium model needs a strong reason, and design is it."

"#;
const CODEX_HEAVYWEIGHT: &str =
    "codex = { id = \"gpt-6.1-sol\", name = \"Sol\", effort = \"high\" }\n";

/// What `gc agent list --json` answers: the agents of the city's
/// configuration, qualified by rig where a rig's.
const AGENTS: [&str; 6] = [
    "mayor",
    "weforge-method.liaison",
    "weforge-method.hand",
    "bd.dog",
    "alpha/gc.implementation-worker",
    "alpha/gc.design-author",
];

struct PolicyCity {
    h: Harness,
    city: PathBuf,
    /// The answer to `agent list`; none leaves it unanswered.
    agents: Value,
}

impl PolicyCity {
    /// A city whose own provider is `provider`, holding `capacity`.
    fn with(provider: &str, capacity: &str) -> Self {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        fs::write(
            city.join("city.toml"),
            format!("[workspace]\nname = \"test\"\nprovider = \"{provider}\"\n"),
        )
        .unwrap();
        fs::write(city.join("capacity.toml"), capacity).unwrap();
        // `gc agent list --json` answers `{"agents": [{"name", "qualified_name",
        // ...}]}`: the name is the agent's own and the qualified name carries
        // its rig and binding.
        Self {
            h,
            city,
            agents: listing(&AGENTS),
        }
    }

    fn new(capacity: &str) -> Self {
        Self::with("claude", capacity)
    }

    fn load(&self) -> table::Table {
        table::load(&self.city).expect("the city's table loads")
    }

    fn run(&self, args: &[&str]) -> Output {
        let key = json!([
            "gc",
            [
                "--city",
                self.city.to_str().unwrap(),
                "agent",
                "list",
                "--json"
            ]
        ])
        .to_string();
        let answers = self.h.root.path().join("answers.json");
        fs::write(&answers, json!({ key: self.agents }).to_string()).unwrap();
        std::process::Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
            .arg("--city")
            .arg(&self.city)
            .args(args)
            .current_dir(&self.city)
            .env_clear()
            .envs(self.h.env())
            .env("STUB_FIXTURE", &answers)
            .env("STUB_LOG", &self.h.log)
            .output()
            .unwrap()
    }

    /// The lines of a successful run's stdout, each split into its fields.
    fn lines(&self, args: &[&str]) -> Vec<Vec<String>> {
        let output = self.run(args);
        assert_eq!(
            output.status.code(),
            Some(0),
            "stdout: {}, stderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(|line| line.split_whitespace().map(str::to_owned).collect())
            .collect()
    }

    /// The one line `policy resolve <kind>` answers, as its five fields:
    /// kind, tier, provider, model and effort.
    fn resolved(&self, kind: &str, provider: Option<&str>) -> Vec<String> {
        let mut args = vec!["resolve", kind];
        if let Some(provider) = provider {
            args.extend(["--provider", provider]);
        }
        let mut lines = self.lines(&args);
        assert_eq!(lines.len(), 1, "one line: {lines:?}");
        lines.remove(0)
    }
}

/// The answer to `agent list` for the agents named by their qualified names.
fn listing(qualified_names: &[&str]) -> Value {
    let listing: Vec<Value> = qualified_names
        .iter()
        .map(|qualified| {
            let own = qualified
                .rsplit_once('/')
                .map_or(*qualified, |(_, own)| own);
            let name = own.split_once('.').map_or(own, |(_, name)| name);
            json!({"name": name, "qualified_name": qualified})
        })
        .collect();
    json!([{"stdout": json!({"agents": listing}).to_string()}])
}

fn fields(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_owned).collect()
}

/// The 1-based line of `needle`'s first occurrence in `text`.
fn line_of(text: &str, needle: &str) -> usize {
    text[..text.find(needle).expect("the needle is in the text")]
        .matches('\n')
        .count()
        + 1
}

#[test]
fn each_kind_resolves_to_its_tier_in_the_table_or_the_pack() {
    let city = PolicyCity::new(POLICY_TABLE);
    // The table sets design to premium; research and plan it does not set.
    assert_eq!(
        city.resolved("design", None),
        fields("design premium claude claude-fable-5-2 high")
    );
    assert_eq!(
        city.resolved("research", None),
        fields("research middleweight claude claude-sonnet-5-5 high")
    );
    assert_eq!(
        city.resolved("plan", None),
        fields("plan heavyweight claude claude-opus-5-5 high")
    );
    assert_eq!(
        city.resolved("implement", None),
        fields("implement middleweight claude claude-sonnet-5-5 high")
    );
}

#[test]
fn a_kind_the_table_leaves_out_takes_the_packs_default_tier() {
    // Design is heavyweight in the pack's defaults, so that no city spends its
    // premium tier until its owner writes that it should.
    let city = PolicyCity::new(&POLICY_TABLE.replace(DESIGN_KIND, ""));
    assert_eq!(
        city.resolved("design", None),
        fields("design heavyweight claude claude-opus-5-5 high")
    );
}

#[test]
fn a_tie_binds_a_session_and_an_agent_names_its_sessions_provider() {
    let city = PolicyCity::new(POLICY_TABLE);
    // A session has no provider of its own to give: design is tied to Claude.
    assert_eq!(city.resolved("design", None)[2], "claude");
    // An agent runs in its session's harness, whatever its kind's tie.
    assert_eq!(
        city.resolved("design", Some("codex")),
        fields("design premium codex gpt-6-astra high")
    );
}

#[test]
fn a_kind_that_is_not_tied_runs_on_the_citys_own_provider() {
    let city = PolicyCity::with("codex", POLICY_TABLE);
    assert_eq!(
        city.resolved("research", None),
        fields("research middleweight codex gpt-6.1-terra high")
    );
    // The tie still wins over the city's provider.
    assert_eq!(city.resolved("design", None)[2], "claude");
}

#[test]
fn a_kind_with_no_model_at_its_tier_on_a_provider_is_refused() {
    let city = PolicyCity::new(&POLICY_TABLE.replace(CODEX_HEAVYWEIGHT, ""));
    let output = city.run(&["resolve", "plan", "--provider", "codex"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let refusal = String::from_utf8_lossy(&output.stderr);
    for named in ["plan", "heavyweight", "codex"] {
        assert!(
            refusal.contains(named),
            "the refusal names {named}: {refusal}"
        );
    }
}

#[test]
fn a_tie_to_a_provider_with_no_model_at_the_default_tier_is_refused_with_its_line() {
    // Plan takes the pack's default, heavyweight, which codex has no model for
    // here, so the tie cannot be kept: the table is refused at the tie's line.
    let text = format!(
        "{}\n[kinds.plan]\nprovider = \"codex\"\n",
        POLICY_TABLE.replace(CODEX_HEAVYWEIGHT, "")
    );
    let city = PolicyCity::new(&text);
    let output = city.run(&["resolve", "plan"]);
    assert_eq!(output.status.code(), Some(2));
    let line = line_of(&text, "provider = \"codex\"");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(&format!("capacity.toml:{line}:")),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_move_takes_the_next_class_up_or_down_that_has_a_model() {
    let city = PolicyCity::new(POLICY_TABLE);
    let table = city.load();
    let moved = |kind, provider, direction| {
        resolve(&table, &city.city, kind, Some(provider), Some(direction))
    };
    let up = moved("implement", "claude", Move::Up).unwrap();
    assert_eq!(
        (up.tier, up.model.as_str()),
        (Class::Heavyweight, "claude-opus-5-5")
    );
    assert_eq!(up.short, "opus");
    let down = moved("implement", "claude", Move::Down).unwrap();
    assert_eq!(
        (down.tier, down.model.as_str()),
        (Class::Lightweight, "claude-haiku-5-5")
    );
    assert_eq!(down.short, "haiku");

    // Where the provider has no model at the class beyond, the move goes on to
    // the next that has one: codex here holds no heavyweight model.
    let table = PolicyCity::new(&POLICY_TABLE.replace(CODEX_HEAVYWEIGHT, "")).load();
    let skip = resolve(
        &table,
        &city.city,
        "implement",
        Some("codex"),
        Some(Move::Up),
    )
    .unwrap();
    assert_eq!(
        (skip.tier, skip.model.as_str()),
        (Class::Premium, "gpt-6-astra")
    );
}

#[test]
fn a_move_where_no_class_lies_beyond_is_refused() {
    let city = PolicyCity::new(POLICY_TABLE);
    let table = city.load();
    // Design is premium, the top; a lightweight kind would have no class below.
    let up = resolve(&table, &city.city, "design", Some("claude"), Some(Move::Up));
    let refusal = up.expect_err("nothing lies above premium");
    for named in ["design", "premium", "claude"] {
        assert!(
            refusal.contains(named),
            "the refusal names {named}: {refusal}"
        );
    }
    let lowest = POLICY_TABLE.replace(
        "[kinds.upkeep]\ntier = \"middleweight\"",
        "[kinds.upkeep]\ntier = \"lightweight\"",
    );
    let table = PolicyCity::new(&lowest).load();
    let down = resolve(
        &table,
        &city.city,
        "upkeep",
        Some("claude"),
        Some(Move::Down),
    );
    assert!(down.is_err(), "nothing lies below lightweight");
}

#[test]
fn an_unmoved_resolution_carries_the_fields_the_doors_read() {
    let city = PolicyCity::new(POLICY_TABLE);
    let table = city.load();
    let design = resolve(&table, &city.city, "design", None, None).unwrap();
    assert_eq!(design.kind, "design");
    assert_eq!(design.tier, Class::Premium);
    assert_eq!(design.tie.as_deref(), Some("claude"));
    assert_eq!(
        (
            design.provider.as_str(),
            design.model.as_str(),
            design.name.as_str()
        ),
        ("claude", "claude-fable-5-2", "Fable")
    );
    assert_eq!((design.effort.as_str(), design.short), ("high", "fable"));
    assert!(design.why.contains("premium model"));
    // A kind with no tie says so.
    let research = resolve(&table, &city.city, "research", None, None).unwrap();
    assert_eq!(research.tie, None);
}

#[test]
fn show_prints_each_kind_with_its_tier_then_names_what_no_kind_lists() {
    let city = PolicyCity::new(POLICY_TABLE);
    let lines = city.lines(&["show"]);
    // A kind's line begins with the kind and its tier.
    for (kind, tier) in [
        ("design", "premium"),
        ("plan", "heavyweight"),
        ("critique", "heavyweight"),
        ("orchestrate", "heavyweight"),
        ("implement", "middleweight"),
        ("review", "middleweight"),
        ("research", "middleweight"),
        ("upkeep", "middleweight"),
        ("deploy", "middleweight"),
    ] {
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with(&[kind.to_owned(), tier.to_owned()])),
            "a line for {kind} at {tier}: {lines:?}"
        );
    }
    // Of the agents `gc` lists, only the one no kind lists is unlisted: the
    // janitor's `dog` matches `bd.dog`, the rig is removed from a qualified
    // name, and the hand is never named.
    let unlisted: Vec<&Vec<String>> = lines
        .iter()
        .filter(|line| line.first().is_some_and(|word| word == "unlisted:"))
        .collect();
    assert_eq!(unlisted.len(), 1, "{lines:?}");
    assert_eq!(unlisted[0][1], "gc.design-author");
    assert!(
        lines
            .iter()
            .flatten()
            .all(|word| !word.contains("weforge-method.hand")),
        "{lines:?}"
    );
}

#[test]
fn show_prints_the_launch_routes_a_hands_template_on_its_own_provider() {
    let table = format!(
        "{POLICY_TABLE}\n[launch]\nprovider = \"claude\"\n\n[launch.providers]\n\
         codex = {{ tier = \"heavyweight\", effort = \"medium\" }}\n\n[launch.agents]\n\
         \"weforge-method.hand-codex\" = {{ tier = \"middleweight\" }}\n"
    );
    let lines = PolicyCity::new(&table).lines(&["show"]);
    let launch: Vec<&Vec<String>> = lines
        .iter()
        .filter(|line| line.first().is_some_and(|word| word == "launch"))
        .collect();
    let words = |text: &str| -> Vec<String> { text.split(' ').map(str::to_owned).collect() };
    assert!(
        launch.contains(&&words("launch provider claude")),
        "{lines:?}"
    );
    assert!(
        launch.contains(&&words("launch codex heavyweight gpt-6.1-sol medium")),
        "{lines:?}"
    );
    // The Codex hand's template keeps Codex, whatever the launch provider.
    assert!(
        launch.contains(&&words(
            "launch weforge-method.hand-codex codex middleweight gpt-6.1-terra high"
        )),
        "{lines:?}"
    );
}

#[test]
fn show_refuses_a_role_that_matches_two_agents_of_one_scope() {
    // The role `dog` matches `bd.dog` and `gc.dog` of the rig `alpha`.
    let mut city = PolicyCity::new(POLICY_TABLE);
    city.agents = listing(&["alpha/bd.dog", "alpha/gc.dog"]);
    let output = city.run(&["show"]);
    assert_eq!(output.status.code(), Some(1));
    // The refusal names the kind, the role and both agents, and no table is
    // printed.
    let stderr = fields(&String::from_utf8(output.stderr).unwrap());
    for word in ["dog", "alpha/bd.dog", "alpha/gc.dog"] {
        assert!(
            stderr.iter().any(|field| field == word),
            "{word}: {stderr:?}"
        );
    }
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
}

#[test]
fn show_refuses_a_launch_route_that_matches_two_agents_of_one_scope() {
    let table = format!("{POLICY_TABLE}\n[launch.agents]\nscout = {{ tier = \"heavyweight\" }}\n");
    let mut city = PolicyCity::new(&table);
    city.agents = listing(&["mayor", "alpha/gc.scout", "alpha/bd.scout"]);
    let output = city.run(&["show"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(
            "[launch.agents] names scout which matches more than one agent of the rig alpha"
        ),
        "{stderr}"
    );
}

#[test]
fn show_does_not_refuse_the_same_names_in_two_scopes() {
    // `bd.dog` of one rig and of another, and of the city, are three scopes.
    let mut city = PolicyCity::new(POLICY_TABLE);
    city.agents = listing(&["alpha/bd.dog", "beta/bd.dog", "bd.dog"]);
    let lines = city.lines(&["show"]);
    assert!(
        lines
            .iter()
            .all(|line| line.first().is_none_or(|word| word != "unlisted:")),
        "{lines:?}"
    );
}

#[test]
fn show_prints_the_rest_where_gc_cannot_list_the_agents() {
    let mut city = PolicyCity::new(POLICY_TABLE);
    city.agents = json!([{"code": 1, "stderr": "gc: no supervisor"}]);
    let lines = city.lines(&["show"]);
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with(&["design".to_owned(), "premium".to_owned()]))
    );
    assert!(
        lines
            .iter()
            .all(|line| line.first().is_none_or(|word| word != "unlisted:")),
        "{lines:?}"
    );
}

#[test]
fn a_table_of_todays_shape_has_no_policy_yet() {
    let city = PolicyCity::new(TODAY_TABLE);
    for args in [&["show"][..], &["resolve", "design"]] {
        let output = city.run(args);
        assert_eq!(output.status.code(), Some(0), "{args:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(stdout.lines().count(), 1, "{args:?}: {stdout}");
    }
}

#[test]
fn check_warns_of_a_city_with_no_policy_and_exits_one() {
    let city = PolicyCity::new(TODAY_TABLE);
    let output = city.run(&["check"]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines[0], "warnings: 1, failures: 0", "{stdout}");
    assert_eq!(lines.len(), 2, "{stdout}");
    assert!(lines[1].starts_with("no-policy: "), "{stdout}");
}

/// A table of the new shape that lists only the Mayor, with Claude alone.
fn check_table(second: &str, roles: &str) -> String {
    format!(
        r#"dir = "state"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"

[classes.premium]
claude = {{ id = "claude-fable-5-2", name = "Fable", effort = "high" }}
[classes.heavyweight]
claude = {{ id = "claude-opus-5-5", name = "Opus", effort = "high" }}
[classes.middleweight]
claude = {{ id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }}
[classes.lightweight]
claude = {{ id = "claude-haiku-5-5", name = "Haiku", effort = "high" }}

[policy]
speed = "standard"
second = "{second}"

[kinds.orchestrate]
tier = "heavyweight"
provider = "claude"
why = "Coordination and logistics need a long context window."
roles = {roles}
"#
    )
}

/// A city for `weforge-policy check`: its table, its fragment as `policy
/// apply` writes it for `agents`, and the double answering `config show` and
/// `agent list`.
struct CheckCity {
    city: PolicyCity,
    /// The agents `agent list` answers.
    agents: Vec<&'static str>,
    /// The configuration `config show --json` answers.
    config: Value,
}

impl CheckCity {
    fn new() -> Self {
        Self::with(&check_table("none", r#"["mayor"]"#), &["mayor"])
    }

    /// A city whose fragment is what `apply` writes for `agents`.
    fn with(table: &str, agents: &[&'static str]) -> Self {
        let city = PolicyCity::new(table);
        let mut this = Self {
            city,
            agents: agents.to_vec(),
            config: Value::Null,
        };
        this.write_fragment(agents);
        this.config = this.loaded();
        this
    }

    /// The loaded configuration with `fields` added to the Claude provider's.
    fn claude(&mut self, fields: Value) {
        let mut config = self.loaded();
        let claude = config["config"]["Providers"]["claude"]
            .as_object_mut()
            .unwrap();
        claude.extend(fields.as_object().unwrap().clone());
        self.config = config;
    }

    /// The configuration Gas City gives once it loads the fragment: each
    /// provider the fragment declares, with the fragment's floor.
    fn loaded(&self) -> Value {
        let text = fs::read_to_string(self.routes()).unwrap();
        let fragment: toml::Table = toml::from_str(&text).unwrap();
        let providers: serde_json::Map<String, Value> = fragment["providers"]
            .as_table()
            .unwrap()
            .iter()
            .map(|(name, section)| {
                let floor = serde_json::to_value(&section["option_defaults"]).unwrap();
                (name.clone(), json!({ "OptionDefaults": floor }))
            })
            .collect();
        json!({"config": {"Providers": providers}})
    }

    fn routes(&self) -> PathBuf {
        self.city.city.join("state").join("routes.toml")
    }

    fn write_fragment(&self, agents: &[&str]) {
        let table = self.city.load();
        let agents: Vec<String> = agents.iter().map(|agent| (*agent).to_owned()).collect();
        let text = fragment::render(
            &table,
            &State::default(),
            &agents,
            &Providers::new("claude", ["claude"]),
        )
        .unwrap();
        fs::create_dir_all(self.routes().parent().unwrap()).unwrap();
        fs::write(self.routes(), text).unwrap();
    }

    /// Run `weforge-policy check`, answering `config show` with the
    /// configuration and `agent list` with the agents, or with `listing` where
    /// given.
    fn run(&self) -> (Option<i32>, Vec<String>) {
        self.run_with(None)
    }

    fn run_with(&self, listing: Option<Value>) -> (Option<i32>, Vec<String>) {
        let call = |args: &[&str]| {
            let mut full = vec!["--city", self.city.city.to_str().unwrap()];
            full.extend(args);
            json!(["gc", full]).to_string()
        };
        let agents = listing.unwrap_or_else(|| listing_of(&self.agents));
        let answers = self.city.h.root.path().join("answers.json");
        fs::write(
            &answers,
            json!({
                call(&["config", "show", "--json"]): [{"stdout": self.config.to_string()}],
                call(&["agent", "list", "--json"]): agents,
            })
            .to_string(),
        )
        .unwrap();
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
            .arg("--city")
            .arg(&self.city.city)
            .arg("check")
            .current_dir(&self.city.city)
            .env_clear()
            .envs(self.city.h.env())
            .env("STUB_FIXTURE", &answers)
            .env("STUB_LOG", &self.city.h.log)
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        (
            output.status.code(),
            stdout.lines().map(str::to_owned).collect(),
        )
    }

    /// The findings of a run that found exactly `warnings` and `failures`: the
    /// lines after the first.
    fn found(&self, code: i32, warnings: usize, failures: usize) -> Vec<String> {
        let (status, lines) = self.run();
        assert_eq!(status, Some(code), "{lines:?}");
        assert_eq!(
            lines[0],
            format!("warnings: {warnings}, failures: {failures}"),
            "{lines:?}"
        );
        lines[1..].to_vec()
    }
}

fn listing_of(qualified: &[&str]) -> Value {
    listing(qualified)
}

#[test]
fn check_is_level_for_a_city_that_is_as_its_table_says() {
    let city = CheckCity::new();
    assert_eq!(city.found(0, 0, 0), ["level"]);
}

#[test]
fn check_warns_of_an_agent_no_kind_lists() {
    let mut city = CheckCity::with(&check_table("none", r#"["mayor"]"#), &["mayor", "extra"]);
    city.agents = vec!["mayor", "extra"];
    let lines = city.found(1, 1, 0);
    assert_eq!(lines, ["unlisted: extra runs at the research tier"]);
}

#[test]
fn check_warns_of_a_role_that_matches_no_listed_agent() {
    let city = CheckCity::with(&check_table("none", r#"["mayor", "ghost"]"#), &["mayor"]);
    let lines = city.found(1, 1, 0);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("role: kind orchestrate lists role ghost"),
        "{lines:?}"
    );
}

#[test]
fn check_warns_of_a_fragment_that_does_not_exist() {
    let city = CheckCity::new();
    fs::remove_file(city.routes()).unwrap();
    let lines = city.found(1, 1, 0);
    assert!(lines[0].starts_with("fragment: "), "{lines:?}");
    assert!(lines[0].contains("does not exist"), "{lines:?}");
}

#[test]
fn check_warns_of_a_fragment_older_than_the_table() {
    let city = CheckCity::new();
    let fragment = fs::File::options().write(true).open(city.routes()).unwrap();
    fragment
        .set_modified(SystemTime::now() - Duration::from_secs(7 * 24 * 3600))
        .unwrap();
    let lines = city.found(1, 1, 0);
    assert!(lines[0].starts_with("fragment-old: "), "{lines:?}");
}

#[test]
fn check_warns_of_a_fragment_that_differs_from_what_apply_would_write() {
    let city = CheckCity::new();
    let mut text = fs::read_to_string(city.routes()).unwrap();
    text.push_str("# a hand's edit\n");
    fs::write(city.routes(), text).unwrap();
    let lines = city.found(1, 1, 0);
    assert!(lines[0].starts_with("fragment: "), "{lines:?}");
    assert!(lines[0].contains("is not what"), "{lines:?}");
}

#[test]
fn check_fails_a_fragment_entry_for_an_agent_the_listing_lacks() {
    let city = CheckCity::new();
    city.write_fragment(&["mayor", "gc.gone"]);
    // The entry also makes the fragment differ from what apply would write.
    let lines = city.found(2, 1, 1);
    assert!(
        lines[0].starts_with("fragment-agent: ") && lines[0].contains("gc.gone"),
        "{lines:?}"
    );
}

#[test]
fn check_fails_a_provider_the_configuration_gives_no_floor_the_fragment_declares() {
    // `city.toml` declares Claude itself, so Gas City keeps that declaration
    // and drops the fragment's `option_defaults`.
    let mut city = CheckCity::new();
    city.config = json!({"config": {"Providers": {"claude": {"OptionDefaults": {}}}}});
    let lines = city.found(2, 0, 1);
    assert!(lines[0].starts_with("floor: "), "{lines:?}");
    assert!(lines[0].contains("claude"), "{lines:?}");
    // A floor other than the fragment's fails the same way.
    city.claude(json!({
        "OptionDefaults": {"model": "claude-opus-5-5", "effort": "max"}
    }));
    let lines = city.found(2, 0, 1);
    assert!(lines[0].starts_with("floor: "), "{lines:?}");
}

#[test]
fn check_fails_an_agent_whose_provider_cannot_run_its_model() {
    let mut city = CheckCity::new();
    let mut config = city.loaded();
    config["config"]["Providers"]["codex"] = json!({"Base": "builtin:codex"});
    config["config"]["Agents"] = json!([
        {"Dir": "", "Name": "mayor", "Provider": "codex",
         "OptionDefaults": {"model": "claude-opus-5-5", "effort": "high"}},
    ]);
    city.config = config;
    let found = city.found(2, 0, 1);
    assert_eq!(
        found,
        [
            "mismatch: mayor would start provider codex (codex) on model claude-opus-5-5, \
          which the table names under claude"
        ]
    );
}

#[test]
fn check_fails_a_provider_patch_the_fragment_would_leave_without_its_provider() {
    // The check's table names Claude alone, so the fragment never declares
    // Codex, and a patch of Codex in `city.toml` would stop the city loading.
    let city = CheckCity::new();
    let toml = city.city.city.join("city.toml");
    let mut text = fs::read_to_string(&toml).unwrap();
    text.push_str("\n[[patches.providers]]\nname = \"codex\"\nready_delay_ms = 0\n");
    fs::write(&toml, text).unwrap();
    let lines = city.found(2, 0, 1);
    assert!(
        lines[0].starts_with("provider-patch: ") && lines[0].contains("codex"),
        "{lines:?}"
    );
}

#[test]
fn check_fails_where_gc_cannot_load_the_city_for_a_stale_entry() {
    let city = CheckCity::new();
    let (status, lines) = city.run_with(Some(json!([{
        "code": 1,
        "stderr": "applying patches: patches.agent[0]: agent \"gc.gone\" not found in merged config\n"
    }])));
    assert_eq!(status, Some(2), "{lines:?}");
    assert_eq!(lines[0], "warnings: 0, failures: 1", "{lines:?}");
    assert!(lines[1].starts_with("fragment-agent: "), "{lines:?}");
    // gc finds the pack's commands by loading the city, so the finding names
    // the program itself as the mend's command.
    let mend = format!("weforge-policy apply --city {}", city.city.city.display());
    assert!(lines[1].contains(&mend), "{lines:?}");
}

#[test]
fn check_fails_a_second_model_above_the_tier_second_names() {
    // Within the tier: Sonnet under a middleweight ceiling is level.
    let table = check_table("middleweight", r#"["mayor"]"#);
    let mut city = CheckCity::with(&table, &["mayor"]);
    city.claude(json!({
        "args_append": ["review_model=claude-sonnet-5-5"]
    }));
    assert_eq!(city.found(0, 0, 0), ["level"]);
    // Above it: Opus is heavyweight.
    city.claude(json!({
        "args_append": ["review_model=claude-opus-5-5"]
    }));
    let lines = city.found(2, 0, 1);
    assert!(
        lines[0].starts_with("second-model: ") && lines[0].contains("claude-opus-5-5"),
        "{lines:?}"
    );
}

#[test]
fn check_reads_a_second_model_without_the_long_window_suffix_as_the_tables() {
    let table = check_table("middleweight", r#"["mayor"]"#)
        .replace("\"claude-sonnet-5-5\"", "\"claude-sonnet-5-5[1m]\"")
        .replace("\"claude-opus-5-5\"", "\"claude-opus-5-5[1m]\"");
    let mut city = CheckCity::with(&table, &["mayor"]);
    city.claude(json!({
        "args_append": ["review_model=claude-sonnet-5-5"]
    }));
    assert_eq!(city.found(0, 0, 0), ["level"]);
    city.claude(json!({
        "args_append": ["review_model=claude-opus-5-5"]
    }));
    let lines = city.found(2, 0, 1);
    assert!(
        lines[0].contains("claude-opus-5-5, above second's tier"),
        "{lines:?}"
    );
}

#[test]
fn check_reads_a_flag_followed_by_its_model_and_a_quoted_value() {
    let table = check_table("middleweight", r#"["mayor"]"#);
    let mut city = CheckCity::with(&table, &["mayor"]);
    // A quoted TOML string, as `-c review_model="..."` gives it, is level.
    city.claude(json!({
        "args_append": ["-c", "review_model=\"claude-sonnet-5-5\""]
    }));
    assert_eq!(city.found(0, 0, 0), ["level"]);
    // The two-word flag names the model in the next argument.
    city.claude(json!({
        "args_append": ["--fallback-model", "claude-opus-5-5"]
    }));
    let lines = city.found(2, 0, 1);
    assert!(
        lines[0].starts_with("second-model: ") && lines[0].contains("claude-opus-5-5"),
        "{lines:?}"
    );
    // And under `second = "none"` any such flag fails.
    let mut none = CheckCity::new();
    none.claude(json!({
        "args_append": ["--fallback-model", "claude-haiku-5-5"]
    }));
    let lines = none.found(2, 0, 1);
    assert!(
        lines[0].starts_with("second-model: ") && lines[0].contains("claude-haiku-5-5"),
        "{lines:?}"
    );
}

#[test]
fn check_fails_any_second_model_where_second_is_none() {
    let mut city = CheckCity::new();
    city.config["config"]["Agents"] =
        json!([{"name": "mayor", "advisorModel": "claude-haiku-5-5"}]);
    let lines = city.found(2, 0, 1);
    assert!(
        lines[0].starts_with("second-model: ") && lines[0].contains("claude-haiku-5-5"),
        "{lines:?}"
    );
}

#[test]
fn check_fails_the_subagent_model_force_variable_set_anywhere() {
    let mut city = CheckCity::new();
    city.claude(json!({
        "env": {"CLAUDE_CODE_SUBAGENT_MODEL_FORCE": "claude-opus-5-5"}
    }));
    let lines = city.found(2, 0, 1);
    assert!(
        lines[0].starts_with("force: ") && lines[0].contains("Providers.claude.env"),
        "{lines:?}"
    );
}

#[test]
fn a_table_that_cannot_be_read_whole_exits_two_with_its_line() {
    let text = format!("{POLICY_TABLE}\n[kinds.brainstorm]\ntier = \"middleweight\"\n");
    let city = PolicyCity::new(&text);
    let line = line_of(&text, "[kinds.brainstorm]");
    for args in [&["show"][..], &["resolve", "design"]] {
        let output = city.run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(&format!("capacity.toml:{line}:")),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

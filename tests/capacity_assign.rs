//! city-capacity: `route assign`, which chooses the providers a part's rig
//! implements and reviews on, by the meters' room and the proven models.

mod support;

use std::fs;
use std::process::Command;

use serde_json::{Map, Value, json};
use support::Harness;

/// A policy table: kinds with tiers, two providers.
const TABLE: &str = r#"dir = "state"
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

const NOW: &str = "2026-11-12T12:00:00Z";
const MERGE: &str = "cccccccccccccccccccccccccccccccccccccccc";

/// A city with the double answering the meter's readings,
/// the rig list, the convoy listing and the bead writes.
struct Assign {
    h: Harness,
    city: std::path::PathBuf,
    fixture: Map<String, Value>,
}

impl Assign {
    fn new() -> Self {
        Self::with(TABLE, &["claude", "codex"])
    }

    /// A city whose table is `table` and whose configuration has `providers`.
    fn with(table: &str, providers: &[&str]) -> Self {
        let h = Harness::new();
        h.link("gc");
        for provider in providers {
            h.link(provider);
        }
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        fs::write(city.join("capacity.toml"), table).unwrap();
        fs::write(
            city.join("city.toml"),
            "[workspace]\nprovider = \"claude\"\n",
        )
        .unwrap();
        fs::write(
            city.join("pack.toml"),
            "[imports.weforge-method]\nsource = \"https://example.invalid/weforge-method\"\nversion = \"sha:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n[imports.gc]\nsource = \"https://example.invalid/gascity-packs\"\nversion = \"sha:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"\n",
        )
        .unwrap();
        fs::create_dir(city.join("state")).unwrap();
        let mut assign = Self {
            h,
            city,
            fixture: Map::new(),
        };
        assign.answer(
            &["config", "show", "--json"],
            json!({"stdout": json!({"config": {"Providers": providers.iter().map(|p| (p.to_string(), json!({}))).collect::<Map<String, Value>>()}}).to_string()}),
        );
        let agents: Vec<_> = TABLE_ROLES
            .iter()
            .flat_map(|role| {
                [
                    json!({"qualified_name": role, "name": role}),
                    json!({"qualified_name": format!("workshop/{role}"), "dir": "workshop", "name": role}),
                ]
            })
            .collect();
        assign.answer(
            &["agent", "list", "--json"],
            json!({"stdout": json!({"agents": agents}).to_string()}),
        );
        assign.answer(
            &["rig", "list", "--json"],
            json!({"stdout": json!({"rigs": [
                {"name": "hq", "prefix": "city", "hq": true},
                {"name": "workshop", "prefix": "wk"}
            ]}).to_string()}),
        );
        // No convoy is slung in the rig.
        assign.answer(
            &[
                "bd", "--rig", "workshop", "list", "--all", "--json", "-n", "0",
            ],
            json!({"stdout": "[]"}),
        );
        assign.answer(&["reload", "--soft", "--timeout", "5m"], json!({}));
        assign
    }

    /// Codex's app-server says the account allows no ordinary use until
    /// Saturday.
    fn codex_used_up(&mut self) {
        let answer = json!({"id": 2, "result": {
            "ordinaryUsageAllowed": false,
            "rateLimits": {"primary": {"usedPercent": 100, "resetsAt": 1_798_322_246}}
        }});
        self.fixture.insert(
            json!(["codex", ["app-server"]]).to_string(),
            json!([{"stdout": format!("{answer}\n")}]),
        );
    }

    fn answer(&mut self, args: &[&str], answer: Value) {
        let mut full = vec!["--city".to_owned(), self.city.display().to_string()];
        full.extend(args.iter().map(|s| s.to_string()));
        self.fixture
            .insert(json!(["gc", full]).to_string(), json!([answer]));
    }

    /// The provider's meters, read at the run's time: the percent of its
    /// window gone through, with the window two days from its end.
    fn meter(&self, provider: &str, percent: u32) {
        self.meter_at(provider, percent, NOW);
    }

    /// The same, read at `at`: a reading more than two hours old is stale.
    fn meter_at(&self, provider: &str, percent: u32, at: &str) {
        let path = self.city.join("state/readings.jsonl");
        let mut text = fs::read_to_string(&path).unwrap_or_default();
        text += &json!({
            "at": at,
            "provider": provider,
            "meter": provider,
            "percent": percent,
            "resets_at": "2026-11-14T12:00:00Z",
            "window_seconds": 604800
        })
        .to_string();
        text += "\n";
        fs::write(path, text).unwrap();
    }

    /// The route proofs the store lists, closed and proved.
    fn proofs(&mut self, pairs: &[&str]) {
        let rows: Vec<_> = pairs
            .iter()
            .enumerate()
            .map(|(n, pairs)| {
                json!({"id": format!("proof-{n}"), "issue_type": "task", "status": "closed",
                    "labels": ["route-proof"], "created_at": NOW, "metadata": {
                    "weforge.capacity.proof.result": "proved",
                    "weforge.capacity.proof.pairs": pairs,
                    "weforge.capacity.proof.rig": "workshop",
                    "weforge.capacity.proof.merge": MERGE
                }})
            })
            .collect();
        self.answer(
            &[
                "bd",
                "list",
                "--label",
                "route-proof",
                "--all",
                "--json",
                "-n",
                "0",
            ],
            json!({"stdout": Value::Array(rows).to_string()}),
        );
    }

    /// The convoy listing the rig answers with.
    fn listing(&mut self, rows: Value) {
        self.answer(
            &[
                "bd", "--rig", "workshop", "list", "--all", "--json", "-n", "0",
            ],
            json!({"stdout": rows.to_string()}),
        );
    }

    /// A comment the part is expected to be given.
    fn comment(&mut self, part: &str, text: &str) {
        self.answer(
            &["bd", "--rig", "workshop", "comments", "add", part, text],
            json!({}),
        );
    }

    /// What the runs wrote: each comment, each update of a part and each
    /// reload, as the `gc` arguments after the city.
    fn writes(&self) -> Vec<String> {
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
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .filter(|call| {
                call.contains(" comments add ")
                    || call.starts_with("reload")
                    || (call.starts_with("bd ") && call.contains(" update "))
            })
            .collect()
    }

    /// The model the fragment gives an agent of the rig, or of the city when
    /// `rig` is `None`, where an entry of the assignment's gives one.
    fn model_of(&self, rig: Option<&str>, name: &str) -> Option<String> {
        let fragment = self.fragment();
        fragment["patches"]["agent"]
            .as_array()
            .unwrap()
            .iter()
            .rev()
            .find(|entry| {
                entry.get("rig").and_then(toml::Value::as_str) == rig
                    && entry["name"].as_str() == Some(name)
            })
            .map(|entry| {
                entry["option_defaults"]["model"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
    }

    fn nothing_written(&self) {
        assert!(
            !self.city.join("state/routes.json").exists(),
            "routes.json was written: {}",
            fs::read_to_string(self.city.join("state/routes.json")).unwrap_or_default()
        );
        assert!(!self.city.join("state/routes.toml").exists());
        assert_eq!(self.writes(), Vec::<String>::new());
    }

    fn run(&self, args: &[&str], code: i32) -> String {
        let fixture = self.h.root.path().join("answers.json");
        let mut answers = self.fixture.clone();
        for (provider, version) in [
            ("claude", "2.1.322 (Claude Code)\n"),
            ("codex", "codex-cli 0.167.0\n"),
            ("gemini", "gemini 1.0.0\n"),
        ] {
            answers
                .entry(json!([provider, ["--version"]]).to_string())
                .or_insert_with(|| json!([{"stdout": version}]));
        }
        fs::write(&fixture, Value::Object(answers).to_string()).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_weforge-capacity"))
            .args(["--city", self.city.to_str().unwrap(), "route", "assign"])
            .args(args)
            .current_dir(&self.city)
            .env_clear()
            .envs(self.h.env())
            .env("WEFORGE_NOW", NOW)
            .env("STUB_LOG", &self.h.log)
            .env("STUB_FIXTURE", fixture)
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.status.code(), Some(code), "{args:?}: {text}");
        text
    }

    fn saved(&self) -> Value {
        serde_json::from_str(&fs::read_to_string(self.city.join("state/routes.json")).unwrap())
            .unwrap()
    }

    fn fragment(&self) -> toml::Value {
        toml::from_str(&fs::read_to_string(self.city.join("state/routes.toml")).unwrap()).unwrap()
    }
}

const TABLE_ROLES: [&str; 18] = [
    "mayor",
    "weforge-method.liaison",
    "gc.run-operator",
    "gc.implementation-worker",
    "gc.publisher",
    "superpowers.implementer",
    "superpowers.finisher",
    "superpowers.review-fixer",
    "gc.implementation-reviewer",
    "gc.design-implementation-reviewer",
    "gc.design-test-risk-reviewer",
    "gc.quality-judge",
    "gc.review-synthesizer",
    "superpowers.code-reviewer",
    "superpowers.code-quality-reviewer",
    "superpowers.plan-reviewer",
    "superpowers.spec-reviewer",
    "dog",
];

#[test]
fn of_two_providers_the_one_with_more_room_implements_and_the_other_reviews() {
    let mut a = Assign::new();
    // Claude has 80 points left and Codex 40.
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-5@high review=gpt-6.1-terra@high"]);
    a.answer(
        &[
            "bd",
            "--rig",
            "workshop",
            "comments",
            "add",
            "wk-abc",
            "Assigned: implement claude-sonnet-5-5@high on claude, review gpt-6.1-terra@high on codex (2026-11-12T12:00:00Z)",
        ],
        json!({}),
    );

    let text = a.run(&["wk-abc"], 0);

    assert!(
        text.contains(
            "assigned: workshop implement claude-sonnet-5-5@high on claude, review gpt-6.1-terra@high on codex"
        ),
        "{text}"
    );
    assert!(text.contains("meter: claude "), "{text}");
    assert!(text.contains("meter: codex "), "{text}");
    assert!(text.contains("recorded: wk-abc"), "{text}");
    assert!(text.contains("reloaded: soft"), "{text}");

    // What it leaves standing in the routes state, and in the fragment.
    let assignment = &a.saved()["assignments"]["workshop"];
    assert_eq!(assignment["implement"], "claude");
    assert_eq!(assignment["review"], "codex");
    assert_eq!(assignment["part"], "wk-abc");
    assert_eq!(assignment["at"], NOW);
    let fragment = a.fragment();
    let entries = fragment["patches"]["agent"].as_array().unwrap();
    let implementer = entries
        .iter()
        .find(|entry| {
            entry.get("rig").and_then(toml::Value::as_str) == Some("workshop")
                && entry["name"].as_str() == Some("superpowers.implementer")
        })
        .expect("an implementer entry for the rig");
    assert_eq!(
        implementer["option_defaults"]["model"].as_str(),
        Some("claude-sonnet-5-5")
    );
    let reviewer = entries
        .iter()
        .find(|entry| {
            entry.get("rig").and_then(toml::Value::as_str) == Some("workshop")
                && entry["name"].as_str() == Some("superpowers.code-reviewer")
        })
        .expect("a reviewer entry for the rig");
    assert_eq!(
        reviewer["option_defaults"]["model"].as_str(),
        Some("gpt-6.1-terra")
    );
}

/// A city made from the template includes `routes.toml` at its root, so an
/// assignment writes that file and keeps its state in the table's directory.
#[test]
fn an_assignment_writes_the_file_city_toml_includes() {
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-5@high review=gpt-6.1-terra@high"]);
    a.answer(
        &[
            "bd",
            "--rig",
            "workshop",
            "comments",
            "add",
            "wk-abc",
            "Assigned: implement claude-sonnet-5-5@high on claude, review gpt-6.1-terra@high on codex (2026-11-12T12:00:00Z)",
        ],
        json!({}),
    );
    fs::write(
        a.city.join("city.toml"),
        "include = [\"routes.toml\"]\n\n[workspace]\nprovider = \"claude\"\n",
    )
    .unwrap();

    a.run(&["wk-abc"], 0);

    let rooted = fs::read_to_string(a.city.join("routes.toml")).unwrap();
    assert!(rooted.contains("superpowers.implementer"), "{rooted}");
    assert!(!a.city.join("state/routes.toml").exists());
    assert_eq!(a.saved()["assignments"]["workshop"]["part"], "wk-abc");
}

const SOLE: &str =
    "implement claude-sonnet-5-5@high on claude, review claude-sonnet-5-5@high on claude";
const BOTH: &str = "implement claude-sonnet-5-5@high on claude, review gpt-6.1-terra@high on codex";
const STAMP: &str = "(2026-11-12T12:00:00Z)";

/// The table with the codex provider and its models taken out.
fn only_claude() -> String {
    TABLE
        .replace("[providers.codex]\nreader = \"codex-session-files\"\n", "")
        .lines()
        .filter(|line| !line.starts_with("codex = "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The table with a third provider, `gemini`, beside the other two.
fn three_providers() -> String {
    let mut table = TABLE.replace(
        "[providers.codex]\nreader = \"codex-session-files\"\n",
        "[providers.codex]\nreader = \"codex-session-files\"\n[providers.gemini]\nreader = \"codex-session-files\"\n",
    );
    for (class, id) in [
        ("premium", "gem-ultra"),
        ("heavyweight", "gem-pro"),
        ("middleweight", "gem-flash"),
        ("lightweight", "gem-lite"),
    ] {
        let at = table.find(&format!("[classes.{class}]")).unwrap();
        let end = at + table[at..].find("\n[").unwrap_or(table[at..].len());
        table.insert_str(
            end,
            &format!("\ngemini = {{ id = \"{id}\", name = \"{id}\", effort = \"high\" }}"),
        );
    }
    table
}

#[test]
fn of_one_provider_both_kinds_run_on_it_and_the_form_says_why() {
    let mut a = Assign::with(&only_claude(), &["claude"]);
    a.meter("claude", 20);
    a.proofs(&["implement=claude-sonnet-5-5@high review=claude-sonnet-5-5@high"]);
    a.comment("wk-abc", &format!("Assigned: {SOLE} {STAMP}"));

    let text = a.run(&["wk-abc"], 0);

    assert!(
        text.contains(&format!("assigned: workshop {SOLE}")),
        "{text}"
    );
    assert!(
        text.contains("one model: claude is the city's only provider"),
        "{text}"
    );
    let assignment = &a.saved()["assignments"]["workshop"];
    assert_eq!(assignment["implement"], "claude");
    assert_eq!(assignment["review"], "claude");
}

#[test]
fn of_three_providers_the_two_with_most_room_take_the_kinds() {
    let mut a = Assign::with(&three_providers(), &["claude", "codex", "gemini"]);
    // Claude has most room, then gemini; codex has the least.
    a.meter("claude", 20);
    a.meter("gemini", 40);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-5@high review=gem-flash@high"]);
    a.comment(
        "wk-abc",
        &format!(
            "Assigned: implement claude-sonnet-5-5@high on claude, review gem-flash@high on gemini {STAMP}"
        ),
    );

    let text = a.run(&["wk-abc"], 0);

    assert!(
        text.contains(
            "assigned: workshop implement claude-sonnet-5-5@high on claude, review gem-flash@high on gemini"
        ),
        "{text}"
    );
    for provider in ["claude", "codex", "gemini"] {
        assert!(text.contains(&format!("meter: {provider} ")), "{text}");
    }
    assert_eq!(a.saved()["assignments"]["workshop"]["review"], "gemini");
    assert_eq!(
        a.model_of(Some("workshop"), "superpowers.code-reviewer")
            .as_deref(),
        Some("gem-flash")
    );
}

#[test]
fn a_provider_that_takes_only_one_kind_still_finds_the_pair_of_two() {
    // Review sits at the heavyweight tier, which codex has no model at: codex
    // can implement but not review, though it has the least room.
    let table = TABLE
        .replace(
            "[kinds.review]\ntier = \"middleweight\"",
            "[kinds.review]\ntier = \"heavyweight\"",
        )
        .replace(
            "codex = { id = \"gpt-6.1-sol\", name = \"Sol\", effort = \"high\" }\n",
            "",
        );
    let mut a = Assign::with(&table, &["claude", "codex"]);
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=gpt-6.1-terra@high review=claude-opus-5-5@high"]);
    a.comment(
        "wk-abc",
        &format!(
            "Assigned: implement gpt-6.1-terra@high on codex, review claude-opus-5-5@high on claude {STAMP}"
        ),
    );

    let text = a.run(&["wk-abc"], 0);

    assert!(
        text.contains(
            "assigned: workshop implement gpt-6.1-terra@high on codex, review claude-opus-5-5@high on claude"
        ),
        "{text}"
    );
    assert!(!text.contains("one model"), "{text}");
}

#[test]
fn a_stale_meter_is_chosen_after_every_fresh_one() {
    let mut a = Assign::with(&three_providers(), &["claude", "codex", "gemini"]);
    a.meter("claude", 20);
    a.meter("gemini", 40);
    // Codex's reading is six hours old, past the two the table allows; it
    // would have the most room if it counted.
    a.meter_at("codex", 5, "2026-11-12T06:00:00Z");
    a.proofs(&["implement=claude-sonnet-5-5@high review=gem-flash@high"]);
    a.comment(
        "wk-abc",
        &format!(
            "Assigned: implement claude-sonnet-5-5@high on claude, review gem-flash@high on gemini {STAMP}"
        ),
    );

    let text = a.run(&["wk-abc"], 0);

    assert!(text.contains("meter: codex stale"), "{text}");
    assert!(text.contains("review gem-flash@high on gemini"), "{text}");
}

#[test]
fn with_no_fresh_reading_nothing_is_chosen_and_nothing_is_written() {
    let mut a = Assign::new();
    a.meter_at("claude", 20, "2026-11-12T06:00:00Z");
    a.meter_at("codex", 60, "2026-11-12T06:00:00Z");
    a.proofs(&["implement=claude-sonnet-5-5@high review=gpt-6.1-terra@high"]);

    let text = a.run(&["wk-abc"], 2);

    assert!(text.contains("meter: claude stale"), "{text}");
    assert!(text.contains("meter: codex stale"), "{text}");
    assert!(text.contains("--implement and --review"), "{text}");
    a.nothing_written();
}

#[test]
fn with_no_fresh_reading_the_mayor_may_still_name_the_providers() {
    let mut a = Assign::new();
    a.meter_at("claude", 20, "2026-11-12T06:00:00Z");
    a.meter_at("codex", 60, "2026-11-12T06:00:00Z");
    a.proofs(&["implement=gpt-6.1-terra@high review=claude-sonnet-5-5@high"]);
    a.comment(
        "wk-abc",
        &format!(
            "Assigned: implement gpt-6.1-terra@high on codex, review claude-sonnet-5-5@high on claude {STAMP}; named: both are idle"
        ),
    );

    let text = a.run(
        &[
            "wk-abc",
            "--implement",
            "codex",
            "--review",
            "claude",
            "--reason",
            "both are idle",
        ],
        0,
    );

    assert!(
        text.contains(
            "assigned: workshop implement gpt-6.1-terra@high on codex, review claude-sonnet-5-5@high on claude"
        ),
        "{text}"
    );
    assert_eq!(a.saved()["assignments"]["workshop"]["implement"], "codex");
}

#[test]
fn a_provider_with_no_room_is_not_chosen_while_another_can_take_the_kind() {
    let mut a = Assign::new();
    // Claude is used up.
    a.meter("claude", 100);
    a.meter("codex", 20);
    a.proofs(&["implement=gpt-6.1-terra@high review=gpt-6.1-terra@high"]);
    a.comment(
        "wk-abc",
        &format!(
            "Assigned: implement gpt-6.1-terra@high on codex, review gpt-6.1-terra@high on codex {STAMP}"
        ),
    );

    let text = a.run(&["wk-abc"], 0);

    assert!(text.contains("meter: claude no room"), "{text}");
    assert!(
        text.contains(
            "assigned: workshop implement gpt-6.1-terra@high on codex, review gpt-6.1-terra@high on codex"
        ),
        "{text}"
    );
    assert!(text.contains("one model: claude has no room"), "{text}");
}

fn build(convoy: Value, drain: Value) -> Value {
    json!([
        {"id": "wk-c1", "title": "the policy build", "status": "open", "metadata": convoy},
        drain
    ])
}

fn slung() -> Value {
    json!({"gc.plan.kind": "convoy", "gc.execution_routed_to": "workshop/superpowers.implementer"})
}

fn draining(status: &str) -> Value {
    json!({"id": "wk-d1", "status": status, "metadata": {"gc.kind": "drain", "gc.parent_convoy_id": "wk-c1"}})
}

/// A rig that was assigned wk-abc, with a first assignment standing.
fn assigned_once() -> Assign {
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-5@high review=gpt-6.1-terra@high"]);
    a.comment("wk-abc", &format!("Assigned: {BOTH} {STAMP}"));
    a.run(&["wk-abc"], 0);
    a
}

#[test]
fn a_rig_with_a_build_running_keeps_its_assignment() {
    let mut a = assigned_once();
    a.listing(build(slung(), draining("in_progress")));

    // The standing assignment is the rig's, whichever part is asked for, and
    // even where the meters would now choose otherwise.
    a.meter("claude", 90);
    a.meter("codex", 5);
    let text = a.run(&["wk-def"], 0);

    assert!(
        text.contains(&format!("assigned: workshop {BOTH}")),
        "{text}"
    );
    assert!(
        text.contains("stands: workshop runs the policy build; the new build runs on it"),
        "{text}"
    );
    assert!(!text.contains("recorded:"), "{text}");
    assert_eq!(a.saved()["assignments"]["workshop"]["part"], "wk-abc");
    assert_eq!(
        a.writes().len(),
        2,
        "the first assignment's comment and reload: {:?}",
        a.writes()
    );
}

#[test]
fn a_parked_build_open_and_slung_still_holds_the_rig() {
    let mut a = assigned_once();
    a.listing(build(slung(), draining("open")));

    let text = a.run(&["wk-def"], 0);

    assert!(
        text.contains("stands: workshop runs the policy build"),
        "{text}"
    );
    assert_eq!(a.saved()["assignments"]["workshop"]["part"], "wk-abc");
}

#[test]
fn a_stopped_build_and_a_derived_unslung_convoy_do_not_hold_the_rig() {
    for rows in [
        // Stopped: its convoy stays open and its drain is closed.
        build(slung(), draining("closed")),
        // Derived and not yet slung: it carries no route.
        build(json!({"gc.plan.kind": "convoy"}), draining("open")),
    ] {
        let mut a = assigned_once();
        a.listing(rows);
        a.comment("wk-def", &format!("Assigned: {BOTH} {STAMP}"));

        let text = a.run(&["wk-def"], 0);

        assert!(text.contains("recorded: wk-def"), "{text}");
        assert!(!text.contains("stands:"), "{text}");
        assert_eq!(a.saved()["assignments"]["workshop"]["part"], "wk-def");
    }
}

#[test]
fn a_chosen_model_not_proven_names_the_proof_to_run_and_changes_nothing() {
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&[]);

    let text = a.run(&["wk-abc"], 0);

    assert!(
        text.contains(
            "prove: route prove --rig workshop implement=claude-sonnet-5-5 review=gpt-6.1-terra"
        ),
        "{text}"
    );
    assert!(!text.contains("assigned:"), "{text}");
    a.nothing_written();
}

#[test]
fn a_proof_of_an_older_release_assigns_without_a_new_proof() {
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-4@high review=gpt-6-terra@high"]);
    a.answer(
        &[
            "bd",
            "--rig",
            "workshop",
            "comments",
            "add",
            "wk-abc",
            "Assigned: implement claude-sonnet-5-5@high on claude, review gpt-6.1-terra@high on codex (2026-11-12T12:00:00Z)",
        ],
        json!({}),
    );

    let text = a.run(&["wk-abc"], 0);

    assert!(!text.contains("prove:"), "{text}");
    assert!(
        text.contains(
            "assigned: workshop implement claude-sonnet-5-5@high on claude, review gpt-6.1-terra@high on codex"
        ),
        "{text}"
    );
    assert!(a.saved()["assignments"]["workshop"].is_object(), "{text}");
}

#[test]
fn a_named_provider_is_chosen_whatever_the_room_and_needs_a_reason() {
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=gpt-6.1-terra@high review=claude-sonnet-5-5@high"]);

    // Named without a reason: refused, and nothing is written.
    let text = a.run(&["wk-abc", "--implement", "codex"], 2);
    assert!(text.contains("--reason is required"), "{text}");
    a.nothing_written();

    a.comment(
        "wk-abc",
        &format!(
            "Assigned: implement gpt-6.1-terra@high on codex, review claude-sonnet-5-5@high on claude {STAMP}; named: codex is idle"
        ),
    );
    let text = a.run(
        &[
            "wk-abc",
            "--implement",
            "codex",
            "--reason",
            "codex is idle",
        ],
        0,
    );
    assert!(
        text.contains(
            "assigned: workshop implement gpt-6.1-terra@high on codex, review claude-sonnet-5-5@high on claude"
        ),
        "{text}"
    );
    assert_eq!(a.saved()["assignments"]["workshop"]["implement"], "codex");
}

#[test]
fn a_named_provider_without_a_model_at_the_kinds_tier_is_refused() {
    let table = TABLE
        .replace(
            "[kinds.review]\ntier = \"middleweight\"",
            "[kinds.review]\ntier = \"heavyweight\"",
        )
        .replace(
            "codex = { id = \"gpt-6.1-sol\", name = \"Sol\", effort = \"high\" }\n",
            "",
        );
    let a = Assign::with(&table, &["claude", "codex"]);
    a.meter("claude", 20);
    a.meter("codex", 60);

    let text = a.run(&["wk-abc", "--review", "codex", "--reason", "idle"], 2);

    assert!(
        text.contains("codex has no model at review's tier"),
        "{text}"
    );
    a.nothing_written();
}

#[test]
fn a_move_takes_the_model_a_tier_up_or_down_and_reaches_the_fragment() {
    // Up: implement on claude moves from Sonnet to Opus.
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-opus-5-5@high review=gpt-6.1-terra@high"]);
    a.comment(
        "wk-abc",
        &format!(
            "Assigned: implement claude-opus-5-5@high on claude, review gpt-6.1-terra@high on codex {STAMP}"
        ),
    );
    a.comment("wk-abc", "Moved: implement up: a hard migration");
    a.answer(
        &[
            "bd",
            "--rig",
            "workshop",
            "update",
            "wk-abc",
            "--set-metadata",
            "weforge.policy.moved=implement:up",
        ],
        json!({}),
    );
    let text = a.run(
        &[
            "wk-abc",
            "--move",
            "implement=up",
            "--reason",
            "a hard migration",
        ],
        0,
    );
    assert!(
        text.contains(
            "assigned: workshop implement claude-opus-5-5@high on claude, review gpt-6.1-terra@high on codex"
        ),
        "{text}"
    );
    assert_eq!(
        a.saved()["assignments"]["workshop"]["moves"]["implement"],
        "up"
    );
    assert_eq!(
        a.model_of(Some("workshop"), "superpowers.implementer")
            .as_deref(),
        Some("claude-opus-5-5")
    );
    // The review it did not move stays at its tier.
    assert_eq!(
        a.model_of(Some("workshop"), "superpowers.code-reviewer")
            .as_deref(),
        Some("gpt-6.1-terra")
    );
    // The record of what the reload put in force: an `applied` line
    // with the agents' models after the assignment.
    let log = fs::read_to_string(a.city.join("state/policy.jsonl")).unwrap();
    let applied: Value = log
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .rfind(|line| line["door"] == "applied")
        .expect("an applied line");
    let held = |name: &str| {
        applied["agents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|agent| agent["agent"] == format!("workshop/{name}").as_str())
            .map(|agent| agent["model"].as_str().unwrap().to_owned())
    };
    assert_eq!(
        held("superpowers.implementer").as_deref(),
        Some("claude-opus-5-5")
    );
    assert_eq!(
        held("superpowers.code-reviewer").as_deref(),
        Some("gpt-6.1-terra")
    );

    // The assignment stands with its move while a build runs on it.
    a.listing(build(slung(), draining("in_progress")));
    let text = a.run(&["wk-def"], 0);
    assert!(
        text.contains("implement claude-opus-5-5@high on claude"),
        "{text}"
    );
    assert!(text.contains("stands: workshop"), "{text}");

    // Down: review on codex moves from Terra to Luna.
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-5@high review=gpt-6-luna@high"]);
    a.comment(
        "wk-abc",
        &format!(
            "Assigned: implement claude-sonnet-5-5@high on claude, review gpt-6-luna@high on codex {STAMP}"
        ),
    );
    a.comment("wk-abc", "Moved: review down: a small change");
    a.answer(
        &[
            "bd",
            "--rig",
            "workshop",
            "update",
            "wk-abc",
            "--set-metadata",
            "weforge.policy.moved=review:down",
        ],
        json!({}),
    );
    let text = a.run(
        &[
            "wk-abc",
            "--move",
            "review=down",
            "--reason",
            "a small change",
        ],
        0,
    );
    assert!(text.contains("review gpt-6-luna@high on codex"), "{text}");
    assert_eq!(
        a.model_of(Some("workshop"), "superpowers.code-reviewer")
            .as_deref(),
        Some("gpt-6-luna")
    );
    assert_eq!(
        a.model_of(Some("workshop"), "superpowers.implementer")
            .as_deref(),
        Some("claude-sonnet-5-5")
    );
}

/// The table with some of codex's models taken out, so its classes are sparse.
fn codex_without(models: &[&str]) -> String {
    let mut table = TABLE.to_owned();
    for model in models {
        let line = table
            .lines()
            .find(|line| line.starts_with("codex = ") && line.contains(model))
            .expect("a codex model in the table")
            .to_owned();
        table = table.replace(&format!("{line}\n"), "");
    }
    table
}

fn moved_marks(a: &mut Assign, kind: &str, direction: &str, reason: &str) {
    a.comment("wk-abc", &format!("Moved: {kind} {direction}: {reason}"));
    a.answer(
        &[
            "bd",
            "--rig",
            "workshop",
            "update",
            "wk-abc",
            "--set-metadata",
            &format!("weforge.policy.moved={kind}:{direction}"),
        ],
        json!({}),
    );
}

#[test]
fn a_move_up_takes_the_next_class_that_holds_a_model_on_the_provider() {
    // Codex holds no heavyweight model: up from middleweight is premium there.
    let table = codex_without(&["gpt-6.1-sol"]);
    let mut a = Assign::with(&table, &["claude", "codex"]);
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=gpt-6-astra@high review=claude-sonnet-5-5@high"]);
    a.comment(
        "wk-abc",
        &format!(
            "Assigned: implement gpt-6-astra@high on codex, review claude-sonnet-5-5@high on claude {STAMP}; named: complex"
        ),
    );
    moved_marks(&mut a, "implement", "up", "complex");
    let text = a.run(
        &[
            "wk-abc",
            "--implement",
            "codex",
            "--move",
            "implement=up",
            "--reason",
            "complex",
        ],
        0,
    );
    assert!(
        text.contains("implement gpt-6-astra@high on codex"),
        "{text}"
    );
    assert!(
        text.contains("review claude-sonnet-5-5@high on claude"),
        "{text}"
    );
    assert_eq!(
        a.saved()["assignments"]["workshop"]["moves"]["implement"],
        "up"
    );
    assert_eq!(
        a.model_of(Some("workshop"), "superpowers.implementer")
            .as_deref(),
        Some("gpt-6-astra")
    );
    assert_eq!(
        a.model_of(Some("workshop"), "superpowers.code-reviewer")
            .as_deref(),
        Some("claude-sonnet-5-5")
    );

    // The assignment stands with the moved model while a build runs on it.
    a.listing(build(slung(), draining("in_progress")));
    let text = a.run(&["wk-def"], 0);
    assert!(
        text.contains("implement gpt-6-astra@high on codex"),
        "{text}"
    );
    assert!(text.contains("stands: workshop"), "{text}");
}

#[test]
fn a_move_down_takes_the_next_class_that_holds_a_model_on_the_provider() {
    // Review takes the premium tier here, and codex holds no heavyweight
    // model: down from premium is middleweight.
    let table = codex_without(&["gpt-6.1-sol"]).replace(
        "[kinds.review]\ntier = \"middleweight\"",
        "[kinds.review]\ntier = \"premium\"",
    );
    let mut a = Assign::with(&table, &["claude", "codex"]);
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-5@high review=gpt-6.1-terra@high"]);
    a.comment(
        "wk-abc",
        &format!(
            "Assigned: implement claude-sonnet-5-5@high on claude, review gpt-6.1-terra@high on codex {STAMP}; named: small"
        ),
    );
    moved_marks(&mut a, "review", "down", "small");
    let text = a.run(
        &[
            "wk-abc",
            "--review",
            "codex",
            "--move",
            "review=down",
            "--reason",
            "small",
        ],
        0,
    );
    assert!(
        text.contains("review gpt-6.1-terra@high on codex"),
        "{text}"
    );
    assert_eq!(
        a.model_of(Some("workshop"), "superpowers.code-reviewer")
            .as_deref(),
        Some("gpt-6.1-terra")
    );

    a.listing(build(slung(), draining("in_progress")));
    let text = a.run(&["wk-def"], 0);
    assert!(
        text.contains("review gpt-6.1-terra@high on codex"),
        "{text}"
    );
    assert!(text.contains("stands: workshop"), "{text}");
}

#[test]
fn a_provider_with_no_class_in_the_direction_of_a_move_cannot_take_the_kind() {
    // Codex holds nothing above middleweight, so a move up leaves it out and
    // the kind goes to claude; naming codex is refused.
    let table = codex_without(&["gpt-6-astra", "gpt-6.1-sol"]);
    let mut a = Assign::with(&table, &["claude", "codex"]);
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&[]);
    let text = a.run(
        &[
            "wk-abc",
            "--implement",
            "codex",
            "--move",
            "implement=up",
            "--reason",
            "complex",
        ],
        2,
    );
    assert!(text.contains("codex has no model"), "{text}");
    assert!(text.contains("moved up"), "{text}");
    a.nothing_written();
}

#[test]
fn a_move_is_refused_without_a_reason_or_past_the_ends_of_the_tiers() {
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&[]);
    let text = a.run(&["wk-abc", "--move", "implement=up"], 2);
    assert!(text.contains("--reason is required"), "{text}");
    let text = a.run(&["wk-abc", "--move", "upkeep=up", "--reason", "x"], 2);
    assert!(text.contains("cannot move upkeep"), "{text}");
    a.nothing_written();
}

#[test]
fn the_part_is_given_a_comment_and_a_second_assignment_adds_one_and_replaces_nothing() {
    let mut a = assigned_once();
    let first = a.writes();
    assert_eq!(
        first,
        vec![
            format!("bd --rig workshop comments add wk-abc Assigned: {BOTH} {STAMP}"),
            "reload --soft --timeout 5m".to_owned()
        ]
    );
    a.comment("wk-abc", &format!("Assigned: {BOTH} {STAMP}"));

    // The same part, assigned again.
    let text = a.run(&["wk-abc"], 0);

    assert!(text.contains("recorded: wk-abc"), "{text}");
    let comments: Vec<_> = a
        .writes()
        .into_iter()
        .filter(|call| call.contains(" comments add wk-abc "))
        .collect();
    assert_eq!(comments.len(), 2, "{comments:?}");
    // No write of the bead other than comments: nothing replaced.
    assert!(
        a.writes().iter().all(|call| !call.contains(" update ")),
        "{:?}",
        a.writes()
    );
}

#[test]
fn city_assigns_upkeep_alone_and_writes_nothing_on_a_part() {
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["upkeep=claude-sonnet-5-5@high"]);

    let text = a.run(&["city"], 0);

    assert!(
        text.contains("assigned: city upkeep claude-sonnet-5-5@high on claude"),
        "{text}"
    );
    assert!(text.contains("reloaded: soft"), "{text}");
    let assignment = &a.saved()["assignments"]["city"];
    assert_eq!(assignment["upkeep"], "claude");
    assert!(assignment.get("implement").is_none(), "{assignment}");
    assert_eq!(
        a.model_of(None, "dog").as_deref(),
        Some("claude-sonnet-5-5")
    );
    assert!(
        a.writes().iter().all(|call| !call.contains("comments")),
        "{:?}",
        a.writes()
    );

    let text = a.run(&["city", "--implement", "claude", "--reason", "x"], 2);
    assert!(text.contains("upkeep alone"), "{text}");
    let text = a.run(&["city", "--upkeep", "claude"], 2);
    assert!(text.contains("--reason is required"), "{text}");
    let text = a.run(&["workshop-1", "--upkeep", "claude", "--reason", "x"], 2);
    assert!(text.contains("names the city's upkeep provider"), "{text}");
}

#[test]
fn city_upkeep_with_every_reading_stale_is_refused_until_the_mayor_names_the_provider() {
    let mut a = Assign::new();
    a.proofs(&["upkeep=claude-sonnet-5-5@high"]);

    // No meter has a reading: the rule chooses nothing, and says what to run.
    let text = a.run(&["city"], 2);
    assert!(text.contains("no provider has a fresh reading"), "{text}");
    assert!(text.contains("--upkeep"), "{text}");
    a.nothing_written();

    // A provider named without a reason is refused.
    let text = a.run(&["city", "--upkeep", "claude"], 2);
    assert!(text.contains("--reason is required"), "{text}");
    a.nothing_written();

    // A named provider whose model is unproven at the tier is not assigned: the
    // proof to run is named and nothing changes.
    let text = a.run(
        &["city", "--upkeep", "codex", "--reason", "stale meters"],
        0,
    );
    assert!(text.contains("prove: route prove --rig city"), "{text}");
    a.nothing_written();

    // Named with a reason, the provider takes upkeep although no reading is fresh.
    let text = a.run(
        &["city", "--upkeep", "claude", "--reason", "stale meters"],
        0,
    );
    assert!(
        text.contains("assigned: city upkeep claude-sonnet-5-5@high on claude"),
        "{text}"
    );
    assert_eq!(a.saved()["assignments"]["city"]["upkeep"], "claude");
}

/// The roles of the review kind in `TABLE`.
const REVIEWERS: [&str; 9] = [
    "gc.implementation-reviewer",
    "gc.design-implementation-reviewer",
    "gc.design-test-risk-reviewer",
    "gc.quality-judge",
    "gc.review-synthesizer",
    "superpowers.code-reviewer",
    "superpowers.code-quality-reviewer",
    "superpowers.plan-reviewer",
    "superpowers.spec-reviewer",
];

/// A table naming codex, in a city whose configuration holds claude alone:
/// the fragment writes no entry for codex, so it can be assigned nothing.
fn claude_only_configured() -> Assign {
    let a = Assign::with(TABLE, &["claude"]);
    a.meter("claude", 60);
    a.meter("codex", 10);
    a
}

#[test]
fn a_provider_the_configuration_lacks_is_not_chosen_though_it_has_the_most_room() {
    let mut a = claude_only_configured();
    a.proofs(&["implement=claude-sonnet-5-5@high review=claude-sonnet-5-5@high"]);
    a.comment("wk-abc", &format!("Assigned: {SOLE} {STAMP}"));

    let text = a.run(&["wk-abc"], 0);

    assert!(
        text.contains(&format!("assigned: workshop {SOLE}")),
        "{text}"
    );
    assert!(!text.contains("codex"), "{text}");
    let assignment = &a.saved()["assignments"]["workshop"];
    assert_eq!(assignment["implement"], "claude");
    assert_eq!(assignment["review"], "claude");
    // What is reported stands in the configuration the agents run.
    assert_eq!(
        a.model_of(Some("workshop"), "superpowers.code-reviewer")
            .as_deref(),
        Some("claude-sonnet-5-5")
    );
}

#[test]
fn a_named_provider_the_configuration_lacks_is_refused_and_nothing_is_written() {
    let mut a = claude_only_configured();
    a.proofs(&["implement=claude-sonnet-5-5@high review=gpt-6.1-terra@high"]);

    let text = a.run(
        &["wk-abc", "--review", "codex", "--reason", "codex is idle"],
        2,
    );

    assert!(
        text.contains("codex is absent from the resolved city configuration"),
        "{text}"
    );
    a.nothing_written();
}

#[test]
fn a_standing_assignment_is_left_as_it_was_where_a_refused_one_is_asked() {
    let mut a = Assign::with(TABLE, &["claude", "codex"]);
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-5@high review=gpt-6.1-terra@high"]);
    a.comment("wk-abc", &format!("Assigned: {BOTH} {STAMP}"));
    a.run(&["wk-abc"], 0);
    let before = fs::read_to_string(a.city.join("state/routes.json")).unwrap();
    let writes = a.writes();

    // The configuration loses codex; naming it is refused.
    a.answer(
        &["config", "show", "--json"],
        json!({"stdout": json!({"config": {"Providers": {"claude": {}}}}).to_string()}),
    );
    let text = a.run(
        &["wk-abc", "--review", "codex", "--reason", "codex is idle"],
        2,
    );

    assert!(
        text.contains("absent from the resolved city configuration"),
        "{text}"
    );
    assert_eq!(
        fs::read_to_string(a.city.join("state/routes.json")).unwrap(),
        before
    );
    assert_eq!(a.writes(), writes);
}

#[test]
fn city_upkeep_is_not_given_to_a_provider_the_configuration_lacks() {
    let mut a = claude_only_configured();
    // Codex has the room; claude alone is configured.
    a.proofs(&["upkeep=claude-sonnet-5-5@high"]);

    let text = a.run(&["city"], 0);

    assert!(
        text.contains("assigned: city upkeep claude-sonnet-5-5@high on claude"),
        "{text}"
    );
    assert_eq!(a.saved()["assignments"]["city"]["upkeep"], "claude");
    assert_eq!(
        a.model_of(None, "dog").as_deref(),
        Some("claude-sonnet-5-5")
    );

    let text = a.run(&["city", "--implement", "codex", "--reason", "x"], 2);
    assert!(text.contains("upkeep alone"), "{text}");
    let text = a.run(&["city", "--upkeep", "codex", "--reason", "x"], 2);
    assert!(
        text.contains("absent from the resolved city configuration"),
        "{text}"
    );
}

#[test]
fn a_kind_with_no_agent_in_the_rig_is_refused_and_nothing_is_written() {
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-5@high review=gpt-6.1-terra@high"]);
    // The listing holds no reviewer of the workshop.
    let agents: Vec<_> = TABLE_ROLES
        .iter()
        .filter(|role| !REVIEWERS.contains(role))
        .map(|role| json!({"qualified_name": format!("workshop/{role}"), "dir": "workshop", "name": role}))
        .collect();
    a.answer(
        &["agent", "list", "--json"],
        json!({"stdout": json!({"agents": agents}).to_string()}),
    );

    let text = a.run(&["wk-abc"], 2);

    assert!(
        text.contains("route target review is absent from workshop"),
        "{text}"
    );
    a.nothing_written();
}

#[test]
fn an_assignment_whose_reload_is_not_answered_records_its_fragment_and_fails() {
    // The fragment is written, and `gc session new` reads it at once, so the
    // record's line is written though no reload loaded it, and says so.
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-5@high review=gpt-6.1-terra@high"]);
    a.comment("wk-abc", &format!("Assigned: {BOTH} {STAMP}"));
    a.answer(
        &["reload", "--soft", "--timeout", "5m"],
        json!({"code": 1, "stderr": "gc: the city is not running\n"}),
    );
    a.run(&["wk-abc"], 1);
    let log = fs::read_to_string(a.city.join("state/policy.jsonl")).unwrap();
    let applied: Vec<Value> = log
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["door"] == "applied")
        .collect();
    assert_eq!(applied.len(), 1, "{log}");
    assert_eq!(applied[0]["loaded"], false, "{log}");
    assert!(applied[0]["written"].as_str().is_some(), "{log}");
}

const PAID: &str = "refused: codex is used up until Sat 21:57Z, and a run would be paid";

/// The kept readings may still give Codex room; its own word holds over them.
#[test]
fn no_assignment_is_made_on_codex_while_a_run_there_would_be_paid() {
    for (args, proof) in [
        // Chosen by the meters.
        (
            &["wk-abc"][..],
            "implement=claude-sonnet-5-5@high review=gpt-6.1-terra@high",
        ),
        // Named by the Mayor.
        (
            &["wk-abc", "--implement", "codex", "--reason", "x"],
            "implement=gpt-6.1-terra@high review=claude-sonnet-5-5@high",
        ),
        (
            &["city", "--upkeep", "codex", "--reason", "x"],
            "upkeep=gpt-6.1-terra@high",
        ),
    ] {
        let mut a = Assign::new();
        a.meter("claude", 20);
        a.meter("codex", 60);
        a.proofs(&[proof]);
        a.codex_used_up();

        let text = a.run(args, 2);

        assert!(text.contains(PAID), "{args:?}: {text}");
        assert!(!text.contains("assigned:"), "{args:?}: {text}");
        a.nothing_written();
    }
}

#[test]
fn a_city_with_only_codex_is_refused_too() {
    let only_codex = TABLE
        .replace("[providers.claude]\nreader = \"claude-oauth-usage\"\n", "")
        .replace("mayor_provider = \"claude\"", "mayor_provider = \"codex\"")
        .replace("provider = \"claude\"\n", "provider = \"codex\"\n")
        .replace(
            "meters = { \"claude:Fable\" = { within = \"claude\", use = \"design\" } }\n",
            "",
        )
        .lines()
        .filter(|line| !line.starts_with("claude = "))
        .collect::<Vec<_>>()
        .join("\n");
    let mut a = Assign::with(&only_codex, &["codex"]);
    fs::write(
        a.city.join("city.toml"),
        "[workspace]\nprovider = \"codex\"\n",
    )
    .unwrap();
    a.meter("codex", 60);
    a.proofs(&["implement=gpt-6.1-terra@high review=gpt-6.1-terra@high"]);
    a.codex_used_up();

    let text = a.run(&["wk-abc"], 2);

    assert!(text.contains(PAID), "{text}");
    a.nothing_written();
}

#[test]
fn a_standing_assignment_on_codex_takes_no_new_build_while_a_run_would_be_paid() {
    let mut a = assigned_once();
    a.listing(build(slung(), draining("in_progress")));
    a.codex_used_up();
    let writes = a.writes();
    let fragment = a.fragment();

    let text = a.run(&["wk-def"], 2);

    assert!(text.contains(PAID), "{text}");
    assert!(!text.contains("assigned:"), "{text}");
    assert_eq!(a.writes(), writes);
    assert_eq!(a.fragment(), fragment);
}

/// A proof's entries stand over the rig's assignment until it ends, so both
/// what runs now and what the assignment names are asked about.
#[test]
fn an_open_proof_hides_codex_neither_way() {
    for (proof, implement) in [
        // Naming Claude for both kinds would still review on Codex.
        (json!({"review": "gpt-6.1-terra"}), "claude"),
        // Codex is named beneath a proof on Claude, and stands once it ends.
        (
            json!({"implement": "claude-sonnet-5-5", "review": "claude-sonnet-5-5"}),
            "codex",
        ),
    ] {
        let mut a = Assign::new();
        a.meter("claude", 20);
        a.proofs(&[
            "implement=claude-sonnet-5-5@high review=claude-sonnet-5-5@high",
            "implement=gpt-6.1-terra@high",
        ]);
        let open = json!({"proofs": {"p": {"rig": "workshop", "pairs": proof}}});
        fs::write(a.city.join("state/routes.json"), open.to_string()).unwrap();
        a.codex_used_up();

        let args = [
            "wk-abc",
            "--implement",
            implement,
            "--review",
            "claude",
            "--reason",
            "x",
        ];
        let text = a.run(&args, 2);

        assert!(text.contains(PAID), "{implement}: {text}");
        assert_eq!(a.saved(), open);
        assert!(!a.city.join("state/routes.toml").exists());
        assert_eq!(a.writes(), Vec::<String>::new());
    }
}

#[test]
fn an_assignment_that_leaves_codex_alone_goes_through_while_it_is_used_up() {
    let mut a = Assign::new();
    a.meter("claude", 20);
    a.meter("codex", 60);
    a.proofs(&["implement=claude-sonnet-5-5@high review=claude-sonnet-5-5@high"]);
    a.codex_used_up();
    a.comment("wk-abc", &format!("Assigned: {SOLE} {STAMP}; named: x"));

    let text = a.run(
        &[
            "wk-abc",
            "--implement",
            "claude",
            "--review",
            "claude",
            "--reason",
            "x",
        ],
        0,
    );

    assert!(
        text.contains(&format!("assigned: workshop {SOLE}")),
        "{text}"
    );
}

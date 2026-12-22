//! city-capacity: route persistence and the standing proof contract.

mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::process::Command;

use serde_json::{Map, Value, json};
use support::Harness;
use weforge_method::capacity::routes::{self, Usable};
use weforge_method::capacity::table;

const TABLE: &str = r#"dir = "state"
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

#[test]
fn a_writer_restores_missing_defaults_before_any_gc_call() {
    let mut r = Routes::new();
    r.reads(json!([]));
    let table = table::load(&r.city).unwrap();
    let routes = table.dir(&r.city).join("routes.toml");
    assert!(!routes.exists());
    let h = &r.h;
    // The wrapper snapshots the fragment BEFORE forwarding every call to the
    // answers-mode double. Writing it only after gc returns cannot pass.
    let snapshots = h.root.path().join("at-call");
    fs::create_dir(&snapshots).unwrap();
    let double_dir = h.root.path().join("double");
    fs::create_dir(&double_dir).unwrap();
    let double = double_dir.join("gc");
    symlink(env!("CARGO_BIN_EXE_weforge-test-double"), &double).unwrap();
    let wrapper = h.bin.join("gc");
    fs::remove_file(&wrapper).unwrap();
    support::stand_in(
        &wrapper,
        r#"#!/bin/sh
set -eu
if [ ! -s "$ROUTES_AT_CALL" ]; then
    echo 'routes missing before gc' >&2
    exit 96
fi
cp "$ROUTES_AT_CALL" "$ROUTES_SNAPSHOTS/$$.toml"
exec "$ROUTE_DOUBLE" "$@"
"#,
    );

    // Stop at the missing proof, before set can publish anything else.
    let output = r
        .command(&["set", "implement", "claude-sonnet-5-5", "--reason", "swap"])
        .env("ROUTES_AT_CALL", &routes)
        .env("ROUTES_SNAPSHOTS", &snapshots)
        .env("ROUTE_DOUBLE", &double)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("unproven"));
    let calls = r.gc_calls();
    assert_eq!(calls.len(), 2, "agent listing and proof read");
    let captures: Vec<_> = fs::read_dir(&snapshots).unwrap().collect();
    assert_eq!(
        captures.len(),
        calls.len(),
        "one pre-call snapshot per call"
    );
    let mut fragments = vec![fs::read_to_string(&routes).unwrap()];
    fragments.extend(
        captures
            .into_iter()
            .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap()),
    );
    for fragment in fragments {
        let parsed: toml::Value = toml::from_str(&fragment).unwrap();
        let entries = parsed["patches"]["agent"].as_array().unwrap();
        assert_eq!(entries.len(), 16, "all sixteen roles at every gc call");
        for group in table.groups.values() {
            let model = table.model(&group.default).unwrap();
            for role in &group.roles {
                let matches: Vec<_> = entries
                    .iter()
                    .filter(|entry| entry["name"].as_str() == Some(role))
                    .collect();
                assert_eq!(matches.len(), 1, "exactly one default entry for {role}");
                let entry = matches[0];
                assert_eq!(entry["rig"].as_str(), Some("*"));
                assert_eq!(entry["provider"].as_str(), Some(model.provider.as_str()));
                assert_eq!(
                    entry["option_defaults"]["model"].as_str(),
                    Some(model.id.as_str())
                );
                assert_eq!(
                    entry["option_defaults"]["effort"].as_str(),
                    Some(group.effort[&model.provider].as_str())
                );
            }
        }
    }
}

/// A table of the new shape: kinds with tiers, no groups.
const KINDS_TABLE: &str = r#"dir = "state"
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

const MERGE: &str = "cccccccccccccccccccccccccccccccccccccccc";

struct Routes {
    h: Harness,
    city: std::path::PathBuf,
    fixture: Map<String, Value>,
    sequence: std::cell::Cell<usize>,
}

impl Routes {
    fn new() -> Self {
        Self::with_table(TABLE)
    }

    /// A city whose table names kinds (the new shape).
    fn kinds() -> Self {
        let mut routes = Self::with_table(KINDS_TABLE);
        fs::write(
            routes.city.join("city.toml"),
            "[workspace]\nprovider = \"claude\"\n",
        )
        .unwrap();
        routes.answer(
            &["config", "show", "--json"],
            json!({"stdout": json!({"config": {"Providers": {"claude": {}, "codex": {}}}}).to_string()}),
        );
        routes
    }

    fn with_table(table_text: &str) -> Self {
        let h = Harness::new();
        h.link("gc");
        h.link("claude");
        h.link("codex");
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        fs::write(city.join("capacity.toml"), table_text).unwrap();
        fs::write(
            city.join("city.toml"),
            "[providers.codex]\nresume_command = 'codex resume --model gpt-6.1-sol'\n",
        )
        .unwrap();
        // Gas City's own form: every import's version is \"sha:<hex>\".
        fs::write(
            city.join("pack.toml"),
            "[imports.weforge-method]\nsource = \"https://example.invalid/weforge-method\"\nversion = \"sha:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n[imports.gc]\nsource = \"https://example.invalid/gascity-packs\"\nversion = \"sha:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"\n",
        )
        .unwrap();
        let mut routes = Self {
            h,
            city,
            fixture: Map::new(),
            sequence: std::cell::Cell::new(0),
        };
        routes.agents(None);
        routes
    }

    fn agents(&mut self, missing: Option<&str>) {
        let table = table::load(&self.city).unwrap();
        let agents: Vec<_> = table.groups.values().flat_map(|group| &group.roles)
            .chain(table.kinds.values().flat_map(|kind| &kind.roles))
            .flat_map(|role| [
                json!({"qualified_name": role, "name": role}),
                json!({"qualified_name": format!("workshop/{role}"), "dir": "workshop", "name": role}),
            ])
            .filter(|agent| missing.is_none_or(|role| agent["qualified_name"] != format!("workshop/{role}")))
            .collect();
        self.answer(
            &["agent", "list", "--json"],
            json!({"stdout": json!({"agents": agents}).to_string()}),
        );
    }

    fn answer(&mut self, args: &[&str], answer: Value) {
        let mut full = vec!["--city".to_owned(), self.city.display().to_string()];
        full.extend(args.iter().map(|s| s.to_string()));
        self.fixture
            .insert(json!(["gc", full]).to_string(), json!([answer]));
    }

    fn reads(&mut self, proofs: Value) {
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
            json!({"stdout":proofs.to_string()}),
        );
    }

    fn command(&self, args: &[&str]) -> Command {
        let n = self.sequence.get();
        self.sequence.set(n + 1);
        let fixture = self.h.root.path().join(format!("answers-{n}.json"));
        let mut answers = self.fixture.clone();
        for (provider, version) in [
            ("claude", "2.1.322 (Claude Code)\n"),
            ("codex", "codex-cli 0.167.0\n"),
        ] {
            answers
                .entry(json!([provider, ["--version"]]).to_string())
                .or_insert_with(|| json!([{"stdout": version}]));
        }
        fs::write(&fixture, Value::Object(answers).to_string()).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-capacity"));
        command
            .args(["--city", self.city.to_str().unwrap(), "route"])
            .args(args)
            .current_dir(&self.city)
            .env_clear()
            .envs(self.h.env())
            .env("STUB_LOG", &self.h.log)
            .env("STUB_FIXTURE", fixture);
        command
    }

    fn run(&self, args: &[&str], code: i32) -> String {
        let output = self.command(args).output().unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.status.code(), Some(code), "{args:?}: {text}");
        text
    }

    fn state(&self, state: Value) {
        fs::create_dir_all(self.city.join("state")).unwrap();
        fs::write(self.city.join("state/routes.json"), state.to_string()).unwrap();
    }

    fn saved(&self) -> Value {
        serde_json::from_str(&fs::read_to_string(self.city.join("state/routes.json")).unwrap())
            .unwrap()
    }

    fn fragment(&self) -> String {
        fs::read_to_string(self.city.join("state/routes.toml")).unwrap()
    }

    fn gc_calls(&self) -> Vec<Value> {
        self.h
            .calls()
            .into_iter()
            .filter(|call| call["tool"] == "gc")
            .collect()
    }

    fn note_codex_override(&mut self) {
        let mut found = false;
        let mut fixture = Map::new();
        for (key, value) in &self.fixture {
            let mut key: Value = serde_json::from_str(key).unwrap();
            if let Some(args) = key[1].as_array_mut()
                && args.get(3) == Some(&json!("create"))
            {
                let at = args.iter().position(|v| v == "--description").unwrap() + 1;
                let description = args[at].as_str().unwrap().to_owned()
                    + " While Codex's command override stands, a resumed session runs Sol at high.";
                args[at] = description.into();
                found = true;
            }
            fixture.insert(key.to_string(), value.clone());
        }
        assert!(found);
        self.fixture = fixture;
    }

    fn set_answers(
        &mut self,
        subject: &str,
        model: &str,
        rig: Option<&str>,
        reload: Value,
        capacity_exists: bool,
    ) {
        self.reads(json!([proof("implement", model)]));
        self.answer(&["reload", "--soft", "--timeout", "5m"], reload);
        self.answer(
            &[
                "bd", "list", "--label", "capacity", "--status", "open", "--json", "-n", "0",
            ],
            json!({"stdout":if capacity_exists {"[{\"id\":\"capacity-record\"}]"} else {"[]"}}),
        );
        if !capacity_exists {
            self.answer(
                &[
                    "bd",
                    "create",
                    "--title",
                    "weforge: the city's capacity, and the record of its route swaps",
                    "--type",
                    "task",
                    "--priority",
                    "2",
                    "--label",
                    "capacity",
                    "--json",
                ],
                json!({"stdout":"{\"id\":\"capacity-record\"}"}),
            );
        }
        let scope = rig.map(|r| format!(" in {r}")).unwrap_or_default();
        self.answer(
            &[
                "bd",
                "comments",
                "add",
                "capacity-record",
                &format!("route set {subject} {model}{scope}: city-capacity swap"),
            ],
            json!({}),
        );
    }
}

fn proof(group: &str, model: &str) -> Value {
    json!({"id":"proof-example","issue_type":"task","status":"closed","labels":["route-proof"],"created_at":"2026-11-12T12:00:00Z", "metadata":{
        "weforge.capacity.proof.result":"proved", "weforge.capacity.proof.pairs":format!("{group}={model}@high"),
        "weforge.capacity.proof.rig":"workshop", "weforge.capacity.proof.merge":MERGE
    }})
}

fn active(rig: &str, group: &str, model: &str) -> Value {
    json!({"city":{},"roles":{},"rigs":{},"proofs":{"proof-example":{"rig":rig,"pairs":{group:model}}}})
}

#[test]
fn show_preserves_handwritten_routes_and_creates_nothing_on_first_read() {
    for mut r in [Routes::new(), Routes::kinds()] {
        r.reads(json!([]));
        let dir = r.city.join("state");
        let text = r.run(&["show"], 0);
        let calls = r.gc_calls();
        assert_eq!(calls.len(), 1, "proof read only");
        assert_eq!(calls[0]["argv"][2], "bd");
        assert_eq!(
            text.contains("the city has no policy yet"),
            !table::load(&r.city).unwrap().groups.is_empty()
        );
        assert!(!dir.exists(), "show created {}", dir.display());
        fs::create_dir(&dir).unwrap();
        let routes = "[[patches.agent]]\nname = 'gc.publisher'\nprovider = 'antigravity'\n";
        fs::write(dir.join("routes.toml"), routes).unwrap();
        r.run(&["show"], 0);
        assert_eq!(r.fragment(), routes);
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    }
}

#[test]
fn show_lists_each_model_in_range_with_its_proof() {
    let mut r = Routes::new();
    r.reads(json!([proof("implement", "claude-sonnet-5-5")]));
    let text = r.run(&["show"], 0);
    assert!(
        text.contains("implement  gpt-6.1-sol@high (Sol)  range middleweight..heavyweight"),
        "{text}"
    );
    assert!(
        text.contains("claude-sonnet-5-5@high  proven by cccccccccccc"),
        "{text}"
    );
    assert!(text.contains("gpt-6.1-terra@high  unproven"));
    assert!(!text.contains("gpt-6-astra@"));
}

#[test]
fn a_newer_audit_leaves_a_proven_pair_proven() {
    let mut r = Routes::new();
    r.reads(json!([proof("implement", "claude-sonnet-5-5")]));
    let text = r.run(&["show"], 0);
    assert!(
        text.contains("claude-sonnet-5-5@high  proven by cccccccccccc (harness not recorded)"),
        "{text}"
    );
    assert!(
        r.gc_calls().iter().all(|call| {
            !call["argv"]
                .as_array()
                .unwrap()
                .iter()
                .any(|arg| arg == "route-audit")
        }),
        "route show must not read audits: {:?}",
        r.gc_calls()
    );
}

#[test]
fn the_proof_of_2026_11_17_still_proves_sol() {
    let mut r = Routes::new();
    r.set_answers("implement", "gpt-6.1-sol", None, json!({}), true);
    let mut p = proof("implement", "gpt-6.1-sol");
    p["created_at"] = "2026-11-17T06:49:00Z".into();
    p["metadata"]["weforge.capacity.proof.pairs"] =
        "implement=gpt-6.1-sol@high review=gpt-6.1-sol@medium".into();
    r.reads(json!([p]));
    let text = r.run(&["show"], 0);
    for effort in ["high", "medium"] {
        assert!(
            text.contains(&format!(
                "gpt-6.1-sol@{effort}  proven by cccccccccccc (harness not recorded)"
            )),
            "{text}"
        );
    }
    r.run(
        &[
            "set",
            "implement",
            "gpt-6.1-sol",
            "--reason",
            "city-capacity swap",
        ],
        0,
    );
    assert_eq!(r.saved()["city"]["implement"], "gpt-6.1-sol");
}

#[test]
fn a_recorded_harness_that_matches_proves() {
    let mut r = Routes::new();
    let mut p = proof("implement", "gpt-6.1-sol");
    p["metadata"]["weforge.capacity.proof.harness"] = "codex=codex@0.167.0".into();
    r.reads(json!([p]));
    let text = r.run(&["show"], 0);
    assert!(
        text.lines()
            .any(|line| line == "  gpt-6.1-sol@high  proven by cccccccccccc"),
        "{text}"
    );
}

#[test]
fn a_new_version_makes_the_pair_due() {
    let mut r = Routes::new();
    r.set_answers("implement", "gpt-6.1-sol", None, json!({}), true);
    let mut p = proof("implement", "gpt-6.1-sol");
    p["metadata"]["weforge.capacity.proof.harness"] = "codex=codex@0.166.0".into();
    r.reads(json!([p]));
    let text = r.run(&["show"], 0);
    assert!(
        text.contains(
            "gpt-6.1-sol@high  smoke test due: codex version 0.166.0 to 0.167.0, since cccccccccccc"
        ),
        "{text}"
    );
    let text = r.run(
        &[
            "set",
            "implement",
            "gpt-6.1-sol",
            "--reason",
            "city-capacity swap",
        ],
        2,
    );
    assert!(
        text.contains("implement=gpt-6.1-sol is due a smoke test (codex version 0.166.0 to 0.167.0); run route prove --rig <rig> implement=gpt-6.1-sol"),
        "{text}"
    );
    assert!(!r.city.join("state/routes.json").exists());
    assert!(!r.gc_calls().iter().any(|call| call["argv"][2] == "reload"));
}

#[test]
fn a_new_effort_makes_the_pair_due() {
    let mut r = Routes::new();
    let mut p = proof("implement", "gpt-6.1-sol");
    p["metadata"]["weforge.capacity.proof.pairs"] = "implement=gpt-6.1-sol@medium".into();
    r.reads(json!([p]));
    let text = r.run(&["show"], 0);
    assert!(
        text.contains(
            "gpt-6.1-sol@high  smoke test due: effort medium to high, since cccccccccccc"
        ),
        "{text}"
    );
}

#[test]
fn a_new_command_makes_the_pair_due() {
    let mut r = Routes::new();
    let mut p = proof("implement", "gpt-6.1-sol");
    p["metadata"]["weforge.capacity.proof.harness"] = "codex=codex-old@0.167.0".into();
    r.reads(json!([p]));
    let text = r.run(&["show"], 0);
    assert!(
        text.contains("smoke test due: codex harness codex-old to codex, since cccccccccccc"),
        "{text}"
    );
}

#[test]
fn the_newest_passing_proof_governs() {
    let mut older = proof("implement", "gpt-6.1-sol");
    older["metadata"]["weforge.capacity.proof.harness"] = "codex=codex@0.167.0".into();
    let mut newer = older.clone();
    newer["created_at"] = "2026-11-13T12:00:00Z".into();
    newer["metadata"]["weforge.capacity.proof.harness"] = "codex=codex@0.166.0".into();
    let mut failed = older.clone();
    failed["created_at"] = "2026-11-14T12:00:00Z".into();
    failed["metadata"]["weforge.capacity.proof.result"] = "failed".into();
    for proofs in [json!([older, newer, failed]), json!([failed, newer, older])] {
        let mut r = Routes::new();
        r.reads(proofs);
        let text = r.run(&["show"], 0);
        assert!(
            text.contains("smoke test due: codex version 0.166.0 to 0.167.0, since cccccccccccc"),
            "{text}"
        );
    }
}

#[test]
fn an_unreadable_harness_warns_and_holds_nothing() {
    let mut r = Routes::new();
    let mut p = proof("implement", "gpt-6.1-sol");
    p["metadata"]["weforge.capacity.proof.harness"] = "codex=codex@0.166.0".into();
    r.reads(json!([p]));
    r.fixture.insert(
        json!(["codex", ["--version"]]).to_string(),
        json!([{"code":1,"stderr":"version unavailable"}]),
    );
    let text = r.run(&["show"], 0);
    assert!(
        text.contains("gpt-6.1-sol@high  proven by cccccccccccc"),
        "{text}"
    );
    assert!(
        text.contains(
            "warning: cannot read codex's harness version; its pairs are read by effort alone"
        ),
        "{text}"
    );
    assert!(!text.contains("smoke test due"), "{text}");
}

#[test]
fn differences_are_named_in_effort_command_version_order() {
    let mut r = Routes::new();
    let mut p = proof("implement", "gpt-6.1-sol");
    p["metadata"]["weforge.capacity.proof.pairs"] = "implement=gpt-6.1-sol@medium".into();
    p["metadata"]["weforge.capacity.proof.harness"] = "codex=codex-old@0.166.0".into();
    r.reads(json!([p]));
    let text = r.run(&["show"], 0);
    assert!(
        text.contains("smoke test due: effort medium to high, codex harness codex-old to codex, codex version 0.166.0 to 0.167.0, since cccccccccccc"),
        "{text}"
    );
}

#[test]
fn set_refuses_outside_the_range() {
    let r = Routes::new();
    let text = r.run(
        &[
            "set",
            "review",
            "claude-sonnet-5-5",
            "--reason",
            "city-capacity swap",
        ],
        2,
    );
    assert!(
        text.contains("refused:") && text.contains("range"),
        "{text}"
    );
    assert!(r.gc_calls().is_empty());
    assert!(!r.city.join("state/routes.json").exists());
}

#[test]
fn set_refuses_an_unproven_model_naming_the_prove() {
    let mut r = Routes::new();
    r.reads(json!([]));
    let text = r.run(
        &[
            "set",
            "implement",
            "claude-sonnet-5-5",
            "--reason",
            "city-capacity swap",
        ],
        2,
    );
    assert!(
        text.contains("refused:")
            && text.contains("route prove --rig")
            && text.contains("implement=claude-sonnet-5-5"),
        "{text}"
    );
    assert!(!r.city.join("state/routes.json").exists());
}

#[test]
fn set_refuses_another_codex_model_while_the_override_stands() {
    let r = Routes::new();
    let text = r.run(
        &[
            "set",
            "implement",
            "gpt-6.1-terra",
            "--reason",
            "city-capacity swap",
        ],
        2,
    );
    assert!(
        text.contains("refused:") && text.contains("override") && text.contains("gpt-6.1-sol"),
        "{text}"
    );
    assert!(r.gc_calls().is_empty());
}

#[test]
fn set_writes_reloads_soft_and_records_on_the_capacity_bead() {
    let mut r = Routes::new();
    r.set_answers("implement", "claude-sonnet-5-5", None, json!({}), true);
    let text = r.run(
        &[
            "set",
            "implement",
            "claude-sonnet-5-5",
            "--reason",
            "city-capacity swap",
        ],
        0,
    );
    assert_eq!(r.saved()["city"]["implement"], "claude-sonnet-5-5");
    assert!(
        text.contains("reloaded: soft") && text.contains("recorded: capacity capacity-record"),
        "{text}"
    );
    assert!(r.fragment().contains("claude-sonnet-5-5"));
    let calls = r.gc_calls();
    assert_eq!(calls[0]["argv"][2], "agent");
    assert_eq!(calls[2]["argv"][2], "reload");
    assert_eq!(calls.last().unwrap()["argv"][3], "comments");
}

/// A city made from the template includes `routes.toml` at its root, so the
/// route tool writes that file and no other.
#[test]
fn set_writes_the_file_city_toml_includes() {
    let mut r = Routes::new();
    let written = fs::read_to_string(r.city.join("city.toml")).unwrap();
    fs::write(
        r.city.join("city.toml"),
        format!("include = [\"routes.toml\"]\n\n{written}"),
    )
    .unwrap();
    r.set_answers("implement", "claude-sonnet-5-5", None, json!({}), true);
    r.run(
        &[
            "set",
            "implement",
            "claude-sonnet-5-5",
            "--reason",
            "city-capacity swap",
        ],
        0,
    );
    let rooted = fs::read_to_string(r.city.join("routes.toml")).unwrap();
    assert!(rooted.contains("claude-sonnet-5-5"), "{rooted}");
    assert!(!r.city.join("state/routes.toml").exists());
    assert_eq!(r.saved()["city"]["implement"], "claude-sonnet-5-5");
}

#[test]
fn set_makes_the_capacity_bead_when_absent() {
    let mut r = Routes::new();
    r.set_answers("implement", "claude-sonnet-5-5", None, json!({}), false);
    r.run(
        &[
            "set",
            "implement",
            "claude-sonnet-5-5",
            "--reason",
            "city-capacity swap",
        ],
        0,
    );
    assert!(r.gc_calls().iter().any(|c| c["argv"][3] == "create"));
}

#[test]
fn a_rig_entry_follows_the_city_s() {
    let mut r = Routes::new();
    r.set_answers(
        "gc.publisher",
        "claude-sonnet-5-5",
        Some("workshop"),
        json!({}),
        true,
    );
    r.run(
        &[
            "set",
            "gc.publisher",
            "claude-sonnet-5-5",
            "--rig",
            "workshop",
            "--reason",
            "city-capacity swap",
        ],
        0,
    );
    assert_eq!(
        r.saved()["rigs"]["workshop"]["roles"]["gc.publisher"],
        "claude-sonnet-5-5"
    );
    let fragment = r.fragment();
    let parsed: toml::Value = toml::from_str(&fragment).unwrap();
    let entries = parsed["patches"]["agent"].as_array().unwrap();
    assert_eq!(entries.len(), 17);
    assert_eq!(entries.last().unwrap()["rig"].as_str(), Some("workshop"));
    assert_eq!(
        entries.last().unwrap()["name"].as_str(),
        Some("gc.publisher")
    );
}

fn proof_create(r: &mut Routes, rig: &str, group: &str, model: &str) {
    let formula = if group == "janitor" {
        "the dog's orders"
    } else {
        "superpowers-build-from-convoy"
    };
    let pairs = format!("{group}={model}@high");
    let recorded = if model.starts_with("claude-") {
        "claude=claude@2.1.322"
    } else {
        "codex=codex@0.167.0"
    };
    proof_create_recorded(r, rig, formula, &pairs, recorded);
}

fn proof_create_recorded(r: &mut Routes, rig: &str, formula: &str, pairs: &str, recorded: &str) {
    let pins = "weforge-method:aaaaaaaaaaaa gascity-packs:bbbbbbbbbbbb";
    let metadata=json!({"weforge.capacity.proof.rig":rig,"weforge.capacity.proof.pairs":pairs,"weforge.capacity.proof.formula":formula,"weforge.capacity.proof.pins":pins,"weforge.capacity.proof.harness":recorded}).to_string();
    let description = format!(
        "Route proof in {rig}. Formula: {formula}. Pairs: {pairs}. Pins: {pins}. Harness: {recorded}. Nothing else is slung in {rig} while this proof is open."
    );
    r.answer(
        &[
            "bd",
            "create",
            "--title",
            &format!("weforge: route proof of {pairs} in {rig}"),
            "--type",
            "task",
            "--priority",
            "1",
            "--label",
            "route-proof",
            "--description",
            &description,
            "--metadata",
            &metadata,
            "--json",
        ],
        json!({"stdout":"{\"id\":\"proof-example\"}"}),
    );
    r.answer(&["reload", "--soft", "--timeout", "5m"], json!({}));
}

#[test]
fn invalid_rig_targets_are_refused_before_state_proof_or_reload_changes() {
    for operation in ["set", "prove"] {
        for (rig, missing, expected) in [
            ("typo", None, "typo"),
            (
                "workshop",
                Some("superpowers.review-fixer"),
                "superpowers.review-fixer",
            ),
        ] {
            let mut r = Routes::new();
            r.state(json!({"city":{},"roles":{},"rigs":{},"proofs":{}}));
            r.set_answers("implement", "claude-sonnet-5-5", Some(rig), json!({}), true);
            proof_create(&mut r, rig, "implement", "claude-sonnet-5-5");
            // A role missing from this rig still exists at city scope. Checking
            // bare role names instead of resolved identities must not pass.
            r.agents(missing);
            let dir = r.city.join("state");
            let defaults =
                routes::render(&table::load(&r.city).unwrap(), &routes::load(&dir).unwrap());
            fs::write(dir.join("routes.toml"), defaults).unwrap();
            let before_state = fs::read(r.city.join("state/routes.json")).unwrap();
            let before_fragment = r.fragment();
            let args = if operation == "set" {
                vec![
                    "set",
                    "implement",
                    "claude-sonnet-5-5",
                    "--rig",
                    rig,
                    "--reason",
                    "city-capacity swap",
                ]
            } else {
                vec!["prove", "--rig", rig, "implement=claude-sonnet-5-5"]
            };
            let text = r.run(&args, 2);
            assert!(text.contains(expected), "{text}");
            assert_eq!(
                fs::read(r.city.join("state/routes.json")).unwrap(),
                before_state
            );
            assert_eq!(r.fragment(), before_fragment);
            assert!(
                !r.gc_calls()
                    .iter()
                    .any(|call| call["argv"][2] == "reload" || call["argv"][3] == "create")
            );
        }
    }
}

#[test]
fn prove_is_refused_when_a_harness_cannot_be_read() {
    let mut r = Routes::new();
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "gpt-6.1-sol");
    // Complete the normal successful proof fixture: failure must come from
    // ignoring the unreadable version, rather than an unanswered gc command.
    r.note_codex_override();
    r.fixture.insert(
        json!(["codex", ["--version"]]).to_string(),
        json!([{"code": 1, "stderr": "version unavailable"}]),
    );
    let output = r
        .command(&["prove", "--rig", "workshop", "implement=gpt-6.1-sol"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("refused: cannot read codex's harness version"),
        "stdout: {text}; stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(r.gc_calls().is_empty());
    assert!(!r.city.join("state").exists(), "no lock, fragment or state");
}

#[test]
fn prove_opens_its_task_with_its_keys_and_writes_the_rig_s_entries() {
    let mut r = Routes::new();
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "claude-sonnet-5-5");
    let text = r.run(
        &["prove", "--rig", "workshop", "implement=claude-sonnet-5-5"],
        0,
    );
    assert_eq!(
        r.saved()["proofs"]["proof-example"]["pairs"]["implement"],
        "claude-sonnet-5-5"
    );
    assert!(
        text.contains("opened: route-proof proof-example")
            && text.contains(
                "sling: superpowers-build-from-convoy in workshop, alone, until the proof ends"
            ),
        "{text}"
    );
    let parsed: toml::Value = toml::from_str(&r.fragment()).unwrap();
    let entries = parsed["patches"]["agent"].as_array().unwrap();
    assert_eq!(entries.len(), 22);
    assert!(
        entries[16..]
            .iter()
            .all(|e| e["rig"].as_str() == Some("workshop"))
    );
}

/// The proof opens only where the pins the program reads are the ones the
/// expected task names.
fn prove_with_the_expected_pins(mut r: Routes) {
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "claude-sonnet-5-5");
    let text = r.run(
        &["prove", "--rig", "workshop", "implement=claude-sonnet-5-5"],
        0,
    );
    assert!(text.contains("opened: route-proof proof-example"), "{text}");
}

#[test]
fn the_pins_are_read_from_the_factory_through_the_link() {
    let r = Routes::new();
    let factory = r.h.root.path().join("factory");
    let release = factory.join("share/weforge-factory");
    fs::create_dir_all(&release).unwrap();
    fs::write(
        release.join("release.toml"),
        "revision = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n\
         gascity_packs = \"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"\n",
    )
    .unwrap();
    std::os::unix::fs::symlink(&factory, r.city.join("factory")).unwrap();
    // A city of the factory's imports by path, with no version to read.
    fs::write(
        r.city.join("pack.toml"),
        "[imports.weforge-method]\nsource = \"./factory/packs/weforge-method\"\n",
    )
    .unwrap();

    prove_with_the_expected_pins(r);
}

#[test]
fn a_city_with_no_link_reads_pack_toml_with_its_sha_prefix() {
    let r = Routes::new();
    let pack = fs::read_to_string(r.city.join("pack.toml")).unwrap();
    assert!(pack.contains("sha:aaaa"), "{pack}");

    prove_with_the_expected_pins(r);
}

/// A command override that pins the table's model with `[1m]`, which asks for
/// the long window, pins that model.
#[test]
fn an_override_pinning_the_other_form_of_an_id_pins_that_model() {
    let mut r = Routes::new();
    fs::write(
        r.city.join("city.toml"),
        "[providers.claude]\nresume_command = 'claude --model claude-sonnet-5-5[1m]'\n",
    )
    .unwrap();
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "claude-sonnet-5-5");
    r.run(
        &["prove", "--rig", "workshop", "implement=claude-sonnet-5-5"],
        0,
    );
}

#[test]
fn a_proof_of_two_providers_records_both_harnesses() {
    let mut r = Routes::new();
    r.reads(json!([]));
    let pairs = "implement=claude-sonnet-5-5@high review=gpt-6.1-sol@medium";
    let recorded = "claude=claude@2.1.322 codex=codex@0.167.0";
    proof_create_recorded(
        &mut r,
        "workshop",
        "superpowers-build-from-convoy",
        pairs,
        recorded,
    );
    r.note_codex_override();
    // Reverse the input order to require a stable record independent of it.
    r.run(
        &[
            "prove",
            "--rig",
            "workshop",
            "review=gpt-6.1-sol",
            "implement=claude-sonnet-5-5",
        ],
        0,
    );
}

#[test]
fn a_proof_records_a_shared_provider_only_once() {
    let mut r = Routes::new();
    r.reads(json!([]));
    proof_create_recorded(
        &mut r,
        "workshop",
        "superpowers-build-from-convoy",
        "implement=claude-sonnet-5-5@high review=claude-opus-5-5@high",
        "claude=claude@2.1.322",
    );
    r.run(
        &[
            "prove",
            "--rig",
            "workshop",
            "implement=claude-sonnet-5-5",
            "review=claude-opus-5-5",
        ],
        0,
    );
}

#[test]
fn a_proof_does_not_require_an_unused_provider_s_harness() {
    let mut r = Routes::new();
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "claude-sonnet-5-5");
    r.fixture.insert(
        json!(["codex", ["--version"]]).to_string(),
        json!([{"code": 1}]),
    );
    r.run(
        &["prove", "--rig", "workshop", "implement=claude-sonnet-5-5"],
        0,
    );
}

#[test]
fn prove_refuses_while_the_rig_has_a_proof_open() {
    let mut r = Routes::new();
    let mut p = proof("implement", "claude-sonnet-5-5");
    p["status"] = "open".into();
    r.reads(json!([p]));
    let text = r.run(&["prove", "--rig", "workshop", "review=claude-opus-5-5"], 2);
    assert!(
        text.contains("refused:") && text.contains("proof open"),
        "{text}"
    );
    assert!(!r.city.join("state/routes.json").exists());
}

#[test]
fn proved_closes_removes_and_reloads() {
    let mut r = Routes::new();
    r.state(active("workshop", "implement", "claude-sonnet-5-5"));
    r.reads(json!([proof("implement", "claude-sonnet-5-5")]));
    r.answer(
        &[
            "bd",
            "update",
            "proof-example",
            "--set-metadata",
            "weforge.capacity.proof.result=proved",
            "--set-metadata",
            &format!("weforge.capacity.proof.merge={MERGE}"),
        ],
        json!({}),
    );
    r.answer(
        &[
            "bd",
            "close",
            "proof-example",
            "--reason",
            &format!("Proved by the merge {MERGE}"),
        ],
        json!({}),
    );
    r.answer(&["reload", "--soft", "--timeout", "5m"], json!({}));
    let text = r.run(&["proved", "proof-example", "--merge", MERGE], 0);
    assert!(r.saved()["proofs"].as_object().unwrap().is_empty());
    assert!(!r.fragment().contains("# proof"));
    assert!(
        text.contains("closed: route-proof proof-example proved")
            && text.contains("removed: proof entries in workshop"),
        "{text}"
    );
    assert_eq!(r.gc_calls()[1]["argv"][3], "update");
    assert_eq!(r.gc_calls()[2]["argv"][3], "close");
}

#[test]
fn a_proof_passes_at_a_proposal() {
    let mut r = Routes::new();
    r.state(active("workshop", "implement", "claude-sonnet-5-5"));
    r.reads(json!([proof("implement", "claude-sonnet-5-5")]));
    r.answer(
        &[
            "bd",
            "update",
            "proof-example",
            "--set-metadata",
            "weforge.capacity.proof.result=proved",
            "--set-metadata",
            "weforge.capacity.proof.proposal=42",
        ],
        json!({}),
    );
    r.answer(
        &[
            "bd",
            "close",
            "proof-example",
            "--reason",
            "Proved by the proposal 42",
        ],
        json!({}),
    );
    r.answer(&["reload", "--soft", "--timeout", "5m"], json!({}));
    let text = r.run(&["proved", "proof-example", "--proposal", "42"], 0);
    assert!(r.saved()["proofs"].as_object().unwrap().is_empty());
    assert!(!r.fragment().contains("# proof"));
    assert!(
        text.contains("closed: route-proof proof-example proved")
            && text.contains("removed: proof entries in workshop"),
        "{text}"
    );
    assert_eq!(r.gc_calls()[1]["argv"][3], "update");
    assert_eq!(r.gc_calls()[2]["argv"][3], "close");
    assert!(
        r.gc_calls()
            .iter()
            .all(|call| !call["argv"].to_string().contains("proof.merge")),
        "a proposal is never stored in proof.merge"
    );
}

const PROPOSAL: &str = "7f3a9c1e5b2d48a06c9e1f3b5d7a9c0e2f4a6b8d";

fn proposal_proof(group: &str, model: &str) -> Value {
    let mut p = proof(group, model);
    let metadata = p["metadata"].as_object_mut().unwrap();
    metadata.remove("weforge.capacity.proof.merge");
    metadata.insert("weforge.capacity.proof.proposal".into(), PROPOSAL.into());
    p
}

#[test]
fn a_proof_at_a_proposal_is_standing_and_shown_as_proven() {
    use std::collections::BTreeMap;
    use weforge_method::capacity::routes::standing;
    let mut r = Routes::new();
    let table = table::load(&r.city).unwrap();
    let map = standing(
        &table,
        &[proposal_proof("implement", "claude-sonnet-5-5")],
        &BTreeMap::new(),
    );
    let pair = &map[&("implement".into(), "claude-sonnet-5-5".into())];
    assert_eq!(pair.proposal.as_deref(), Some(PROPOSAL));
    assert_eq!(pair.merge, None, "a proposal is never taken for a merge");
    assert!(pair.due.is_empty());

    r.reads(json!([proposal_proof("implement", "claude-sonnet-5-5")]));
    let text = r.run(&["show"], 0);
    assert!(
        text.lines().any(|line| line.starts_with(&format!(
            "  claude-sonnet-5-5@high  proven by proposal {PROPOSAL}"
        ))),
        "the proposal is shown whole: {text}"
    );
}

#[test]
fn route_set_accepts_a_pair_proven_at_a_proposal() {
    let mut r = Routes::new();
    r.set_answers("implement", "claude-sonnet-5-5", None, json!({}), true);
    r.reads(json!([proposal_proof("implement", "claude-sonnet-5-5")]));
    let text = r.run(
        &[
            "set",
            "implement",
            "claude-sonnet-5-5",
            "--reason",
            "city-capacity swap",
        ],
        0,
    );
    assert_eq!(r.saved()["city"]["implement"], "claude-sonnet-5-5");
    assert!(text.contains("reloaded: soft"), "{text}");
}

#[test]
fn exactly_one_of_merge_run_and_proposal_is_taken() {
    // Zero and every combination of more than one are refused before any
    // command, with the proof's entries kept.
    let r = Routes::new();
    r.state(active("workshop", "implement", "claude-sonnet-5-5"));
    let merge = ["--merge", MERGE];
    let run = ["--run", "city-capacity order"];
    let proposal = ["--proposal", PROPOSAL];
    let combinations: [Vec<&str>; 5] = [
        vec![],
        [merge, proposal].concat(),
        [run, proposal].concat(),
        [merge, run].concat(),
        [merge, run, proposal].concat(),
    ];
    for flags in combinations {
        let mut args = vec!["proved", "proof-example"];
        args.extend(flags.iter());
        r.run(&args, 2);
        assert!(r.gc_calls().is_empty(), "{flags:?}");
        assert!(r.saved()["proofs"].get("proof-example").is_some());
    }

    // Each evidence alone is taken.
    for (flag, value, key) in [
        ("--merge", MERGE, "merge"),
        ("--proposal", PROPOSAL, "proposal"),
    ] {
        let mut r = Routes::new();
        r.state(active("workshop", "implement", "claude-sonnet-5-5"));
        r.reads(json!([]));
        r.answer(
            &[
                "bd",
                "update",
                "proof-example",
                "--set-metadata",
                "weforge.capacity.proof.result=proved",
                "--set-metadata",
                &format!("weforge.capacity.proof.{key}={value}"),
            ],
            json!({}),
        );
        r.answer(
            &[
                "bd",
                "close",
                "proof-example",
                "--reason",
                &format!("Proved by the {key} {value}"),
            ],
            json!({}),
        );
        r.answer(&["reload", "--soft", "--timeout", "5m"], json!({}));
        r.run(&["proved", "proof-example", flag, value], 0);
        assert!(
            r.saved()["proofs"].as_object().unwrap().is_empty(),
            "{flag}"
        );
    }

    // A janitor's city proof still requires --run, and takes no proposal.
    let r = Routes::new();
    r.state(active("city", "janitor", "claude-sonnet-5-5"));
    for flags in [
        vec!["--proposal", PROPOSAL],
        vec!["--run", "city-capacity order", "--proposal", PROPOSAL],
    ] {
        let mut args = vec!["proved", "proof-example"];
        args.extend(flags.iter());
        r.run(&args, 2);
        assert!(r.gc_calls().is_empty(), "{flags:?}");
        assert!(r.saved()["proofs"].get("proof-example").is_some());
    }
}

#[test]
fn a_blank_proposal_is_refused_before_anything_is_written() {
    use std::collections::BTreeMap;
    use weforge_method::capacity::routes::standing;
    let r = Routes::new();
    r.state(active("workshop", "implement", "claude-sonnet-5-5"));
    let before = fs::read_to_string(r.city.join("state/routes.json")).unwrap();
    for blank in ["", "   "] {
        let text = r.run(&["proved", "proof-example", "--proposal", blank], 2);
        assert!(
            text.contains("refused:") && text.contains("proposal"),
            "{text}"
        );
        assert!(
            r.gc_calls().is_empty(),
            "no external mutation for {blank:?}"
        );
        assert_eq!(
            fs::read_to_string(r.city.join("state/routes.json")).unwrap(),
            before,
            "routes state is untouched for {blank:?}"
        );
        assert!(!r.city.join("state/routes.toml").exists());
    }

    // A blank stored proposal establishes no standing.
    let table = table::load(&r.city).unwrap();
    for blank in ["", "   "] {
        let mut p = proposal_proof("implement", "claude-sonnet-5-5");
        p["metadata"]["weforge.capacity.proof.proposal"] = blank.into();
        let map = standing(&table, &[p], &BTreeMap::new());
        assert!(map.is_empty(), "{blank:?}");
    }
}

#[test]
fn failed_closes_with_its_reason() {
    let mut r = Routes::new();
    r.state(active("workshop", "implement", "claude-sonnet-5-5"));
    r.reads(json!([proof("implement", "claude-sonnet-5-5")]));
    r.answer(
        &[
            "bd",
            "update",
            "proof-example",
            "--set-metadata",
            "weforge.capacity.proof.result=failed",
        ],
        json!({}),
    );
    r.answer(
        &[
            "bd",
            "close",
            "proof-example",
            "--reason",
            "Failed: city-capacity needs a prompt fix",
        ],
        json!({}),
    );
    r.answer(&["reload", "--soft", "--timeout", "5m"], json!({}));
    r.run(
        &[
            "failed",
            "proof-example",
            "--reason",
            "city-capacity needs a prompt fix",
        ],
        0,
    );
    assert!(r.saved()["proofs"].as_object().unwrap().is_empty());
}

#[test]
fn a_closed_proof_s_entries_are_warned_of() {
    let mut r = Routes::new();
    r.state(active("workshop", "implement", "claude-sonnet-5-5"));
    r.reads(json!([proof("implement", "claude-sonnet-5-5")]));
    let text = r.run(&["show"], 0);
    assert!(
        text.contains("warning: proof proof-example is closed and its entries remain in workshop"),
        "{text}"
    );
    assert!(r.saved()["proofs"].get("proof-example").is_some());
}

#[test]
fn a_failed_reload_leaves_the_file_written_and_exits_1() {
    let mut r = Routes::new();
    r.set_answers(
        "implement",
        "claude-sonnet-5-5",
        None,
        json!({"code":1,"stderr":"reload failed"}),
        true,
    );
    let text = r.run(
        &[
            "set",
            "implement",
            "claude-sonnet-5-5",
            "--reason",
            "city-capacity swap",
        ],
        1,
    );
    assert!(r.fragment().contains("claude-sonnet-5-5"));
    assert_eq!(r.saved()["city"]["implement"], "claude-sonnet-5-5");
    assert!(
        text.contains("recorded: capacity capacity-record"),
        "record after reload failure: {text}"
    );
}

#[test]
fn an_empty_or_short_routes_file_is_rewritten_whole() {
    for content in ["", "[[patches.agent]]\nname = 'gc.publisher'\n"] {
        let mut r = Routes::new();
        r.reads(json!([]));
        fs::create_dir_all(r.city.join("state")).unwrap();
        fs::write(r.city.join("state/routes.toml"), content).unwrap();
        r.run(
            &["set", "implement", "claude-sonnet-5-5", "--reason", "swap"],
            2,
        );
        let parsed: toml::Value = toml::from_str(&r.fragment()).unwrap();
        assert_eq!(parsed["patches"]["agent"].as_array().unwrap().len(), 16);
    }
}

#[test]
fn two_sets_at_once_are_serialized() {
    let mut r = Routes::new();
    // A separate fixture per process avoids making the double's JSON file a
    // competing lock; the production routes state is the shared resource.
    r.set_answers(
        "implement",
        "claude-sonnet-5-5",
        None,
        json!({"sleep_secs":1}),
        true,
    );
    let mut a = r.command(&[
        "set",
        "implement",
        "claude-sonnet-5-5",
        "--reason",
        "city-capacity swap",
    ]);
    r.set_answers(
        "gc.publisher",
        "claude-sonnet-5-5",
        Some("workshop"),
        json!({}),
        true,
    );
    let mut b = r.command(&[
        "set",
        "gc.publisher",
        "claude-sonnet-5-5",
        "--rig",
        "workshop",
        "--reason",
        "city-capacity swap",
    ]);
    a.stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    b.stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let a = a.spawn().unwrap();
    let b = b.spawn().unwrap();
    for output in [a.wait_with_output().unwrap(), b.wait_with_output().unwrap()] {
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let state = r.saved();
    assert_eq!(state["city"]["implement"], "claude-sonnet-5-5");
    assert_eq!(
        state["rigs"]["workshop"]["roles"]["gc.publisher"],
        "claude-sonnet-5-5"
    );
    let rendered: toml::Value = toml::from_str(&r.fragment()).unwrap();
    assert_eq!(rendered["patches"]["agent"].as_array().unwrap().len(), 17);
    let calls = r.gc_calls();
    let reloads: Vec<_> = calls
        .iter()
        .enumerate()
        .filter(|(_, c)| c["argv"][2] == "reload")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(reloads.len(), 2);
    assert!(
        reloads[1] >= reloads[0] + 5,
        "the second transaction must wait through first reload"
    );
}

#[test]
fn the_janitor_s_proof_ends_on_a_run() {
    let mut r = Routes::new();
    r.state(active("city", "janitor", "claude-sonnet-5-5"));
    r.reads(json!([]));
    r.answer(
        &[
            "bd",
            "update",
            "proof-example",
            "--set-metadata",
            "weforge.capacity.proof.result=proved",
            "--set-metadata",
            "weforge.capacity.proof.run=city-capacity completed order",
        ],
        json!({}),
    );
    r.answer(
        &[
            "bd",
            "close",
            "proof-example",
            "--reason",
            "Proved by the run city-capacity completed order",
        ],
        json!({}),
    );
    r.answer(&["reload", "--soft", "--timeout", "5m"], json!({}));
    r.run(
        &[
            "proved",
            "proof-example",
            "--run",
            "city-capacity completed order",
        ],
        0,
    );
    assert!(r.saved()["proofs"].as_object().unwrap().is_empty());
}

#[test]
fn standing_contains_only_passing_pairs_and_a_city_run_has_no_merge() {
    use std::collections::BTreeMap;
    use weforge_method::capacity::routes::standing;
    let r = Routes::new();
    let table = table::load(&r.city).unwrap();
    let mut janitor = proof("janitor", "claude-sonnet-5-5");
    janitor["metadata"]
        .as_object_mut()
        .unwrap()
        .remove("weforge.capacity.proof.merge");
    janitor["metadata"]["weforge.capacity.proof.rig"] = "city".into();
    janitor["metadata"]["weforge.capacity.proof.run"] = "city-capacity completed order".into();
    let map = standing(
        &table,
        &[proof("implement", "claude-sonnet-5-5"), janitor],
        &BTreeMap::new(),
    );
    assert_eq!(map.len(), 2, "unproven pairs must not appear as proofs");
    assert_eq!(
        map[&("implement".into(), "claude-sonnet-5-5".into())].merge,
        Some(MERGE.into())
    );
    assert_eq!(
        map[&("janitor".into(), "claude-sonnet-5-5".into())].merge,
        None
    );
}

#[test]
fn a_proof_requires_closed_status_and_evidence_and_a_different_effort_is_due() {
    use std::collections::BTreeMap;
    use weforge_method::capacity::routes::standing;
    let r = Routes::new();
    let table = table::load(&r.city).unwrap();
    for (key, value) in [
        ("status", json!("open")),
        ("result", json!("failed")),
        ("pairs", json!("implement=claude-sonnet-5-5@medium")),
        ("merge", json!("incomplete")),
        ("labels", json!([])),
    ] {
        let mut p = proof("implement", "claude-sonnet-5-5");
        if key == "status" || key == "labels" {
            p[key] = value;
        } else {
            p["metadata"][format!("weforge.capacity.proof.{key}")] = value;
        }
        let map = standing(&table, &[p], &BTreeMap::new());
        if key == "pairs" {
            let pair = &map[&("implement".into(), "claude-sonnet-5-5".into())];
            assert_eq!(pair.due, ["effort medium to high"]);
            assert!(!pair.recorded);
        } else {
            assert!(map.is_empty(), "{key}");
        }
    }
}

#[test]
fn proof_entries_name_the_task_and_city_janitor_s_matches_its_group_entry() {
    let r = Routes::new();
    r.state(active("city", "janitor", "claude-sonnet-5-5"));
    let state = routes::load(&r.city.join("state")).unwrap();
    let fragment = routes::render(&table::load(&r.city).unwrap(), &state);
    assert!(fragment.contains("# proof \"proof-example\""), "{fragment}");
    let parsed: toml::Value = toml::from_str(&fragment).unwrap();
    let entries = parsed["patches"]["agent"].as_array().unwrap();
    let last = entries.last().unwrap();
    assert_eq!(last["name"].as_str(), Some("dog"));
    // The group's own entry for the dog carries rig = "*"; the proof's agrees.
    let group = entries
        .iter()
        .find(|entry| entry["name"].as_str() == Some("dog"))
        .unwrap();
    assert_eq!(group["rig"].as_str(), Some("*"));
    assert_eq!(last["rig"].as_str(), Some("*"));
}

#[test]
fn run_is_refused_for_an_implementation_proof_before_any_command() {
    let r = Routes::new();
    r.state(active("workshop", "implement", "claude-sonnet-5-5"));
    let text = r.run(
        &["proved", "proof-example", "--run", "city-capacity order"],
        2,
    );
    assert!(
        text.contains("refused:") && text.contains("janitor"),
        "{text}"
    );
    assert!(r.gc_calls().is_empty());
    assert!(r.saved()["proofs"].get("proof-example").is_some());
}

#[test]
fn a_failed_metadata_write_keeps_the_proof_open_and_its_entries() {
    let mut r = Routes::new();
    r.state(active("workshop", "implement", "claude-sonnet-5-5"));
    r.reads(json!([]));
    r.answer(
        &[
            "bd",
            "update",
            "proof-example",
            "--set-metadata",
            "weforge.capacity.proof.result=failed",
        ],
        json!({"code":1}),
    );
    r.run(
        &["failed", "proof-example", "--reason", "city-capacity fix"],
        1,
    );
    assert!(r.saved()["proofs"].get("proof-example").is_some());
    assert!(!r.gc_calls().iter().any(|c| c["argv"][3] == "close"));
}

#[test]
fn reload_drift_names_the_sessions_that_may_drain() {
    let mut r = Routes::new();
    r.set_answers("implement","claude-sonnet-5-5",None,json!({"stderr":"soft reload: failed to accept config drift on 2 session(s) (workshop/worker-a, workshop/worker-b); affected sessions may still drain\n"}),true);
    let text = r.run(
        &[
            "set",
            "implement",
            "claude-sonnet-5-5",
            "--reason",
            "city-capacity swap",
        ],
        0,
    );
    assert!(text.contains("warning: the reload could not keep workshop/worker-a, workshop/worker-b; they may drain"),"{text}");
}

#[test]
fn codex_proof_names_the_override_and_the_current_pins() {
    let mut r = Routes::new();
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "gpt-6.1-sol");
    r.note_codex_override();
    r.run(&["prove", "--rig", "workshop", "implement=gpt-6.1-sol"], 0);
}

#[test]
fn janitor_proof_opens_city_entries_with_its_group_s_rig() {
    let mut r = Routes::new();
    r.reads(json!([]));
    proof_create(&mut r, "city", "janitor", "claude-sonnet-5-5");
    r.run(&["prove", "--rig", "city", "janitor=claude-sonnet-5-5"], 0);
    let parsed: toml::Value = toml::from_str(&r.fragment()).unwrap();
    let entries = parsed["patches"]["agent"].as_array().unwrap();
    assert_eq!(entries.len(), 17);
    assert_eq!(entries.last().unwrap()["rig"].as_str(), Some("*"));
}

#[test]
fn a_failed_proof_is_not_printed_as_proven() {
    let mut r = Routes::new();
    r.state(active("workshop", "implement", "claude-sonnet-5-5"));
    r.reads(json!([proof("implement", "claude-sonnet-5-5")]));
    r.answer(
        &[
            "bd",
            "update",
            "proof-example",
            "--set-metadata",
            "weforge.capacity.proof.result=failed",
        ],
        json!({}),
    );
    r.answer(
        &[
            "bd",
            "close",
            "proof-example",
            "--reason",
            "Failed: city-capacity fix",
        ],
        json!({}),
    );
    r.answer(&["reload", "--soft", "--timeout", "5m"], json!({}));
    let text = r.run(
        &["failed", "proof-example", "--reason", "city-capacity fix"],
        0,
    );
    assert!(
        !text.contains("claude-sonnet-5-5@high  proven by"),
        "{text}"
    );
}

#[test]
fn an_unrelated_provider_override_is_not_named_on_a_codex_proof() {
    let mut r = Routes::new();
    fs::write(
        r.city.join("city.toml"),
        "[providers.claude]\nresume_command = 'claude --model claude-sonnet-5-5'\n",
    )
    .unwrap();
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "gpt-6.1-sol");
    r.run(&["prove", "--rig", "workshop", "implement=gpt-6.1-sol"], 0);
}

#[test]
fn missing_effort_in_the_table_is_refused_instead_of_panicking() {
    let r = Routes::new();
    fs::write(
        r.city.join("capacity.toml"),
        TABLE.replace(
            "effort = { claude = \"high\", codex = \"high\" }",
            "effort = { claude = \"high\" }",
        ),
    )
    .unwrap();
    let text = r.run(&["show"], 2);
    assert!(
        text.contains("refused:") && text.contains("effort"),
        "{text}"
    );
    assert!(r.gc_calls().is_empty());
}

#[test]
fn a_pin_that_names_no_commit_is_refused() {
    for version in ["sha:main", "sha:abc123", "v1.5.1", "sha:"] {
        let r = Routes::new();
        fs::write(
            r.city.join("pack.toml"),
            format!(
                "[imports.weforge-method]\nversion = \"{version}\"\n[imports.gc]\nversion = \"sha:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"\n"
            ),
        )
        .unwrap();
        let text = r.run(&["prove", "--rig", "workshop", "implement=gpt-6.1-sol"], 2);
        assert!(
            text.contains("refused: invalid pin for weforge-method"),
            "{version}: {text}"
        );
    }
}

// ---- Task 4.1: the route tool reads kinds -------------------------------

/// A closed, passing proof of `pairs` in the new shape.
fn kind_proof(pairs: &str) -> Value {
    json!({"id":"proof-example","issue_type":"task","status":"closed","labels":["route-proof"],"created_at":"2026-11-24T12:00:00Z", "metadata":{
        "weforge.capacity.proof.result":"proved", "weforge.capacity.proof.pairs":pairs,
        "weforge.capacity.proof.rig":"workshop", "weforge.capacity.proof.merge":MERGE,
        "weforge.capacity.proof.harness":"claude=claude@2.1.322 codex=codex@0.167.0"
    }})
}

#[test]
fn in_the_new_shape_a_proof_is_read_as_its_kinds_and_proven_at_the_classes_effort() {
    let mut r = Routes::kinds();
    r.reads(json!([kind_proof("implement=claude-sonnet-5-5@high")]));
    let text = r.run(&["show"], 0);
    assert!(text.contains("implement  middleweight"), "{text}");
    assert!(
        text.lines()
            .any(|line| line == "  claude-sonnet-5-5@high  proven by cccccccccccc"),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|line| line == "  gpt-6.1-terra@high  unproven"),
        "{text}"
    );
    // The proof names implement, not review: review's Sonnet stays unproven.
    let review = text.split("review  ").nth(1).expect("a review kind");
    assert!(
        review.contains("claude-sonnet-5-5@high  unproven"),
        "{text}"
    );
}

/// The long window's suffix may come to the table's id or leave it after a
/// pair was proved.
#[test]
fn in_the_new_shape_a_proof_under_the_other_form_of_an_id_proves_the_model() {
    for (proved, held) in [
        ("claude-sonnet-5-5[1m]", "claude-sonnet-5-5"),
        ("claude-sonnet-5-5", "claude-sonnet-5-5[1m]"),
    ] {
        let mut r = Routes::kinds();
        fs::write(
            r.city.join("capacity.toml"),
            KINDS_TABLE.replace("\"claude-sonnet-5-5\"", &format!("\"{held}\"")),
        )
        .unwrap();
        r.reads(json!([kind_proof(&format!("implement={proved}@high"))]));
        let text = r.run(&["show"], 0);
        let proven = format!("  {held}@high  proven by cccccccccccc");
        assert!(text.lines().any(|line| line == proven), "{text}");
    }
}

#[test]
fn in_the_new_shape_a_janitor_proof_is_upkeeps() {
    let mut r = Routes::kinds();
    let mut proof = kind_proof("janitor=claude-sonnet-5-5@high");
    proof["metadata"]["weforge.capacity.proof.rig"] = "city".into();
    proof["metadata"]["weforge.capacity.proof.run"] = "run-1".into();
    proof["metadata"]
        .as_object_mut()
        .unwrap()
        .remove("weforge.capacity.proof.merge");
    r.reads(json!([proof]));
    let text = r.run(&["show"], 0);
    let upkeep = text.split("upkeep  ").nth(1).expect("an upkeep kind");
    assert!(
        upkeep
            .lines()
            .any(|line| line == "  claude-sonnet-5-5@high  proven by run"),
        "{text}"
    );
}

#[test]
fn in_the_new_shape_a_proof_at_another_effort_is_due() {
    let mut r = Routes::kinds();
    r.reads(json!([kind_proof("implement=claude-sonnet-5-5@medium")]));
    let text = r.run(&["show"], 0);
    assert!(
        text.contains(
            "  claude-sonnet-5-5@high  smoke test due: effort medium to high, since cccccccccccc"
        ),
        "{text}"
    );
}

#[test]
fn in_the_new_shape_route_set_is_refused_naming_route_assign() {
    let r = Routes::kinds();
    let text = r.run(
        &["set", "implement", "claude-sonnet-5-5", "--reason", "swap"],
        2,
    );
    assert!(
        text.contains("refused") && text.contains("route assign"),
        "{text}"
    );
    assert!(r.gc_calls().is_empty(), "nothing is asked of gc");
    assert!(
        !r.city.join("state").exists(),
        "no state or fragment written"
    );
}

#[test]
fn in_the_new_shape_prove_takes_kinds_at_the_classes_efforts() {
    let mut r = Routes::kinds();
    r.reads(json!([]));
    proof_create_recorded(
        &mut r,
        "workshop",
        "superpowers-build-from-convoy",
        "implement=gpt-6.1-terra@high review=claude-sonnet-5-5@high",
        "claude=claude@2.1.322 codex=codex@0.167.0",
    );
    let text = r.run(
        &[
            "prove",
            "--rig",
            "workshop",
            "implement=gpt-6.1-terra",
            "review=claude-sonnet-5-5",
        ],
        0,
    );
    let proof = &r.saved()["proofs"]["proof-example"];
    assert_eq!(proof["rig"], "workshop");
    assert_eq!(proof["pairs"]["implement"], "gpt-6.1-terra");
    assert_eq!(proof["pairs"]["review"], "claude-sonnet-5-5");
    assert!(text.contains("opened: route-proof proof-example"), "{text}");
    // The proof's entries follow the kinds' entries, in the rig alone.
    let parsed: toml::Value = toml::from_str(&r.fragment()).unwrap();
    let entries = parsed["patches"]["agent"].as_array().unwrap();
    let alpha: Vec<_> = entries
        .iter()
        .filter(|entry| entry.get("rig").and_then(toml::Value::as_str) == Some("workshop"))
        .collect();
    assert!(!alpha.is_empty(), "the proof writes entries for alpha");
    let implementer = alpha
        .iter()
        .find(|entry| entry["name"].as_str() == Some("superpowers.implementer"))
        .expect("an implementer entry");
    assert_eq!(
        implementer["option_defaults"]["model"].as_str(),
        Some("gpt-6.1-terra")
    );
    assert_eq!(
        implementer["option_defaults"]["effort"].as_str(),
        Some("high")
    );
}

#[test]
fn in_the_new_shape_a_proof_of_a_provider_the_configuration_lacks_is_refused() {
    let mut r = Routes::kinds();
    // The configuration holds claude alone; the table's model is codex's.
    r.answer(
        &["config", "show", "--json"],
        json!({"stdout": json!({"config": {"Providers": {"claude": {}}}}).to_string()}),
    );
    r.reads(json!([]));
    let text = r.run(
        &["prove", "--rig", "workshop", "implement=gpt-6.1-terra"],
        2,
    );
    assert!(text.contains("refused"), "{text}");
    assert!(text.contains("provider codex is absent"), "{text}");
    assert!(
        !r.city.join("state/routes.json").exists(),
        "no state is saved: {text}"
    );
    assert!(
        !r.city.join("state/routes.toml").exists(),
        "no fragment is written: {text}"
    );
    assert!(
        r.gc_calls()
            .iter()
            .all(|call| !call.to_string().contains("\"create\"")),
        "no proof task is created: {text}"
    );
}

#[test]
fn in_the_new_shape_only_upkeep_proves_in_the_city() {
    let mut r = Routes::kinds();
    r.reads(json!([]));
    let text = r.run(
        &["prove", "--rig", "city", "implement=claude-sonnet-5-5"],
        2,
    );
    assert!(text.contains("refused"), "{text}");
    assert!(!r.city.join("state/routes.json").exists(), "{text}");
    proof_create_recorded(
        &mut r,
        "city",
        "the dog's orders",
        "upkeep=claude-sonnet-5-5@high",
        "claude=claude@2.1.322",
    );
    r.run(&["prove", "--rig", "city", "upkeep=claude-sonnet-5-5"], 0);
    assert_eq!(
        r.saved()["proofs"]["proof-example"]["pairs"]["upkeep"],
        "claude-sonnet-5-5"
    );
}

#[test]
fn in_the_new_shape_show_lists_each_convoy_kind_and_an_assignment() {
    let mut r = Routes::kinds();
    r.state(json!({"assignments": {"alpha": {
        "implement": "codex", "review": "claude", "upkeep": "claude",
        "part": "wm-86r61", "at": "2026-11-24T12:00:00Z"
    }}}));
    r.reads(json!([]));
    let text = r.run(&["show"], 0);
    for kind in ["implement", "review", "upkeep"] {
        assert!(text.contains(&format!("{kind}  middleweight")), "{text}");
    }
    assert!(
        text.lines()
            .any(|line| line == "  in alpha: gpt-6.1-terra@high (assigned)"),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|line| line == "  in alpha: claude-sonnet-5-5@high (assigned)"),
        "{text}"
    );
}

#[test]
fn a_routes_state_of_groups_loads_in_the_new_shape_and_is_dropped_at_the_first_write() {
    let mut r = Routes::kinds();
    // WeForge's routes state on 2026-11-19: groups at the city and in one rig.
    r.state(json!({
        "city": {"implement": "gpt-6.1-sol", "review": "claude-opus-5-5"},
        "roles": {},
        "rigs": {"alpha": {"groups": {"implement": "claude-sonnet-5-5"}, "roles": {}}},
        "proofs": {}
    }));
    r.reads(json!([]));
    let text = r.run(&["show"], 0);
    assert_eq!(
        text.lines()
            .filter(|line| line.contains("route: dropped"))
            .count(),
        1,
        "{text}"
    );
    assert!(!text.contains("(set)"), "{text}");
    proof_create_recorded(
        &mut r,
        "workshop",
        "superpowers-build-from-convoy",
        "implement=claude-sonnet-5-5@high",
        "claude=claude@2.1.322",
    );
    r.run(
        &["prove", "--rig", "workshop", "implement=claude-sonnet-5-5"],
        0,
    );
    let saved = r.saved();
    assert!(
        saved["city"].as_object().is_none_or(|m| m.is_empty()),
        "{saved}"
    );
    assert!(
        saved["rigs"].as_object().is_none_or(|m| m.is_empty()),
        "{saved}"
    );
}

#[test]
fn usable_answers_proven_due_and_unproven() {
    let r = Routes::kinds();
    let table = table::load(&r.city).unwrap();
    let proofs = [kind_proof("implement=claude-sonnet-5-5@high"), {
        let mut proof = kind_proof("review=claude-sonnet-5-5@medium");
        proof["id"] = "proof-review".into();
        proof
    }];
    let standing = routes::standing(&table, &proofs, &std::collections::BTreeMap::new());
    assert_eq!(
        routes::usable(&table, &standing, "implement", "claude-sonnet-5-5"),
        Usable::Proven
    );
    assert_eq!(
        routes::usable(&table, &standing, "review", "claude-sonnet-5-5"),
        Usable::Due(vec!["effort medium to high".to_owned()])
    );
    // A proof is of its kind: implement's proof does not prove review's, and a
    // model nobody proved, or the table lacks, is unproven.
    assert_eq!(
        routes::usable(&table, &standing, "upkeep", "claude-sonnet-5-5"),
        Usable::Unproven
    );
    assert_eq!(
        routes::usable(&table, &standing, "implement", "gpt-6.1-terra"),
        Usable::Unproven
    );
    assert_eq!(
        routes::usable(&table, &standing, "implement", "no-such-model"),
        Usable::Unproven
    );
}

#[test]
fn in_the_new_shape_show_words_each_model_as_usable_answers_for_it() {
    let mut r = Routes::kinds();
    let proofs = [kind_proof("implement=claude-sonnet-5-5@high"), {
        let mut proof = kind_proof("review=claude-sonnet-5-5@medium");
        proof["id"] = "proof-review".into();
        proof
    }];
    r.reads(json!(proofs));
    let table = table::load(&r.city).unwrap();
    let standing = routes::standing(&table, &proofs, &std::collections::BTreeMap::new());
    let text = r.run(&["show"], 0);
    let mut seen = [false; 3];
    for kind in ["implement", "review", "upkeep"] {
        let section = text
            .split(&format!("{kind}  middleweight\n"))
            .nth(1)
            .expect("a kind")
            .split("middleweight\n")
            .next()
            .unwrap();
        for id in ["claude-sonnet-5-5", "gpt-6.1-terra"] {
            let line = section
                .lines()
                .find(|line| line.starts_with(&format!("  {id}@")))
                .unwrap_or_else(|| panic!("no {id} under {kind}: {text}"));
            let (word, at) = match routes::usable(&table, &standing, kind, id) {
                Usable::Proven => ("proven by", 0),
                Usable::Due(_) => ("smoke test due", 1),
                Usable::Unproven => ("unproven", 2),
            };
            assert!(line.contains(word), "{kind} {id}: {line}");
            seen[at] = true;
        }
    }
    assert_eq!(seen, [true; 3], "the listing showed each answer: {text}");
}

//! city-capacity: route persistence and the standing proof contract.

mod support;

use std::fs;
use std::process::Command;

use serde_json::{Map, Value, json};
use support::Harness;
use weforge_method::capacity::routes::{self, Usable};
use weforge_method::capacity::table;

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
            "[workspace]\nprovider = \"claude\"\n",
        )
        .unwrap();
        // Gas City's own form: every import's version is "sha:<hex>".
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
        routes.answer(
            &["config", "show", "--json"],
            json!({"stdout": json!({"config": {"Providers": {"claude": {}, "codex": {}}}}).to_string()}),
        );
        routes.agents(None);
        routes
    }

    fn codex_override(&self, model: &str) {
        fs::write(
            self.city.join("city.toml"),
            format!(
                "[workspace]\nprovider = \"claude\"\n[providers.codex]\nresume_command = 'codex resume --model {model}'\n"
            ),
        )
        .unwrap();
    }

    fn agents(&mut self, missing_kind_in_workshop: Option<&str>) {
        let table = table::load(&self.city).unwrap();
        let agents: Vec<_> = table
            .kinds
            .iter()
            .flat_map(|(kind, entry)| {
                entry.roles.iter().flat_map(move |role| {
                    let mut list = vec![json!({"qualified_name": role, "name": role})];
                    if missing_kind_in_workshop != Some(kind.as_str()) {
                        list.push(json!({
                            "qualified_name": format!("workshop/{role}"),
                            "dir": "workshop",
                            "name": role
                        }));
                    }
                    list
                })
            })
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
            json!({"stdout": proofs.to_string()}),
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

    fn note_codex_override(&mut self, name: &str) {
        let mut found = false;
        let mut fixture = Map::new();
        for (key, value) in &self.fixture {
            let mut key: Value = serde_json::from_str(key).unwrap();
            if let Some(args) = key[1].as_array_mut()
                && args.get(3) == Some(&json!("create"))
            {
                let at = args.iter().position(|v| v == "--description").unwrap() + 1;
                let description = args[at].as_str().unwrap().to_owned()
                    + &format!(
                        " While Codex's command override stands, a resumed session runs {name} at high."
                    );
                args[at] = description.into();
                found = true;
            }
            fixture.insert(key.to_string(), value.clone());
        }
        assert!(found);
        self.fixture = fixture;
    }
}

fn proof(kind: &str, model: &str) -> Value {
    json!({"id":"proof-example","issue_type":"task","status":"closed","labels":["route-proof"],"created_at":"2026-11-12T12:00:00Z", "metadata":{
        "weforge.capacity.proof.result":"proved", "weforge.capacity.proof.pairs":format!("{kind}={model}@high"),
        "weforge.capacity.proof.rig":"workshop", "weforge.capacity.proof.merge":MERGE
    }})
}

fn kind_proof(pairs: &str) -> Value {
    json!({"id":"proof-example","issue_type":"task","status":"closed","labels":["route-proof"],"created_at":"2026-11-24T12:00:00Z", "metadata":{
        "weforge.capacity.proof.result":"proved", "weforge.capacity.proof.pairs":pairs,
        "weforge.capacity.proof.rig":"workshop", "weforge.capacity.proof.merge":MERGE,
        "weforge.capacity.proof.harness":"claude=claude@2.1.322 codex=codex@0.167.0"
    }})
}

fn active(rig: &str, kind: &str, model: &str) -> Value {
    json!({"proofs":{"proof-example":{"rig":rig,"pairs":{kind:model}}}})
}

fn proof_create(r: &mut Routes, rig: &str, kind: &str, model: &str) {
    let formula = if kind == "upkeep" {
        "the dog's orders"
    } else {
        "superpowers-build-from-convoy"
    };
    let pairs = format!("{kind}={model}@high");
    let recorded = if model.starts_with("claude-") {
        "claude=claude@2.1.322"
    } else {
        "codex=codex@0.167.0"
    };
    proof_create_recorded(r, rig, formula, &pairs, recorded);
}

fn proof_create_recorded(r: &mut Routes, rig: &str, formula: &str, pairs: &str, recorded: &str) {
    let pins = "weforge-method:aaaaaaaaaaaa gascity-packs:bbbbbbbbbbbb";
    let metadata = json!({"weforge.capacity.proof.rig":rig,"weforge.capacity.proof.pairs":pairs,"weforge.capacity.proof.formula":formula,"weforge.capacity.proof.pins":pins,"weforge.capacity.proof.harness":recorded}).to_string();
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
fn show_preserves_handwritten_routes_and_creates_nothing_on_first_read() {
    let mut r = Routes::new();
    r.reads(json!([]));
    let dir = r.city.join("state");
    let text = r.run(&["show"], 0);
    let calls = r.gc_calls();
    assert_eq!(calls.len(), 1, "proof read only");
    assert_eq!(calls[0]["argv"][2], "bd");
    assert!(!text.contains("no policy yet"), "{text}");
    assert!(!dir.exists(), "show created {}", dir.display());
    fs::create_dir(&dir).unwrap();
    let routes = "[[patches.agent]]\nname = 'gc.publisher'\nprovider = 'antigravity'\n";
    fs::write(dir.join("routes.toml"), routes).unwrap();
    r.run(&["show"], 0);
    assert_eq!(r.fragment(), routes);
    assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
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
fn a_recorded_harness_that_matches_proves() {
    let mut r = Routes::new();
    let mut p = proof("implement", "gpt-6.1-terra");
    p["metadata"]["weforge.capacity.proof.harness"] = "codex=codex@0.167.0".into();
    r.reads(json!([p]));
    let text = r.run(&["show"], 0);
    assert!(
        text.lines()
            .any(|line| line == "  gpt-6.1-terra@high  proven by cccccccccccc"),
        "{text}"
    );
}

#[test]
fn a_new_version_makes_the_pair_due() {
    let mut r = Routes::new();
    let mut p = proof("implement", "gpt-6.1-terra");
    p["metadata"]["weforge.capacity.proof.harness"] = "codex=codex@0.166.0".into();
    r.reads(json!([p]));
    let text = r.run(&["show"], 0);
    assert!(
        text.contains(
            "gpt-6.1-terra@high  smoke test due: codex version 0.166.0 to 0.167.0, since cccccccccccc"
        ),
        "{text}"
    );
}

#[test]
fn a_new_command_makes_the_pair_due() {
    let mut r = Routes::new();
    let mut p = proof("implement", "gpt-6.1-terra");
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
    let mut older = proof("implement", "gpt-6.1-terra");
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
    let mut p = proof("implement", "gpt-6.1-terra");
    p["metadata"]["weforge.capacity.proof.harness"] = "codex=codex@0.166.0".into();
    r.reads(json!([p]));
    r.fixture.insert(
        json!(["codex", ["--version"]]).to_string(),
        json!([{"code":1,"stderr":"version unavailable"}]),
    );
    let text = r.run(&["show"], 0);
    assert!(
        text.contains("gpt-6.1-terra@high  proven by cccccccccccc"),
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
    let mut p = proof("implement", "gpt-6.1-terra");
    p["metadata"]["weforge.capacity.proof.pairs"] = "implement=gpt-6.1-terra@medium".into();
    p["metadata"]["weforge.capacity.proof.harness"] = "codex=codex-old@0.166.0".into();
    r.reads(json!([p]));
    let text = r.run(&["show"], 0);
    assert!(
        text.contains("smoke test due: effort medium to high, codex harness codex-old to codex, codex version 0.166.0 to 0.167.0, since cccccccccccc"),
        "{text}"
    );
}

#[test]
fn prove_refuses_another_codex_model_while_the_override_stands() {
    let r = Routes::new();
    r.codex_override("gpt-6.1-sol");
    let text = r.run(
        &["prove", "--rig", "workshop", "implement=gpt-6.1-terra"],
        2,
    );
    assert!(
        text.contains("refused:") && text.contains("override") && text.contains("gpt-6.1-sol"),
        "{text}"
    );
    assert!(r.gc_calls().is_empty());
}

/// A city made from the template includes `routes.toml` at its root, so the
/// route tool writes that file and no other.
#[test]
fn prove_writes_the_file_city_toml_includes() {
    let mut r = Routes::new();
    let written = fs::read_to_string(r.city.join("city.toml")).unwrap();
    fs::write(
        r.city.join("city.toml"),
        format!("include = [\"routes.toml\"]\n\n{written}"),
    )
    .unwrap();
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "claude-sonnet-5-5");
    r.run(
        &["prove", "--rig", "workshop", "implement=claude-sonnet-5-5"],
        0,
    );
    let rooted = fs::read_to_string(r.city.join("routes.toml")).unwrap();
    assert!(rooted.contains("claude-sonnet-5-5"), "{rooted}");
    assert!(!r.city.join("state/routes.toml").exists());
    assert_eq!(
        r.saved()["proofs"]["proof-example"]["pairs"]["implement"],
        "claude-sonnet-5-5"
    );
}

#[test]
fn invalid_rig_targets_are_refused_before_state_proof_or_reload_changes() {
    for (rig, missing, expected) in [
        ("typo", None, "typo"),
        ("workshop", Some("implement"), "implement"),
    ] {
        let mut r = Routes::new();
        r.state(json!({"proofs":{}}));
        r.reads(json!([]));
        proof_create(&mut r, rig, "implement", "claude-sonnet-5-5");
        r.agents(missing);
        let before_state = fs::read(r.city.join("state/routes.json")).unwrap();
        let text = r.run(&["prove", "--rig", rig, "implement=claude-sonnet-5-5"], 2);
        assert!(text.contains(expected), "{text}");
        assert_eq!(
            fs::read(r.city.join("state/routes.json")).unwrap(),
            before_state
        );
        assert!(!r.city.join("state/routes.toml").exists());
        assert!(
            !r.gc_calls()
                .iter()
                .any(|call| call["argv"][2] == "reload" || call["argv"][3] == "create")
        );
    }
}

#[test]
fn prove_is_refused_when_a_harness_cannot_be_read() {
    let mut r = Routes::new();
    r.codex_override("gpt-6.1-sol");
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "gpt-6.1-sol");
    // Complete the normal successful proof fixture: failure must come from
    // ignoring the unreadable version, rather than an unanswered gc command.
    r.note_codex_override("Sol");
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
    let workshop_impl: Vec<_> = entries
        .iter()
        .filter(|e| {
            e.get("rig").and_then(toml::Value::as_str) == Some("workshop")
                && e["name"].as_str() == Some("superpowers.implementer")
        })
        .collect();
    assert_eq!(
        workshop_impl.len(),
        1,
        "one proof entry for workshop/superpowers.implementer: {workshop_impl:?}"
    );
    assert_eq!(
        workshop_impl[0]["option_defaults"]["model"].as_str(),
        Some("claude-sonnet-5-5")
    );
}

/// A proving run is a build like any other: its own pairs, or a route standing
/// beside them, would take it to Codex past the account's allowance.
#[test]
fn prove_opens_no_proof_whose_work_would_run_on_codex_while_a_run_there_would_be_paid() {
    for (standing, pair) in [
        (json!({}), "implement=gpt-6.1-terra"),
        // The proof is Claude's and the rig's reviewing stands on Codex.
        (
            json!({"assignments": {"workshop": {"implement": "claude", "review": "codex"}}}),
            "implement=claude-sonnet-5-5",
        ),
    ] {
        let mut r = Routes::new();
        r.reads(json!([]));
        r.state(standing.clone());
        r.fixture.insert(
            json!(["codex", ["app-server"]]).to_string(),
            json!([{"stdout": "{\"id\":2,\"result\":{\"ordinaryUsageAllowed\":false}}\n"}]),
        );

        let text = r.run(&["prove", "--rig", "workshop", pair], 2);

        assert!(
            text.contains("refused: codex is used up until its reset, and a run would be paid"),
            "{pair}: {text}"
        );
        assert_eq!(r.saved(), standing);
        assert!(!r.city.join("state/routes.toml").exists());
        assert!(!r.gc_calls().iter().any(|call| {
            call["argv"]
                .as_array()
                .is_some_and(|argv| argv.iter().any(|arg| arg == "create"))
        }));
    }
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
        "[workspace]\nprovider = \"claude\"\n[providers.claude]\nresume_command = 'claude --model claude-sonnet-5-5[1m]'\n",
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
    r.codex_override("gpt-6.1-sol");
    r.reads(json!([]));
    let pairs = "implement=claude-sonnet-5-5@high review=gpt-6.1-sol@high";
    let recorded = "claude=claude@2.1.322 codex=codex@0.167.0";
    proof_create_recorded(
        &mut r,
        "workshop",
        "superpowers-build-from-convoy",
        pairs,
        recorded,
    );
    r.note_codex_override("Sol");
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
    let calls = r.gc_calls();
    let update = calls
        .iter()
        .position(|call| call["argv"][3] == "update")
        .expect("bd update");
    let close = calls
        .iter()
        .position(|call| call["argv"][3] == "close")
        .expect("bd close");
    assert!(update < close, "{calls:?}");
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
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "claude-sonnet-5-5");
    r.answer(
        &["reload", "--soft", "--timeout", "5m"],
        json!({"code":1,"stderr":"reload failed"}),
    );
    let text = r.run(
        &["prove", "--rig", "workshop", "implement=claude-sonnet-5-5"],
        1,
    );
    assert!(r.fragment().contains("claude-sonnet-5-5"));
    assert_eq!(
        r.saved()["proofs"]["proof-example"]["pairs"]["implement"],
        "claude-sonnet-5-5"
    );
    assert!(text.contains("opened: route-proof proof-example"), "{text}");
}

#[test]
fn two_writes_at_once_are_serialized() {
    let mut r = Routes::new();
    // A separate fixture per process avoids making the double's JSON file a
    // competing lock; the production routes state is the shared resource.
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "claude-sonnet-5-5");
    r.answer(
        &["reload", "--soft", "--timeout", "5m"],
        json!({"sleep_secs":1}),
    );
    let mut a = r.command(&["prove", "--rig", "workshop", "implement=claude-sonnet-5-5"]);
    proof_create(&mut r, "city", "upkeep", "gpt-6.1-terra");
    // Give the city proof its own task id so both proofs land in state.
    let mut city_fixture = Map::new();
    for (key, value) in &r.fixture {
        if key.contains("the dog's orders") {
            city_fixture.insert(key.clone(), json!([{"stdout":"{\"id\":\"proof-city\"}"}]));
        } else {
            city_fixture.insert(key.clone(), value.clone());
        }
    }
    r.fixture = city_fixture;
    let mut b = r.command(&["prove", "--rig", "city", "upkeep=gpt-6.1-terra"]);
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
    assert_eq!(
        state["proofs"]["proof-example"]["pairs"]["implement"],
        "claude-sonnet-5-5"
    );
    assert_eq!(
        state["proofs"]["proof-city"]["pairs"]["upkeep"],
        "gpt-6.1-terra"
    );
    let fragment = r.fragment();
    assert!(
        fragment.contains("# proof \"proof-example\" implement")
            && fragment.contains("# proof \"proof-city\" upkeep"),
        "{fragment}"
    );
    let rendered: toml::Value = toml::from_str(&fragment).unwrap();
    let entries = rendered["patches"]["agent"].as_array().unwrap();
    assert!(
        entries.iter().any(|entry| {
            entry.get("rig").and_then(toml::Value::as_str) == Some("workshop")
                && entry["name"].as_str() == Some("superpowers.implementer")
                && entry["option_defaults"]["model"].as_str() == Some("claude-sonnet-5-5")
        }),
        "missing workshop implementer proof entry: {fragment}"
    );
    assert!(
        entries.iter().any(|entry| {
            entry.get("rig").is_none()
                && entry["name"].as_str() == Some("dog")
                && entry["option_defaults"]["model"].as_str() == Some("gpt-6.1-terra")
        }),
        "missing city upkeep proof entry: {fragment}"
    );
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
        "the second transaction must wait through first reload: {reloads:?}"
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
        map[&("implement".into(), "claude:sonnet".into())].merge,
        Some(MERGE.into())
    );
    assert_eq!(map[&("upkeep".into(), "claude:sonnet".into())].merge, None);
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
            assert_eq!(
                routes::usable(&table, &map, "implement", "claude-sonnet-5-5"),
                Usable::Due(vec!["effort medium to high".to_owned()])
            );
            assert!(!map[&("implement".into(), "claude:sonnet".into())].recorded);
        } else {
            assert!(map.is_empty(), "{key}");
        }
    }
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
        text.contains("refused:") && text.contains("upkeep"),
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
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "claude-sonnet-5-5");
    r.answer(
        &["reload", "--soft", "--timeout", "5m"],
        json!({"stderr":"soft reload: failed to accept config drift on 2 session(s) (workshop/worker-a, workshop/worker-b); affected sessions may still drain\n"}),
    );
    let text = r.run(
        &["prove", "--rig", "workshop", "implement=claude-sonnet-5-5"],
        0,
    );
    assert!(
        text.contains(
            "warning: the reload could not keep workshop/worker-a, workshop/worker-b; they may drain"
        ),
        "{text}"
    );
}

#[test]
fn codex_proof_names_the_override_and_the_current_pins() {
    let mut r = Routes::new();
    r.codex_override("gpt-6.1-sol");
    r.reads(json!([]));
    proof_create(&mut r, "workshop", "implement", "gpt-6.1-sol");
    r.note_codex_override("Sol");
    r.run(&["prove", "--rig", "workshop", "implement=gpt-6.1-sol"], 0);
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
        "[workspace]\nprovider = \"claude\"\n[providers.claude]\nresume_command = 'claude --model claude-sonnet-5-5'\n",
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
        TABLE.replace("name = \"Terra\", effort = \"high\"", "name = \"Terra\""),
    )
    .unwrap();
    let text = r.run(&["show"], 2);
    assert!(text.contains("effort"), "{text}");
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

#[test]
fn a_proof_is_read_as_its_kinds_and_proven_at_the_classes_effort() {
    let mut r = Routes::new();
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
fn a_proof_under_the_other_form_of_an_id_proves_the_model() {
    for (proved, held) in [
        ("claude-sonnet-5-5[1m]", "claude-sonnet-5-5"),
        ("claude-sonnet-5-5", "claude-sonnet-5-5[1m]"),
    ] {
        let mut r = Routes::new();
        fs::write(
            r.city.join("capacity.toml"),
            TABLE.replace("\"claude-sonnet-5-5\"", &format!("\"{held}\"")),
        )
        .unwrap();
        r.reads(json!([kind_proof(&format!("implement={proved}@high"))]));
        let text = r.run(&["show"], 0);
        let proven = format!("  {held}@high  proven by cccccccccccc");
        assert!(text.lines().any(|line| line == proven), "{text}");
    }
}

#[test]
fn a_proof_of_an_older_release_proves_the_lines_current_model() {
    let mut r = Routes::new();
    let proofs = [kind_proof(
        "implement=claude-sonnet-5-4@high review=gpt-6-terra@high",
    )];
    r.reads(json!(proofs));
    let table = table::load(&r.city).unwrap();
    let standing = routes::standing(&table, &proofs, &std::collections::BTreeMap::new());
    for (kind, id) in [
        ("implement", "claude-sonnet-5-5"),
        ("review", "gpt-6.1-terra"),
    ] {
        assert_eq!(
            routes::usable(&table, &standing, kind, id),
            Usable::Proven,
            "{kind} {id}"
        );
    }
    let text = r.run(&["show"], 0);
    for id in ["claude-sonnet-5-5", "gpt-6.1-terra"] {
        let proven = format!("  {id}@high  proven by cccccccccccc");
        assert!(text.lines().any(|line| line == proven), "{text}");
    }
}

#[test]
fn a_proof_of_another_line_proves_nothing() {
    let r = Routes::new();
    let table = table::load(&r.city).unwrap();
    let proofs = [kind_proof(
        "implement=claude-opus-5-4@high review=gpt-6-sol@high",
    )];
    let standing = routes::standing(&table, &proofs, &std::collections::BTreeMap::new());
    for (kind, id) in [
        ("implement", "claude-sonnet-5-5"),
        ("review", "gpt-6.1-terra"),
    ] {
        assert_eq!(
            routes::usable(&table, &standing, kind, id),
            Usable::Unproven,
            "{kind} {id}"
        );
    }
}

#[test]
fn an_older_releases_proof_is_due_on_an_effort_or_harness_change() {
    let mut r = Routes::new();
    let mut harness = kind_proof("review=gpt-6-terra@high");
    harness["id"] = "proof-review".into();
    harness["metadata"]["weforge.capacity.proof.harness"] = "codex=codex@0.166.0".into();
    r.reads(json!([
        kind_proof("implement=claude-sonnet-5-4@medium"),
        harness
    ]));
    let text = r.run(&["show"], 0);
    for due in [
        "  claude-sonnet-5-5@high  smoke test due: effort medium to high, since cccccccccccc",
        "  gpt-6.1-terra@high  smoke test due: codex version 0.166.0 to 0.167.0, since cccccccccccc",
    ] {
        assert!(text.lines().any(|line| line == due), "{text}");
    }
}

#[test]
fn a_line_at_two_efforts_holds_each_model_to_its_own() {
    let r = Routes::with_table(&TABLE.replace(
        r#"claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }"#,
        r#"claude = { id = "claude-sonnet-5-6", name = "Sonnet", effort = "medium" }"#,
    ));
    let table = table::load(&r.city).unwrap();
    let proofs = [kind_proof("implement=claude-sonnet-5-5@high")];
    let standing = routes::standing(&table, &proofs, &std::collections::BTreeMap::new());
    assert_eq!(
        routes::usable(&table, &standing, "implement", "claude-sonnet-5-5"),
        Usable::Proven
    );
    assert_eq!(
        routes::usable(&table, &standing, "implement", "claude-sonnet-5-6"),
        Usable::Due(vec!["effort high to medium".to_owned()])
    );
}

#[test]
fn a_janitor_proof_is_upkeeps() {
    let mut r = Routes::new();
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
fn a_proof_at_another_effort_is_due() {
    let mut r = Routes::new();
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
fn route_set_is_no_longer_a_subcommand() {
    let r = Routes::new();
    let text = r.run(
        &["set", "implement", "claude-sonnet-5-5", "--reason", "swap"],
        2,
    );
    assert!(text.contains("unrecognized subcommand"), "{text}");
    assert!(r.gc_calls().is_empty(), "nothing is asked of gc");
    assert!(
        !r.city.join("state").exists(),
        "no state or fragment written"
    );
}

#[test]
fn prove_takes_kinds_at_the_classes_efforts() {
    let mut r = Routes::new();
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
fn a_proof_of_a_provider_the_configuration_lacks_is_refused() {
    let mut r = Routes::new();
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
fn only_upkeep_proves_in_the_city() {
    let mut r = Routes::new();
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
fn show_lists_each_convoy_kind_and_an_assignment() {
    let mut r = Routes::new();
    r.state(json!({"assignments": {"alpha": {
        "implement": "codex", "review": "claude", "upkeep": "claude",
        "part": "wm-abcde", "at": "2026-11-24T12:00:00Z"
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
fn a_routes_state_with_retired_keys_loads_and_loses_them_on_write() {
    let mut r = Routes::new();
    // A routes state with the retired empty keys a live city holds before its
    // first write under this version.
    r.state(json!({
        "city": {},
        "roles": {},
        "rigs": {},
        "proofs": {}
    }));
    r.reads(json!([]));
    let text = r.run(&["show"], 0);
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
    for retired in ["city", "roles", "rigs"] {
        assert!(
            saved.get(retired).is_none(),
            "retired key {retired} remained: {saved}"
        );
    }
    assert_eq!(
        saved["proofs"]["proof-example"]["pairs"]["implement"],
        "claude-sonnet-5-5"
    );
}

#[test]
fn usable_answers_proven_due_and_unproven() {
    let r = Routes::new();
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
fn show_words_each_model_as_usable_answers_for_it() {
    let mut r = Routes::new();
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

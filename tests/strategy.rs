//! Personal-pack: begin the serving record in the city's planning scope.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Map, Value, json};
use support::Harness;

const NOW: &str = "2026-11-19T08:00:00Z";
const TITLE: &str = "weforge: the record of what the operator's strategy tool has been served";

fn initial_metadata(time: &str, changes: Value) -> String {
    let values = std::collections::BTreeMap::from([
        ("weforge.strategy.begun", time.to_owned()),
        ("weforge.strategy.before", time.to_owned()),
        ("weforge.strategy.done", "[]".to_owned()),
        ("weforge.strategy.changes", changes.to_string()),
    ]);
    serde_json::to_string(&values).unwrap()
}

#[test]
fn start_makes_the_standing_bead_with_the_time_it_is_run() {
    let h = Harness::new();
    h.link("gc");
    let city = h.root.path().join("city");
    fs::create_dir(&city).unwrap();
    let city_text = city.to_str().unwrap();
    let metadata = initial_metadata(NOW, json!({}));
    let create = [
        "bd",
        "create",
        "--title",
        TITLE,
        "--type",
        "task",
        "--priority",
        "2",
        "--label",
        "strategy",
        "--metadata",
        &metadata,
        "--json",
    ];
    let answers: Vec<(&[&str], Value)> = vec![
        (
            &[
                "bd",
                "list",
                "--label",
                "strategy",
                "--status",
                "open,in_progress",
                "--json",
                "-n",
                "0",
            ],
            json!({"stdout": "[]"}),
        ),
        (
            &[
                "bd", "list", "--label", "strategy", "--status", "closed", "--json", "-n", "0",
            ],
            json!({"stdout": "[]"}),
        ),
        (
            &["bd", "list", "--all", "--json", "-n", "0"],
            json!({"stdout": "[]"}),
        ),
        (&create, json!({"stdout": "{\"id\":\"test-strategy\"}"})),
    ];
    let mut fixture = Map::new();
    for (args, answer) in answers {
        let mut full = vec!["--city", city_text];
        full.extend_from_slice(args);
        fixture.insert(json!(["gc", full]).to_string(), json!([answer]));
    }
    let fixture_path = h.root.path().join("answers.json");
    fs::write(&fixture_path, Value::Object(fixture).to_string()).unwrap();

    // A sibling path keeps this test compilable before the new binary exists.
    // Cargo builds the binary for integration tests once it is declared.
    let program =
        Path::new(env!("CARGO_BIN_EXE_weforge-test-double")).with_file_name("weforge-own-pack");
    let output = Command::new(&program)
        .args(["strategy", "start"])
        .current_dir(&city)
        .env_clear()
        .envs(h.env())
        .env("GC_CITY", &city)
        .env("WEFORGE_NOW", NOW)
        .env("STUB_FIXTURE", &fixture_path)
        .env("STUB_LOG", &h.log)
        .output()
        .expect("strategy start must be available as weforge-own-pack");
    assert_eq!(
        output.status.code(),
        Some(0),
        "strategy start failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let calls = h.calls();
    let created: Vec<_> = calls
        .iter()
        .filter(|call| call["argv"][2] == "bd" && call["argv"][3] == "create")
        .collect();
    assert_eq!(created.len(), 1, "start must create one standing bead");
    let written: Vec<_> = calls
        .iter()
        .filter(|call| call["argv"][2] == "bd" && call["argv"][3] == "update")
        .collect();
    assert!(
        written.is_empty(),
        "creation must include the initial state"
    );
    let mut expected = vec!["--city", city_text];
    expected.extend_from_slice(&create);
    assert_eq!(created[0]["argv"], json!(expected));
    assert!(calls.iter().all(|call| {
        call["tool"] == "gc"
            && call["argv"][0] == "--city"
            && call["argv"][1] == city_text
            && !call["argv"].as_array().unwrap().iter().any(|arg| {
                arg.as_str()
                    .is_some_and(|arg| arg.contains("weforge.strategy.pipeline"))
            })
    }));
}

struct StrategyTest {
    h: Harness,
    city: std::path::PathBuf,
    answers: Map<String, Value>,
}

impl StrategyTest {
    fn new(open: Value, closed: Value, rows: Value) -> Self {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        let mut test = Self {
            h,
            city,
            answers: Map::new(),
        };
        test.answer(
            &["rig", "list", "--json"],
            json!({"stdout": json!({"rigs": [
                {"name": "city", "prefix": "zz"},
                {"name": "example", "prefix": "longscope"}
            ]}).to_string()}),
        );
        test.answer(
            &[
                "bd",
                "list",
                "--label",
                "strategy",
                "--status",
                "open,in_progress",
                "--json",
                "-n",
                "0",
            ],
            json!({"stdout": open.to_string()}),
        );
        test.answer(
            &[
                "bd", "list", "--label", "strategy", "--status", "closed", "--json", "-n", "0",
            ],
            json!({"stdout": closed.to_string()}),
        );
        test.answer(
            &["bd", "list", "--all", "--json", "-n", "0"],
            json!({"stdout": rows.to_string()}),
        );
        test
    }

    fn answer(&mut self, args: &[&str], answer: Value) {
        let mut full = vec!["--city", self.city.to_str().unwrap()];
        full.extend_from_slice(args);
        self.answers
            .insert(json!(["gc", full]).to_string(), json!([answer]));
    }

    fn create(&mut self, time: &str, changes: Value, answer: Value) {
        self.answer(
            &[
                "bd",
                "create",
                "--title",
                TITLE,
                "--type",
                "task",
                "--priority",
                "2",
                "--label",
                "strategy",
                "--metadata",
                &initial_metadata(time, changes),
                "--json",
            ],
            answer,
        );
    }

    fn assert_created_state(&self, time: &str, changes: Value) {
        let calls = self.h.calls();
        let writes: Vec<_> = calls
            .iter()
            .filter(|call| call["argv"][3] != "list")
            .collect();
        assert_eq!(writes.len(), 1, "start must write once, when creating");
        assert_eq!(
            writes[0]["argv"],
            json!([
                "--city",
                self.city.to_str().unwrap(),
                "bd",
                "create",
                "--title",
                TITLE,
                "--type",
                "task",
                "--priority",
                "2",
                "--label",
                "strategy",
                "--metadata",
                initial_metadata(time, changes),
                "--json"
            ])
        );
    }

    fn write(&mut self, time: &str, changes: Value, again: bool, reopen: bool) {
        let begun = format!("weforge.strategy.begun={time}");
        let before = format!("weforge.strategy.before={time}");
        let changes = format!("weforge.strategy.changes={changes}");
        let mut args = vec![
            "bd",
            "update",
            "test-strategy",
            "--set-metadata",
            &begun,
            "--set-metadata",
            &before,
            "--set-metadata",
            "weforge.strategy.done=[]",
            "--set-metadata",
            &changes,
        ];
        if again {
            args.extend(["--unset-metadata", "weforge.strategy.pipeline"]);
        }
        if reopen {
            args.extend(["--status", "open"]);
        }
        self.answer(&args, json!({"stdout": ""}));
    }

    fn run(&self, args: &[&str]) -> std::process::Output {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        Command::new(
            Path::new(env!("CARGO_BIN_EXE_weforge-test-double")).with_file_name("weforge-own-pack"),
        )
        .args(["strategy", "start"])
        .args(args)
        .current_dir(&self.city)
        .env_clear()
        .envs(self.h.env())
        .env("GC_CITY", &self.city)
        .env("WEFORGE_NOW", NOW)
        .env("STUB_FIXTURE", fixture)
        .env("STUB_LOG", &self.h.log)
        .output()
        .unwrap()
    }

    fn no_writes(&self) {
        assert!(
            self.h.calls().iter().all(|call| call["argv"][3] == "list"),
            "a refusal must write nothing: {:?}",
            self.h.calls()
        );
    }

    fn assert_restart_comment(&self, reason: &str) {
        let calls = self.h.calls();
        let comments: Vec<_> = calls
            .iter()
            .enumerate()
            .filter(|(_, call)| call["argv"][3] == "comments")
            .collect();
        assert_eq!(comments.len(), 1, "restart must comment exactly once");
        let (comment_index, comment) = comments[0];
        assert_eq!(
            comment["argv"],
            json!([
                "--city",
                self.city.to_str().unwrap(),
                "bd",
                "comments",
                "add",
                "test-strategy",
                format!("begun again at {NOW}: {reason}")
            ])
        );
        let updates: Vec<_> = calls
            .iter()
            .enumerate()
            .filter(|(_, call)| call["argv"][3] == "update")
            .collect();
        assert_eq!(updates.len(), 1, "restart must update exactly once");
        assert!(
            updates[0].0 < comment_index,
            "comment must follow the update"
        );
    }
}

fn standing() -> Value {
    json!({"id": "test-strategy", "status": "open", "labels": ["strategy"], "metadata": {
        "weforge.strategy.begun": "2026-11-18T00:00:00Z",
        "weforge.strategy.before": "2026-11-18T00:00:00Z",
        "weforge.strategy.done": "[]",
        "weforge.strategy.changes": "{}",
        "weforge.strategy.pipeline": "{}"
    }})
}

fn assert_exit(output: &std::process::Output, code: i32, contains: &str) {
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(code), "{text}");
    assert!(text.contains(contains), "missing {contains:?}: {text}");
}

#[test]
fn start_since_sets_an_earlier_time() {
    let rows = json!([
        {"id": "test-change", "issue_type": "epic", "status": "open", "priority": 2, "labels": ["personal-pack"]},
        {"id": "test-phase", "parent": "test-change", "labels": ["phase:build"]}
    ]);
    let changes =
        json!({"personal-pack": {"status": "open", "priority": 2, "blocks": [], "at": NOW}});
    let since = "2026-11-17T00:00:00Z";
    let mut t = StrategyTest::new(json!([]), json!([]), rows);
    t.create(
        since,
        changes.clone(),
        json!({"stdout": "{\"id\":\"test-strategy\"}"}),
    );
    assert_exit(
        &t.run(&["--since", "2026-11-17T00:00:00Z"]),
        0,
        "2026-11-17T00:00:00Z",
    );
    t.assert_created_state(since, changes);
}

#[test]
fn failed_creation_needs_no_followup_state_write() {
    let mut t = StrategyTest::new(json!([]), json!([]), json!([]));
    t.create(
        NOW,
        json!({}),
        json!({"code": 1, "stderr": "write refused"}),
    );
    assert_exit(&t.run(&[]), 1, "city");
    t.assert_created_state(NOW, json!({}));
}

#[test]
fn start_makes_no_second_bead() {
    let t = StrategyTest::new(json!([standing()]), json!([]), json!([]));
    assert_exit(&t.run(&[]), 2, "2026-11-18T00:00:00Z");
    t.no_writes();
}

#[test]
fn a_standing_bead_a_hand_has_claimed_is_still_the_record() {
    let mut claimed = standing();
    claimed["status"] = json!("in_progress");
    claimed["assignee"] = json!("weforge-method.strategy");
    claimed["metadata"]["weforge.charge.hand"] = json!("weforge-method.strategy");
    let t = StrategyTest::new(json!([claimed]), json!([]), json!([]));
    assert_exit(&t.run(&[]), 2, "2026-11-18T00:00:00Z");
    t.no_writes();
}

#[test]
fn start_again_with_a_reason_moves_the_time_and_comments_it() {
    let mut t = StrategyTest::new(json!([standing()]), json!([]), json!([]));
    t.write(NOW, json!({}), true, false);
    t.answer(
        &[
            "bd",
            "comments",
            "add",
            "test-strategy",
            &format!("begun again at {NOW}: record resumed"),
        ],
        json!({"stdout": ""}),
    );
    assert_exit(&t.run(&["--again", "--reason", "record resumed"]), 0, NOW);
    t.assert_restart_comment("record resumed");
}

#[test]
fn start_again_without_a_reason_is_refused() {
    let t = StrategyTest::new(json!([standing()]), json!([]), json!([]));
    assert_exit(&t.run(&["--again"]), 2, "reason");
    t.no_writes();
}

#[test]
fn start_with_a_closed_bead_is_refused_without_again() {
    let mut record = standing();
    record["status"] = "closed".into();
    record["closed_at"] = "2026-11-18T03:00:00Z".into();
    let t = StrategyTest::new(json!([]), json!([record]), json!([]));
    assert_exit(&t.run(&[]), 2, "2026-11-18T03:00:00Z");
    t.no_writes();
}

#[test]
fn start_again_reopens_a_closed_bead() {
    let mut record = standing();
    record["status"] = "closed".into();
    record["closed_at"] = "2026-11-18T03:00:00Z".into();
    let mut t = StrategyTest::new(json!([]), json!([record]), json!([]));
    t.write(NOW, json!({}), true, true);
    t.answer(
        &[
            "bd",
            "comments",
            "add",
            "test-strategy",
            &format!("begun again at {NOW}: record resumed"),
        ],
        json!({"stdout": ""}),
    );
    assert_exit(&t.run(&["--again", "--reason", "record resumed"]), 0, NOW);
    t.assert_restart_comment("record resumed");
}

#[test]
fn a_reason_naming_a_store_id_is_refused() {
    for id in ["zz-123ab", "zz-a", "zz-123456789.12", "longscope-123456"] {
        let t = StrategyTest::new(json!([standing()]), json!([]), json!([]));
        assert_exit(
            &t.run(&["--again", "--reason", &format!("resume after {id}")]),
            2,
            "store ID",
        );
        t.no_writes();
    }
}

#[test]
fn hyphenated_ordinary_words_are_accepted_as_reasons() {
    for reason in [
        "resume after a re-check",
        "the tool moved to a pre-built copy",
        "co-owner asked",
        "re-start after a pause",
        "we re-begin it",
    ] {
        let mut t = StrategyTest::new(json!([standing()]), json!([]), json!([]));
        t.write(NOW, json!({}), true, false);
        t.answer(
            &[
                "bd",
                "comments",
                "add",
                "test-strategy",
                &format!("begun again at {NOW}: {reason}"),
            ],
            json!({"stdout": ""}),
        );
        assert_exit(&t.run(&["--again", "--reason", reason]), 0, NOW);
        t.assert_restart_comment(reason);
    }
}

#[test]
fn unreadable_store_prefixes_write_nothing() {
    for answer in [
        json!({"code": 1, "stderr": "scope unavailable"}),
        json!({"stdout": "not-json"}),
        json!({"stdout": "{\"rigs\":[]}"}),
        json!({"stdout": "{\"rigs\":[{}]}"}),
        json!({"stdout": "{\"rigs\":[{\"prefix\":\"\"}]}"}),
    ] {
        let mut t = StrategyTest::new(json!([standing()]), json!([]), json!([]));
        t.answer(&["rig", "list", "--json"], answer);
        assert_exit(
            &t.run(&["--again", "--reason", "record resumed"]),
            1,
            "city",
        );
        t.no_writes();
    }
}

#[test]
fn two_standing_beads_are_refused() {
    let t = StrategyTest::new(json!([standing(), standing()]), json!([]), json!([]));
    assert_exit(&t.run(&[]), 2, "2 open strategy beads");
    t.no_writes();
}

#[test]
fn an_unreadable_state_names_its_key() {
    for (key, value) in [
        ("begun", "not-a-time"),
        ("before", "not-a-time"),
        ("done", "{"),
        ("done", "{}"),
        ("pipeline", "[]"),
        ("changes", "[]"),
    ] {
        let key = format!("weforge.strategy.{key}");
        let mut record = standing();
        record["metadata"][&key] = value.into();
        let t = StrategyTest::new(json!([record]), json!([]), json!([]));
        assert_exit(&t.run(&["--again", "--reason", "record resumed"]), 2, &key);
        t.no_writes();
    }
}

#[test]
fn start_takes_the_epics_fields_and_no_pipeline() {
    let rows = json!([
        {"id": "test-change", "issue_type": "epic", "status": "deferred", "priority": 4, "labels": ["personal-pack"], "dependencies": [{"type": "blocks", "depends_on_id": "test-other"}]},
        {"id": "test-phase", "parent": "test-change", "labels": ["phase:build"]},
        {"id": "test-other", "issue_type": "epic", "status": "open", "priority": 1, "labels": ["another-change"]},
        {"id": "test-other-phase", "parent": "test-other", "labels": ["phase:plan"]},
        {"id": "test-part", "parent": "test-change", "issue_type": "epic", "status": "open", "priority": 1, "labels": ["personal-pack"]},
        {"id": "test-arc", "issue_type": "epic", "status": "open", "priority": 1, "labels": ["an-arc"]}
    ]);
    let mut t = StrategyTest::new(json!([]), json!([]), rows);
    // The outer changes object is emitted in slug order.
    let changes: Value = serde_json::from_str(&format!(r#"{{"another-change":{{"status":"open","priority":1,"blocks":[],"at":"{NOW}"}},"personal-pack":{{"status":"deferred","priority":4,"blocks":["another-change"],"at":"{NOW}"}}}}"#)).unwrap();
    t.create(
        NOW,
        changes.clone(),
        json!({"stdout": "{\"id\":\"test-strategy\"}"}),
    );
    assert_exit(&t.run(&[]), 0, NOW);
    t.assert_created_state(NOW, changes);
}

#[test]
fn unreadable_city_scope_writes_nothing() {
    let mut t = StrategyTest::new(json!([]), json!([]), json!([]));
    t.answer(
        &["bd", "list", "--all", "--json", "-n", "0"],
        json!({"code": 1, "stderr": "scope unavailable"}),
    );
    assert_exit(&t.run(&[]), 1, "city");
    t.no_writes();
}

#[test]
fn a_reason_naming_a_url_is_refused() {
    let t = StrategyTest::new(json!([standing()]), json!([]), json!([]));
    assert_exit(
        &t.run(&["--again", "--reason", "see https://example.invalid/record"]),
        2,
        "URL",
    );
    t.no_writes();
}

#[test]
fn an_oversized_snapshot_is_refused_before_creating_a_bead() {
    let mut rows = vec![];
    for n in 0..700 {
        let id = format!("test-epic-{n}");
        let slug = format!("change-{n}-{}", "x".repeat(160));
        rows.push(json!({"id": id, "issue_type": "epic", "status": "open", "priority": 2, "labels": [slug]}));
        rows.push(json!({"id": format!("test-phase-{n}"), "parent": id, "labels": ["phase:plan"]}));
    }
    let t = StrategyTest::new(json!([]), json!([]), json!(rows));
    assert_exit(&t.run(&[]), 2, "0 entries in done");
    t.no_writes();
}

#[test]
fn missing_state_keys_and_invalid_done_records_are_refused() {
    for suffix in ["begun", "before", "done", "changes"] {
        let mut row = standing();
        let key = format!("weforge.strategy.{suffix}");
        row["metadata"].as_object_mut().unwrap().remove(&key);
        let t = StrategyTest::new(json!([row]), json!([]), json!([]));
        assert_exit(&t.run(&["--again", "--reason", "record resumed"]), 2, &key);
        t.no_writes();
    }
    for entry in [
        json!({"key": "personal-pack:decision:test-record", "at": NOW, "as": "unknown"}),
        json!({"key": "personal-pack:decision:test-record", "at": "bad-time", "as": "served"}),
        json!({"key": "city:position:test-record", "at": NOW, "as": "served"}),
    ] {
        let mut row = standing();
        row["metadata"]["weforge.strategy.done"] = json!([entry]).to_string().into();
        let t = StrategyTest::new(json!([row]), json!([]), json!([]));
        assert_exit(
            &t.run(&["--again", "--reason", "record resumed"]),
            2,
            "weforge.strategy.done",
        );
        t.no_writes();
    }
}

#[test]
fn the_command_wrapper_and_help_describe_the_strategy_record() {
    use std::os::unix::fs::PermissionsExt;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let wrapper = root.join("commands/strategy/run.sh");
    assert_eq!(
        fs::read_to_string(&wrapper).unwrap(),
        "#!/bin/sh\nexec weforge-own-pack strategy \"$@\"\n"
    );
    assert_ne!(
        fs::metadata(wrapper).unwrap().permissions().mode() & 0o111,
        0
    );
    let help = fs::read_to_string(root.join("commands/strategy/help.md")).unwrap();
    for text in [
        "strategy start",
        "strategy owed",
        "strategy served",
        "--since",
        "--again",
        "--reason",
        "--change",
        "--json",
        "--through",
        "--pass",
        "weforge.strategy.begun",
        "weforge.strategy.before",
        "weforge.strategy.done",
        "weforge.strategy.pipeline",
        "weforge.strategy.changes",
        "calls no tool",
        "knows of none",
        "100 KB",
    ] {
        assert!(help.contains(text), "strategy help omits {text}");
    }
}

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
        self.run_strategy("start", args)
    }

    fn run_strategy(&self, command: &str, args: &[&str]) -> std::process::Output {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        Command::new(
            Path::new(env!("CARGO_BIN_EXE_weforge-test-double")).with_file_name("weforge-own-pack"),
        )
        .args(["strategy", command])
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

#[test]
fn no_standing_bead_lists_nothing_and_writes_nothing() {
    let mut t = StrategyTest::new(json!([]), json!([]), json!([]));
    // No snapshot or rig read is needed when there is no record to serve.
    t.answers.retain(|key, _| key.contains("strategy"));

    let output = t.run_strategy("owed", &[]);

    assert_exit(&output, 0, "record: not begun");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "record: not begun; the Mayor begins it with gc weforge-method strategy start\n"
    );
    assert!(output.stderr.is_empty());
    let calls = t.h.calls();
    assert_eq!(
        calls.len(),
        2,
        "only open and closed record reads: {calls:?}"
    );
    t.no_writes();
}

fn strategy_fixture(name: &str) -> Value {
    serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/strategy")
                .join(name),
        )
        .unwrap(),
    )
    .unwrap()
}

struct OwedTest {
    test: StrategyTest,
    city_rows: Value,
    rig_rows: Value,
    mail: Value,
    comments: Value,
    record: Value,
}

impl OwedTest {
    fn new() -> Self {
        let mut record = standing();
        record["metadata"]["weforge.charge.hand"] = "weforge-method.serving".into();
        record["metadata"]["weforge.strategy.changes"] = json!({
            "alpha": {"status":"open", "priority":2, "blocks":[], "at":"2026-11-18T00:00:00Z"},
            "beta": {"status":"closed", "priority":2, "blocks":[], "at":"2026-11-18T00:00:00Z"}
        })
        .to_string()
        .into();
        Self {
            test: StrategyTest::new(json!([]), json!([]), json!([])),
            city_rows: strategy_fixture("city.json"),
            rig_rows: strategy_fixture("rig.json"),
            mail: strategy_fixture("mail.json"),
            comments: strategy_fixture("comments.json"),
            record,
        }
    }

    fn prepare(&mut self) {
        self.test.answer(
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
            json!({"stdout": json!([self.record.clone()]).to_string()}),
        );
        let mut rows = self.city_rows.as_array().unwrap().clone();
        rows.push(self.record.clone());
        self.test.answer(
            &["bd", "list", "--all", "--json", "-n", "0"],
            json!({"stdout": json!(rows).to_string()}),
        );
        self.test.answer(
            &["rig", "list", "--json"],
            json!({"stdout": "{\"rigs\":[{\"name\":\"example\"}]}"}),
        );
        self.test.answer(
            &[
                "bd", "--rig", "example", "list", "--all", "--json", "-n", "0",
            ],
            json!({"stdout": self.rig_rows.to_string()}),
        );
        self.test.answer(
            &[
                "bd",
                "list",
                "--all",
                "--include-ephemeral",
                "--type",
                "message",
                "--json",
                "-n",
                "0",
            ],
            json!({"stdout": self.mail.to_string()}),
        );
        for (id, rows) in self.comments.as_object().unwrap() {
            self.test.answer(
                &["bd", "comments", id, "--json"],
                json!({"stdout": rows.to_string()}),
            );
        }
    }

    fn listing(&mut self, args: &[&str]) -> Value {
        self.prepare();
        let mut full = vec!["--json"];
        full.extend_from_slice(args);
        let output = self.test.run_strategy("owed", &full);
        assert_exit(&output, 0, "owed");
        assert!(
            output.stderr.is_empty(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

fn hook_rows(listing: &Value, hook: &str) -> Vec<Value> {
    listing["owed"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["hook"] == hook)
        .cloned()
        .collect()
}

#[test]
fn each_strategy_hook_is_listed_once() {
    let listing = OwedTest::new().listing(&[]);
    let rows = listing["owed"].as_array().unwrap();
    let keys: std::collections::BTreeSet<_> = rows
        .iter()
        .map(|row| row["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys.len(), rows.len());
    for hook in [
        "change-opened",
        "spec-approved",
        "plan-approved",
        "decision",
        "course-changed",
        "change-closed",
        "position",
    ] {
        assert!(
            !hook_rows(&listing, hook).is_empty(),
            "missing {hook}: {listing}"
        );
    }
}

#[test]
fn a_change_with_a_part_epic_is_a_change_and_an_arc_is_not() {
    let listing = OwedTest::new().listing(&[]);
    let opened = hook_rows(&listing, "change-opened");
    assert_eq!(opened.len(), 2);
    assert!(
        opened
            .iter()
            .all(|row| row["target"] == "alpha" || row["target"] == "beta")
    );
}

#[test]
fn a_comment_newer_than_the_epic_s_updated_at_is_listed() {
    let listing = OwedTest::new().listing(&[]);
    let comment = hook_rows(&listing, "decision")
        .into_iter()
        .find(|row| row["record"] == "test-comment")
        .unwrap();
    assert_eq!(comment["at"], "2026-11-18T07:00:00Z");
}

#[test]
fn an_added_dependency_is_timed_by_its_own_creation() {
    let mut t = OwedTest::new();
    t.city_rows[0]["dependencies"] =
        json!([{"type":"blocks","depends_on_id":"test-beta","created_at":"2026-11-18T06:00:00Z"}]);
    let listing = t.listing(&[]);
    let rows = hook_rows(&listing, "course-changed");
    assert!(rows.iter().any(|row| row["at"] == "2026-11-18T06:00:00Z"));
}

#[test]
fn a_removed_dependency_is_an_untimed_candidate() {
    let mut t = OwedTest::new();
    let mut changes: Value = serde_json::from_str(
        t.record["metadata"]["weforge.strategy.changes"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    changes["alpha"]["blocks"] = json!(["beta"]);
    t.record["metadata"]["weforge.strategy.changes"] = changes.to_string().into();
    let listing = t.listing(&[]);
    assert!(
        hook_rows(&listing, "course-changed")
            .iter()
            .any(|row| row["at"].is_null() && row["candidate"] == true)
    );
    assert!(listing["owed"].as_array().unwrap().last().unwrap()["at"].is_null());
}

#[test]
fn only_blocks_between_change_epics_count() {
    let mut t = OwedTest::new();
    t.city_rows[0]["dependencies"] = json!([
        {"type":"related","depends_on_id":"test-beta","created_at":"2026-11-18T06:00:00Z"},
        {"type":"blocks","depends_on_id":"test-arc","created_at":"2026-11-18T06:00:00Z"}
    ]);
    let listing = t.listing(&[]);
    assert_eq!(
        hook_rows(&listing, "course-changed").len(),
        1,
        "only proposal opened"
    );
}

#[test]
fn a_hook_served_or_passed_over_is_not_listed_again() {
    let mut t = OwedTest::new();
    t.record["metadata"]["weforge.strategy.done"] = json!([
        {"key":"alpha:decision:test-comment","at":"2026-11-18T07:00:00Z","as":"passed"},
        {"key":"alpha:change-opened:test-alpha","at":"2026-11-18T01:00:00Z","as":"served"}
    ])
    .to_string()
    .into();
    let listing = t.listing(&[]);
    assert!(
        listing["owed"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["key"] != "alpha:decision:test-comment"
                && row["key"] != "alpha:change-opened:test-alpha")
    );
}

#[test]
fn a_hook_before_the_record_s_start_is_not_listed() {
    let mut t = OwedTest::new();
    t.record["metadata"]["weforge.strategy.begun"] = "2026-11-18T06:30:00Z".into();
    t.record["metadata"]["weforge.strategy.before"] = "2026-11-18T06:30:00Z".into();
    let listing = t.listing(&[]);
    assert!(hook_rows(&listing, "change-opened").is_empty());
    assert!(!hook_rows(&listing, "decision").is_empty());
}

#[test]
fn decisions_and_course_changes_are_candidates() {
    let listing = OwedTest::new().listing(&[]);
    for row in listing["owed"].as_array().unwrap() {
        assert_eq!(
            row["candidate"],
            row["hook"] == "decision" || row["hook"] == "course-changed"
        );
    }
}

#[test]
fn a_comment_on_an_arc_s_epic_or_a_standing_bead_is_not_a_candidate() {
    let mut t = OwedTest::new();
    t.city_rows[7]["comment_count"] = 1.into();
    t.record["comment_count"] = 1.into();
    t.comments["test-arc"] = json!([{"id":"test-arc-comment","created_at":"2026-11-18T07:00:00Z"}]);
    t.comments["test-strategy"] =
        json!([{"id":"test-standing-comment","created_at":"2026-11-18T07:00:00Z"}]);
    let listing = t.listing(&[]);
    assert!(
        listing["owed"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["record"] != "test-arc-comment"
                && row["record"] != "test-standing-comment")
    );
    assert!(
        t.test
            .h
            .calls()
            .iter()
            .all(|call| !(call["argv"][3] == "comments"
                && (call["argv"][4] == "test-arc" || call["argv"][4] == "test-strategy")))
    );
}

#[test]
fn mail_from_a_hand_is_a_candidate_and_from_an_order_a_wake_or_a_build_is_not() {
    let listing = OwedTest::new().listing(&[]);
    let rows: Vec<_> = hook_rows(&listing, "decision")
        .into_iter()
        .filter(|row| row["record"].as_str().unwrap().starts_with("test-mail-"))
        .collect();
    assert_eq!(rows.len(), 3, "{rows:?}");
}

#[test]
fn a_hand_s_mail_is_the_change_its_charge_names_in_any_scope() {
    let listing = OwedTest::new().listing(&[]);
    for id in ["test-mail-city-charge", "test-mail-rig-charge"] {
        assert!(
            hook_rows(&listing, "decision")
                .iter()
                .any(|row| row["record"] == id && row["target"] == "alpha")
        );
    }
}

#[test]
fn a_hand_s_mail_with_no_charge_is_the_longest_slug_its_name_begins() {
    let mut t = OwedTest::new();
    let mut epic = t.city_rows[0].clone();
    epic["id"] = "test-alpha-followup".into();
    epic["labels"] = json!(["alpha-followup"]);
    epic["comment_count"] = 0.into();
    t.city_rows.as_array_mut().unwrap().push(epic);
    t.city_rows.as_array_mut().unwrap().push(json!({"id":"test-followup-phase","parent":"test-alpha-followup","labels":["phase:build"],"status":"open"}));
    let listing = t.listing(&[]);
    assert!(
        hook_rows(&listing, "decision")
            .iter()
            .any(|row| row["record"] == "test-mail-prefix" && row["target"] == "alpha-followup")
    );
}

#[test]
fn a_hand_s_mail_charged_on_the_standing_bead_is_not_listed() {
    let listing = OwedTest::new().listing(&[]);
    assert!(
        hook_rows(&listing, "decision")
            .iter()
            .all(|row| row["record"] != "test-mail-standing")
    );
}

#[test]
fn an_epic_closed_with_a_phase_open_is_a_course_change_and_not_a_close() {
    let mut t = OwedTest::new();
    t.city_rows[0]["status"] = "closed".into();
    t.city_rows[0]["closed_at"] = "2026-11-18T06:00:00Z".into();
    let listing = t.listing(&[]);
    assert!(
        hook_rows(&listing, "change-closed")
            .iter()
            .all(|row| row["target"] != "alpha")
    );
    assert!(
        hook_rows(&listing, "course-changed")
            .iter()
            .any(|row| row["record"] == "test-alpha")
    );
}

#[test]
fn a_change_of_priority_deferral_or_dependency_is_a_course_change() {
    for (key, value) in [("priority", json!(1)), ("status", json!("deferred"))] {
        let mut t = OwedTest::new();
        t.city_rows[0][key] = value;
        let listing = t.listing(&[]);
        assert!(
            hook_rows(&listing, "course-changed")
                .iter()
                .any(|row| row["what"] != "proposal opened")
        );
    }
}

#[test]
fn a_task_transition_a_park_one_part_s_merge_and_a_hold_for_pace_are_never_listed() {
    let listing = OwedTest::new().listing(&[]);
    for row in listing["owed"].as_array().unwrap() {
        assert!(
            ![
                "test-part",
                "test-park",
                "test-rig-part",
                "test-rig-task",
                "test-workflow"
            ]
            .contains(&row["record"].as_str().unwrap())
        );
        assert!(!row["what"].as_str().unwrap().contains("hold"));
    }
}

#[test]
fn change_lists_a_change_s_whole_record_with_no_bead() {
    let mut t = OwedTest::new();
    t.prepare();
    t.test.answer(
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
        json!({"stdout":"[]"}),
    );
    let output = t
        .test
        .run_strategy("owed", &["--json", "--change", "alpha"]);
    assert_exit(&output, 0, "owed");
    let listing: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        listing["owed"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["target"] == "alpha")
    );
    assert_eq!(hook_rows(&listing, "change-opened").len(), 1);
    assert!(
        hook_rows(&listing, "course-changed")
            .iter()
            .any(|row| row["what"] == "epic fields")
    );
}

#[test]
fn a_closed_standing_bead_is_named_and_not_begun_again() {
    let mut record = standing();
    record["status"] = "closed".into();
    record["closed_at"] = "2026-11-18T04:00:00Z".into();
    let t = StrategyTest::new(json!([]), json!([record]), json!([]));
    let output = t.run_strategy("owed", &[]);
    assert_exit(&output, 0, "record: closed at 2026-11-18T04:00:00Z");
    t.no_writes();
}

#[test]
fn an_unreadable_city_scope_lists_nothing() {
    for args in [
        vec!["bd", "list", "--all", "--json", "-n", "0"],
        vec![
            "bd", "--rig", "example", "list", "--all", "--json", "-n", "0",
        ],
        vec![
            "bd",
            "list",
            "--all",
            "--include-ephemeral",
            "--type",
            "message",
            "--json",
            "-n",
            "0",
        ],
        vec!["bd", "comments", "test-alpha", "--json"],
    ] {
        let mut t = OwedTest::new();
        t.prepare();
        t.test
            .answer(&args, json!({"code":1,"stderr":"scope unavailable"}));
        let output = t.test.run_strategy("owed", &[]);
        assert_exit(
            &output,
            1,
            if args.contains(&"example") {
                "example"
            } else {
                "city"
            },
        );
        assert!(output.stdout.is_empty());
        assert_eq!(String::from_utf8_lossy(&output.stderr).lines().count(), 1);
    }
}

#[test]
fn the_listing_holds_no_tool_and_no_text_of_a_record() {
    let mut t = OwedTest::new();
    let listing = t.listing(&[]);
    let text = listing.to_string();
    assert!(!text.contains("private body"));
    assert!(!text.contains("mail body"));
    for row in listing["owed"].as_array().unwrap() {
        assert_eq!(row.as_object().unwrap().len(), 7);
    }
    assert!(t.test.h.calls().iter().all(|call| call["tool"] == "gc"
        && !["create", "update"].contains(&call["argv"][3].as_str().unwrap_or(""))));
}

#[test]
fn the_hook_derivation_uses_only_supplied_listings() {
    use std::collections::BTreeMap;
    use weforge_method::{
        capacity::pipeline::Stores,
        own_pack::hooks::{Facts, derive},
    };
    let stores = Stores {
        city: strategy_fixture("city.json").as_array().unwrap().clone(),
        rigs: vec![(
            "example".into(),
            strategy_fixture("rig.json").as_array().unwrap().clone(),
        )],
    };
    let comments: BTreeMap<String, Vec<Value>> =
        serde_json::from_value(strategy_fixture("comments.json")).unwrap();
    let mail = strategy_fixture("mail.json");
    let pipeline = BTreeMap::new();
    let facts = Facts {
        stores: &stores,
        comments: &comments,
        mail: mail.as_array().unwrap(),
        pipeline: &pipeline,
        state: None,
        standing_id: None,
        change: None,
        through: NOW,
    };
    let hooks = derive(&facts, &|_| Err("this snapshot needs no digest".into())).unwrap();
    assert!(hooks.iter().any(|hook| hook.record == "test-comment"));
    assert!(
        hooks
            .iter()
            .any(|hook| hook.record == "test-mail-rig-charge" && hook.target == "alpha")
    );
}

#[test]
fn text_lists_timed_hooks_in_order_and_untimed_candidates_last() {
    let mut t = OwedTest::new();
    let mut changes: Value = serde_json::from_str(
        t.record["metadata"]["weforge.strategy.changes"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    changes["alpha"]["blocks"] = json!(["beta"]);
    t.record["metadata"]["weforge.strategy.changes"] = changes.to_string().into();
    t.prepare();
    let output = t.test.run_strategy("owed", &[]);
    assert_exit(&output, 0, "through:");
    let text = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(
        lines[0],
        "record: begun 2026-11-18T00:00:00Z, done before 2026-11-18T00:00:00Z"
    );
    assert_eq!(*lines.last().unwrap(), format!("through: {NOW}"));
    assert!(lines[lines.len() - 2].starts_with("candidate: alpha:course-changed:"));
    assert!(lines[lines.len() - 2].contains(" - "));
    let times: Vec<_> = lines[1..lines.len() - 2]
        .iter()
        .map(|line| line.split_whitespace().nth(2).unwrap())
        .collect();
    assert!(times.windows(2).all(|pair| pair[0] <= pair[1]));
}

#[test]
fn whole_change_ignores_a_later_cursor_and_done_entries() {
    let mut t = OwedTest::new();
    t.record["metadata"]["weforge.strategy.before"] = NOW.into();
    t.record["metadata"]["weforge.strategy.done"] =
        json!([{"key":"alpha:decision:test-comment","at":NOW,"as":"served"}])
            .to_string()
            .into();
    let listing = t.listing(&["--change", "alpha"]);
    assert_eq!(hook_rows(&listing, "change-opened").len(), 1);
    assert!(
        hook_rows(&listing, "decision")
            .iter()
            .any(|row| row["record"] == "test-comment")
    );
}

#[test]
fn malformed_required_listings_print_no_partial_output() {
    for text in ["not-json", "{}", "[null]"] {
        let mut t = OwedTest::new();
        t.prepare();
        t.test.answer(
            &["bd", "comments", "test-alpha", "--json"],
            json!({"stdout":text}),
        );
        let output = t.test.run_strategy("owed", &["--json"]);
        assert_exit(&output, 1, "city");
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn a_numeric_comment_id_keeps_its_identity_in_the_key() {
    let mut t = OwedTest::new();
    t.comments["test-alpha"][0]["id"] = 17.into();
    let listing = t.listing(&[]);
    assert!(
        hook_rows(&listing, "decision")
            .iter()
            .any(|row| row["key"] == "alpha:decision:17" && row["record"] == "17")
    );
}

#[test]
fn a_closed_proposal_keeps_both_its_opening_and_decision_hooks() {
    for args in [vec![], vec!["--change", "alpha"]] {
        let mut t = OwedTest::new();
        let proposal = t
            .city_rows
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|row| row["id"] == "test-proposal")
            .unwrap();
        proposal["status"] = "closed".into();
        proposal["closed_at"] = "2026-11-18T06:00:00Z".into();
        let listing = t.listing(&args);
        for (hook, at) in [
            ("course-changed", "2026-11-18T05:00:00Z"),
            ("decision", "2026-11-18T06:00:00Z"),
        ] {
            assert!(
                hook_rows(&listing, hook)
                    .iter()
                    .any(|row| row["key"] == format!("alpha:{hook}:test-proposal")
                        && row["at"] == at),
                "missing {hook} for {args:?}: {listing}"
            );
        }
    }
}

#[test]
fn whole_change_reports_the_existing_record_without_filtering_its_hooks() {
    let mut t = OwedTest::new();
    t.record["metadata"]["weforge.strategy.before"] = NOW.into();
    let listing = t.listing(&["--change", "alpha"]);
    assert_eq!(listing["begun"], "2026-11-18T00:00:00Z");
    assert_eq!(listing["before"], NOW);
    assert_eq!(hook_rows(&listing, "change-opened").len(), 1);
    let output = t.test.run_strategy("owed", &["--change", "alpha"]);
    assert_exit(&output, 0, "record: begun 2026-11-18T00:00:00Z");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .next()
            .unwrap(),
        format!("record: begun 2026-11-18T00:00:00Z, done before {NOW}")
    );
}

#[test]
fn whole_change_refuses_duplicate_standing_records() {
    let mut t = OwedTest::new();
    t.prepare();
    t.test.answer(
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
        json!({"stdout":json!([t.record.clone(),t.record.clone()]).to_string()}),
    );
    let output = t.test.run_strategy("owed", &["--change", "alpha"]);
    assert_exit(&output, 2, "2 open strategy beads");
    assert!(output.stdout.is_empty());
}

#[test]
fn whole_change_names_a_closed_record_and_still_lists_the_whole_change() {
    let mut t = OwedTest::new();
    t.prepare();
    t.record["status"] = "closed".into();
    t.record["closed_at"] = "2026-11-18T06:00:00Z".into();
    t.test.answer(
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
        json!({"stdout":"[]"}),
    );
    t.test.answer(
        &[
            "bd", "list", "--label", "strategy", "--status", "closed", "--json", "-n", "0",
        ],
        json!({"stdout":json!([t.record.clone()]).to_string()}),
    );
    let output = t.test.run_strategy("owed", &["--change", "alpha"]);
    assert_exit(&output, 0, "record: closed at 2026-11-18T06:00:00Z");
    assert!(String::from_utf8_lossy(&output.stdout).contains("alpha:change-opened:test-alpha"));
}

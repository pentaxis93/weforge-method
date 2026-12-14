mod support;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::Harness;
use weforge_method::item::store::Store;

const INIT_ARGS: [&str; 9] = [
    "init",
    "--prefix",
    "lia",
    "--proxied-server",
    "--non-interactive",
    "--skip-agents",
    "--skip-hooks",
    "--init-if-missing",
    "--quiet",
];

struct ItemTest {
    harness: Harness,
    city: PathBuf,
    fixture: PathBuf,
}

impl ItemTest {
    fn new() -> Self {
        let harness = Harness::new();
        harness.link("bd");
        harness.link("gc");
        let city = harness.root.path().join("city");
        fs::create_dir(&city).unwrap();
        let fixture = harness.root.path().join("answers.json");
        fs::write(&fixture, "{}").unwrap();
        Self {
            harness,
            city,
            fixture,
        }
    }

    fn allow_init(&self) {
        let key = json!(["bd", INIT_ARGS]).to_string();
        fs::write(&self.fixture, json!({ key: [{}] }).to_string()).unwrap();
    }

    fn routes(&self, contents: &str) -> PathBuf {
        let beads = self.city.join(".beads");
        fs::create_dir(&beads).unwrap();
        let path = beads.join("routes.jsonl");
        fs::write(&path, contents).unwrap();
        path
    }

    fn configure(&self, command: &mut Command) {
        command
            .current_dir(self.harness.root.path())
            .env_clear()
            .envs(self.harness.env())
            .env("GC_CITY", &self.city)
            .env("BEADS_DIR", self.city.join(".beads"))
            .env("STUB_FIXTURE", &self.fixture)
            .env("STUB_LOG", &self.harness.log)
            .env("HOME", self.harness.root.path())
            .env("DOLT_ROOT_PATH", self.harness.root.path().join("dolt"));
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-item"));
        self.configure(&mut command);
        command.args(args);
        command
    }

    fn with_real_store() -> Self {
        let test = Self::new();
        fs::remove_file(test.harness.bin.join("bd")).unwrap();
        fs::create_dir(test.harness.root.path().join("dolt")).unwrap();
        fs::create_dir_all(test.store_root()).unwrap();
        successful(test.bd(&[
            "init",
            "--prefix",
            "lia",
            "--skip-agents",
            "--skip-hooks",
            "--non-interactive",
            "--quiet",
        ]));
        test
    }

    fn answer_gc(&self, responses: &[(&[&str], Value)]) {
        let answers: serde_json::Map<String, Value> = responses
            .iter()
            .map(|(args, response)| {
                let mut argv = vec!["--city", self.city.to_str().unwrap()];
                argv.extend_from_slice(args);
                (json!(["gc", argv]).to_string(), json!([response]))
            })
            .collect();
        fs::write(&self.fixture, json!(answers).to_string()).unwrap();
    }

    fn store_root(&self) -> PathBuf {
        Store::at(&self.city).root().to_path_buf()
    }

    fn bd(&self, args: &[&str]) -> Output {
        let root = self.store_root();
        let mut command = Command::new("bd");
        self.configure(&mut command);
        command
            .args(args)
            .current_dir(&root)
            .env("BEADS_DIR", root.join(".beads"))
            .env("BEADS_ACTOR", "item-test")
            .env_remove("BEADS_DB")
            .env_remove("BD_DB")
            .output()
            .unwrap()
    }

    fn bd_json(&self, args: &[&str]) -> Value {
        serde_json::from_slice(&successful(self.bd(args)).stdout).unwrap()
    }

    fn run(&self, args: &[&str]) -> String {
        let output = successful(self.command(args).output().unwrap());
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn capture(&self, options: &[&str]) -> String {
        let mut args = vec!["capture", "--title", "check-instrument", "--to", "operator"];
        args.extend_from_slice(options);
        self.run(&args).strip_prefix("item: ").unwrap().to_owned()
    }

    fn item(&self, id: &str) -> Value {
        self.bd_json(&["show", id, "--json"])[0].clone()
    }

    fn items(&self) -> Vec<Value> {
        self.bd_json(&["list", "--json", "-n", "0", "--status", "all"])
            .as_array()
            .unwrap()
            .clone()
    }

    fn comments(&self, id: &str) -> Vec<String> {
        self.bd_json(&["comments", id, "--json"])
            .as_array()
            .unwrap()
            .iter()
            .map(|comment| comment["text"].as_str().unwrap().to_owned())
            .collect()
    }
}

#[test]
fn init_makes_the_store_with_its_own_prefix() {
    let test = ItemTest::new();
    test.allow_init();
    let store = test.city.join(".gc/weforge-liaison");

    let output = test
        .command(&["init"])
        .env("BEADS_DB", "caller-beads-db")
        .env("BD_DB", "caller-bd-db")
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let store_path = stdout.trim().strip_prefix("store: ").unwrap();
    assert_eq!(Path::new(store_path), store);

    let calls = test.harness.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0]["tool"], "bd");
    assert_eq!(calls[0]["argv"], json!(INIT_ARGS));
    assert_eq!(calls[0]["cwd"], json!(store));
    assert_eq!(calls[0]["gc_env"]["BEADS_DIR"], json!(store.join(".beads")));
    let env = calls[0]["gc_env"].as_object().unwrap();
    assert!(!env.contains_key("BEADS_DB"), "bd received BEADS_DB");
    assert!(!env.contains_key("BD_DB"), "bd received BD_DB");
}

#[test]
fn init_calls_no_gc_and_writes_no_route() {
    let test = ItemTest::new();
    test.allow_init();
    let contents = "{ \"prefix\": \"town\", \"path\": \".\" }\n";
    let routes = test.routes(contents);

    let output = test.command(&["init"]).output().unwrap();

    assert!(output.status.success(), "{output:?}");
    assert!(test.harness.calls().iter().all(|call| call["tool"] != "gc"));
    assert_eq!(fs::read(routes).unwrap(), contents.as_bytes());
}

#[test]
fn init_refuses_a_prefix_the_city_routes() {
    let test = ItemTest::new();
    test.routes("{\"prefix\":\"lia\",\"path\":\"../rig\"}\n");

    let output = test.command(&["init"]).output().unwrap();

    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(test.harness.calls().is_empty());
    assert!(!test.city.join(".gc/weforge-liaison").exists());
}

#[test]
fn an_act_without_the_store_says_so() {
    let test = ItemTest::new();

    let output = test.command(&["list"]).output().unwrap();

    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("item init"));
    assert!(test.harness.calls().is_empty());
}

#[test]
fn every_act_has_a_help_entry() {
    let output = ItemTest::new().command(&["--help"]).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let parser_help = String::from_utf8(output.stdout).unwrap();
    let parsed: BTreeSet<_> = parser_help
        .split_once("Commands:\n")
        .unwrap()
        .1
        .lines()
        .take_while(|line| line.starts_with("  "))
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    let help = include_str!("../commands/item/help.md");
    let documented: BTreeSet<_> = help
        .split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|span| span.strip_prefix("item "))
        .filter_map(|form| form.split_whitespace().next())
        .collect();

    assert!(!parsed.is_empty());
    assert_eq!(parsed, documented);
}

#[test]
fn the_lock_is_exclusive() {
    let test = ItemTest::new();
    test.allow_init();
    let _guard = Store::at(&test.city).lock().unwrap();

    let started = Instant::now();
    let output = test.command(&["init"]).output().unwrap();

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(started.elapsed() >= Duration::from_secs(5));
    assert!(String::from_utf8_lossy(&output.stderr).contains("weforge-liaison/lock"));
    assert!(test.harness.calls().is_empty());
}

fn successful(output: Output) -> Output {
    assert!(
        output.status.success(),
        "exit {}: {}{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[test]
#[ignore = "runs bd"]
fn capture_writes_each_field_where_decision_5_puts_it() {
    let test = ItemTest::with_real_store();
    let title = "Check the instrument";
    let due = "2027-01-08T09:30:00Z";
    let now = "2026-12-14T09:00:00Z";
    let pointer = "change:example";
    let line = "from the inbox";
    let output = successful(
        test.command(&[
            "capture",
            "--title",
            title,
            "--to",
            "liaison",
            "--priority",
            "1",
            "--due",
            due,
            "--points",
            pointer,
            "--key",
            "inbox-fixture",
            "--line",
            line,
        ])
        .env("WEFORGE_NOW", now)
        .output()
        .unwrap(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let id = stdout.trim().strip_prefix("item: ").unwrap();
    let issues = test.bd_json(&["show", id, "--json"]);
    let item = &issues[0];

    assert_eq!(item["id"], id);
    assert_eq!(item["title"], title);
    assert_eq!(item["labels"], json!(["to:liaison"]));
    assert_eq!(item["status"], "open");
    assert_eq!(item["priority"], 1);
    assert_eq!(item["due_at"], due);
    assert_eq!(item["metadata"]["weforge.item.points"], json!([pointer]));
    assert_eq!(item["metadata"]["weforge.item.key"], "21e72e5cf157");
    assert_eq!(item["metadata"]["weforge.item.since"], now);

    let comments = test.bd_json(&["comments", id, "--json"]);
    assert_eq!(comments.as_array().unwrap().len(), 1);
    assert_eq!(
        comments[0]["text"].as_str().unwrap().split_once(": "),
        Some(("captured", line))
    );
}

#[test]
#[ignore = "runs bd"]
fn capture_with_a_key_twice_makes_one_item() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&["--key", "arrival"]);
    assert_eq!(
        test.capture(&["--key", "arrival"]),
        format!("{id} existing")
    );
    assert_eq!(test.items().len(), 1);
    assert_eq!(test.comments(&id).len(), 1);
}

#[test]
#[ignore = "runs bd"]
fn capture_without_a_key_twice_makes_one_item() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&["--points", "mail:town-a", "--points", "change:example"]);
    assert_eq!(
        test.capture(&["--points", "change:example", "--points", "mail:town-a"]),
        format!("{id} existing")
    );
    assert_eq!(test.items().len(), 1);
}

#[test]
#[ignore = "runs bd"]
fn a_file_pointer_carries_its_digest() {
    let test = ItemTest::with_real_store();
    let path = test.city.join("sample notes.txt");
    fs::write(&path, "abc").unwrap();
    let pointer = format!("file:{}", path.display());
    let id = test.capture(&["--points", &pointer]);
    let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(
        test.item(&id)["metadata"]["weforge.item.points"],
        json!([format!("{pointer}@{digest}")])
    );
}

#[test]
#[ignore = "runs bd"]
fn a_note_run_twice_writes_one_line() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&[]);
    let note = ["note", &id, "take a second reading"];
    test.run(&note);
    let comments = test.comments(&id);
    test.run(&note);
    assert_eq!(comments.len(), 2);
    assert_eq!(test.comments(&id), comments);
}

#[test]
#[ignore = "runs bd"]
fn two_arrivals_with_different_keys_are_two_lines() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&["--private"]);
    for key in ["arrival-one", "arrival-two", "arrival-one", "arrival-two"] {
        test.run(&["note", &id, "--arrived", "--key", key]);
    }
    assert_eq!(test.comments(&id), ["captured", "arrived", "arrived"]);
    assert_eq!(
        test.item(&id)["metadata"]["weforge.item.applied"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
#[ignore = "runs bd"]
fn a_run_cut_off_after_its_line_is_finished_by_the_next() {
    let test = ItemTest::with_real_store();
    let pointer = "change:example";
    let id = test.capture(&["--points", pointer]);
    successful(test.bd(&["comment", &id, "changed"]));
    successful(test.bd(&["update", &id, "--unset-metadata", "weforge.item.points"]));
    let comments = test.comments(&id);
    test.run(&["change", &id, "--remove", pointer, "--priority", "1"]);
    assert_eq!(test.comments(&id), comments);
    assert_eq!(test.item(&id)["priority"], 1);
}

#[test]
#[ignore = "runs bd"]
fn requeue_clears_the_wait_and_can_add_a_pointer() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&[]);
    successful(test.bd(&[
        "update",
        &id,
        "--status",
        "blocked",
        "--set-metadata",
        "weforge.item.waiting_on=party:mayor",
    ]));
    let pointer = "change:example";
    test.run(&["change", &id, "--requeue", "--add", pointer]);
    let item = test.item(&id);
    assert_eq!(item["status"], "open");
    assert!(item["metadata"].get("weforge.item.waiting_on").is_none());
    assert_eq!(item["metadata"]["weforge.item.points"], json!([pointer]));
    assert_eq!(test.comments(&id), ["captured", "changed"]);
}

#[test]
#[ignore = "runs bd"]
fn removing_the_last_pointer_clears_the_metadata_key() {
    let test = ItemTest::with_real_store();
    let pointer = "change:example";
    let id = test.capture(&["--points", pointer]);
    test.run(&["change", &id, "--remove", pointer]);
    assert!(
        test.item(&id)["metadata"]
            .get("weforge.item.points")
            .is_none()
    );
    assert_eq!(test.comments(&id), ["captured", "changed"]);
}

#[test]
#[ignore = "runs bd"]
fn a_capture_after_its_item_closed_answers_the_closed_item() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&["--key", "arrival"]);
    test.run(&["close", &id, "--reason", "checked"]);
    assert_eq!(
        test.capture(&["--key", "arrival"]),
        format!("{id} existing")
    );
    assert_eq!(test.items().len(), 1);
    assert_eq!(test.item(&id)["status"], "closed");
}

#[test]
#[ignore = "runs bd"]
fn every_act_stamps_since_from_the_injected_clock() {
    let test = ItemTest::with_real_store();
    let run = |args: &[&str], time: &str| {
        let output = successful(
            test.command(args)
                .env("WEFORGE_NOW", time)
                .output()
                .unwrap(),
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    let time = "2026-12-14T09:00:00Z";
    let captured = run(
        &["capture", "--title", "Instrument", "--to", "operator"],
        time,
    );
    let id = captured.strip_prefix("item: ").unwrap();
    assert_eq!(test.item(id)["metadata"]["weforge.item.since"], time);

    for (act, time) in [
        (vec!["note", id, "checked"], "2026-12-14T09:01:00Z"),
        (
            vec!["change", id, "--priority", "1"],
            "2026-12-14T09:02:00Z",
        ),
        (
            vec!["close", id, "--reason", "done"],
            "2026-12-14T09:03:00Z",
        ),
    ] {
        run(&act, time);
        assert_eq!(test.item(id)["metadata"]["weforge.item.since"], time);
    }
}

#[test]
#[ignore = "runs bd"]
fn a_due_time_beside_a_pointed_deadline_is_refused() {
    let test = ItemTest::with_real_store();
    let due = "2027-01-08T09:30:00Z";
    let id = "town-123";
    let args = [
        "--city",
        test.city.to_str().unwrap(),
        "bd",
        "show",
        id,
        "--json",
    ];
    let key = json!(["gc", args]).to_string();
    fs::write(
        &test.fixture,
        json!({ key: [{"stdout": json!([{"id": id, "due_at": due}]).to_string()}] }).to_string(),
    )
    .unwrap();
    let output = test
        .command(&[
            "capture",
            "--title",
            "Instrument",
            "--to",
            "operator",
            "--due",
            due,
            "--points",
            "bead:town-123",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains(id));
    assert!(test.items().is_empty());
}

#[test]
#[ignore = "runs bd"]
fn close_needs_a_reason_and_deletes_nothing() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&[]);
    let output = test.command(&["close", &id]).output().unwrap();
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert_eq!(test.item(&id)["status"], "open");
    let reason = "The check is complete";
    assert_eq!(
        test.run(&["close", &id, "--reason", reason]),
        format!("closed: {id}")
    );
    let item = test.item(&id);
    let record = test.comments(&id);
    assert_eq!(item["status"], "closed");
    assert_eq!(item["close_reason"], reason);
    assert_eq!(test.run(&["close", &id]), format!("closed: {id}"));
    assert_eq!(test.comments(&id), record);
    assert_eq!(test.item(&id)["revision"], item["revision"]);
}

#[test]
#[ignore = "runs bd"]
fn closing_a_waiting_item_can_resume_after_recording_the_reason() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&[]);
    successful(test.bd(&[
        "update",
        &id,
        "--status",
        "blocked",
        "--set-metadata",
        "weforge.item.waiting_on=party:mayor",
    ]));
    successful(test.bd(&["comment", &id, "closed: checked"]));

    assert_eq!(
        test.run(&["close", &id, "--reason", "checked"]),
        format!("closed: {id}")
    );
    let item = test.item(&id);
    assert_eq!(item["status"], "closed");
    assert_eq!(item["close_reason"], "checked");
    assert!(item["metadata"].get("weforge.item.waiting_on").is_none());
    assert_eq!(test.comments(&id), ["captured", "closed: checked"]);
}

#[test]
#[ignore = "runs bd"]
fn a_private_item_holds_only_its_handle_and_state_after_every_act() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&["--private"]);
    let check = |words: &[&str]| {
        let item = test.item(&id);
        assert_eq!(item["title"], "check-instrument");
        assert!(
            item["labels"]
                .as_array()
                .unwrap()
                .contains(&json!("private"))
        );
        assert!(item["metadata"].get("weforge.item.points").is_none());
        assert!(item["metadata"].get("weforge.item.waiting_on").is_none());
        assert_eq!(test.comments(&id), words);
        item
    };
    check(&["captured"]);
    test.run(&["note", &id, "--arrived"]);
    check(&["captured", "arrived"]);
    test.run(&["change", &id, "--priority", "1"]);
    assert_eq!(check(&["captured", "arrived", "changed"])["priority"], 1);
    test.run(&["close", &id]);
    let item = check(&["captured", "arrived", "changed", "closed"]);
    assert_eq!(item["status"], "closed");
    assert_eq!(item["close_reason"], "closed");
}

#[test]
#[ignore = "runs bd"]
fn a_private_item_refuses_every_free_text_and_pointer() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&["--private"]);
    let refused = "invented sensitive content";
    let pointer = "change:invented-sensitive-pointer";
    let capture = ["capture", "--private", "--to", "operator", "--title"];
    for (args, excluded) in [
        ([&capture[..], &[refused]].concat(), refused),
        (
            [&capture[..], &["check-another", "--points", pointer]].concat(),
            pointer,
        ),
        (
            [&capture[..], &["check-another", "--line", refused]].concat(),
            refused,
        ),
        (vec!["note", &id, refused], refused),
        (vec!["note", &id, "--arrived", refused], refused),
        (vec!["change", &id, "--add", pointer], pointer),
        (vec!["close", &id, "--reason", refused], refused),
    ] {
        let output = test.command(&args).output().unwrap();
        assert_eq!(output.status.code(), Some(3), "{output:?}");
        assert!(!String::from_utf8_lossy(&output.stdout).contains(excluded));
        assert!(!String::from_utf8_lossy(&output.stderr).contains(excluded));
    }
    assert_eq!(test.items().len(), 1);
    assert_eq!(test.comments(&id), ["captured"]);
    assert_eq!(test.item(&id)["status"], "open");
}

#[test]
fn a_failed_create_changes_nothing() {
    let test = ItemTest::new();
    fs::create_dir_all(test.store_root().join(".beads")).unwrap();
    let digest = "21e72e5cf157";
    let field = format!("weforge.item.key={digest}");
    let lookup = [
        "list",
        "--json",
        "-n",
        "0",
        "--metadata-field",
        &field,
        "--status",
        "all",
    ];
    let metadata = json!({"weforge.item.key": digest}).to_string();
    let create = [
        "create",
        "--title",
        "Instrument",
        "--labels",
        "to:operator",
        "--priority",
        "2",
        "--metadata",
        &metadata,
        "--json",
    ];
    let lookup_key = json!(["bd", lookup]).to_string();
    let create_key = json!(["bd", create]).to_string();
    fs::write(
        &test.fixture,
        json!({
            lookup_key: [{"stdout": "[]"}],
            create_key: [{"code": 1}],
        })
        .to_string(),
    )
    .unwrap();
    let output = test
        .command(&[
            "capture",
            "--title",
            "Instrument",
            "--to",
            "operator",
            "--key",
            "inbox-fixture",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let calls = test.harness.calls();
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert_eq!(calls[0]["argv"], json!(lookup));
    assert_eq!(calls[1]["argv"], json!(create));
}

#[test]
#[ignore = "runs bd"]
fn take_up_prints_the_record_whole_and_each_bead_pointed_at() {
    let test = ItemTest::with_real_store();
    let captured = "Instrument arrived from the workshop";
    let noted = "Dial inspected before calibration";
    let id = test.capture(&[
        "--line",
        captured,
        "--points",
        "bead:town-101",
        "--points",
        "bead:town-102",
    ]);
    test.run(&["note", &id, noted]);

    let show = ["bd", "show", "town-101", "town-102", "--json"];
    let key = |args: &[&str]| {
        let mut command = vec!["--city", test.city.to_str().unwrap()];
        command.extend_from_slice(args);
        json!(["gc", command]).to_string()
    };
    fs::write(
        &test.fixture,
        json!({
            key(&["rig", "list", "--json"]): [{"stdout": json!({
                "rigs": [{"name": "town", "prefix": "town", "hq": true}]
            }).to_string()}],
            key(&show): [{"stdout": include_str!("fixtures/item/beads.json")}],
            key(&["bd", "comments", "town-101", "--json"]): [
                {"stdout": json!([{"id": "1", "text": "Scale adjusted"}]).to_string()}
            ],
            key(&["bd", "comments", "town-102", "--json"]): [
                {"stdout": json!([{"id": "2", "text": "Needle replaced"}]).to_string()}
            ]
        })
        .to_string(),
    )
    .unwrap();

    let opened = test.run(&["take-up", &id]);
    for value in [
        id.as_str(),
        "check-instrument",
        captured,
        noted,
        "town-101",
        "Check the scale",
        "Scale adjusted",
        "town-102",
        "Fit the needle",
        "Needle replaced",
    ] {
        assert!(opened.contains(value), "missing {value:?} in {opened}");
    }
    let calls = test.harness.calls();
    let shows: Vec<_> = calls
        .iter()
        .filter(|call| call["tool"] == "gc" && call["argv"][3] == "show")
        .map(|call| &call["argv"])
        .collect();
    let mut batch = vec!["--city", test.city.to_str().unwrap()];
    batch.extend(show);
    assert_eq!(shows, vec![&json!(batch)]);
}

#[test]
#[ignore = "runs bd"]
fn take_up_names_each_pointer_it_did_not_open() {
    let test = ItemTest::with_real_store();
    let pointers = ["patch:patch-41", "change:check-dial", "session:bench"];
    let id = test.capture(&[
        "--points",
        pointers[0],
        "--points",
        pointers[1],
        "--points",
        pointers[2],
    ]);

    let output = test.run(&["take-up", &id]);
    for pointer in pointers {
        assert!(
            output
                .lines()
                .any(|line| line == format!("not opened: {pointer}")),
            "{output}"
        );
    }
    assert!(test.harness.calls().is_empty());
}

#[test]
#[ignore = "runs bd"]
fn take_up_reports_a_changed_file() {
    let test = ItemTest::with_real_store();
    let path = test.harness.root.path().join("instrument.txt");
    fs::write(&path, "original calibration").unwrap();
    let id = test.capture(&["--points", &format!("file:{}", path.display())]);
    let stored = test.item(&id);
    let point = stored["metadata"]["weforge.item.points"][0]
        .as_str()
        .unwrap();
    let (_, old_digest) = point.rsplit_once('@').unwrap();
    fs::write(&path, "second calibration").unwrap();

    let output = test.run(&["take-up", &id]);
    assert!(output.contains(path.to_str().unwrap()), "{output}");
    assert!(output.contains(old_digest), "{output}");
    assert!(
        output.lines().any(|line| line.ends_with(" changed")),
        "{output}"
    );
}

#[test]
#[ignore = "runs bd"]
fn take_up_reads_the_deadline_from_the_bead_pointed_at() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&["--points", "bead:town-101", "--points", "bead:town-102"]);
    let earlier = "2027-01-08T09:30:00Z";
    test.answer_gc(&[
        (
            &["rig", "list", "--json"],
            json!({"stdout": town_listing().to_string()}),
        ),
        (
            &["bd", "show", "town-101", "town-102", "--json"],
            json!({"stdout": json!([
                {"id": "town-101", "due_at": "2027-01-09T09:30:00Z"},
                {"id": "town-102", "metadata": {"weforge.escalation.deadline": earlier}}
            ]).to_string()}),
        ),
        (
            &["bd", "comments", "town-101", "--json"],
            json!({"stdout": "[]"}),
        ),
        (
            &["bd", "comments", "town-102", "--json"],
            json!({"stdout": "[]"}),
        ),
    ]);

    let output = test.run(&["take-up", &id]);
    assert!(
        output
            .lines()
            .any(|line| line == format!("deadline: {earlier}")),
        "{output}"
    );
}

fn town_listing() -> Value {
    json!({"rigs": [{"name": "town", "prefix": "town", "hq": true}]})
}

#[test]
#[ignore = "runs bd"]
fn one_item_of_each_party_in_hand() {
    let test = ItemTest::with_real_store();
    let first = test.capture(&["--key", "operator-first"]);
    let second = test.capture(&["--key", "operator-second"]);
    let own = test
        .run(&["capture", "--title", "Sort tools", "--to", "liaison"])
        .strip_prefix("item: ")
        .unwrap()
        .to_owned();
    test.run(&["take-up", &first]);

    let refused = test.command(&["take-up", &second]).output().unwrap();
    assert_eq!(refused.status.code(), Some(3), "{refused:?}");
    assert!(String::from_utf8_lossy(&refused.stderr).contains(&first));
    assert_eq!(test.item(&second)["status"], "open");
    test.run(&["take-up", &own]);
    assert_eq!(test.item(&first)["status"], "in_progress");
    assert_eq!(test.item(&own)["status"], "in_progress");
}

#[test]
#[ignore = "runs bd"]
fn two_take_ups_at_once_put_one_item_in_hand() {
    let test = ItemTest::with_real_store();
    let first = test.capture(&["--key", "operator-first"]);
    let second = test.capture(&["--key", "operator-second"]);
    let start = |id: &str| {
        test.command(&["take-up", id])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap()
    };

    let first_run = start(&first);
    let second_run = start(&second);
    let mut exits = [first_run, second_run].map(|run| run.wait_with_output().unwrap());
    exits.sort_by_key(|exit| exit.status.code());
    assert_eq!(
        exits.each_ref().map(|exit| exit.status.code()),
        [Some(0), Some(3)],
        "{exits:?}"
    );
    let in_hand: Vec<_> = test
        .items()
        .into_iter()
        .filter(|item| item["status"] == "in_progress")
        .collect();
    assert_eq!(in_hand.len(), 1);
    let held = in_hand[0]["id"].as_str().unwrap();
    assert!(String::from_utf8_lossy(&exits[1].stderr).contains(held));
}

#[test]
#[ignore = "runs bd"]
fn change_to_refuses_a_second_item_in_hand_for_a_party() {
    let test = ItemTest::with_real_store();
    let operator = test.capture(&[]);
    let own = test
        .run(&["capture", "--title", "Sort tools", "--to", "liaison"])
        .strip_prefix("item: ")
        .unwrap()
        .to_owned();
    test.run(&["take-up", &operator]);
    test.run(&["take-up", &own]);

    let refused = test
        .command(&["change", &own, "--to", "operator"])
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(3), "{refused:?}");
    assert!(String::from_utf8_lossy(&refused.stderr).contains(&operator));
    assert_eq!(test.item(&own)["labels"], json!(["to:liaison"]));
}

#[test]
#[ignore = "runs bd"]
fn a_mail_pointer_is_peeked_not_read() {
    let test = ItemTest::with_real_store();
    let mail_id = "town-101";
    let id = test.capture(&["--points", &format!("mail:{mail_id}")]);
    let peek = ["mail", "peek", mail_id];
    test.answer_gc(&[(&peek, json!({"stdout": "Workshop calibration complete"}))]);

    let output = test.run(&["take-up", &id]);
    assert!(output.contains(mail_id), "{output}");
    assert!(output.contains("Workshop calibration complete"), "{output}");
    let calls = test.harness.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(
        calls[0]["argv"],
        json!([
            "--city",
            test.city.to_str().unwrap(),
            "mail",
            "peek",
            "town-101"
        ])
    );
}

#[test]
#[ignore = "runs bd"]
fn take_up_twice_writes_one_line() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&[]);
    let time = "2027-01-08T09:30:00Z";
    let path = test.store_root().join("load.json");
    let mut load = json!({"session": "bench", "began": time, "compactions": 2, "taken": []});
    fs::write(&path, load.to_string()).unwrap();

    for now in [time, "2027-01-08T10:00:00Z"] {
        successful(
            test.command(&["take-up", &id])
                .env("WEFORGE_NOW", now)
                .output()
                .unwrap(),
        );
    }
    assert_eq!(test.comments(&id), ["captured", "taken up"]);
    let item = test.item(&id);
    assert_eq!(item["metadata"]["weforge.item.taken_at"], time);
    assert_eq!(item["metadata"]["weforge.item.since"], time);
    load["taken"] = json!([id]);
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(path).unwrap()).unwrap(),
        load
    );
}

#[test]
#[ignore = "runs bd"]
fn set_down_waiting_records_on_whom_and_since_when() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&[]);
    test.run(&["take-up", &id]);
    let time = "2027-01-08T09:30:00Z";
    let waiting_on = "party:workshop";
    let waiting_line = "Dial sent for inspection";
    let args = [
        "set-down",
        &id,
        "--waiting-on",
        waiting_on,
        "--line",
        waiting_line,
    ];

    for now in [time, "2027-01-08T10:00:00Z"] {
        successful(
            test.command(&args)
                .env("WEFORGE_NOW", now)
                .output()
                .unwrap(),
        );
    }
    let item = test.item(&id);
    assert_eq!(item["status"], "blocked");
    assert_eq!(item["metadata"]["weforge.item.since"], time);
    assert_eq!(item["metadata"]["weforge.item.waiting_on"], waiting_on);
    assert_eq!(
        test.comments(&id)[2..],
        [format!("waiting on {waiting_on}: {waiting_line}")]
    );

    test.run(&["take-up", &id]);
    let item = test.item(&id);
    assert_eq!(item["status"], "in_progress");
    assert!(item["metadata"].get("weforge.item.waiting_on").is_none());
    test.run(&["set-down", &id, "--queued"]);
    assert_eq!(test.item(&id)["status"], "open");
}

#[test]
#[ignore = "runs bd"]
fn a_pointed_bead_that_cannot_be_read_is_named_and_the_item_still_taken_up() {
    let test = ItemTest::with_real_store();
    let point = "bead:town-101";
    let id = test.capture(&["--points", point]);
    test.answer_gc(&[
        (
            &["rig", "list", "--json"],
            json!({"stdout": town_listing().to_string()}),
        ),
        (
            &["bd", "show", "town-101", "--json"],
            json!({"stdout": json!([{"id": "town-1019", "title": "Different bead"}]).to_string()}),
        ),
    ]);

    let output = test.run(&["take-up", &id]);
    assert!(
        output
            .lines()
            .any(|line| line.starts_with(&format!("not read: {point}:"))),
        "{output}"
    );
    assert!(
        output.lines().any(|line| line == "deadline: unread"),
        "{output}"
    );
    assert_eq!(test.item(&id)["status"], "in_progress");
}

#[test]
#[ignore = "runs bd"]
fn a_private_item_can_be_set_down_to_wait_without_a_pointer() {
    let test = ItemTest::with_real_store();
    let due = "2027-01-08T09:30:00Z";
    let id = test.capture(&["--private", "--priority", "1", "--due", due]);
    let output = test.run(&["take-up", &id]);
    assert!(output.contains("check-instrument"), "{output}");
    assert!(!output.contains(&id), "{output}");
    assert!(!output.contains("captured"), "{output}");

    let refused = test
        .command(&["set-down", &id, "--waiting-on", "party:workshop"])
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(3), "{refused:?}");
    assert!(!String::from_utf8_lossy(&refused.stderr).contains("party:workshop"));
    successful(
        test.command(&["set-down", &id, "--waiting"])
            .env("WEFORGE_NOW", "2026-12-14T16:00:00Z")
            .output()
            .unwrap(),
    );
    let item = test.item(&id);
    assert_eq!(item["status"], "blocked");
    assert!(item["metadata"].get("weforge.item.waiting_on").is_none());
    assert_eq!(test.comments(&id), ["captured", "taken up", "waiting"]);

    let output = successful(
        test.command(&["list"])
            .env("WEFORGE_NOW", "2026-12-14T16:01:00Z")
            .output()
            .unwrap(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let row = stdout.lines().next().unwrap();
    assert!(row.starts_with(&format!("item: {id} |")), "{stdout}");
    for field in [
        "title: check-instrument",
        "party: operator",
        "priority: 1",
        &format!("deadline: {due}"),
        "state: waiting",
        "waiting for: 60s",
    ] {
        assert!(row.split(" | ").any(|part| part == field), "{stdout}");
    }
    assert!(!row.contains("waiting on:"), "{stdout}");
    assert!(!row.contains("captured"), "{stdout}");
    assert!(!row.contains("taken up"), "{stdout}");
}

#[test]
#[ignore = "runs bd"]
fn start_returns_each_item_left_in_hand_with_its_line() {
    for include_liaison in [false, true] {
        let test = ItemTest::with_real_store();
        let mut ids = vec![test.capture(&[])];
        if include_liaison {
            let liaison = test.run(&[
                "capture",
                "--private",
                "--title",
                "check-scale",
                "--to",
                "liaison",
            ]);
            ids.push(liaison.strip_prefix("item: ").unwrap().to_owned());
        }
        ids.sort();
        for id in &ids {
            test.run(&["take-up", id]);
            assert_eq!(test.item(id)["status"], "in_progress");
        }

        let output = test.run(&["start"]);
        let mut returned = output
            .lines()
            .map_while(|line| line.strip_prefix("returned: "))
            .collect::<Vec<_>>();
        returned.sort_unstable();
        assert_eq!(returned, ids);

        for id in &ids {
            assert_eq!(test.item(id)["status"], "open");
            assert_eq!(test.comments(id).len(), 3);
        }
    }
}

#[test]
#[ignore = "runs bd"]
fn start_with_nothing_queued_takes_up_nothing() {
    let test = ItemTest::with_real_store();
    let closed = test.capture(&[]);
    test.run(&["close", &closed, "--reason", "calibrated"]);
    let output = test.run(&["start"]);

    assert_eq!(output, "load: unread");
    assert_eq!(test.item(&closed)["status"], "closed");
    assert_eq!(test.comments(&closed).len(), 2);
}

#[test]
#[ignore = "runs bd"]
fn start_with_only_waiting_items_lists_an_ended_wait_among_the_queued() {
    let test = ItemTest::with_real_store();
    let active = test.capture(&["--key", "workshop"]);
    let ended = test.capture(&["--key", "repair"]);
    for (id, waiting_on) in [(&active, "party:workshop"), (&ended, "bead:town-101")] {
        test.run(&["take-up", id]);
        successful(
            test.command(&["set-down", id, "--waiting-on", waiting_on])
                .env("WEFORGE_NOW", "2026-12-14T16:00:00Z")
                .output()
                .unwrap(),
        );
    }
    test.answer_gc(&[
        (
            &["rig", "list", "--json"],
            json!({"stdout": town_listing().to_string()}),
        ),
        (
            &["bd", "show", "town-101", "--json"],
            json!({"stdout": json!([{"id": "town-101", "status": "closed"}]).to_string()}),
        ),
    ]);
    let output = successful(
        test.command(&["start"])
            .env("WEFORGE_NOW", "2026-12-14T16:01:00Z")
            .output()
            .unwrap(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let mut lines = stdout.lines();
    let queued = lines.next().unwrap();
    let waiting = lines.next().unwrap();

    assert!(queued.starts_with(&format!("item: {ended} |")), "{stdout}");
    assert!(queued.contains("state: queued"), "{stdout}");
    assert!(
        waiting.starts_with(&format!("item: {active} |")),
        "{stdout}"
    );
    assert!(waiting.contains("state: waiting"), "{stdout}");
    assert!(waiting.contains("party:workshop"), "{stdout}");
    assert!(waiting.contains("60s"), "{stdout}");
    assert_eq!(lines.next(), Some("load: unread"));
    assert_eq!(lines.next(), None);
    assert_eq!(test.item(&active)["status"], "blocked");
    assert_eq!(test.item(&ended)["status"], "blocked");
}

#[test]
#[ignore = "runs bd"]
fn start_with_an_unreadable_store_changes_nothing() {
    let test = ItemTest::new();
    fs::create_dir_all(test.store_root().join(".beads")).unwrap();
    let args = [
        "list",
        "--json",
        "-n",
        "0",
        "--status",
        "open,in_progress,blocked",
    ];
    let key = json!(["bd", args]).to_string();
    fs::write(&test.fixture, json!({ key: [{"code": 1}] }).to_string()).unwrap();

    let output = test.command(&["start"]).output().unwrap();

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let calls = test.harness.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0]["argv"], json!(args));
}

#[test]
#[ignore = "runs bd"]
fn the_list_prints_nothing_of_a_record() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&["--line", "instrument arrived", "--points", "bead:town-101"]);
    test.run(&["note", &id, "measure voltage"]);
    test.answer_gc(&[
        (
            &["rig", "list", "--json"],
            json!({"stdout": town_listing().to_string()}),
        ),
        (
            &["bd", "show", "town-101", "--json"],
            json!({"stdout": "[]"}),
        ),
    ]);

    let output = test.run(&["list"]);

    let row = output.lines().next().unwrap();
    assert!(row.starts_with(&format!("item: {id} |")), "{output}");
    assert!(row.contains("deadline: unread"), "{output}");
    assert!(row.contains("bead:town-101"), "{output}");
    assert!(!output.contains("instrument arrived"), "{output}");
    assert!(!output.contains("measure voltage"), "{output}");
    assert_eq!(test.harness.calls().len(), 2);
}

#[test]
#[ignore = "runs bd"]
fn boundary_fails_while_an_item_is_in_hand_or_the_store_is_unreadable() {
    let test = ItemTest::with_real_store();
    test.run(&["boundary"]);
    let id = test.capture(&[]);
    test.run(&["take-up", &id]);

    let held = test.command(&["boundary"]).output().unwrap();
    assert_eq!(held.status.code(), Some(1), "{held:?}");
    assert!(String::from_utf8_lossy(&held.stderr).contains(&id));

    fs::remove_dir_all(test.store_root().join(".beads")).unwrap();
    let unread = test.command(&["boundary"]).output().unwrap();
    assert_eq!(unread.status.code(), Some(1), "{unread:?}");
    assert!(!unread.stderr.is_empty(), "{unread:?}");
}

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::io::{Seek, Write};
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
const OPEN_ITEMS: [&str; 6] = [
    "list",
    "--json",
    "-n",
    "0",
    "--status",
    "open,in_progress,blocked",
];
const BACKUP_STATUS: [&str; 3] = ["backup", "status", "--json"];
const BACKUP_SYNC: [&str; 2] = ["backup", "sync"];
const PROMPT_INPUT: &str = r#"{"session_id":"hook-session"}"#;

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

    fn with_list_answer(answer: Value) -> Self {
        let test = Self::new();
        fs::create_dir_all(test.store_root().join(".beads")).unwrap();
        test.answer_bd(&[(&OPEN_ITEMS, answer)]);
        test
    }

    fn answer_bd(&self, responses: &[(&[&str], Value)]) {
        let answers: serde_json::Map<String, Value> = responses
            .iter()
            .map(|(args, response)| (json!(["bd", args]).to_string(), json!([response])))
            .collect();
        fs::write(&self.fixture, json!(answers).to_string()).unwrap();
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

    fn hook(&self, act: &str, alias: &str, input: &str) -> Output {
        let mut stdin = tempfile::tempfile_in(self.harness.root.path()).unwrap();
        stdin.write_all(input.as_bytes()).unwrap();
        stdin.rewind().unwrap();
        self.command(&[act])
            .env("GC_ALIAS", alias)
            .env("WEFORGE_NOW", "2026-12-14T16:00:00Z")
            .stdin(stdin)
            .output()
            .unwrap()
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
fn backup_without_a_store_skips() {
    let test = ItemTest::new();

    assert_eq!(test.run(&["backup"]), "backup: skipped no store");
    assert!(test.harness.calls().is_empty());
    assert!(!test.city.join(".gc").exists());
    assert!(!test.city.join(".dolt-backup").exists());
}

#[test]
fn backup_skips_while_the_dog_holds_its_lock() {
    let test = ItemTest::new();
    fs::create_dir_all(test.store_root().join(".beads")).unwrap();
    let lock_path = test.harness.root.path().join("dog.lock");
    let lock = fs::File::create(&lock_path).unwrap();
    lock.lock().unwrap();
    let outcome_path = test.harness.root.path().join("outcome.json");

    let started = Instant::now();
    let output = successful(
        test.command(&["backup"])
            .env("GC_DOLT_BACKUP_LOCK_FILE", &lock_path)
            .env("GC_ORDER_OUTCOME_FILE", &outcome_path)
            .output()
            .unwrap(),
    );

    assert!(started.elapsed() >= Duration::from_secs(5));
    let reason = "the dog's backup holds its lock";
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("backup: skipped {reason}")
    );
    let outcome: Value = serde_json::from_slice(&fs::read(outcome_path).unwrap()).unwrap();
    assert_eq!(
        outcome,
        json!({"outcome": "skipped", "reason": reason, "scopes": []})
    );
    assert!(test.harness.calls().is_empty());
}

#[test]
fn backup_makes_its_destination_once_and_syncs() {
    let test = ItemTest::new();
    let store = test.store_root();
    fs::create_dir_all(store.join(".beads")).unwrap();
    let destination = test.city.join(".dolt-backup/lia");
    let url = format!("file://{}", destination.display());
    let init = ["backup", "init", url.as_str(), "--json"];
    let status_key = json!(["bd", BACKUP_STATUS]).to_string();
    let init_key = json!(["bd", init]).to_string();
    let sync_key = json!(["bd", BACKUP_SYNC]).to_string();
    fs::write(
        &test.fixture,
        json!({
            status_key: [
                {"stdout": r#"{"dolt":{"configured":false}}"#},
                {"stdout": r#"{"dolt":{"configured":true}}"#}
            ],
            init_key: [{"stdout": "{}"}],
            sync_key: [{}, {}]
        })
        .to_string(),
    )
    .unwrap();

    assert_eq!(test.run(&["backup"]), "backup: synced");
    assert!(destination.is_dir());
    assert_eq!(test.run(&["backup"]), "backup: synced");

    let calls = test.harness.calls();
    let arguments: Vec<_> = calls.iter().map(|call| &call["argv"]).collect();
    assert_eq!(
        json!(arguments),
        json!([BACKUP_STATUS, init, BACKUP_SYNC, BACKUP_STATUS, BACKUP_SYNC])
    );
    for call in &calls {
        assert_eq!(call["tool"], "bd");
        assert_eq!(call["cwd"], json!(store));
        assert_eq!(call["gc_env"]["BEADS_DIR"], json!(store.join(".beads")));
    }
    assert!(
        test.city
            .join(".gc/runtime/packs/dolt/backup-sync.lock")
            .is_file()
    );
}

#[test]
fn a_failed_sync_exits_one_naming_it() {
    let test = ItemTest::new();
    fs::create_dir_all(test.store_root().join(".beads")).unwrap();
    test.answer_bd(&[
        (
            &BACKUP_STATUS,
            json!({"stdout": r#"{"dolt":{"configured":true}}"#}),
        ),
        (&BACKUP_SYNC, json!({"code": 7})),
    ]);

    let output = test.command(&["backup"]).output().unwrap();

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("bd backup sync"));
    let calls = test.harness.calls();
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert_eq!(calls[1]["argv"], json!(BACKUP_SYNC));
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
fn only_state_changes_stamp_since_from_the_injected_clock() {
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

    for (act, time, since) in [
        (
            vec!["take-up", id],
            "2026-12-14T09:01:00Z",
            "2026-12-14T09:01:00Z",
        ),
        (
            vec!["set-down", id, "--waiting-on", "party:workshop"],
            "2026-12-14T09:02:00Z",
            "2026-12-14T09:02:00Z",
        ),
        (
            vec!["note", id, "--arrived", "--key", "arrival"],
            "2026-12-14T09:03:00Z",
            "2026-12-14T09:02:00Z",
        ),
        (
            vec!["change", id, "--priority", "1"],
            "2026-12-14T09:04:00Z",
            "2026-12-14T09:02:00Z",
        ),
        (
            vec!["change", id, "--requeue"],
            "2026-12-14T09:05:00Z",
            "2026-12-14T09:05:00Z",
        ),
        (
            vec!["change", id, "--requeue", "--priority", "2"],
            "2026-12-14T09:06:00Z",
            "2026-12-14T09:05:00Z",
        ),
        (
            vec!["take-up", id],
            "2026-12-14T09:07:00Z",
            "2026-12-14T09:07:00Z",
        ),
        (
            vec!["start"],
            "2026-12-14T09:08:00Z",
            "2026-12-14T09:08:00Z",
        ),
        (
            vec!["close", id, "--reason", "done"],
            "2026-12-14T09:09:00Z",
            "2026-12-14T09:09:00Z",
        ),
    ] {
        run(&act, time);
        assert_eq!(
            test.item(id)["metadata"]["weforge.item.since"],
            since,
            "{act:?}"
        );
    }
}

#[test]
#[ignore = "runs bd"]
fn a_wait_keeps_its_age_after_an_arrival_is_recorded() {
    let test = ItemTest::with_real_store();
    let id = test.capture(&[]);
    test.run(&["take-up", &id]);

    for (act, time) in [
        (
            ["set-down", &id, "--waiting-on", "party:workshop"],
            "2026-12-14T09:00:00Z",
        ),
        (
            ["note", &id, "--arrived", "progress update"],
            "2026-12-14T09:05:00Z",
        ),
    ] {
        successful(
            test.command(&act)
                .env("WEFORGE_NOW", time)
                .output()
                .unwrap(),
        );
    }
    assert_eq!(
        test.comments(&id).last().unwrap(),
        "arrived: progress update"
    );

    let output = successful(
        test.command(&["list"])
            .env("WEFORGE_NOW", "2026-12-14T09:10:00Z")
            .output()
            .unwrap(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let row = stdout.lines().next().unwrap();
    assert!(row.starts_with(&format!("item: {id} |")), "{stdout}");
    assert!(
        row.split(" | ").any(|field| field == "waiting for: 600s"),
        "{stdout}"
    );
}

#[test]
#[ignore = "runs bd"]
fn a_due_time_can_be_set_when_a_rig_bead_has_no_deadline() {
    let test = ItemTest::with_real_store();
    let listing = ["rig", "list", "--json"];
    let show = [
        "bd",
        "--rig",
        "workshop",
        "list",
        "--all",
        "-n",
        "0",
        "--include-infra",
        "--include-gates",
        "--include-templates",
        "--id",
        "work-123",
        "--json",
    ];
    test.answer_gc(&[
        (&listing, json!({"stdout": json!({"rigs": [{"name": "workshop", "prefix": "work"}]}).to_string()})),
        (&show, json!({"stdout": json!([{"id": "work-123"}]).to_string()})),
    ]);
    let output = test
        .command(&[
            "capture",
            "--title",
            "Instrument",
            "--to",
            "operator",
            "--due",
            "2027-01-08T09:30:00Z",
            "--points",
            "bead:work-123",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[ignore = "runs bd"]
fn a_missing_pointed_bead_is_distinguished_from_an_unreadable_store() {
    let test = ItemTest::with_real_store();
    let listing = ["rig", "list", "--json"];
    let show = [
        "bd",
        "--rig",
        "workshop",
        "list",
        "--all",
        "-n",
        "0",
        "--include-infra",
        "--include-gates",
        "--include-templates",
        "--id",
        "work-123",
        "--json",
    ];
    let rigs =
        json!({"stdout": json!({"rigs": [{"name": "workshop", "prefix": "work"}]}).to_string()});
    for (answer, expected) in [
        (json!({"stdout":"[]"}), "was not found"),
        (json!({"code":1}), "could not read pointed bead"),
    ] {
        test.answer_gc(&[(&listing, rigs.clone()), (&show, answer)]);
        let output = test
            .command(&[
                "capture",
                "--title",
                "Instrument",
                "--to",
                "operator",
                "--due",
                "2027-01-08T09:30:00Z",
                "--points",
                "bead:work-123",
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(expected),
            "{output:?}"
        );
        assert!(test.items().is_empty());
    }
}

#[test]
#[ignore = "runs bd"]
fn a_due_time_beside_a_pointed_deadline_is_refused() {
    let test = ItemTest::with_real_store();
    let due = "2027-01-08T09:30:00Z";
    let id = "town-123";
    let listing = ["rig", "list", "--json"];
    let show = [
        "bd",
        "list",
        "--all",
        "-n",
        "0",
        "--include-infra",
        "--include-gates",
        "--include-templates",
        "--id",
        id,
        "--json",
    ];
    test.answer_gc(&[
        (&listing, json!({"stdout": json!({"rigs": [{"name": "town", "prefix": "town", "hq": true}]}).to_string()})),
        (&show, json!({"stdout": json!([{"id": id, "due_at": due}]).to_string()})),
    ]);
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

#[test]
#[ignore = "runs bd"]
fn status_prints_in_the_liaison_s_session_alone() {
    let test = ItemTest::with_real_store();

    let output = successful(test.hook("status", "liaison", PROMPT_INPUT));
    let line = String::from_utf8(output.stdout).unwrap();
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.starts_with("items: "), "{line}");
    assert!(line.contains(" | queued 0 | "), "{line}");

    for alias in ["mayor", "weforge-method/hand"] {
        let output = successful(test.hook("status", alias, PROMPT_INPUT));
        assert!(output.stdout.is_empty(), "{alias}: {output:?}");
    }
    let without_store = ItemTest::new();
    let output = successful(without_store.hook("status", "liaison", PROMPT_INPUT));
    assert!(output.stdout.is_empty(), "{output:?}");
}

fn status_item(id: &str, title: &str, status: &str, due: Option<&str>) -> Value {
    json!({
        "id": id, "title": title, "status": status, "priority": 2,
        "labels": ["to:operator"], "created_at": "2026-12-14T15:00:00Z",
        "due_at": due
    })
}

fn prompt_status(test: &ItemTest) -> String {
    let output = successful(test.hook("status", "liaison", PROMPT_INPUT));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
#[ignore = "runs bd"]
fn status_names_at_most_three_due_titles_and_counts_the_rest() {
    let mut pointed = status_item("lia-1", "check-gauge", "blocked", None);
    pointed["metadata"]["weforge.item.points"] = json!(["bead:town-101"]);
    let mut unread = status_item("lia-2", "check-relay", "open", None);
    unread["metadata"]["weforge.item.points"] = json!(["bead:missing-101"]);
    let list = json!([
        status_item("lia-3", "check-clock", "open", Some("2026-12-15T16:00:00Z")),
        pointed,
        status_item(
            "lia-4",
            "check-battery",
            "open",
            Some("2026-12-15T15:00:00Z")
        ),
        status_item("lia-5", "check-scale", "open", Some("2026-12-14T15:59:00Z")),
        status_item("lia-6", "check-lamp", "open", Some("2026-12-15T16:00:01Z")),
        unread
    ]);
    let test = ItemTest::with_list_answer(json!({ "stdout": list.to_string() }));
    fs::write(test.city.join("city.toml"), "").unwrap();
    fs::write(
        test.city.join(".gc/site.toml"),
        "workspace_name = 'town'\nworkspace_prefix = 'town'\nrig = []\n",
    )
    .unwrap();
    let read = pointed_read("town-101");
    let pointed = json!([{ "id": "town-101", "due_at": "2026-12-14T17:00:00Z" }]);
    test.answer_bd(&[
        (&OPEN_ITEMS, json!({ "stdout": list.to_string() })),
        (&read, json!({ "stdout": pointed.to_string() })),
    ]);

    let line = prompt_status(&test);
    let due = line.split(" | due: ").nth(1).unwrap();
    let overdue = due.find("check-scale 2026-12-14T15:59:00Z").unwrap();
    let pointed = due.find("check-gauge 2026-12-14T17:00:00Z").unwrap();
    let tomorrow = due.find("check-battery 2026-12-15T15:00:00Z").unwrap();
    assert!(overdue < pointed && pointed < tomorrow, "{line}");
    assert!(due.contains("+1 more"), "{line}");
    assert!(
        due.contains("deadlines unread for lia-2 (the bead's store could not be identified)"),
        "{line}"
    );
    for other in ["check-clock", "check-lamp", "check-relay"] {
        assert!(!line.contains(other), "{line}");
    }
    assert!(line.contains(" | queued 5 | waiting 1 | "), "{line}");
    let calls = test.harness.calls();
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(calls.iter().all(|call| call["tool"] == "bd"), "{calls:?}");

    // A store that does not answer is named with its reason, and the deadlines
    // the items carry themselves still stand.
    test.answer_bd(&[
        (&OPEN_ITEMS, json!({ "stdout": list.to_string() })),
        (&read, json!({ "sleep_secs": 8, "stdout": "[]" })),
    ]);
    let line = prompt_status(&test);
    assert!(line.contains("check-scale 2026-12-14T15:59:00Z"), "{line}");
    assert!(
        line.contains("deadlines unread for lia-1 (bd list: "),
        "{line}"
    );
    assert!(line.contains("timed out"), "{line}");
}

fn pointed_read(ids: &str) -> [&str; 10] {
    [
        "list",
        "--all",
        "-n",
        "0",
        "--include-infra",
        "--include-gates",
        "--include-templates",
        "--id",
        ids,
        "--json",
    ]
}

#[test]
#[ignore = "runs bd"]
fn status_prints_nothing_of_another_item_s_record() {
    let test = ItemTest::with_real_store();
    let item = test.capture(&["--line", "instrument arrived"]);
    test.run(&["note", &item, "measure voltage"]);
    let own = test.run(&["capture", "--title", "check-switch", "--to", "liaison"]);
    let own = own.strip_prefix("item: ").unwrap();
    test.run(&["take-up", own]);

    let line = prompt_status(&test);
    assert!(line.contains("in hand check-switch (own)"), "{line}");
    assert!(line.contains(" | queued 1 | "), "{line}");
    for record in ["check-instrument", "instrument arrived", "measure voltage"] {
        assert!(!line.contains(record), "{line}");
    }
    assert!(test.harness.calls().is_empty());
}

#[test]
#[ignore = "runs bd"]
fn an_unreadable_store_reads_as_unread_not_as_empty() {
    let test = ItemTest::with_list_answer(json!({ "code": 1 }));

    let line = prompt_status(&test);
    assert!(line.starts_with("items: could not be read"), "{line}");
    assert!(!line.contains("queued"), "{line}");
    assert!(!line.contains("waiting"), "{line}");
    assert_eq!(test.harness.calls().len(), 1);
}

#[test]
#[ignore = "runs bd"]
fn an_unreadable_load_reads_as_unread() {
    let test = ItemTest::with_list_answer(json!({ "stdout": "[]" }));
    let load = test.store_root().join("load.json");
    fs::write(&load, "{malformed").unwrap();

    let line = prompt_status(&test);
    assert!(line.contains(" | queued 0 | "), "{line}");
    assert!(line.ends_with(" | load: unread\n"), "{line}");

    test.answer_bd(&[(&OPEN_ITEMS, json!({ "stdout": "[]" }))]);
    fs::write(
        load,
        r#"{"session":"different","began":"2026-12-14T15:00:00Z","compactions":0,"taken":[]}"#,
    )
    .unwrap();
    let line = prompt_status(&test);
    assert!(line.ends_with(" | load: unread\n"), "{line}");
}

#[test]
#[ignore = "runs bd"]
fn a_new_session_starts_a_new_load() {
    let test = ItemTest::with_real_store();
    let start = |id, source| {
        let input = json!({ "session_id": id, "source": source }).to_string();
        successful(test.hook("session", "liaison", &input));
    };
    start("hook-session", "startup");
    let item = test.capture(&[]);
    test.run(&["take-up", &item]);
    start("hook-session", "compact");
    start("hook-session", "resume");
    start("different", "compact");

    let line = prompt_status(&test);
    assert!(
        line.ends_with(" | load: since 2026-12-14T16:00:00Z, 1 taken up, 1 compacted\n"),
        "{line}"
    );
    assert!(test.run(&["list"]).ends_with("1 taken up, 1 compacted"));

    start("next", "startup");
    let old = prompt_status(&test);
    assert!(old.ends_with(" | load: unread\n"), "{old}");
    let next = successful(test.hook("status", "liaison", r#"{"session_id":"next"}"#));
    assert!(String::from_utf8_lossy(&next.stdout).ends_with("0 taken up, 0 compacted\n"));

    start("hook-session", "resume");
    let line = prompt_status(&test);
    assert!(line.ends_with("0 taken up, 0 compacted\n"), "{line}");
    start("hook-session", "compact");
    start("hook-session", "clear");
    let line = prompt_status(&test);
    assert!(line.ends_with("0 taken up, 0 compacted\n"), "{line}");
}

#[test]
fn the_start_hook_prints_nothing_in_any_session() {
    let test = ItemTest::with_list_answer(json!({ "stdout": "[]" }));
    let load = test.store_root().join("load.json");
    let valid = r#"{"session_id":"hook-session","source":"startup"}"#;
    for (alias, input) in [
        ("mayor", valid),
        ("weforge-method/hand", valid),
        ("liaison", "{malformed"),
    ] {
        let output = successful(test.hook("session", alias, input));
        assert!(
            output.stdout.is_empty() && output.stderr.is_empty(),
            "{output:?}"
        );
        assert!(!load.exists());
    }
    let without_store = ItemTest::new();
    let output = successful(without_store.hook("session", "liaison", valid));
    assert!(
        output.stdout.is_empty() && output.stderr.is_empty(),
        "{output:?}"
    );
    assert!(!without_store.store_root().exists());

    let output = successful(test.hook("session", "liaison", valid));
    assert!(
        output.stdout.is_empty() && output.stderr.is_empty(),
        "{output:?}"
    );
    assert!(load.is_file());
    assert!(test.harness.calls().is_empty());
}

#[test]
#[ignore = "runs bd"]
fn a_hung_bd_leaves_the_prompt_within_its_deadline() {
    let test = ItemTest::with_list_answer(json!({ "sleep_secs": 8, "stdout": "[]" }));

    let start = Instant::now();
    let line = prompt_status(&test);
    assert!(start.elapsed() < Duration::from_secs(4), "{line}");
    assert!(line.starts_with("items: could not be read"), "{line}");
    assert_eq!(test.harness.calls().len(), 1);
}

#[test]
#[ignore = "runs bd"]
fn an_open_prompt_input_leaves_the_load_unread_within_the_deadline() {
    let test = ItemTest::with_list_answer(json!({ "stdout": "[]" }));
    fs::write(
        test.store_root().join("load.json"),
        r#"{"session":"hook-session","began":"2026-12-14T15:00:00Z","compactions":0,"taken":[]}"#,
    )
    .unwrap();
    let start = Instant::now();
    let mut child = test
        .command(&["status"])
        .env("GC_ALIAS", "liaison")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let open_input = child.stdin.take().unwrap();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() >= Duration::from_secs(4) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("status waited for the open input past its deadline");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = successful(child.wait_with_output().unwrap());
    drop(open_input);
    let line = String::from_utf8(output.stdout).unwrap();
    assert!(line.contains(" | queued 0 | "), "{line}");
    assert!(line.ends_with(" | load: unread\n"), "{line}");
}

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::json;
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

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-item"));
        command
            .args(args)
            .current_dir(self.harness.root.path())
            .env_clear()
            .envs(self.harness.env())
            .env("GC_CITY", &self.city)
            .env("BEADS_DIR", self.city.join(".beads"))
            .env("STUB_FIXTURE", &self.fixture)
            .env("STUB_LOG", &self.harness.log);
        command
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

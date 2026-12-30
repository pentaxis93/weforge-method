//! The bridge over real git repositories and hubs, with `bd`, `gc` and the forge
//! doubled: no live store or forge is used.
mod support;

use std::collections::HashMap;
use std::fs;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use support::{Harness, Supervisor};
use weforge_method::bridge::fnv1a;

const PUSH: &str = "CALL DOLT_PUSH('origin', 'main')";
/// The test double's last Dolt push.
const DOLT_HEAD: &str = "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0";
/// What a record says the bridge last published.
const OLD: &str = "3333333333333333333333333333333333333333";
const DOLD: &str = "b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1";
/// A commit the bridge never published.
const OTHER: &str = "4444444444444444444444444444444444444444";

struct Bridge {
    harness: Harness,
    base: PathBuf,
    city: PathBuf,
    rig1: PathBuf,
    rig2: PathBuf,
    hubs: PathBuf,
    outcome: PathBuf,
    env: HashMap<String, String>,
    supervisor: Supervisor,
}

struct Ran {
    status: i32,
    stdout: String,
    stderr: String,
}

impl Ran {
    fn report(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

fn args_of(call: &Value) -> Vec<&str> {
    let args = call["args"].as_array().expect("args");
    args.iter().map(|arg| arg.as_str().expect("arg")).collect()
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("read")).expect("json")
}

fn set_age(path: &Path, age: Duration) {
    fs::File::open(path)
        .and_then(|file| file.set_modified(SystemTime::now() - age))
        .expect("set the age");
}

impl Bridge {
    /// A city and two rigs, each a repository with a store whose origin is a
    /// seeded hub of its own.
    fn new() -> Bridge {
        let harness = Harness::new();
        for name in ["bd", "gc", "forge", "weforge-forge"] {
            harness.link(name);
        }
        let base = fs::canonicalize(harness.root.path()).expect("base");
        let [city, rig1, rig2] = ["weforge", "rig1", "rig2"].map(|name| base.join(name));
        let hubs = base.join(".local/share/weforge/beads/hubs");
        let outcome = base.join("order-outcome.json");
        let supervisor = Supervisor::new(&base);
        let mut env = harness.env();
        for (name, path) in [
            ("HOME", &base),
            ("GC_ORDER_OUTCOME_FILE", &outcome),
            ("GC_CITY", &city),
            ("GC_HOME", &supervisor.home),
            ("STUB_LOG", &harness.log),
            ("WEFORGE_FORGE_CMD", &harness.bin.join("forge")),
        ] {
            env.insert(name.into(), path.display().to_string());
        }
        env.insert("BEADS_DIR".into(), "/never/the/inherited/store".into());
        env.insert(
            "STUB_RIGS".into(),
            json!({"rigs": [
                {"name": "rig1", "path": rig1, "hq": false},
                {"name": "hq-alias", "path": city, "hq": true},
                {"name": "rig2", "path": rig2},
            ]})
            .to_string(),
        );
        let bridge = Bridge {
            harness,
            base,
            city,
            rig1,
            rig2,
            hubs,
            outcome,
            env,
            supervisor,
        };
        for root in [&bridge.city, &bridge.rig1, &bridge.rig2] {
            fs::create_dir_all(root.join(".beads")).expect("beads");
            bridge.git(root, &["init", "-q", "-b", "main"]);
            bridge.set_remote(root, &bridge.own_hub(root), None);
            bridge.make_hub(&bridge.hub(root));
        }
        bridge
    }

    /// Real git, which must succeed.
    fn git(&self, repo: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.test"])
            .args(args)
            .current_dir(repo)
            .env_clear()
            .envs(&self.env)
            .output()
            .expect("git");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    fn hub(&self, root: &Path) -> PathBuf {
        let name = root.file_name().unwrap().to_string_lossy();
        self.hubs.join(format!("{name}.git"))
    }

    fn own_hub(&self, root: &Path) -> String {
        format!("git+file://{}", self.hub(root).display())
    }

    fn make_hub(&self, hub: &Path) {
        fs::create_dir_all(hub).unwrap();
        self.git(hub, &["init", "-q", "--bare", "-b", "main"]);
        let tree = self.git(hub, &["mktree"]);
        let commit = self.git(hub, &["commit-tree", &tree, "-m", "seed"]);
        self.git(hub, &["update-ref", "refs/heads/main", &commit]);
    }

    /// What the hub holds under `name`, if anything.
    fn head(&self, hub: &Path, name: &str) -> Option<String> {
        let found = self.git(hub, &["for-each-ref", "--format=%(objectname)", name]);
        (!found.is_empty()).then_some(found)
    }

    fn pushed(&self, root: &Path) -> bool {
        self.head(&self.hub(root), "refs/dolt/data").is_some()
    }

    /// The hub made for a city that declares none, and its remote.
    fn made_hub(&self) -> (PathBuf, String) {
        let path = self.city.display().to_string();
        let hub = self.hubs.join(format!("weforge-city-{}.git", fnv1a(&path)));
        let remote = format!("git+file://{}", hub.display());
        (hub, remote)
    }

    fn set_remote(&self, root: &Path, remote: &str, origin: Option<&str>) {
        let state = json!({"sync.remote": remote, "origin": origin.unwrap_or(remote)});
        fs::write(root.join(".beads/stub.json"), state.to_string()).unwrap();
    }

    fn state(&self, root: &Path) -> Value {
        read_json(&root.join(".beads/stub.json"))
    }

    fn set_state(&self, root: &Path, key: &str, value: Value) {
        let mut state = self.state(root);
        state[key] = value;
        fs::write(root.join(".beads/stub.json"), state.to_string()).unwrap();
    }

    fn run_with(&self, args: &[&str], extra: &[(&str, &str)]) -> Ran {
        // gc creates the outcome file empty before each run.
        fs::write(&self.outcome, "").unwrap();
        let mut env = self.env.clone();
        env.extend(
            extra
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<Vec<_>>(),
        );
        let output = Command::new(env!("CARGO_BIN_EXE_weforge-bridge"))
            .args(args)
            .current_dir(&self.base)
            .env_clear()
            .envs(env)
            .output()
            .expect("run the bridge");
        Ran {
            status: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    fn run(&self, extra: &[(&str, &str)]) -> Ran {
        let city = self.city.display().to_string();
        let hubs = self.hubs.display().to_string();
        self.run_with(&["--city", &city, "--hubs", &hubs], extra)
    }

    fn ok(&self) -> Ran {
        let ran = self.run(&[]);
        assert_eq!(ran.status, 0, "{}", ran.report());
        ran
    }

    /// A run in which each command of `failures`, `{scope: {command: status}}`,
    /// fails saying `error`.
    fn failing(&self, failures: Value, error: &str) -> Ran {
        let failures = failures.to_string();
        let ran = self.run(&[("STUB_FAILURES", &failures), ("STUB_ERROR", error)]);
        assert_eq!(ran.status, 0, "{}", ran.report());
        ran
    }

    /// A run whose forge answers for `weforge` as `answers` scripts it.
    fn with_forge(&self, answers: Value) -> Ran {
        let answers = json!({"weforge": answers}).to_string();
        let ran = self.run(&[("STUB_FORGE", &answers)]);
        assert_eq!(ran.status, 0, "{}", ran.report());
        ran
    }

    fn settings(&self, text: &str) {
        fs::write(self.city.join("weforge.toml"), text).expect("weforge.toml");
    }

    /// The city's line names `weforge` for publishing.
    fn pushing(self) -> Bridge {
        self.settings("[autonomy]\npublish_stores = [\"weforge\"]\n");
        self
    }

    fn calls(&self, program: &str, root: Option<&Path>) -> Vec<Value> {
        self.harness
            .calls()
            .into_iter()
            .filter(|call| call["program"] == program)
            .filter(|call| root.is_none_or(|r| call["cwd"] == r.display().to_string().as_str()))
            .collect()
    }

    fn has(&self, root: &Path, args: &[&str]) -> bool {
        self.calls("bd", Some(root))
            .iter()
            .any(|call| args_of(call) == args)
    }

    fn forge_args(&self) -> Vec<Vec<String>> {
        self.calls("forge", None)
            .iter()
            .map(|call| args_of(call).iter().map(|a| a.to_string()).collect())
            .collect()
    }

    fn forge_push(&self, lease: Option<&str>) -> Vec<String> {
        let city = self.city.display().to_string();
        let mut args = vec!["--repo", &city, "push-ref", "refs/dolt/data"];
        if let Some(lease) = lease {
            args.extend(["--lease", lease]);
        }
        args.iter().map(|a| a.to_string()).collect()
    }

    /// The bodies of the mails sent, each to the Mayor through the city and
    /// with the city's store.
    fn mails(&self) -> Vec<String> {
        let city = self.city.display().to_string();
        let beads = self.city.join(".beads").display().to_string();
        self.calls("gc", None)
            .iter()
            .filter(|call| args_of(call).get(2) == Some(&"mail"))
            .map(|call| {
                assert_eq!(call["cwd"], city.as_str());
                assert_eq!(call["beads"], beads.as_str());
                let args = args_of(call);
                assert_eq!(Path::new(args[1]), self.city);
                assert_eq!(
                    args[3..8],
                    ["send", "mayor", "--notify", "--from", "controller"]
                );
                format!("{}\n{}", args[9], args[11])
            })
            .collect()
    }

    fn declared(&self) -> Option<Value> {
        let text = fs::read_to_string(&self.outcome).expect("the outcome file");
        (!text.is_empty()).then(|| serde_json::from_str(&text).expect("a declaration"))
    }

    /// The scopes a run declared failed, with their reasons.
    fn failed(&self) -> Vec<(String, String)> {
        let declared = self.declared().expect("a declaration");
        let scopes = declared["scopes"].as_array().expect("scopes");
        let text = |scope: &Value, key: &str| scope[key].as_str().expect(key).to_string();
        scopes
            .iter()
            .map(|scope| (text(scope, "scope"), text(scope, "reason")))
            .collect()
    }

    fn record_file(root: &Path) -> PathBuf {
        root.join(".git/weforge/bridge.json")
    }

    fn record(&self) -> Value {
        read_json(&Self::record_file(&self.city))
    }

    /// The city's record says `OLD` was published.
    fn published_before(&self) {
        let file = Self::record_file(&self.city);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let record = json!({"ref": "refs/dolt/data", "commit": OLD, "dolt": DOLD});
        fs::write(file, record.to_string()).unwrap();
    }
}

fn refused(reason: &str) -> Value {
    json!({"code": 3, "stdout": json!({"refused": reason}).to_string()})
}

// Each scope reaches its hub, and only the named ones their forge.

#[test]
fn the_shipped_order_reaches_every_scope_s_hub() {
    let b = Bridge::new();
    let order = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/bridge.toml");
    let order: toml::Table = fs::read_to_string(order).unwrap().parse().unwrap();
    // The doubles come first; the built bridge is found by name after them.
    let built = Path::new(env!("CARGO_BIN_EXE_weforge-bridge"))
        .parent()
        .unwrap();
    fs::write(&b.outcome, "").unwrap();
    let output = Command::new("sh")
        .args(["-c", order["order"]["exec"].as_str().unwrap()])
        .current_dir(&b.city)
        .env_clear()
        .envs(&b.env)
        .env(
            "PATH",
            format!(
                "{}:{}:{}",
                b.harness.bin.display(),
                built.display(),
                b.env["PATH"]
            ),
        )
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    for root in [&b.city, &b.rig1, &b.rig2] {
        assert!(b.pushed(root), "{}", root.display());
    }
    assert_eq!(b.declared(), None);
}

#[test]
fn every_scope_reaches_its_hub_and_no_store_the_forge_unnamed() {
    let b = Bridge::new();
    b.ok();
    for root in [&b.city, &b.rig1, &b.rig2] {
        assert!(b.pushed(root), "{}", root.display());
        assert!(b.has(root, &["dolt", "commit", "-m", "Commit gc's configuration"]));
    }
    assert!(b.forge_args().is_empty());
    assert_eq!(b.declared(), None);
    assert!(!b.hubs.join("hq-alias.git").exists());
}

#[test]
fn pushes_only_the_named_scopes() {
    // Catches a rig push in the pilot and any forced or extra forge ref.
    let b = Bridge::new().pushing();
    b.ok();
    assert_eq!(b.forge_args(), vec![b.forge_push(None)]);
}

#[test]
fn an_invalid_settings_file_publishes_nothing_and_says_so() {
    let b = Bridge::new();
    b.settings("[autonomy]\npublish_stores = 1\n");
    let ran = b.ok();
    assert!(ran.stderr.contains("weforge.toml"), "{}", ran.report());
    assert!(b.forge_args().is_empty());
}

#[test]
fn a_slow_scope_holds_no_other_back() {
    let b = Bridge::new();
    // The city, listed first, does not finish until the last rig has pushed.
    b.set_state(&b.city, "waits_for", json!(b.hub(&b.rig2)));
    b.ok();
    assert_eq!(b.declared(), None);
}

#[test]
fn a_failing_scope_does_not_stop_the_others() {
    let b = Bridge::new();
    b.failing(
        json!({"rig1": {format!("sql {PUSH}"): 1}}),
        "injected failure",
    );
    assert!(b.pushed(&b.rig2) && b.pushed(&b.city));
    let declared = b.declared().expect("a declaration");
    assert_eq!(declared["outcome"], "partial");
    assert_eq!(declared["reason"], "1 of 3 scopes failed");
    let failed = b.failed();
    assert_eq!(failed[0].0, "rig1");
    assert!(
        failed[0].1.contains("DOLT_PUSH") && failed[0].1.ends_with("injected failure"),
        "{failed:?}"
    );
}

// Setting a hub up.

#[test]
fn a_rig_is_pointed_at_its_own_hub_before_its_first_push() {
    let b = Bridge::new();
    fs::remove_dir_all(b.hub(&b.rig1)).unwrap();
    b.set_remote(&b.rig1, "", Some("git+file:///repository-forge"));
    b.ok();
    let hub = b.hub(&b.rig1);
    assert!(b.head(&hub, "refs/heads/main").is_some() && b.pushed(&b.rig1));
    assert_eq!(b.state(&b.rig1)["sync.remote"], b.own_hub(&b.rig1).as_str());
    let add = format!(
        "CALL DOLT_REMOTE('add', 'origin', '{}')",
        b.own_hub(&b.rig1)
    );
    let calls = b.calls("bd", Some(&b.rig1));
    let at = |wanted: &[&str]| {
        let found = calls.iter().position(|call| args_of(call) == wanted);
        found.unwrap_or_else(|| panic!("{wanted:?} was not called"))
    };
    let order = [
        at(&["sql", "CALL DOLT_REMOTE('remove', 'origin')"]),
        at(&["sql", &add]),
        at(&["sql", PUSH]),
        at(&["config", "set", "sync.remote", &b.own_hub(&b.rig1)]),
    ];
    assert!(order.is_sorted(), "{order:?}");
}

#[test]
fn a_setup_cut_off_is_taken_up_and_an_established_hub_is_not_seeded_again() {
    let b = Bridge::new();
    // rig1's hub was made and never seeded; rig2's holds history.
    let bare = b.hub(&b.rig1);
    fs::remove_dir_all(&bare).unwrap();
    fs::create_dir_all(&bare).unwrap();
    b.git(&bare, &["init", "-q", "--bare", "-b", "main"]);
    let established = b.head(&b.hub(&b.rig2), "refs/heads/main");
    for root in [&b.rig1, &b.rig2] {
        b.set_remote(root, "", Some(""));
    }
    b.ok();
    assert!(b.head(&bare, "refs/heads/main").is_some());
    assert_eq!(b.head(&b.hub(&b.rig2), "refs/heads/main"), established);
    assert!(b.pushed(&b.rig1) && b.pushed(&b.rig2));
    assert!(!b.has(&b.rig1, &["sql", "CALL DOLT_REMOTE('remove', 'origin')"]));
}

#[test]
fn a_scope_already_at_its_hub_is_not_set_up_again() {
    let b = Bridge::new();
    b.ok();
    assert!(!b.calls("bd", None).iter().any(|call| {
        let args = args_of(call).join(" ");
        args.starts_with("config set") || args.contains("DOLT_REMOTE")
    }));
}

#[test]
fn a_hub_path_with_a_space_and_a_quote_is_encoded() {
    let b = Bridge::new();
    let hubs = b.base.join("it's hubs");
    let city = b.city.display().to_string();
    for root in [&b.city, &b.rig1, &b.rig2] {
        b.set_remote(root, "", Some(""));
    }
    let ran = b.run_with(
        &["--city", &city, "--hubs", &hubs.display().to_string()],
        &[],
    );
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert_eq!(b.declared(), None, "{}", ran.report());
    let remote = b.state(&b.rig1)["sync.remote"].clone();
    assert!(remote.as_str().unwrap().ends_with("it%27s%20hubs/rig1.git"));
}

#[test]
fn a_city_with_no_hub_gets_one_of_its_own_and_leaves_another_of_its_name() {
    let b = Bridge::new();
    b.set_remote(&b.city, "", Some(""));
    b.ok();
    let (hub, remote) = b.made_hub();
    assert_eq!(b.state(&b.city)["sync.remote"], remote.as_str());
    assert!(b.head(&hub, "refs/dolt/data").is_some());
    assert!(!b.pushed(&b.city), "weforge.git is some other scope's");
}

#[test]
fn a_city_setup_that_stopped_before_declaring_its_hub_declares_it() {
    let b = Bridge::new();
    let (hub, remote) = b.made_hub();
    b.set_remote(&b.city, "", Some(&remote));
    b.ok();
    assert_eq!(b.state(&b.city)["sync.remote"], remote.as_str());
    assert!(b.head(&hub, "refs/dolt/data").is_some());
}

#[test]
fn an_origin_of_the_city_s_own_is_neither_replaced_nor_pushed_to() {
    let b = Bridge::new();
    b.set_remote(&b.city, "", Some("git+file:///someone-else"));
    b.ok();
    assert_eq!(b.state(&b.city)["origin"], "git+file:///someone-else");
    assert!(!b.has(&b.city, &["sql", PUSH]));
    assert!(b.failed()[0].1.contains("sync.remote is unset"));
}

#[test]
fn a_declared_city_hub_is_neither_repointed_nor_made_again() {
    let b = Bridge::new();
    b.set_remote(&b.city, &b.own_hub(&b.city), Some("git+file:///elsewhere"));
    b.ok();
    assert!(b.failed()[0].1.contains("is not sync.remote"));
    b.set_remote(&b.city, &b.own_hub(&b.city), None);
    fs::remove_dir_all(b.hub(&b.city)).unwrap();
    b.ok();
    assert_eq!(b.failed()[0].0, "weforge");
    assert!(!b.hub(&b.city).exists());
}

// Publishing to the forge.

#[test]
fn records_what_the_forge_accepts() {
    let b = Bridge::new().pushing();
    b.ok();
    let head = b.head(&b.hub(&b.city), "refs/dolt/data").unwrap();
    assert_eq!(
        b.record(),
        json!({"ref": "refs/dolt/data", "commit": head, "dolt": DOLT_HEAD,
               "failures": 0, "mailed": false})
    );
    assert!(!Bridge::record_file(&b.rig1).exists());
}

#[test]
fn mirrors_a_cut_when_the_forge_holds_the_record_and_the_history_holds_it() {
    let b = Bridge::new().pushing();
    b.published_before();
    b.with_forge(json!({"plain": refused("target-moved")}));
    assert_eq!(
        b.forge_args(),
        vec![b.forge_push(None), b.forge_push(Some(OLD))]
    );
    let asked = format!("SELECT 1 FROM dolt_log('{DOLT_HEAD}') WHERE commit_hash = '{DOLD}'");
    assert!(b.has(&b.city, &["sql", "--json", &asked]));
    let head = b.head(&b.hub(&b.city), "refs/dolt/data").unwrap();
    assert_eq!(b.record()["commit"], head.as_str());
    assert!(b.mails().is_empty());
}

#[test]
fn the_watcher_s_mark_is_touched_only_when_what_is_published_reached_its_forge() {
    let b = Bridge::new();
    let mark = b.city.join("mark");
    b.settings(&format!(
        "[autonomy]\npublish_stores = [\"weforge\"]\n\
         [watch]\npublished = {{ mark = \"{}\", within = \"1h\" }}\n",
        mark.display()
    ));
    b.with_forge(json!({"plain": refused("rejected")}));
    assert!(!mark.exists());
    b.ok();
    assert!(mark.exists());
    // Touched, and what a file there holds is left alone.
    fs::write(&mark, "kept").unwrap();
    b.ok();
    assert_eq!(fs::read_to_string(&mark).unwrap(), "kept");
}

#[test]
fn refuses_to_mirror_without_a_record() {
    let b = Bridge::new().pushing();
    b.with_forge(json!({"plain": refused("target-moved")}));
    assert_eq!(b.forge_args(), vec![b.forge_push(None)]);
    assert_eq!(b.mails().len(), 1);
}

#[test]
fn refuses_to_mirror_a_history_that_lacks_the_published_commit() {
    let b = Bridge::new().pushing();
    b.published_before();
    b.set_state(&b.city, "holds", json!(false));
    b.with_forge(json!({"plain": refused("target-moved")}));
    assert_eq!(b.forge_args(), vec![b.forge_push(None)]);
    assert_eq!(b.mails().len(), 1);
    assert!(b.mails()[0].contains("lacks what the bridge last published"));
    assert_eq!(b.record()["commit"], OLD);
    assert_eq!(b.record()["dolt"], DOLD);
}

#[test]
fn a_stale_lease_mails_the_commit_the_forge_holds() {
    let b = Bridge::new().pushing();
    b.published_before();
    let stale = json!({"refused": "stale-lease", "held": OTHER}).to_string();
    b.with_forge(json!({
        "plain": refused("target-moved"),
        "lease": {"code": 3, "stdout": stale},
    }));
    assert_eq!(b.mails().len(), 1);
    assert!(b.mails()[0].contains(OTHER));
    assert_eq!(b.record()["commit"], OLD);
}

#[test]
fn another_refusal_is_mailed_once_while_it_lasts_and_never_mirrored() {
    let b = Bridge::new().pushing();
    b.published_before();
    for _ in 0..2 {
        b.with_forge(json!({"plain": refused("rejected")}));
    }
    assert_eq!(b.forge_args(), vec![b.forge_push(None), b.forge_push(None)]);
    assert_eq!(b.mails().len(), 1);
    assert!(b.failed()[0].1.contains("refused the push as rejected"));
    b.ok();
    b.with_forge(json!({"plain": refused("rejected")}));
    assert_eq!(b.mails().len(), 2);
}

#[test]
fn uses_the_forge_on_path_by_name() {
    let b = Bridge::new().pushing();
    b.run(&[("WEFORGE_FORGE_CMD", "")]);
    assert_eq!(b.calls("weforge-forge", None).len(), 1);
    fs::remove_file(b.harness.bin.join("weforge-forge")).unwrap();
    // Only the double's directory and git's, so no installed forge is found.
    let git = Command::new("sh")
        .args(["-c", "dirname \"$(command -v git)\""])
        .output()
        .unwrap();
    let path = format!(
        "{}:{}",
        b.harness.bin.display(),
        String::from_utf8_lossy(&git.stdout).trim()
    );
    b.run(&[("WEFORGE_FORGE_CMD", ""), ("PATH", &path)]);
    assert!(b.failed()[0].1.contains("weforge-forge"));
}

// Failures.

#[test]
fn a_scope_failing_three_runs_is_mailed_once_with_its_cause() {
    let b = Bridge::new();
    let push = json!({"weforge": {format!("sql {PUSH}"): 1}});
    // What bd prints above the cause, as on a first run.
    let notice = "Thanks for using bd! Quick heads-up: bd shares usage metrics\n".repeat(20);
    // Each secret is one that only one of the three patterns finds.
    let said = format!(
        "{notice}fatal: https://user:s3cret@forge.example/x.git\n\
         with ghs_t0ken\n\
         Authorization: Bearer t0ken-of-another\n\
         {{\"access_token\": \"j5on-t0ken\"}} password='p4ss-t0ken'\n\
         remote: fatal: bad object refs/heads/broken"
    );
    let mut printed = String::new();
    for run in 1..=4 {
        printed += &b.failing(push.clone(), &said).report();
        printed += &fs::read_to_string(&b.outcome).unwrap();
        assert_eq!(b.mails().len(), usize::from(run >= 3), "run {run}");
    }
    let mail = &b.mails()[0];
    assert!(mail.contains("bad object refs/heads/broken"), "{mail}");
    assert!(mail.contains("https://forge.example/x.git"), "{mail}");
    let record = fs::read_to_string(Bridge::record_file(&b.city)).unwrap();
    for kept in [&printed, mail, &record] {
        assert!(
            !kept.contains("s3cret") && !kept.contains("t0ken"),
            "{kept}"
        );
    }
    // A success ends the streak, and the next one is told again.
    b.ok();
    for _ in 0..3 {
        b.failing(push.clone(), "again");
    }
    assert_eq!(b.mails().len(), 2);
}

#[test]
fn a_rig_s_failure_is_mailed_through_the_city() {
    let b = Bridge::new();
    let push = json!({"rig1": {format!("sql {PUSH}"): 1}});
    for _ in 0..3 {
        b.failing(push.clone(), "fatal: no hub");
    }
    assert!(b.mails()[0].starts_with("rig1:"), "{:?}", b.mails());
}

#[test]
fn a_hub_that_cannot_be_kept_sends_nothing_to_the_forge() {
    let b = Bridge::new().pushing();
    let broken = b.hub(&b.city).join("refs/heads/broken");
    fs::write(broken, "1234567890123456789012345678901234567890\n").unwrap();
    b.ok();
    assert!(
        b.failed()[0].1.contains("refs/heads/broken"),
        "{:?}",
        b.failed()
    );
    assert_eq!(b.forge_args(), Vec::<Vec<String>>::new());
}

#[test]
fn nothing_to_commit_is_no_failure() {
    let b = Bridge::new();
    b.failing(
        json!({"weforge": {"dolt commit -m Commit gc's configuration": 1}}),
        "nothing to commit",
    );
    assert_eq!(b.declared(), None);
    assert!(b.pushed(&b.city));
}

#[test]
fn every_scope_failing_declares_skipped_and_fails_a_run_by_hand() {
    let b = Bridge::new();
    let failures = json!({
        "weforge": {format!("sql {PUSH}"): 1},
        "rig1": {format!("sql {PUSH}"): 1},
        "rig2": {format!("sql {PUSH}"): 1},
    });
    b.failing(failures.clone(), "down");
    assert_eq!(b.declared().unwrap()["outcome"], "skipped");
    let failures = failures.to_string();
    let ran = b.run(&[("STUB_FAILURES", &failures), ("GC_ORDER_OUTCOME_FILE", "")]);
    assert_eq!(ran.status, 1, "{}", ran.report());
}

#[test]
fn a_run_that_cannot_list_the_scopes_or_has_no_city_fails_skipped() {
    let b = Bridge::new();
    for extra in [("STUB_RIGS", "not json"), ("GC_CITY", "")] {
        let args: &[&str] = if extra.0 == "GC_CITY" {
            &[]
        } else {
            &["--hubs", "hubs"]
        };
        let ran = b.run_with(args, &[extra]);
        assert_eq!(ran.status, 1, "{}", ran.report());
        assert_eq!(b.declared().unwrap()["outcome"], "skipped");
    }
}

// One writer, and a city that is starting.

#[test]
fn a_second_run_does_nothing_while_the_lock_is_held() {
    // The host's backup takes this lock too.
    let b = Bridge::new();
    let lock = fs::File::create(b.hubs.with_file_name("bridge.lock")).unwrap();
    // SAFETY: lock owns a live descriptor, and flock only changes its lock.
    assert_eq!(unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) }, 0);
    let ran = b.ok();
    assert!(ran.stdout.contains("another run"), "{}", ran.report());
    assert!(b.harness.calls().is_empty());
    assert_eq!(b.declared(), None);
    drop(lock);
    b.ok();
    assert!(b.pushed(&b.city));
}

#[test]
fn a_city_not_yet_ready_ends_skipped() {
    let b = Bridge::new();
    b.supervisor.starting();
    b.ok();
    assert_eq!(b.declared().unwrap()["outcome"], "skipped");
    assert!(b.harness.calls().is_empty());
    b.supervisor.gone();
    b.ok();
    assert!(b.pushed(&b.city), "no answer is not a city starting");
}

// The hubs' upkeep, and what a push leaves in the store.

#[test]
fn what_a_cut_off_push_left_goes_after_an_hour() {
    let b = Bridge::new();
    let cache = b
        .rig1
        .join(".beads/dolt/db/.dolt/git-remote-cache/x/repo.git");
    fs::create_dir_all(&cache).unwrap();
    b.git(&cache, &["init", "-q", "--bare"]);
    let left = [
        b.hub(&b.rig1).join("objects/pack/tmp_pack_cut"),
        b.hub(&b.rig1).join("objects/tmp_objdir-incoming-cut"),
        cache.join("objects/pack/tmp_pack_cut"),
    ];
    let fresh = b.hub(&b.rig1).join("objects/pack/tmp_pack_fresh");
    fs::write(&left[0], "partial").unwrap();
    fs::create_dir_all(&left[1]).unwrap();
    fs::create_dir_all(left[2].parent().unwrap()).unwrap();
    fs::write(&left[2], "partial").unwrap();
    fs::write(&fresh, "partial").unwrap();
    for path in &left {
        set_age(path, Duration::from_secs(2 * 24 * 3600));
    }
    // A failed push cleans up too.
    b.failing(json!({"rig1": {format!("sql {PUSH}"): 1}}), "cut");
    for path in &left {
        assert!(!path.exists(), "{}", path.display());
    }
    assert!(fresh.exists());
}

#[test]
fn a_hub_runs_no_maintenance_of_its_own_and_is_repacked_to_one_pack() {
    let b = Bridge::new();
    let hub = b.hub(&b.city);
    let packs = || {
        let entries = fs::read_dir(hub.join("objects/pack")).unwrap();
        entries
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension() == Some("pack".as_ref()))
            .count()
    };
    // Each push replaces the ref with a commit that shares no history. One
    // pack is left alone; a second is made one with it, and what was replaced
    // within the hour is held in no pack of its own.
    for round in 0..2 {
        let tree = b.git(&hub, &["mktree"]);
        let commit = b.git(&hub, &["commit-tree", &tree, "-m", &round.to_string()]);
        b.git(&hub, &["update-ref", "refs/dolt/replaced", &commit]);
        b.git(&hub, &["repack", "-q", "-d"]);
        assert_eq!(packs(), round + 1);
        b.ok();
        assert_eq!(packs(), 1);
    }
    assert_eq!(b.git(&hub, &["config", "receive.autoGc"]), "false");
}

#[test]
fn one_hub_is_repacked_at_a_time() {
    use std::os::unix::fs::PermissionsExt;
    let b = Bridge::new();
    b.ok();
    let marks = tempfile::tempdir().unwrap();
    let (busy, log) = (marks.path().join("busy"), marks.path().join("log"));
    // git runs this hook as each repack starts, and waits for it.
    let hook = format!(
        "#!/bin/sh\nif mkdir {busy:?}; then sleep 1; rmdir {busy:?}; echo alone; \
         else echo beside; fi >>{log:?}\n"
    );
    let roots = [&b.city, &b.rig1, &b.rig2];
    for root in roots {
        let hub = b.hub(root);
        for round in ["one", "two"] {
            let tree = b.git(&hub, &["mktree"]);
            let commit = b.git(&hub, &["commit-tree", &tree, "-m", round]);
            b.git(&hub, &["update-ref", "refs/dolt/replaced", &commit]);
            b.git(&hub, &["repack", "-q", "-d"]);
        }
        let path = hub.join("hooks/pre-auto-gc");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &hook).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    b.ok();
    let log = fs::read_to_string(&log).unwrap();
    assert_eq!(log, "alone\n".repeat(roots.len()));
}

/// A spool of the store's, `age` old.
fn spool(root: &Path, name: &str, age: u64) -> PathBuf {
    let tmp = root.join(".beads/dolt/.dolt/tmp");
    fs::create_dir_all(&tmp).unwrap();
    let path = tmp.join(name);
    fs::write(&path, vec![7u8; 4096]).unwrap();
    set_age(&path, Duration::from_secs(age));
    path
}

#[test]
fn a_spool_that_a_process_holds_is_kept() {
    let b = Bridge::new();
    let idle = spool(&b.rig1, "nbs-spool-1", 3600);
    let held = spool(&b.rig1, "nbs-spool-2", 3600);
    let young = spool(&b.rig1, "nbs-spool-3", 1);
    let other = spool(&b.rig1, "manifest-4", 3600);
    let _open = fs::File::open(&held).unwrap();
    let ran = b.ok();
    assert!(
        ran.stdout.contains("rig1: removed 1 idle spool"),
        "{}",
        ran.report()
    );
    assert!(!idle.exists());
    assert!(held.exists() && young.exists() && other.exists());
}

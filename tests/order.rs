//! The city's orders run installed programs by name, and those that act run
//! here as written.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::json;
use support::{Harness, Supervisor};
use toml::Table;

const PUSH: &str = "CALL DOLT_PUSH('origin', 'main')";

fn order(name: &str) -> Table {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("orders/{name}.toml"));
    let data: Table = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("orders/{name}.toml: {e}"))
        .parse()
        .unwrap();
    data["order"].as_table().unwrap().clone()
}

#[test]
fn the_bridge_order_pushes_every_scope() {
    let order = order("bridge");

    let harness = Harness::new();
    for name in ["bd", "gc", "forge"] {
        harness.link(name);
    }
    let base = fs::canonicalize(harness.root.path()).unwrap();
    let city = base.join("weforge");
    let rigs: Vec<PathBuf> = ["rig1", "rig2"].iter().map(|n| base.join(n)).collect();
    let hubs = base.join(".local/share/weforge/beads/hubs");
    for root in std::iter::once(&city).chain(&rigs) {
        let name = root.file_name().unwrap().to_string_lossy().into_owned();
        let remote = format!("git+file://{}", hubs.join(format!("{name}.git")).display());
        fs::create_dir_all(root.join(".beads")).unwrap();
        fs::write(
            root.join(".beads/stub.json"),
            json!({"sync.remote": remote, "origin": remote}).to_string(),
        )
        .unwrap();
        // Real git: the scope's repository, and its hub with a branch.
        let hub = hubs.join(format!("{name}.git"));
        let git = |args: &[&str]| {
            let output = Command::new("git").args(args).output().unwrap();
            assert!(output.status.success(), "git {args:?}: {output:?}");
            String::from_utf8(output.stdout).unwrap()
        };
        let (root, hub) = (root.display().to_string(), hub.display().to_string());
        git(&["init", "-q", &root]);
        git(&["init", "-q", "--bare", "-b", "main", &hub]);
        let tree = git(&["-C", &hub, "mktree"]);
        let commit = git(&[
            "-C",
            &hub,
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.test",
            "commit-tree",
            tree.trim(),
            "-m",
            "seed",
        ]);
        git(&["-C", &hub, "update-ref", "refs/heads/main", commit.trim()]);
    }
    let mut env = harness.env();
    let built = Path::new(env!("CARGO_BIN_EXE_weforge-bridge"))
        .parent()
        .unwrap();
    // The doubles come first; the built bridge is found by name after them.
    let path = format!(
        "{}:{}:{}",
        harness.bin.display(),
        built.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    env.insert("PATH".into(), path);
    env.insert("HOME".into(), base.display().to_string());
    // No supervisor of the machine the tests run on is asked.
    let supervisor = Supervisor::new(&base);
    supervisor.gone();
    env.insert("GC_HOME".into(), supervisor.home.display().to_string());
    env.insert("GC_CITY".into(), city.display().to_string());
    env.insert("STUB_LOG".into(), harness.log.display().to_string());
    env.insert(
        "STUB_RIGS".into(),
        json!({"rigs": [
            {"name": "rig1", "path": rigs[0], "prefix": "r1", "hq": false},
            {"name": "hq-alias", "path": city, "prefix": "wf", "hq": true},
            {"name": "rig2", "path": rigs[1], "prefix": "r2", "hq": false},
        ]})
        .to_string(),
    );
    env.insert("STUB_FAILURES".into(), "{}".into());
    // gc creates the file empty before each run and decodes it after one that exits 0.
    let outcome = base.join("order-outcome.json");
    fs::write(&outcome, "").unwrap();
    env.insert(
        "GC_ORDER_OUTCOME_FILE".into(),
        outcome.display().to_string(),
    );
    let output = Command::new("sh")
        .args(["-c", order["exec"].as_str().unwrap()])
        .current_dir(&city)
        .env_clear()
        .envs(&env)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let pushed: std::collections::BTreeSet<String> = harness
        .calls()
        .iter()
        .filter(|c| c["program"] == "bd" && c["args"] == json!(["sql", PUSH]))
        .map(|c| c["cwd"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(pushed.len(), 3, "{pushed:?}");
    assert_eq!(fs::read_to_string(&outcome).unwrap(), "");
}

#[test]
fn the_item_backup_order_reaches_the_program() {
    let order = order("item-backup");

    let harness = Harness::new();
    let mut env = harness.env();
    let built = Path::new(env!("CARGO_BIN_EXE_weforge-item"))
        .parent()
        .unwrap();
    env.insert(
        "PATH".into(),
        format!("{}:{}", built.display(), env["PATH"]),
    );
    let output = Command::new("sh")
        .args(["-c", order["exec"].as_str().unwrap()])
        .current_dir(harness.root.path())
        .env_clear()
        .envs(env)
        .env("GC_CITY", harness.root.path())
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "backup: skipped no store"
    );
}

/// What each order runs and what sets it off. A condition order's check says
/// whether there is work, so the controller's budget for clock orders does not
/// ration it, and a manual one waits for the city to schedule it.
#[test]
fn every_order_runs_its_program() {
    let orders = [
        ("benchmark", "cooldown", "weforge-benchmark watch --order"),
        ("bridge", "cooldown", "weforge-bridge"),
        ("capacity-meter", "cooldown", "weforge-capacity meter"),
        ("item-backup", "cooldown", "weforge-item backup"),
        ("models-refresh", "manual", "weforge-models refresh"),
        ("wake-closed", "condition", "weforge-wake closed"),
        ("wake-doctor", "cooldown", "weforge-wake doctor"),
        ("wake-sweep", "cooldown", "weforge-wake sweep"),
        ("watch", "cooldown", "weforge-watch"),
        ("watchdog", "cooldown", "weforge-watchdog"),
        ("wheel-entry", "cooldown", "weforge-wheel-entry"),
    ];
    for (name, trigger, exec) in orders {
        let order = order(name);
        assert_eq!(order["scope"].as_str(), Some("city"), "{name}");
        assert_eq!(order["no_work_gate"].as_bool(), Some(true), "{name}");
        assert_eq!(order["trigger"].as_str(), Some(trigger), "{name}");
        assert_eq!(order["exec"].as_str(), Some(exec), "{name}");
    }
    assert_eq!(
        order("wake-closed")["check"].as_str(),
        Some("weforge-wake closed --due")
    );
}

#[test]
fn the_liaison_card_order_mails_the_liaison_each_morning_once_the_city_turns_it_on() {
    let order = order("liaison-card");
    assert_eq!(order["trigger"].as_str(), Some("cron"));
    let exec = order["exec"].as_str().unwrap();
    let harness = Harness::new();
    let calls = harness.root.path().join("gc-calls");
    support::stand_in(
        &harness.bin.join("gc"),
        &format!("printf '%s\\n' \"$@\" >> '{}'", calls.display()),
    );
    let run = |card: Option<&str>| {
        let mut command = Command::new("sh");
        command
            .args(["-c", exec])
            .current_dir(harness.root.path())
            .env_clear()
            .envs(harness.env())
            .env("GC_CITY_PATH", "/cities/weforge");
        if let Some(card) = card {
            command.env("WEFORGE_LIAISON_CARD", card);
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{output:?}");
    };

    run(None);
    run(Some("off"));
    assert!(
        !calls.exists(),
        "an order the city has not turned on sends nothing"
    );

    run(Some("on"));
    let today = String::from_utf8(
        Command::new("date")
            .args(["-u", "+%F"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let args = fs::read_to_string(&calls).unwrap();
    let args: Vec<&str> = args.lines().collect();
    // One mail a day, however often the order runs.
    assert_eq!(
        args[..10],
        [
            "--city",
            "/cities/weforge",
            "mail",
            "send",
            "liaison",
            "--from",
            "controller",
            "--notify",
            "--dedup",
            &format!("liaison-card:{}", today.trim()),
        ]
    );
}

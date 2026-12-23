//! The city's orders run installed programs by name.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::json;
use support::Harness;
use toml::Table;

const PUSH: &str = "CALL DOLT_PUSH('origin', 'main')";

/// A wake order runs on a condition, which the controller's per-tick budget for
/// clock-driven orders does not ration: its check says whether there is an
/// event to report, and the run reports it.
fn assert_wake_condition_order(file: &str, case: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("orders")
        .join(file);
    assert!(path.is_file(), "{file} is missing");
    let data: Table = fs::read_to_string(path).unwrap().parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order.len(), 7, "{order:?}");
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("condition"));
    assert_eq!(
        order["check"].as_str(),
        Some(format!("weforge-wake {case} --due").as_str())
    );
    assert_eq!(order["check_timeout"].as_str(), Some("30s"));
    assert_eq!(order["timeout"].as_str(), Some("2m"));
    assert_eq!(
        order["exec"].as_str(),
        Some(format!("weforge-wake {case}").as_str())
    );
}

#[test]
fn the_order_runs_the_bridge_on_a_cooldown() {
    // Catches unusable cached-pack paths as well as wrong scheduling fields.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/bridge.toml");
    assert!(path.is_file(), "bridge order is missing");
    let data: Table = fs::read_to_string(&path).unwrap().parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("cooldown"));
    assert_eq!(order["interval"].as_str(), Some("15m"));
    assert!(
        order.get("timeout").is_none(),
        "upstream's exec default applies"
    );
    assert_eq!(order["exec"].as_str(), Some("weforge-bridge"));

    let harness = Harness::new();
    for name in ["bd", "gc", "git", "forge"] {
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
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(
            root.join(".beads/metadata.json"),
            json!({"dolt_mode": "proxied-server"}).to_string(),
        )
        .unwrap();
        fs::write(
            root.join(".beads/stub.json"),
            json!({"sync.remote": remote, "origin": remote}).to_string(),
        )
        .unwrap();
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
fn the_item_backup_order_runs_on_a_six_hour_cooldown() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/item-backup.toml");
    assert!(path.is_file(), "item-backup order is missing");
    let data: Table = fs::read_to_string(path).unwrap().parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("cooldown"));
    assert_eq!(order["interval"].as_str(), Some("6h"));
    assert_eq!(order["timeout"].as_str(), Some("5m"));
    assert_eq!(order["exec"].as_str(), Some("weforge-item backup"));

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

#[test]
fn the_order_runs_the_watchdog_on_a_cooldown() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/watchdog.toml");
    assert!(path.is_file(), "watchdog order is missing");
    let data: Table = fs::read_to_string(&path).unwrap().parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order.len(), 6, "{order:?}");
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("cooldown"));
    assert_eq!(order["interval"].as_str(), Some("5m"));
    assert_eq!(order["timeout"].as_str(), Some("4m"));
    assert_eq!(order["exec"].as_str(), Some("weforge-watchdog"));
}

#[test]
fn the_closed_order_runs_the_wake_on_a_condition() {
    assert_wake_condition_order("wake-closed.toml", "closed");
}

#[test]
fn the_sweep_order_runs_on_a_five_minute_cooldown() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/wake-sweep.toml");
    let text = fs::read_to_string(path).expect("sweep wake order is missing");
    let data: Table = text.parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order.len(), 6);
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("cooldown"));
    assert_eq!(order["interval"].as_str(), Some("5m"));
    assert_eq!(order["timeout"].as_str(), Some("4m"));
    assert_eq!(order["exec"].as_str(), Some("weforge-wake sweep"));
    for phrase in [
        "weforge.toml",
        "WEFORGE_WAKE_QUIET",
        "WEFORGE_WAKE_CHECKS_KEY",
    ] {
        assert!(text.contains(phrase));
    }
}

#[test]
fn the_waits_order_runs_the_patrol_on_a_five_minute_cooldown() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/wake-waits.toml");
    let text = fs::read_to_string(path).expect("waits wake order is missing");
    let data: Table = text.parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order.len(), 6);
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("cooldown"));
    assert_eq!(order["interval"].as_str(), Some("5m"));
    assert_eq!(order["timeout"].as_str(), Some("4m"));
    assert_eq!(order["exec"].as_str(), Some("weforge-wake waits"));
}

#[test]
fn the_doctor_order_runs_the_wake_every_thirty_minutes() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/wake-doctor.toml");
    let text = fs::read_to_string(path).expect("doctor wake order is missing");
    let data: Table = text.parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order.len(), 6);
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("cooldown"));
    assert_eq!(order["interval"].as_str(), Some("30m"));
    assert_eq!(order["timeout"].as_str(), Some("3m"));
    assert_eq!(order["exec"].as_str(), Some("weforge-wake doctor"));
}

#[test]
fn the_capacity_meter_order_runs_hourly_city_scoped() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/capacity-meter.toml");
    let text = fs::read_to_string(path).expect("capacity-meter order is missing");
    let data: Table = text.parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order.len(), 6);
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("cooldown"));
    assert_eq!(order["interval"].as_str(), Some("1h"));
    assert_eq!(order["timeout"].as_str(), Some("2m"));
    assert_eq!(order["exec"].as_str(), Some("weforge-capacity meter"));
    assert!(text.contains("capacity.toml"));
    assert!(text.contains("no override"));
}

#[test]
fn the_benchmark_order_runs_the_watch_on_a_fifteen_minute_cooldown() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/benchmark.toml");
    let text = fs::read_to_string(path).expect("benchmark order is missing");
    let data: Table = text.parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order.len(), 6, "{order:?}");
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("cooldown"));
    assert_eq!(order["interval"].as_str(), Some("15m"));
    assert_eq!(order["timeout"].as_str(), Some("2m"));
    assert_eq!(
        order["exec"].as_str(),
        Some("weforge-benchmark watch --order")
    );
    // The order is off until the city's override turns it on.
    assert!(text.contains("WEFORGE_BENCHMARK"));
}

#[test]
fn the_policy_audit_order_runs_the_audit_hourly_and_mails_the_mayor() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/policy-audit.toml");
    let text = fs::read_to_string(path).expect("policy-audit order is missing");
    let data: Table = text.parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order.len(), 6, "{order:?}");
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("cooldown"));
    assert_eq!(order["interval"].as_str(), Some("1h"));
    assert_eq!(order["timeout"].as_str(), Some("2m"));
    assert_eq!(order["exec"].as_str(), Some("weforge-policy audit --mail"));
    // The order takes no override.
    assert!(text.contains("takes no override"));
}

#[test]
fn the_liaison_card_order_mails_the_liaison_each_morning_once_the_city_turns_it_on() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("orders/liaison-card.toml");
    let text = fs::read_to_string(path).expect("liaison-card order is missing");
    let data: Table = text.parse().unwrap();
    let order = data["order"].as_table().unwrap();
    assert_eq!(order.len(), 7, "{order:?}");
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["trigger"].as_str(), Some("cron"));
    assert_eq!(order["schedule"].as_str(), Some("30 4 * * *"));
    assert_eq!(order["tz"].as_str(), Some("UTC"));
    assert_eq!(order["timeout"].as_str(), Some("1m"));
    // The city turns the order on and may move its hour by an override.
    assert!(text.contains("WEFORGE_LIAISON_CARD = \"on\""));
    assert!(text.contains("schedule = "));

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
    assert_eq!(
        args,
        vec![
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
            "-s",
            "liaison: rewrite the card",
            "-m",
            "Rewrite STATUS.md, the card at your notebook's root, for the operator's morning, and save it by weforge-method.notebook under the name card. Then check the notebook's limits by the same skill, and consolidate where they are passed.",
        ]
    );
}

/// An upgrade is at its owner's command and at no other time, so no order of
/// any pack the factory ships runs it. The upstream packs are read where the
/// flake's `programs` check gives their sources.
#[test]
fn no_order_of_any_shipped_pack_runs_the_upgrade() {
    /// Every `.toml` file beneath a directory named `orders` under `dir`.
    fn orders(dir: &Path, within: bool, found: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let entry = entry.unwrap();
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                let named = entry.file_name() == "orders";
                orders(&path, within || named, found);
            } else if within
                && path
                    .extension()
                    .is_some_and(|extension| extension == "toml")
            {
                found.push(path);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    orders(&root.join("orders"), true, &mut found);
    assert!(
        !found.is_empty(),
        "the pack has orders, so the walk is wrong"
    );
    orders(&root.join("methodologies/superpowers"), false, &mut found);
    for (variable, packs) in [
        ("GASCITY_PACKS_SRC", ["gascity", "superpowers"]),
        (
            "GASCITY_SRC",
            ["internal/bootstrap/packs/core", "examples/bd"],
        ),
    ] {
        let Some(source) = std::env::var_os(variable) else {
            eprintln!("factory-definition: {variable} is unset; its packs' orders are not read");
            continue;
        };
        for pack in packs {
            let pack = Path::new(&source).join(pack);
            assert!(pack.is_dir(), "{} is missing", pack.display());
            orders(&pack, false, &mut found);
        }
    }
    let upgrade = regex::Regex::new(r"\bupgrade\b").unwrap();
    for path in found {
        let data: Table = fs::read_to_string(&path).unwrap().parse().unwrap();
        let exec = data
            .get("order")
            .and_then(|order| order.get("exec"))
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        assert!(
            !upgrade.is_match(exec),
            "{} runs the upgrade: {exec}",
            path.display()
        );
    }
}

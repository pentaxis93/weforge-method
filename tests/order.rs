//! The city's orders run installed programs by name, and those that act run
//! as written, the bridge's beside its own tests.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use support::Harness;
use toml::Table;

fn order(name: &str) -> Table {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("orders/{name}.toml"));
    let data: Table = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("orders/{name}.toml: {e}"))
        .parse()
        .unwrap();
    data["order"].as_table().unwrap().clone()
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
    assert_eq!(order["scope"].as_str(), Some("city"));
    assert_eq!(order["no_work_gate"].as_bool(), Some(true));
    assert_eq!(order["tz"].as_str(), Some("UTC"));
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

//! The bridge, exercised against the test double in bridge mode: no live store or forge is used.
mod support;

use std::collections::HashMap;
use std::fs;
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::{Harness, Supervisor};
use weforge_method::bridge::fnv1a;

const PUSH: &str = "CALL DOLT_PUSH('origin', 'main')";
/// The bridge's clock for a run, and the two runs after it.
const FIRST: &str = "2026-11-07T10:00:00Z";
const SECOND: &str = "2026-11-07T10:10:00Z";
const THIRD: &str = "2026-11-07T10:20:00Z";
const FOURTH: &str = "2026-11-07T10:30:00Z";
const COMMIT: [&str; 4] = ["dolt", "commit", "-m", "Commit gc's configuration"];

struct Bridge {
    harness: Harness,
    base: PathBuf,
    city: PathBuf,
    rig1: PathBuf,
    rig2: PathBuf,
    hubs: PathBuf,
    outcome: PathBuf,
    env: HashMap<String, String>,
    /// The supervisor's API, which says the city is ready unless a test says
    /// it is starting.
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
    call["args"]
        .as_array()
        .expect("args")
        .iter()
        .map(|arg| arg.as_str().expect("an argument"))
        .collect()
}

fn write_json(path: &Path, value: Value) {
    fs::write(path, value.to_string()).expect("write json");
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("read json")).expect("json")
}

#[test]
fn a_city_not_yet_ready_ends_skipped() {
    let b = Bridge::new();
    b.supervisor.starting();
    let ran = b.run_bridge(&[], json!({}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    let declared = read_json(&b.outcome);
    assert_eq!(declared["outcome"], "skipped", "{declared}");
    assert!(
        declared["reason"]
            .as_str()
            .is_some_and(|why| !why.is_empty())
    );
    assert_eq!(declared["scopes"], json!([]));
    // Only the readiness question was asked: no gc, bd, git or forge call.
    assert_eq!(b.harness.calls(), Vec::<Value>::new());
    assert_eq!(b.supervisor.asked(), vec![Supervisor::health("weforge")]);
}

#[test]
fn no_answer_is_not_a_city_starting() {
    let b = Bridge::new();
    b.supervisor.gone();
    let ran = b.ok(&[]);
    // gc made the outcome file empty, and a run that skips nothing leaves it so.
    assert_eq!(
        fs::read_to_string(&b.outcome).unwrap(),
        "",
        "{}",
        ran.report()
    );
    assert!(!b.harness.calls().is_empty(), "the run went on");
}

#[test]
fn a_second_run_skips_every_hub_while_the_lock_is_held() {
    let b = Bridge::new();
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(b.base.join("bridge.lock"))
        .expect("open the stable lock beside the hubs directory");
    // SAFETY: lock owns a live descriptor, and flock only changes its lock.
    assert_eq!(
        unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0,
        "hold the bridge lock"
    );

    let ran = b.ok(&[]);
    assert!(
        b.calls(None, None).is_empty(),
        "a competing bridge run must skip scope discovery and every hub: {}",
        ran.report()
    );
    let report = ran.report();
    assert_eq!(report.lines().count(), 1, "{report}");
    assert!(report.contains("another run") && report.contains("lock"));
    assert_eq!(
        fs::read_to_string(&b.outcome).unwrap(),
        "",
        "a skipped run declares no scope outcome"
    );

    drop(lock);
    b.ok(&[]);
    assert!(b.has("bd", &b.city, &["sql", PUSH]));
}

#[test]
fn hub_maintenance_settings_are_written_once_before_any_push() {
    let b = Bridge::new();
    // Include a newly created hub and its seed push.
    b.set_remote(&b.rig1, "", None);
    b.ok(&[]);
    let first = b.calls(None, None);
    for root in [&b.city, &b.rig1, &b.rig2] {
        let hub = b.hubs.join(format!("{}.git", Bridge::name(root)));
        let hub = hub.display().to_string();
        let push = first
            .iter()
            .position(|call| {
                (call["cwd"] == root.display().to_string() && args_of(call) == ["sql", PUSH])
                    || args_of(call) == ["push", "-q", &hub, "main"]
            })
            .expect("a push to this hub");
        for (key, value) in [
            ("gc.auto", "0"),
            ("maintenance.auto", "false"),
            ("receive.autoGc", "false"),
        ] {
            let configured = first
                .iter()
                .position(|call| args_of(call) == ["-C", &hub, "config", "--local", key, value])
                .expect("hub maintenance setting");
            assert!(
                configured < push,
                "{key} must precede even the first seed push"
            );
        }
    }
    b.ok(&[]);
    let writes = b
        .calls(Some("git"), None)
        .iter()
        .filter(|call| {
            let args = args_of(call);
            args.len() == 6 && args[2..4] == ["config", "--local"] && args[4] != "--get"
        })
        .count();
    assert_eq!(
        writes, 9,
        "three settings per hub, unchanged on the next run"
    );
}

#[test]
fn hub_gc_follows_fetch_only_when_objects_need_it() {
    for (loose, packs, needs_gc) in [(0, 0, false), (0, 1, false), (1, 1, true), (0, 2, true)] {
        let b = Bridge::new();
        b.set_state(&b.city, "loose", json!(loose));
        b.set_state(&b.city, "packs", json!(packs));
        b.ok(&[]);
        let hub = b.hubs.join("weforge.git").display().to_string();
        let root = b.city.display().to_string();
        let args: Vec<Vec<String>> = b
            .calls(None, Some(&b.city))
            .iter()
            .map(|call| args_of(call).into_iter().map(str::to_string).collect())
            .collect();
        let push = position(&args, &["sql", PUSH]);
        let fetch = position(
            &args,
            &[
                "-C",
                &root,
                "fetch",
                &format!("file://{hub}"),
                "+refs/dolt/data:refs/dolt/data",
            ],
        );
        let count = position(&args, &["-C", &hub, "count-objects", "-v"]);
        let check = position(&args, &["-C", &hub, "cat-file", "-e", "refs/dolt/data"]);
        assert!(push < fetch && fetch < count && count < check);
        let gc = args
            .iter()
            .position(|args| args == &["-C", &hub, "gc", "--quiet"]);
        assert_eq!(gc.is_some(), needs_gc, "loose={loose}, packs={packs}");
        if let Some(gc) = gc {
            assert!(count < gc && gc < check);
        }
    }
}

#[test]
fn every_hub_dolt_and_branch_ref_is_checked() {
    let b = Bridge::new();
    b.set_state(
        &b.city,
        "hub_branches",
        json!(["refs/heads/main", "refs/heads/nested/branch"]),
    );
    b.ok(&[]);
    let hub = b.hubs.join("weforge.git").display().to_string();
    for name in [
        "refs/dolt/data",
        "refs/heads/main",
        "refs/heads/nested/branch",
    ] {
        assert!(
            b.has("git", &b.city, &["-C", &hub, "cat-file", "-e", name]),
            "unchecked {name}"
        );
    }
}

#[test]
fn a_missing_branch_object_fails_its_scope_and_reaches_the_existing_failure_mail() {
    let b = Bridge::new();
    let name = "refs/heads/nested/broken";
    b.set_state(&b.city, "hub_branches", json!(["refs/heads/main", name]));
    b.set_state(&b.city, "missing_ref", json!(name));
    for now in [FIRST, SECOND, THIRD] {
        b.run_bridge(&[], json!({}), &[("WEFORGE_NOW", now)]);
        let failures = b.declared_scopes();
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].0, "weforge");
        assert!(
            failures[0]
                .1
                .contains(&b.hubs.join("weforge.git").display().to_string())
        );
        assert!(failures[0].1.contains(name));
        assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
    }
    let mails: Vec<Value> = b
        .calls(Some("gc"), None)
        .into_iter()
        .filter(|call| args_of(call).contains(&"mail"))
        .collect();
    assert_eq!(mails.len(), 1, "the existing third-run failure mail");
    assert!(args_of(&mails[0]).join(" ").contains(name));
}

#[test]
fn a_real_hub_missing_its_dolt_object_names_the_hub_and_ref_even_when_push_or_fetch_fails() {
    for push_status in [0, 1] {
        let b = Bridge::new();
        // Only git is real; gc and bd remain deterministic command doubles.
        fs::remove_file(b.harness.bin.join("git")).unwrap();
        let git = |root: &Path, args: &[&str]| {
            let output = Command::new("git")
                .args(args)
                .current_dir(root)
                .env_clear()
                .envs(&b.env)
                .output()
                .expect("real git");
            assert!(
                output.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        let hub = b.hubs.join("weforge.git");
        let hub_text = hub.display().to_string();
        git(&b.base, &["init", "-q", "--bare", "-b", "main", &hub_text]);
        git(&b.city, &["init", "-q", "-b", "main"]);
        git(
            &b.city,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.test",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "seed",
            ],
        );
        git(&b.city, &["push", "-q", &hub_text, "main"]);
        fs::create_dir_all(hub.join("refs/dolt")).unwrap();
        let missing = "1234567890123456789012345678901234567890\n";
        fs::write(hub.join("refs/dolt/data"), missing).unwrap();

        let city = b.city.display().to_string();
        let remote = b.own_hub(&b.city);
        let mut answers = serde_json::Map::new();
        for (tool, args, answer) in [
            (
                "gc",
                vec!["--city", &city, "rig", "list", "--json"],
                json!({"stdout":"{\"rigs\":[]}"}),
            ),
            ("bd", COMMIT.to_vec(), json!({})),
            (
                "bd",
                vec!["config", "get", "sync.remote"],
                json!({"stdout":remote}),
            ),
            (
                "bd",
                vec![
                    "sql",
                    "--json",
                    "SELECT url FROM dolt_remotes WHERE name = 'origin'",
                ],
                json!({"stdout":json!([{"url":remote}]).to_string()}),
            ),
            (
                "bd",
                vec!["sql", PUSH],
                json!({"code":push_status, "stderr":if push_status == 0 { "" } else { "injected push failure" }}),
            ),
        ] {
            answers.insert(
                serde_json::to_string(&(tool, args)).unwrap(),
                json!([answer]),
            );
        }
        let fixture = b.base.join("answers.json");
        write_json(&fixture, Value::Object(answers));
        let ran = b.run_bridge(
            &[],
            json!({}),
            &[("STUB_FIXTURE", fixture.to_str().unwrap())],
        );
        assert_eq!(ran.status, 0, "{}", ran.report());
        let failures = b.declared_scopes();
        assert_eq!(failures.len(), 1, "{}", ran.report());
        assert!(failures[0].1.contains(&hub_text), "{:?}", failures);
        assert!(failures[0].1.contains("refs/dolt/data"), "{:?}", failures);
        assert_eq!(
            fs::read_to_string(hub.join("refs/dolt/data")).unwrap(),
            missing,
            "no repair"
        );
    }
}

#[test]
fn a_real_hub_missing_its_dolt_object_during_seed_names_the_hub_and_ref() {
    let b = Bridge::new();
    // Exercise the seed push against real Git, with only bd and gc doubled.
    fs::remove_file(b.harness.bin.join("git")).unwrap();
    fs::create_dir_all(&b.hubs).unwrap();
    let hub = b.hubs.join("rig1.git");
    let hub_text = hub.display().to_string();
    let initialized = Command::new("git")
        .args(["init", "-q", "--bare", "-b", "main", &hub_text])
        .env_clear()
        .envs(&b.env)
        .output()
        .expect("real git");
    assert!(initialized.status.success());
    fs::create_dir_all(hub.join("refs/dolt")).unwrap();
    let missing = "1234567890123456789012345678901234567890\n";
    fs::write(hub.join("refs/dolt/data"), missing).unwrap();

    let city = b.city.display().to_string();
    let city_hub = b.own_hub(&b.city);
    let mut answers = serde_json::Map::new();
    // The city, asked first, declares its hub; rig1 declares none.
    for (tool, args, replies) in [
        (
            "gc",
            vec!["--city", &city, "rig", "list", "--json"],
            vec![
                json!({"stdout":json!({"rigs":[{"name":"rig1","path":b.rig1,"hq":false}]}).to_string()}),
            ],
        ),
        ("bd", COMMIT.to_vec(), vec![json!({})]),
        (
            "bd",
            vec!["config", "get", "sync.remote"],
            vec![json!({"stdout":city_hub}), json!({"stdout":""})],
        ),
        (
            "bd",
            vec![
                "sql",
                "--json",
                "SELECT url FROM dolt_remotes WHERE name = 'origin'",
            ],
            vec![
                json!({"stdout":json!([{"url":city_hub}]).to_string()}),
                json!({"stdout":"[]"}),
            ],
        ),
    ] {
        answers.insert(
            serde_json::to_string(&(tool, args)).unwrap(),
            json!(replies),
        );
    }
    let fixture = b.base.join("answers.json");
    write_json(&fixture, Value::Object(answers));
    let ran = b.run_bridge(
        &[],
        json!({}),
        &[("STUB_FIXTURE", fixture.to_str().unwrap())],
    );
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(ran.stdout.contains("git push -q"), "{}", ran.report());
    let failures = b.declared_scopes();
    let (_, reason) = failures.iter().find(|(name, _)| name == "rig1").unwrap();
    assert!(reason.contains(&hub_text), "{reason}");
    assert!(reason.contains("refs/dolt/data"), "{reason}");
    let error = b.error_of(&b.rig1).expect("retained seed failure");
    assert_eq!(error["text"], *reason);
    assert_eq!(
        fs::read_to_string(hub.join("refs/dolt/data")).unwrap(),
        missing,
        "no repair"
    );
    assert!(!hub.join("refs/heads/main").exists(), "seed push failed");
}

#[test]
fn a_real_hub_missing_main_during_setup_names_the_hub_and_ref() {
    let b = Bridge::new();
    // Git is real; bd and gc use canned answers without a live store or forge.
    fs::remove_file(b.harness.bin.join("git")).unwrap();
    let git = |root: &Path, args: &[&str]| {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .env_clear()
            .envs(&b.env)
            .output()
            .expect("real git");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    };
    fs::create_dir_all(&b.hubs).unwrap();
    let hub = b.hubs.join("rig1.git");
    let hub_text = hub.display().to_string();
    git(&b.base, &["init", "-q", "--bare", "-b", "main", &hub_text]);
    let missing = "1234567890123456789012345678901234567890\n";
    fs::write(hub.join("refs/heads/main"), missing).unwrap();
    // Keep the Dolt ref healthy so diagnosis must identify the broken main.
    let object = git(&b.base, &["-C", &hub_text, "hash-object", "-w", "--stdin"]);
    fs::create_dir_all(hub.join("refs/dolt")).unwrap();
    fs::write(hub.join("refs/dolt/data"), object).unwrap();

    // A healthy scope after rig1 must finish despite rig1's failed setup.
    git(&b.rig2, &["init", "-q", "-b", "main"]);
    git(
        &b.rig2,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.test",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "seed",
        ],
    );
    let healthy_hub = b.hubs.join("rig2.git").display().to_string();
    git(
        &b.base,
        &[
            "clone",
            "-q",
            "--bare",
            b.rig2.to_str().unwrap(),
            &healthy_hub,
        ],
    );
    git(
        &b.base,
        &[
            "-C",
            &healthy_hub,
            "update-ref",
            "refs/dolt/data",
            "refs/heads/main",
        ],
    );
    let remote = b.own_hub(&b.rig2);
    let city_hub = b.own_hub(&b.city);
    let city = b.city.display().to_string();
    let mut answers = serde_json::Map::new();
    for (tool, args, replies) in [
        (
            "gc",
            vec!["--city", &city, "rig", "list", "--json"],
            vec![json!({"stdout":json!({"rigs":[
                {"name":"rig1","path":b.rig1,"hq":false},
                {"name":"rig2","path":b.rig2,"hq":false},
            ]}).to_string()})],
        ),
        ("bd", COMMIT.to_vec(), vec![json!({}); 2]),
        (
            "bd",
            vec!["config", "get", "sync.remote"],
            vec![
                json!({"stdout":city_hub}),
                json!({"stdout":""}),
                json!({"stdout":remote}),
                json!({"stdout":remote}),
            ],
        ),
        (
            "bd",
            vec![
                "sql",
                "--json",
                "SELECT url FROM dolt_remotes WHERE name = 'origin'",
            ],
            vec![
                json!({"stdout":json!([{"url":city_hub}]).to_string()}),
                json!({"stdout":"[]"}),
                json!({"stdout":json!([{"url":remote}]).to_string()}),
                json!({"stdout":json!([{"url":remote}]).to_string()}),
            ],
        ),
        ("bd", vec!["sql", PUSH], vec![json!({})]),
    ] {
        answers.insert(
            serde_json::to_string(&(tool, args)).unwrap(),
            json!(replies),
        );
    }
    let fixture = b.base.join("answers.json");
    write_json(&fixture, Value::Object(answers));
    let ran = b.run_bridge(
        &[],
        json!({}),
        &[("STUB_FIXTURE", fixture.to_str().unwrap())],
    );
    assert_eq!(ran.status, 0, "{}", ran.report());
    let failures = b.declared_scopes();
    let (_, reason) = failures.iter().find(|(name, _)| name == "rig1").unwrap();
    assert_eq!(
        reason,
        &format!("bridge: hub {hub_text}: ref refs/heads/main does not resolve to an object")
    );
    let error = b.error_of(&b.rig1).expect("retained setup failure");
    assert_eq!(error["text"], *reason);
    assert_eq!(
        fs::read_to_string(hub.join("refs/heads/main")).unwrap(),
        missing,
        "no repair"
    );
    assert!(
        !failures.iter().any(|(name, _)| name == "rig2"),
        "{}",
        ran.report()
    );
    assert_eq!(
        git(&b.rig2, &["rev-parse", "refs/dolt/data"]),
        git(
            &b.base,
            &["-C", &healthy_hub, "rev-parse", "refs/heads/main"]
        ),
        "healthy scope fetched its hub after the failed setup"
    );
    assert!(b.error_of(&b.rig2).is_none());
}

#[test]
fn an_unrelated_main_probe_failure_keeps_its_command_error() {
    let b = Bridge::new();
    b.set_remote(&b.rig1, "", None);
    let hub = b.hubs.join("rig1.git").display().to_string();
    let probe = format!("-C {hub} show-ref --verify --quiet refs/heads/main");
    let ran = b.run_bridge(&[], json!({"rig1": {probe: 128}}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    let failures = b.declared_scopes();
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].0, "rig1");
    assert_eq!(failures[0].1, "git exited 128: injected failure");
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
}

#[test]
fn a_syncs_output_survives_the_bridge_being_killed() {
    let b = Bridge::new();
    let city = b.city.display().to_string();
    let remote = b.own_hub(&b.city);
    let fixture = b.base.join("answers.json");
    let stdout = b.base.join("stdout");
    let stderr = b.base.join("stderr");
    // No newline: forwarding must not wait for a complete line either.
    let out_marker = "sync has started https://forge.example/x.git";
    let err_marker = "sync warning before sleep";
    // Longer than the runner's read buffer: userinfo spans multiple chunks.
    let child_stdout = format!(
        "sync has started https://user:{}@forge.example/x.git",
        "secret".repeat(2000)
    );
    let push_key = serde_json::to_string(&("bd", ["sql", PUSH])).unwrap();
    let mut answers = serde_json::Map::new();
    for (tool, args, answer) in [
        (
            "gc",
            vec!["--city", &city, "rig", "list", "--json"],
            json!({"stdout": "{\"rigs\":[]}"}),
        ),
        ("bd", COMMIT.to_vec(), json!({})),
        (
            "bd",
            vec!["config", "get", "sync.remote"],
            json!({"stdout": remote}),
        ),
        (
            "bd",
            vec![
                "sql",
                "--json",
                "SELECT url FROM dolt_remotes WHERE name = 'origin'",
            ],
            json!({"stdout": json!([{"url": remote}]).to_string()}),
        ),
        (
            "bd",
            vec!["sql", PUSH],
            json!({"stdout": child_stdout, "stderr": err_marker, "sleep_after_secs": 60}),
        ),
    ] {
        answers.insert(
            serde_json::to_string(&(tool, args)).unwrap(),
            json!([answer]),
        );
    }
    let hub = b.hubs.join("weforge.git").display().to_string();
    for (key, value) in [
        ("gc.auto", "0"),
        ("maintenance.auto", "false"),
        ("receive.autoGc", "false"),
    ] {
        answers.insert(
            serde_json::to_string(&("git", ["-C", &hub, "config", "--local", "--get", key]))
                .unwrap(),
            json!([{"stdout":value}]),
        );
    }
    write_json(&fixture, Value::Object(answers));

    // Reap the bridge and kill its sleeping descendants even if the test panics.
    struct Running(Child);
    impl Drop for Running {
        fn drop(&mut self) {
            let group = i32::try_from(self.0.id()).expect("process group");
            // SAFETY: the bridge was spawned in its own process group below.
            unsafe { libc::kill(-group, libc::SIGKILL) };
            let _ = self.0.wait();
        }
    }
    let mut env = b.env.clone();
    env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
    let mut running = Running(
        Command::new(env!("CARGO_BIN_EXE_weforge-bridge"))
            .args(["--city", &city, "--hubs", &b.hubs.display().to_string()])
            .current_dir(&b.base)
            .env_clear()
            .envs(env)
            .process_group(0)
            .stdout(fs::File::create(&stdout).unwrap())
            .stderr(fs::File::create(&stderr).unwrap())
            .spawn()
            .expect("spawn the bridge"),
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        let out = fs::read_to_string(&stdout).unwrap();
        let err = fs::read_to_string(&stderr).unwrap();
        if out.contains(out_marker) && err.contains(err_marker) {
            break;
        }
        if running.0.try_wait().unwrap().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let still_running = running.0.try_wait().unwrap().is_none();
    let calls_before = b.calls(None, None).len();
    let skipped = b.ok(&[]);
    assert_eq!(
        b.calls(None, None).len(),
        calls_before,
        "the running bridge must exclude a competing run: {}",
        skipped.report()
    );
    running
        .0
        .kill()
        .expect("kill the bridge while its child sleeps");
    running.0.wait().expect("reap the bridge");
    // Its sleeping child is still alive: only the bridge must own the lock.
    let restarted = b.ok(&[]);
    assert!(restarted.stdout.contains(PUSH), "{}", restarted.report());
    drop(running);
    assert!(
        still_running,
        "bridge exited before it could be interrupted"
    );
    assert_eq!(read_json(&fixture)[&push_key], json!([]), "sync started");
    let out = fs::read_to_string(stdout).unwrap();
    let err = fs::read_to_string(stderr).unwrap();
    assert!(
        !out.contains("secret"),
        "streamed stdout exposed URL userinfo"
    );
    assert!(
        out.contains(out_marker) && err.contains(err_marker),
        "child output was lost when the bridge was killed: stdout={out:?}, stderr={err:?}"
    );
}

impl Bridge {
    fn new() -> Bridge {
        let harness = Harness::new();
        for name in ["bd", "gc", "git", "forge", "weforge-forge"] {
            harness.link(name);
        }
        let base = fs::canonicalize(harness.root.path()).expect("base");
        let city = base.join("weforge");
        let rig1 = base.join("rig1");
        let rig2 = base.join("rig2");
        let hubs = base.join("hubs");
        let outcome = base.join("order-outcome.json");
        let mut env = harness.env();
        env.insert("HOME".into(), base.display().to_string());
        env.insert("WEFORGE_NOW".into(), FIRST.into());
        env.insert(
            "GC_ORDER_OUTCOME_FILE".into(),
            outcome.display().to_string(),
        );
        env.insert("GC_CITY".into(), city.display().to_string());
        let supervisor = Supervisor::new(&base);
        env.insert("GC_HOME".into(), supervisor.home.display().to_string());
        env.insert("STUB_LOG".into(), harness.log.display().to_string());
        env.insert(
            "WEFORGE_FORGE_CMD".into(),
            harness.bin.join("forge").display().to_string(),
        );
        env.insert(
            "BEADS_DIR".into(),
            "/must/never/use/the/inherited/store".into(),
        );
        env.insert(
            "STUB_RIGS".into(),
            json!({"rigs": [
                {"name": "rig1", "path": rig1, "prefix": "r1", "hq": false},
                {"name": "hq-alias", "path": city, "prefix": "wf", "hq": true},
                {"name": "rig2", "path": rig2, "prefix": "r2", "hq": false},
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
            // A scope's git directory is where its record lives; with it in
            // place no run asks git for it.
            fs::create_dir_all(root.join(".git")).expect("git directory");
            bridge.set_mode(root, "proxied-server");
            bridge.set_remote(root, &bridge.own_hub(root), None);
        }
        bridge
    }

    fn name(root: &Path) -> String {
        root.file_name().unwrap().to_string_lossy().into_owned()
    }

    fn own_hub(&self, root: &Path) -> String {
        format!(
            "git+file://{}",
            self.hubs
                .join(format!("{}.git", Self::name(root)))
                .display()
        )
    }

    /// The hub the bridge makes for a city that declares none, and what the
    /// city's `sync.remote` then holds.
    fn made_hub(&self) -> (PathBuf, String) {
        let path = self.city.display().to_string();
        let hub = self.hubs.join(format!("weforge-city-{}.git", fnv1a(&path)));
        let remote = format!("git+file://{}", hub.display());
        (hub, remote)
    }

    fn set_mode(&self, root: &Path, mode: &str) {
        write_json(
            &root.join(".beads/metadata.json"),
            json!({ "dolt_mode": mode }),
        );
    }

    fn set_remote(&self, root: &Path, remote: &str, origin: Option<&str>) {
        write_json(
            &root.join(".beads/stub.json"),
            json!({"sync.remote": remote, "origin": origin.unwrap_or(remote)}),
        );
    }

    fn state(&self, root: &Path) -> Value {
        read_json(&root.join(".beads/stub.json"))
    }

    fn bridge(&self, args: &[&str], failures: Value, extra: &[(&str, &str)]) -> Ran {
        let mut env = self.env.clone();
        env.insert("STUB_FAILURES".into(), failures.to_string());
        for (key, value) in extra {
            env.insert((*key).into(), (*value).into());
        }
        self.launch(args, &env)
    }

    fn launch(&self, args: &[&str], env: &HashMap<String, String>) -> Ran {
        // gc creates the outcome file empty before each run.
        if let Some(file) = env.get("GC_ORDER_OUTCOME_FILE") {
            fs::write(file, "").expect("empty outcome file");
        }
        let output: Output = Command::new(env!("CARGO_BIN_EXE_weforge-bridge"))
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

    fn run_bridge(&self, args: &[&str], failures: Value, extra: &[(&str, &str)]) -> Ran {
        let city = self.city.display().to_string();
        let hubs = self.hubs.display().to_string();
        let mut all = vec!["--city", &city, "--hubs", &hubs];
        all.extend_from_slice(args);
        self.bridge(&all, failures, extra)
    }

    fn ok(&self, args: &[&str]) -> Ran {
        let ran = self.run_bridge(args, json!({}), &[]);
        assert_eq!(ran.status, 0, "{}", ran.report());
        ran
    }

    fn calls(&self, program: Option<&str>, root: Option<&Path>) -> Vec<Value> {
        self.harness
            .calls()
            .into_iter()
            .filter(|call| program.is_none_or(|p| call["program"] == p))
            .filter(|call| root.is_none_or(|r| call["cwd"] == r.display().to_string().as_str()))
            .collect()
    }

    fn has(&self, program: &str, root: &Path, args: &[&str]) -> bool {
        self.calls(Some(program), Some(root))
            .iter()
            .any(|call| args_of(call) == args)
    }

    fn all_args(&self, program: &str, root: &Path) -> Vec<Vec<String>> {
        self.calls(Some(program), Some(root))
            .iter()
            .map(|call| args_of(call).iter().map(|a| a.to_string()).collect())
            .collect()
    }

    fn forge_args(&self) -> Vec<Vec<String>> {
        self.calls(Some("forge"), None)
            .iter()
            .map(|call| args_of(call).iter().map(|a| a.to_string()).collect())
            .collect()
    }

    fn forge_push(&self, root: &Path) -> Vec<String> {
        [
            "--repo",
            &root.display().to_string(),
            "push-ref",
            "refs/dolt/data",
        ]
        .map(String::from)
        .to_vec()
    }
}

/// The test double's defaults for a scope's last Dolt push and fetched hub head.
const DOLT_HEAD: &str = "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0";
const HUB_HEAD: &str = "1111111111111111111111111111111111111111";
const CHAIN_ROOT: &str = "2222222222222222222222222222222222222222";
/// What a record says the bridge last published.
const OLD: &str = "3333333333333333333333333333333333333333";
const DOLD: &str = "b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1";
/// A commit the bridge never published.
const OTHER: &str = "4444444444444444444444444444444444444444";

fn refused(reason: &str) -> Value {
    json!({"code": 3, "stdout": json!({"refused": reason}).to_string()})
}

impl Bridge {
    fn set_state(&self, root: &Path, key: &str, value: Value) {
        let mut state = self.state(root);
        state[key] = value;
        write_json(&root.join(".beads/stub.json"), state);
    }

    fn record_file(root: &Path) -> PathBuf {
        root.join(".git/weforge/bridge.json")
    }

    fn write_record(&self, root: &Path, commit: &str, dolt: &str) {
        let file = Self::record_file(root);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        write_json(
            &file,
            json!({"ref": "refs/dolt/data", "commit": commit, "dolt": dolt}),
        );
    }

    fn record(&self, root: &Path) -> Option<Value> {
        let file = Self::record_file(root);
        file.exists().then(|| read_json(&file))
    }

    /// The city's settings file holds `text`.
    fn settings(&self, text: &str) {
        fs::write(self.city.join("weforge.toml"), text).expect("weforge.toml");
    }

    /// The city's line names `weforge` for publishing.
    fn pushing(&self) -> &Self {
        self.settings("[autonomy]\npublish_stores = [\"weforge\"]\n");
        self
    }

    /// Run the bridge with the forge answering as `forge` scripts it.
    fn with_forge(&self, args: &[&str], forge: Value) -> Ran {
        self.run_bridge(args, json!({}), &[("STUB_FORGE", &forge.to_string())])
    }

    /// Every mail the bridge sent; each is to the Mayor, with `--notify`, from
    /// `controller`, never to `human`.
    fn mails(&self) -> Vec<Value> {
        let mails: Vec<Value> = self
            .calls(Some("gc"), None)
            .into_iter()
            .filter(|call| args_of(call).get(2) == Some(&"mail"))
            .collect();
        for mail in &mails {
            let args = args_of(mail);
            let city = self.city.display().to_string();
            assert_eq!(args[..2], ["--city", city.as_str()]);
            assert_eq!(
                args[3..8],
                ["send", "mayor", "--notify", "--from", "controller"],
                "{args:?}"
            );
            assert_eq!(args[8], "-s", "{args:?}");
            assert!(!args.contains(&"human"), "{args:?}");
        }
        mails
    }

    /// What the run declared to gc, or `None` while the file is as gc made it.
    fn declared(&self) -> Option<Value> {
        let text = fs::read_to_string(&self.outcome).expect("the outcome file");
        (!text.is_empty()).then(|| serde_json::from_str(&text).expect("a declaration"))
    }

    /// The scopes a run declared failed, with their reasons, in order.
    fn declared_scopes(&self) -> Vec<(String, String)> {
        let declared = self.declared().expect("a declaration");
        declared["scopes"]
            .as_array()
            .expect("scopes")
            .iter()
            .map(|scope| {
                (
                    scope["scope"].as_str().expect("scope").to_string(),
                    scope["reason"].as_str().expect("reason").to_string(),
                )
            })
            .collect()
    }

    /// Run the bridge pushing `weforge`, at `now`, with the forge failing as `error` says.
    fn run_at(&self, now: &str, forge: Value, extra: &[(&str, &str)]) -> Ran {
        let forge = forge.to_string();
        let mut env = vec![("STUB_FORGE", forge.as_str()), ("WEFORGE_NOW", now)];
        env.extend_from_slice(extra);
        self.pushing().run_bridge(&[], json!({}), &env)
    }

    /// The `error` object a scope's record holds.
    fn error_of(&self, root: &Path) -> Option<Value> {
        self.record(root)
            .and_then(|record| record.get("error").cloned())
    }
}

/// A forge that fails the city's push with `message`, as a forge error and not a refusal.
fn forge_error(message: &str) -> Value {
    let error = json!({"code": 1, "stdout": json!({"error": message}).to_string()});
    json!({"weforge": {"plain": error}})
}

fn is_fingerprint(text: &str) -> bool {
    text.len() == 16 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn dedup_of(mail: &Value) -> String {
    let args = args_of(mail);
    let at = args.iter().position(|a| *a == "--dedup").expect("--dedup");
    args[at + 1].to_string()
}

fn position(args: &[Vec<String>], wanted: &[&str]) -> usize {
    args.iter()
        .position(|a| a == wanted)
        .unwrap_or_else(|| panic!("{wanted:?} not in {args:?}"))
}

#[test]
fn publishes_the_city_then_each_rig_in_order() {
    // Catches a duplicate HQ, wrong iteration order, inherited store, or a changed push order.
    let b = Bridge::new();
    b.ok(&[]);
    let syncs: Vec<String> = b
        .calls(Some("bd"), None)
        .iter()
        .filter(|call| args_of(call) == ["sql", PUSH])
        .map(|call| call["cwd"].as_str().unwrap().to_string())
        .collect();
    let expected: Vec<String> = [&b.city, &b.rig1, &b.rig2]
        .iter()
        .map(|p| p.display().to_string())
        .collect();
    assert_eq!(syncs, expected);
    for root in [&b.city, &b.rig1, &b.rig2] {
        let calls = b.calls(Some("bd"), Some(root));
        let beads = root.join(".beads").display().to_string();
        assert!(calls.iter().all(|call| call["beads"] == beads.as_str()));
        let args = b.all_args("bd", root);
        assert!(position(&args, &COMMIT) < position(&args, &["sql", PUSH]));
        let git = b.calls(Some("git"), Some(root));
        let hub = b.hubs.join(format!("{}.git", Bridge::name(root)));
        assert_eq!(
            args_of(
                git.iter()
                    .find(|call| args_of(call).contains(&"fetch"))
                    .expect("root fetch")
            ),
            [
                "-C",
                &root.display().to_string(),
                "fetch",
                &format!("file://{}", hub.display()),
                "+refs/dolt/data:refs/dolt/data"
            ]
        );
    }
    assert!(b.calls(Some("forge"), None).is_empty());
}

#[test]
fn the_bridge_touches_no_claim() {
    // Catches a bd reclaim in any scenario: gc's orphan sweep and lease recovery release claims.
    let scenarios: [(&str, Value, bool); 4] = [
        ("publish only", json!({}), false),
        ("push the city", json!({}), true),
        (
            "a failing scope",
            json!({"rig1": {format!("sql {PUSH}"): 3}}),
            false,
        ),
        (
            "a mirrored cut",
            json!({"weforge": {"plain": refused("target-moved")}}),
            true,
        ),
    ];
    for (name, scenario, pushes) in scenarios {
        let b = Bridge::new();
        if pushes {
            b.pushing();
        }
        let args: &[&str] = &[];
        b.write_record(&b.city, OLD, DOLD);
        let ran = if name == "a mirrored cut" {
            b.with_forge(args, scenario)
        } else {
            b.run_bridge(args, scenario, &[])
        };
        assert_eq!(ran.status, 0, "{name}: {}", ran.report());
        let named: Vec<Value> = b
            .calls(None, None)
            .into_iter()
            .filter(|call| args_of(call).iter().any(|arg| arg.contains("reclaim")))
            .collect();
        assert!(named.is_empty(), "{name}: {named:?}");
    }
}

#[test]
fn pushes_only_the_named_scopes() {
    // Catches a rig push in the pilot and any forced or extra forge ref.
    let b = Bridge::new();
    b.pushing().ok(&[]);
    assert_eq!(b.forge_args(), vec![b.forge_push(&b.city)]);
}

#[test]
fn a_failing_scope_does_not_stop_the_next() {
    let b = Bridge::new();
    let ran = b.run_bridge(&[], json!({"rig1": {format!("sql {PUSH}"): 1}}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
    assert!(
        b.all_args("git", &b.rig1)
            .iter()
            .all(|args| !args.iter().any(|arg| arg == "fetch" || arg == "push"))
    );
    assert!(ran.stderr.contains("rig1"));
    assert_eq!(
        b.declared(),
        Some(json!({
            "outcome": "partial",
            "reason": "1 of 3 scopes failed",
            "scopes": [{"scope": "rig1", "reason": "bd exited 1: injected failure"}],
        }))
    );
}

#[test]
fn declares_each_failing_hub_push_with_its_status() {
    // The statuses no longer decide the run's own: gc decodes a declaration on exit 0 only.
    let b = Bridge::new();
    let failures = json!({
        "weforge": {format!("sql {PUSH}"): 4},
        "rig1": {format!("sql {PUSH}"): 2},
    });
    let ran = b.run_bridge(&[], failures, &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
    assert_eq!(
        b.declared_scopes(),
        [
            (
                "weforge".to_string(),
                "bd exited 4: injected failure".to_string()
            ),
            (
                "rig1".to_string(),
                "bd exited 2: injected failure".to_string()
            ),
        ]
    );
}

#[test]
fn creates_a_rig_hub_when_sync_remote_is_unset() {
    let b = Bridge::new();
    b.set_remote(&b.rig1, "", Some("git+file:///repository-forge"));
    b.ok(&[]);
    let hub = b.hubs.join("rig1.git");
    assert!(hub.join("refs/heads/main").is_file());
    assert_eq!(
        fs::read_to_string(hub.join("HEAD")).unwrap(),
        "ref: refs/heads/main\n"
    );
    assert!(hub.join("refs/dolt/data").is_file());
    let set = format!("git+file://{}", hub.display());
    assert!(b.has("bd", &b.rig1, &["config", "set", "sync.remote", &set]));
}

#[test]
fn recovers_an_incomplete_hub_after_a_failed_seed_push() {
    // Catches directory-existence readiness and reseeding an established hub.
    let b = Bridge::new();
    b.set_remote(&b.rig1, "", Some("git+file:///repository-forge"));
    b.set_remote(&b.rig2, "", Some("git+file:///repository-forge"));
    let hub = b.hubs.join("rig1.git");
    let established = b.hubs.join("rig2.git");
    fs::create_dir_all(established.join("refs/heads")).unwrap();
    fs::write(established.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(established.join("refs/heads/main"), "existing-main-history").unwrap();
    fs::write(
        established.join("refs/heads/maintenance"),
        "existing-other-history",
    )
    .unwrap();
    let fail_once = hub.display().to_string();

    let first = b
        .pushing()
        .run_bridge(&[], json!({}), &[("STUB_FAIL_SEED_ONCE", &fail_once)]);
    assert_eq!(first.status, 0, "{}", first.report());
    assert!(first.stderr.contains("injected seed push failure"));
    assert_eq!(
        b.declared_scopes()
            .iter()
            .map(|(scope, _)| scope.as_str())
            .collect::<Vec<_>>(),
        ["rig1"]
    );
    assert!(hub.is_dir());
    assert!(!hub.join("refs/heads/main").exists());
    assert!(!b.has("bd", &b.rig1, &["sql", PUSH]));
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));

    fs::remove_file(&b.harness.log).unwrap();
    let second = b
        .pushing()
        .run_bridge(&[], json!({}), &[("STUB_FAIL_SEED_ONCE", &fail_once)]);
    assert_eq!(second.status, 0, "{}", second.report());
    assert_eq!(
        fs::read_to_string(hub.join("refs/heads/main")).unwrap(),
        "seed"
    );
    assert!(hub.join("refs/dolt/data").is_file());
    assert!(b.has("bd", &b.rig1, &["sql", PUSH]));
    assert_eq!(
        b.state(&b.rig1)["sync.remote"],
        format!("git+file://{}", hub.display()).as_str()
    );
    assert_eq!(
        fs::read_to_string(established.join("refs/heads/main")).unwrap(),
        "existing-main-history"
    );
    assert_eq!(
        fs::read_to_string(established.join("refs/heads/maintenance")).unwrap(),
        "existing-other-history"
    );
    assert_eq!(b.forge_args(), vec![b.forge_push(&b.city)]);
}

#[test]
fn points_a_rig_at_its_hub_before_the_first_sync() {
    // Catches config-only setup, a push to the original forge, and late rewiring.
    let b = Bridge::new();
    b.set_remote(&b.rig1, "git+file:///repository-forge", None);
    b.pushing().ok(&[]);
    let calls = b.calls(Some("bd"), Some(&b.rig1));
    let args = b.all_args("bd", &b.rig1);
    let hub = format!("git+file://{}", b.hubs.join("rig1.git").display());
    let add = format!("CALL DOLT_REMOTE('add', 'origin', '{hub}')");
    let sequence: [Vec<&str>; 5] = [
        vec!["sql", "CALL DOLT_REMOTE('remove', 'origin')"],
        vec!["sql", &add],
        COMMIT.to_vec(),
        vec!["sql", PUSH],
        vec!["config", "set", "sync.remote", &hub],
    ];
    let indexes: Vec<usize> = sequence.iter().map(|c| position(&args, c)).collect();
    assert!(indexes.windows(2).all(|pair| pair[0] <= pair[1]));
    let pushes: Vec<usize> = args
        .iter()
        .enumerate()
        .filter(|(_, a)| *a == &["sql", PUSH])
        .map(|(i, _)| i)
        .collect();
    assert_eq!(pushes.len(), 2);
    assert!(pushes[1] > *indexes.last().unwrap());
    for call in &calls {
        if args_of(call) == ["sql", PUSH] {
            assert_eq!(call["origin"], hub.as_str());
        }
    }
    assert!(b.calls(Some("forge"), Some(&b.rig1)).is_empty());
}

#[test]
fn leaves_a_set_sync_remote_alone() {
    let b = Bridge::new();
    b.ok(&[]);
    assert!(!b.calls(Some("bd"), None).iter().any(|call| {
        let args = args_of(call);
        args[..2.min(args.len())] == ["config", "set"] || args.join(" ").contains("DOLT_REMOTE")
    }));
    assert!(!b.hubs.exists());
}

#[test]
fn repoints_origin_even_when_sync_remote_already_names_the_hub() {
    let b = Bridge::new();
    let hub = format!("git+file://{}", b.hubs.join("rig1.git").display());
    b.set_remote(&b.rig1, &hub, Some("git+file:///repository-forge"));
    b.ok(&[]);
    assert_eq!(b.state(&b.rig1)["origin"], hub.as_str());
    let seen: Vec<Value> = b
        .calls(Some("bd"), Some(&b.rig1))
        .iter()
        .filter(|call| args_of(call) == ["sql", PUSH])
        .map(|call| call["origin"].clone())
        .collect();
    assert_eq!(seen, vec![json!(hub), json!(hub)]);
    assert!(b.hubs.join("rig1.git/refs/dolt/data").is_file());
}

#[test]
fn can_add_an_origin_when_the_rig_has_no_remote() {
    let b = Bridge::new();
    b.set_remote(&b.rig1, "", Some(""));
    b.ok(&[]);
    assert!(!b.has(
        "bd",
        &b.rig1,
        &["sql", "CALL DOLT_REMOTE('remove', 'origin')"]
    ));
}

#[test]
fn a_refused_forge_push_fails_the_scope_and_continues() {
    let b = Bridge::new();
    let ran = b
        .pushing()
        .with_forge(&[], json!({"weforge": {"plain": refused("target-moved")}}));
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(ran.stderr.contains("refused"));
    assert!(ran.stderr.contains("weforge"));
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
    assert_eq!(b.calls(Some("forge"), None).len(), 1);
    assert_eq!(b.mails().len(), 1);
    // The declaration gives the refusal's own reason.
    let scopes = b.declared_scopes();
    assert_eq!(scopes.len(), 1);
    assert_eq!(scopes[0].0, "weforge");
    assert!(
        scopes[0]
            .1
            .starts_with("the forge refused the push as target-moved"),
        "{}",
        scopes[0].1
    );
}

#[test]
fn records_what_the_forge_accepts() {
    // Catches a record of the hub's head before the forge took it, or one per unpushed rig.
    let b = Bridge::new();
    b.pushing().ok(&[]);
    assert_eq!(
        b.record(&b.city),
        Some(json!({"ref": "refs/dolt/data", "commit": HUB_HEAD, "dolt": DOLT_HEAD}))
    );
    assert_eq!(b.record(&b.rig1), None);
    assert_eq!(b.record(&b.rig2), None);
}

#[test]
fn mirrors_a_cut_when_the_forge_holds_the_record_and_the_history_holds_it() {
    let b = Bridge::new();
    b.write_record(&b.city, OLD, DOLD);
    let ran = b
        .pushing()
        .with_forge(&[], json!({"weforge": {"plain": refused("target-moved")}}));
    assert_eq!(ran.status, 0, "{}", ran.report());
    let mut lease = b.forge_push(&b.city);
    lease.extend(["--lease".to_string(), OLD.to_string()]);
    assert_eq!(b.forge_args(), vec![b.forge_push(&b.city), lease]);
    let asked =
        format!("SELECT COUNT(*) AS n FROM dolt_log('{DOLT_HEAD}') WHERE commit_hash = '{DOLD}'");
    assert!(b.has("bd", &b.city, &["sql", "--json", &asked]));
    assert_eq!(
        b.record(&b.city),
        Some(json!({"ref": "refs/dolt/data", "commit": HUB_HEAD, "dolt": DOLT_HEAD}))
    );
    assert!(b.mails().is_empty());
}

#[test]
fn refuses_to_mirror_without_a_record() {
    // Catches a forced replace that nothing checked, as on the first runs after a deploy.
    let b = Bridge::new();
    let ran = b
        .pushing()
        .with_forge(&[], json!({"weforge": {"plain": refused("target-moved")}}));
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert_eq!(b.forge_args(), vec![b.forge_push(&b.city)]);
    let mails = b.mails();
    assert_eq!(mails.len(), 1);
    assert_eq!(
        dedup_of(&mails[0]),
        format!("weforge-bridge:weforge:none:{CHAIN_ROOT}")
    );
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
}

#[test]
fn refuses_to_mirror_a_history_that_lacks_the_published_commit() {
    let b = Bridge::new();
    b.write_record(&b.city, OLD, DOLD);
    b.set_state(&b.city, "holds", json!(false));
    let ran = b
        .pushing()
        .with_forge(&[], json!({"weforge": {"plain": refused("target-moved")}}));
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert_eq!(b.forge_args(), vec![b.forge_push(&b.city)]);
    let mails = b.mails();
    assert_eq!(mails.len(), 1);
    assert_eq!(
        dedup_of(&mails[0]),
        format!("weforge-bridge:weforge:{OLD}:{CHAIN_ROOT}")
    );
    assert_eq!(
        b.record(&b.city),
        Some(json!({"ref": "refs/dolt/data", "commit": OLD, "dolt": DOLD}))
    );
}

#[test]
fn a_stale_lease_mails_the_commit_the_forge_holds() {
    // Catches overwriting a ref someone else wrote, or a mail that hides what they wrote.
    let b = Bridge::new();
    b.write_record(&b.city, OLD, DOLD);
    let stale =
        json!({"code": 3, "stdout": json!({"refused": "stale-lease", "held": OTHER}).to_string()});
    let ran = b.pushing().with_forge(
        &[],
        json!({"weforge": {"plain": refused("target-moved"), "lease": stale}}),
    );
    assert_eq!(ran.status, 0, "{}", ran.report());
    let mails = b.mails();
    assert_eq!(mails.len(), 1);
    assert_eq!(
        dedup_of(&mails[0]),
        format!("weforge-bridge:weforge:{OTHER}:{CHAIN_ROOT}")
    );
    assert!(args_of(&mails[0]).iter().any(|arg| arg.contains(OTHER)));
    assert_eq!(
        b.record(&b.city),
        Some(json!({"ref": "refs/dolt/data", "commit": OLD, "dolt": DOLD}))
    );
}

#[test]
fn other_refusals_are_mailed_not_mirrored() {
    let b = Bridge::new();
    b.write_record(&b.city, OLD, DOLD);
    let ran = b
        .pushing()
        .with_forge(&[], json!({"weforge": {"plain": refused("rejected")}}));
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert_eq!(b.forge_args(), vec![b.forge_push(&b.city)]);
    assert_eq!(b.mails().len(), 1);
}

#[test]
fn a_forge_error_mails_nothing_on_the_first_and_second_runs() {
    let b = Bridge::new();
    let forge = forge_error("fatal: unable to access");
    for (run, now) in [FIRST, SECOND].into_iter().enumerate() {
        let ran = b.run_at(now, forge.clone(), &[]);
        assert_eq!(ran.status, 0, "{}", ran.report());
        assert!(b.mails().is_empty(), "run {}", run + 1);
        assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
        let error = b.error_of(&b.city).expect("the scope's error");
        assert_eq!(error["runs"], run as u64 + 1);
        assert_eq!(error["mailed"], false);
    }
}

#[test]
fn a_forge_error_mails_the_mayor_once_on_the_third_run() {
    let b = Bridge::new();
    b.write_record(&b.city, OLD, DOLD);
    let forge = forge_error("fatal: unable to access");
    for now in [FIRST, SECOND, THIRD] {
        let ran = b.run_at(now, forge.clone(), &[]);
        assert_eq!(ran.status, 0, "{}", ran.report());
    }
    let mails = b.mails();
    assert_eq!(mails.len(), 1);
    let args = args_of(&mails[0]);
    let city = b.city.display().to_string();
    assert_eq!(
        args[..9],
        [
            "--city",
            city.as_str(),
            "mail",
            "send",
            "mayor",
            "--notify",
            "--from",
            "controller",
            "-s"
        ]
    );
    assert_eq!(
        args[9],
        "weforge: the bridge has failed three runs in a row"
    );
    assert_eq!(args[10], "-m");
    let key = dedup_of(&mails[0]);
    let fingerprint = key
        .strip_prefix("weforge-bridge:weforge:error:")
        .expect(&key);
    assert!(is_fingerprint(fingerprint), "{key}");
    let body = args[11];
    assert!(body.contains("fatal: unable to access"), "{body}");
    assert!(body.contains(FIRST) && body.contains(THIRD), "{body}");
    assert!(body.contains("still publishes the other scopes"), "{body}");
    // The record keeps its publication beside the error, and counts the mail.
    let record = b.record(&b.city).expect("a record");
    assert_eq!(record["commit"], OLD);
    assert_eq!(record["dolt"], DOLD);
    assert_eq!(record["ref"], "refs/dolt/data");
    let error = &record["error"];
    assert_eq!(error["fingerprint"], fingerprint);
    assert_eq!(error["runs"], 3);
    assert_eq!(error["first_at"], FIRST);
    assert_eq!(error["last_at"], THIRD);
    assert_eq!(error["mailed"], true);
    // The forge's path lies under the temporary directory, which the text does not keep.
    assert_eq!(
        error["text"],
        "<tmp> exited 1: {\"error\":\"fatal: unable to access\"}"
    );
    let mut keys: Vec<&str> = error
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "fingerprint",
            "first_at",
            "last_at",
            "mailed",
            "runs",
            "text"
        ]
    );

    let ran = b.run_at(FOURTH, forge, &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert_eq!(b.mails().len(), 1);
    let error = b.error_of(&b.city).unwrap();
    assert_eq!(error["runs"], 4);
    assert_eq!(error["mailed"], true);
}

#[test]
fn an_error_naming_two_new_temporary_paths_each_run_still_mails_on_the_third() {
    // Go's `rename <old> <new>: <err>`: catches a fingerprint that keeps the second path.
    let b = Bridge::new();
    for (now, (old, new)) in
        [FIRST, SECOND, THIRD]
            .into_iter()
            .zip([("a1", "b2"), ("c3", "d4"), ("e5", "f6")])
    {
        let forge = forge_error(&format!(
            "rename /tmp/{old} /tmp/{new}: no space left on device"
        ));
        let ran = b.run_at(now, forge, &[]);
        assert_eq!(ran.status, 0, "{}", ran.report());
    }
    assert_eq!(b.mails().len(), 1);
    let error = b.error_of(&b.city).expect("the scope's error");
    assert_eq!(error["runs"], 3);
    assert_eq!(error["mailed"], true);
}

#[test]
fn a_success_after_two_failures_clears_the_count() {
    let b = Bridge::new();
    let forge = forge_error("fatal: unable to access");
    b.run_at(FIRST, forge.clone(), &[]);
    b.run_at(SECOND, forge.clone(), &[]);
    assert_eq!(b.error_of(&b.city).unwrap()["runs"], 2);
    let ran = b.run_at(THIRD, json!({}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert_eq!(
        b.record(&b.city),
        Some(json!({"ref": "refs/dolt/data", "commit": HUB_HEAD, "dolt": DOLT_HEAD}))
    );
    assert_eq!(b.declared(), None);
    b.run_at(FOURTH, forge, &[]);
    assert_eq!(b.error_of(&b.city).unwrap()["runs"], 1);
    assert!(b.mails().is_empty());
}

#[test]
fn a_different_first_line_starts_again_at_one() {
    let b = Bridge::new();
    b.run_at(FIRST, forge_error("fatal: unable to access"), &[]);
    b.run_at(SECOND, forge_error("fatal: unable to access"), &[]);
    let before = b.error_of(&b.city).unwrap();
    assert_eq!(before["runs"], 2);
    b.run_at(THIRD, forge_error("fatal: no such repository"), &[]);
    let after = b.error_of(&b.city).unwrap();
    assert_eq!(after["runs"], 1);
    assert_ne!(after["fingerprint"], before["fingerprint"]);
    assert_eq!(after["first_at"], THIRD);
    assert!(b.mails().is_empty());
}

#[test]
fn a_hub_push_refused_on_three_runs_mails_once_too() {
    let b = Bridge::new();
    let refused_push = json!({"weforge": {format!("sql {PUSH}"): 1}});
    for now in [FIRST, SECOND, THIRD, FOURTH] {
        let ran = b.run_bridge(
            &[],
            refused_push.clone(),
            &[
                ("STUB_ERROR", "unknown push error; no common ancestor"),
                ("WEFORGE_NOW", now),
            ],
        );
        assert_eq!(ran.status, 0, "{}", ran.report());
    }
    let mails = b.mails();
    assert_eq!(mails.len(), 1);
    assert!(dedup_of(&mails[0]).starts_with("weforge-bridge:weforge:error:"));
    // This scope never published: its record holds the error alone.
    let record = b.record(&b.city).expect("a record");
    assert_eq!(
        record.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["error"]
    );
    assert_eq!(
        record["error"]["text"],
        "bd exited 1: unknown push error; no common ancestor"
    );
    assert_eq!(record["error"]["runs"], 4);
}

#[test]
fn an_unpushed_rigs_error_leaves_a_record_with_the_error_alone_until_its_next_success() {
    let b = Bridge::new();
    let failing = json!({"rig1": {format!("sql {PUSH}"): 1}});
    b.run_bridge(&[], failing, &[]);
    let record = b.record(&b.rig1).expect("a record");
    assert_eq!(
        record.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["error"]
    );
    assert_eq!(record["error"]["runs"], 1);
    assert_eq!(b.record(&b.rig2), None);
    let ran = b.run_bridge(&[], json!({}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(!Bridge::record_file(&b.rig1).exists());
    assert_eq!(b.declared(), None);
}

#[test]
fn errors_that_differ_by_a_time_a_pid_and_a_tmp_path_have_one_fingerprint() {
    let b = Bridge::new();
    let messages = [
        "2026-11-07T10:00:00Z pid 4242 failed at /tmp/gc-order-outcome-1.json: boom",
        "2026-11-08T11:22:33.5+01:00 pid 77 failed at /tmp/x/y/z: boom",
        "12:03:04 process 9 failed at /scratch/tmpdir/abc/def: boom",
    ];
    for (message, now) in messages.iter().zip([FIRST, SECOND, THIRD]) {
        let ran = b.run_bridge(
            &[],
            json!({"weforge": {format!("sql {PUSH}"): 1}}),
            &[
                ("STUB_ERROR", message),
                ("WEFORGE_NOW", now),
                ("TMPDIR", "/scratch/tmpdir"),
            ],
        );
        assert_eq!(ran.status, 0, "{}", ran.report());
    }
    let error = b.error_of(&b.city).expect("the error");
    assert_eq!(error["runs"], 3);
    assert_eq!(
        error["text"],
        "bd exited 1: <time> pid <n> failed at <tmp>: boom"
    );
    assert_eq!(b.mails().len(), 1);
}

#[test]
fn a_urls_userinfo_never_reaches_the_record_the_declaration_or_the_mail() {
    let b = Bridge::new();
    let message = "fatal: unable to access 'https://user:s3cret@forge.example/x.git/': boom";
    let mut every_run = String::new();
    for now in [FIRST, SECOND, THIRD] {
        let ran = b.run_bridge(
            &[],
            json!({"weforge": {format!("sql {PUSH}"): 1}}),
            &[("STUB_ERROR", message), ("WEFORGE_NOW", now)],
        );
        assert_eq!(ran.status, 0, "{}", ran.report());
        every_run.push_str(&ran.report());
        every_run.push_str(&fs::read_to_string(&b.outcome).unwrap());
    }
    // The forge's own output is printed too.
    let ran = b.pushing().with_forge(&[], forge_error(message));
    assert!(ran.stdout.contains("https://forge.example/x.git/"));
    every_run.push_str(&ran.report());
    let record = fs::read_to_string(Bridge::record_file(&b.city)).unwrap();
    let mails = serde_json::to_string(&b.mails()).unwrap();
    assert_eq!(b.mails().len(), 1);
    for kept in [&every_run, &record, &mails] {
        assert!(!kept.contains("s3cret"), "{kept}");
        assert!(!kept.contains("user:"), "{kept}");
        assert!(kept.contains("https://forge.example/x.git/"), "{kept}");
    }
}

#[test]
fn a_refusal_does_not_count_as_an_error() {
    // A refusal has its own mail, so it takes no part in the third-run count.
    let b = Bridge::new();
    for now in [FIRST, SECOND, THIRD] {
        let ran = b.run_at(now, json!({"weforge": {"plain": refused("rejected")}}), &[]);
        assert_eq!(ran.status, 0, "{}", ran.report());
    }
    assert_eq!(b.error_of(&b.city), None);
    assert!(
        b.mails()
            .iter()
            .all(|mail| !dedup_of(mail).contains(":error:"))
    );
}

#[test]
fn every_scope_failing_declares_skipped() {
    let b = Bridge::new();
    let failing = |name: &str| (name.to_string(), json!({format!("sql {PUSH}"): 1}));
    let failures: serde_json::Map<String, Value> = ["weforge", "rig1", "rig2"]
        .into_iter()
        .map(failing)
        .collect();
    let ran = b.run_bridge(&[], Value::Object(failures), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert_eq!(
        b.declared(),
        Some(json!({
            "outcome": "skipped",
            "reason": "every scope failed",
            "scopes": [
                {"scope": "weforge", "reason": "bd exited 1: injected failure"},
                {"scope": "rig1", "reason": "bd exited 1: injected failure"},
                {"scope": "rig2", "reason": "bd exited 1: injected failure"},
            ],
        }))
    );
}

#[test]
fn a_run_without_a_failure_leaves_the_outcome_as_gc_made_it() {
    let b = Bridge::new();
    b.pushing().ok(&[]);
    assert_eq!(fs::read_to_string(&b.outcome).unwrap(), "");
}

#[test]
fn failing_to_list_the_scopes_exits_one_with_skipped() {
    let b = Bridge::new();
    let listing = format!("--city {} rig list --json", b.city.display());
    let ran = b.run_bridge(&[], json!({"weforge": {listing: 1}}), &[]);
    assert_eq!(ran.status, 1, "{}", ran.report());
    assert!(ran.stderr.contains("cannot list scopes"));
    let declared = b.declared().expect("a declaration");
    assert_eq!(declared["outcome"], "skipped");
    assert_eq!(declared["scopes"], json!([]));
    assert!(
        declared["reason"]
            .as_str()
            .unwrap()
            .contains("cannot list scopes"),
        "{declared}"
    );
    assert!(b.calls(Some("bd"), None).is_empty());
}

#[test]
fn without_a_city_the_bridge_cannot_run() {
    let b = Bridge::new();
    let mut env = b.env.clone();
    env.remove("GC_CITY");
    env.insert("STUB_FAILURES".into(), "{}".into());
    let ran = b.launch(&[], &env);
    assert_eq!(ran.status, 1, "{}", ran.report());
    assert!(ran.stderr.contains("--city or GC_CITY is required"));
    let declared = b.declared().expect("a declaration");
    assert_eq!(declared["outcome"], "skipped");
    assert_eq!(declared["scopes"], json!([]));
}

#[test]
fn the_declaration_is_exactly_cores_contract() {
    // Core's order outcome, decoded strictly by `cmd/gc/order_outcome.go` from the
    // file `internal/bootstrap/packs/core/assets/scripts/order_outcome.sh` writes
    // (gascity `2e643dc`): an object of `outcome` (`skipped` or `partial`), a
    // string `reason`, and `scopes`, a list of objects of a string `scope` and a
    // string `reason`. The nix sandbox cannot read that pack, so it is copied here.
    for failing in [vec!["rig1"], vec!["weforge", "rig1", "rig2"]] {
        let b = Bridge::new();
        let failures: serde_json::Map<String, Value> = failing
            .iter()
            .map(|name| (name.to_string(), json!({format!("sql {PUSH}"): 1})))
            .collect();
        let ran = b.run_bridge(&[], Value::Object(failures), &[]);
        assert_eq!(ran.status, 0, "{}", ran.report());
        let declared = b.declared().expect("a declaration");
        let declared = declared.as_object().expect("an object");
        let mut keys: Vec<&str> = declared.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["outcome", "reason", "scopes"]);
        assert!(["skipped", "partial"].contains(&declared["outcome"].as_str().unwrap()));
        assert!(declared["reason"].is_string());
        let scopes = declared["scopes"].as_array().expect("scopes");
        assert_eq!(scopes.len(), failing.len());
        for scope in scopes {
            let scope = scope.as_object().expect("a scope");
            let mut keys: Vec<&str> = scope.keys().map(String::as_str).collect();
            keys.sort_unstable();
            assert_eq!(keys, ["reason", "scope"]);
            assert!(scope["scope"].is_string() && scope["reason"].is_string());
        }
    }
}

#[test]
fn without_an_outcome_file_a_failure_still_fails_the_run() {
    // A run by hand has no order to declare to, so its status says what happened.
    let b = Bridge::new();
    let mut env = b.env.clone();
    env.remove("GC_ORDER_OUTCOME_FILE");
    env.insert(
        "STUB_FAILURES".into(),
        json!({"rig1": {format!("sql {PUSH}"): 1}}).to_string(),
    );
    let city = b.city.display().to_string();
    let hubs = b.hubs.display().to_string();
    let ran = b.launch(&["--city", &city, "--hubs", &hubs], &env);
    assert_eq!(ran.status, 1, "{}", ran.report());
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
}

#[test]
fn a_malformed_publication_still_fails_its_scope() {
    for record in [
        json!({"ref": "refs/dolt/data", "commit": OLD}),
        json!({"commit": OLD, "dolt": DOLD}),
        json!({"ref": "refs/other", "commit": OLD, "dolt": DOLD}),
        json!({"error": 3}),
    ] {
        let b = Bridge::new();
        let file = Bridge::record_file(&b.city);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        write_json(&file, record.clone());
        let ran = b.pushing().with_forge(&[], json!({}));
        assert_eq!(ran.status, 0, "{record}: {}", ran.report());
        assert!(ran.stderr.contains("record"), "{record}: {}", ran.stderr);
        assert_eq!(b.declared_scopes().len(), 1, "{record}");
        assert_eq!(read_json(&file), record, "left as it was");
    }
}

#[test]
fn the_mail_key_stays_the_same_while_a_refusal_lasts() {
    // Catches a key built from the hub's head, which moves every run and would mail every run.
    let b = Bridge::new();
    let forge = json!({"weforge": {"plain": refused("target-moved")}});
    b.pushing().with_forge(&[], forge.clone());
    b.set_state(&b.city, "hub_head", json!(OTHER));
    b.pushing().with_forge(&[], forge);
    let keys: Vec<String> = b.mails().iter().map(dedup_of).collect();
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[0], keys[1]);
}

#[test]
fn mails_through_the_city_for_a_rig() {
    // Catches a mail sent with the rig's store, which gc reads as the rig's mailbox.
    let b = Bridge::new();
    b.settings("[autonomy]\npublish_stores = [\"rig2\"]\n");
    let ran = b.with_forge(&[], json!({"rig2": {"plain": refused("target-moved")}}));
    assert_eq!(ran.status, 0, "{}", ran.report());
    let mails = b.mails();
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0]["cwd"], b.city.display().to_string().as_str());
    assert_eq!(
        mails[0]["beads"],
        b.city.join(".beads").display().to_string().as_str()
    );
    assert!(dedup_of(&mails[0]).starts_with("weforge-bridge:rig2:"));
}

#[test]
fn other_failing_steps_fail_their_scope_and_continue() {
    // Catches treating a step's status 3 as special, or aborting the loop.
    let b = Bridge::new();
    let failures = json!({
        "rig1": {"dolt commit -m Commit gc's configuration": 3},
        "rig2": {format!("sql {PUSH}"): 4},
    });
    let ran = b.run_bridge(&[], failures, &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
    let scopes = b.declared_scopes();
    assert_eq!(scopes.len(), 2, "{scopes:?}");
    assert_eq!(scopes[0].1, "bd exited 3: injected failure");
    assert_eq!(scopes[1].1, "bd exited 4: injected failure");
}

#[test]
fn tolerates_nothing_to_commit() {
    let b = Bridge::new();
    let ran = b.run_bridge(
        &[],
        json!({"rig1": {"dolt commit -m Commit gc's configuration": 1}}),
        &[("STUB_ERROR", "nothing to commit")],
    );
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(b.has("bd", &b.rig1, &["sql", PUSH]));
}

#[test]
fn defaults_to_the_city_hubs_and_the_city_s_line() {
    let b = Bridge::new();
    b.settings("[autonomy]\npublish_stores = [\"weforge\", \"rig2\"]\n");
    let default_hubs = b.base.join(".local/share/weforge/beads/hubs");
    for root in [&b.rig1, &b.rig2] {
        let remote = format!(
            "git+file://{}",
            default_hubs
                .join(format!("{}.git", Bridge::name(root)))
                .display()
        );
        b.set_remote(root, &remote, None);
    }
    let ran = b.bridge(&[], json!({}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    let cwds: Vec<String> = b
        .calls(Some("forge"), None)
        .iter()
        .map(|call| call["cwd"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        cwds,
        vec![b.city.display().to_string(), b.rig2.display().to_string()]
    );
}

#[test]
fn refuses_a_scope_that_is_not_proxied() {
    // Catches falling back to bd sync, or committing in a direct-transport scope.
    let b = Bridge::new();
    b.set_mode(&b.rig1, "server");
    let ran = b.run_bridge(&[], json!({}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(ran.stderr.contains("proxied-server"));
    assert_eq!(
        b.declared_scopes(),
        [(
            "rig1".to_string(),
            "bridge: dolt_mode is 'server', not 'proxied-server'".to_string()
        )]
    );
    assert!(b.calls(Some("bd"), Some(&b.rig1)).is_empty());
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
}

#[test]
fn refuses_the_city_when_its_origin_is_not_its_hub() {
    // Catches a DOLT_PUSH to a forge, or the bridge rewiring the city's remote.
    let b = Bridge::new();
    let hub = format!("git+file://{}", b.hubs.join("weforge.git").display());
    b.set_remote(&b.city, &hub, Some("git+file:///repository-forge"));
    let ran = b.pushing().run_bridge(&[], json!({}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(ran.stderr.contains("origin"));
    let city_args = b.all_args("bd", &b.city);
    assert!(!city_args.contains(&vec!["sql".to_string(), PUSH.to_string()]));
    assert!(
        !city_args
            .iter()
            .any(|a| a.join(" ").contains("DOLT_REMOTE"))
    );
    assert!(b.calls(Some("forge"), None).is_empty());
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
}

#[test]
fn refuses_a_hub_that_is_not_a_local_repository() {
    // Catches a DOLT_PUSH to a forge when origin and sync.remote both name it.
    let b = Bridge::new();
    let forge = "git+https://forge.example/weforge.git";
    b.set_remote(&b.city, forge, Some(forge));
    let ran = b.pushing().run_bridge(&[], json!({}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(ran.stderr.contains("git+file://"));
    assert!(!b.has("bd", &b.city, &["sql", PUSH]));
    assert!(b.calls(Some("forge"), None).is_empty());
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
}

#[test]
fn a_city_with_no_hub_gets_one_and_its_pass_ends_whole() {
    // A city made from the factory's template declares no hub for its own scope.
    let b = Bridge::new();
    b.set_remote(&b.city, "", None);
    let ran = b.ok(&[]);
    assert_eq!(b.declared(), None, "{}", ran.report());
    let (hub, remote) = b.made_hub();
    assert_eq!(b.state(&b.city)["sync.remote"], remote.as_str());
    assert_eq!(b.state(&b.city)["origin"], remote.as_str());
    assert!(hub.join("refs/dolt/data").is_file());

    // The next pass finds the hub declared and sets nothing up again.
    fs::remove_file(&b.harness.log).unwrap();
    b.ok(&[]);
    assert_eq!(b.declared(), None);
    assert!(!b.calls(None, Some(&b.city)).iter().any(|call| {
        let args = args_of(call).join(" ");
        args.starts_with("init") || args.contains("DOLT_REMOTE") || args.starts_with("config set")
    }));
}

#[test]
fn a_city_hub_whose_first_push_failed_is_declared_by_a_later_pass() {
    // The failed pass leaves the origin at the hub and sync.remote unset.
    let b = Bridge::new();
    b.set_remote(&b.city, "", None);
    let failures = json!({"weforge": {format!("sql {PUSH}"): 1}});
    b.run_bridge(&[], failures, &[]);
    assert_eq!(
        b.declared_scopes(),
        [(
            "weforge".to_string(),
            "bd exited 1: injected failure".to_string()
        )]
    );
    assert_eq!(b.state(&b.city)["sync.remote"], "");
    let ran = b.ok(&[]);
    assert_eq!(b.declared(), None, "{}", ran.report());
    assert_eq!(b.state(&b.city)["sync.remote"], b.made_hub().1.as_str());
}

#[test]
fn a_new_city_leaves_the_hub_another_scope_has_by_its_name() {
    // Another city's rig, or a city elsewhere, is also called weforge.
    let b = Bridge::new();
    b.set_remote(&b.city, "", None);
    let theirs = b.hubs.join("weforge.git");
    fs::create_dir_all(theirs.join("refs/heads")).unwrap();
    fs::create_dir_all(theirs.join("refs/dolt")).unwrap();
    fs::write(theirs.join("refs/heads/main"), "their-seed").unwrap();
    fs::write(theirs.join("refs/dolt/data"), "their-history").unwrap();

    let ran = b.ok(&[]);

    assert_eq!(b.declared(), None, "{}", ran.report());
    assert_eq!(b.state(&b.city)["sync.remote"], b.made_hub().1.as_str());
    assert_eq!(
        fs::read_to_string(theirs.join("refs/dolt/data")).unwrap(),
        "their-history"
    );
}

#[test]
fn an_undeclared_origin_of_the_city_s_own_is_neither_replaced_nor_pushed_to() {
    let b = Bridge::new();
    b.set_remote(&b.city, "", Some("git+file:///repository-forge"));
    b.pushing().ok(&[]);
    assert_eq!(
        b.declared_scopes(),
        [(
            "weforge".to_string(),
            "bridge: sync.remote is unset".to_string()
        )]
    );
    assert_eq!(b.state(&b.city)["origin"], "git+file:///repository-forge");
    assert!(!b.has("bd", &b.city, &["sql", PUSH]));
    assert!(b.calls(Some("forge"), None).is_empty());
    assert!(!b.made_hub().0.exists());
}

#[test]
fn a_city_hub_that_was_declared_and_is_gone_is_not_made_again() {
    let b = Bridge::new();
    let hub = b.hubs.join("weforge.git").display().to_string();
    let gone = format!("-C {hub} config --local --get gc.auto");
    b.run_bridge(&[], json!({"weforge": {gone: 128}}), &[]);
    assert_eq!(
        b.declared(),
        Some(json!({
            "outcome": "partial",
            "reason": "1 of 3 scopes failed",
            "scopes": [{"scope": "weforge", "reason": "git exited 128: injected failure"}],
        }))
    );
    assert!(
        !b.calls(Some("git"), Some(&b.city))
            .iter()
            .any(|call| args_of(call).first() == Some(&"init"))
    );
    assert!(!b.hubs.join("weforge.git").exists());
}

#[test]
fn a_malformed_scope_does_not_stop_the_next() {
    // Catches an unexpected exception type aborting every later scope.
    let b = Bridge::new();
    fs::write(b.rig1.join(".beads/metadata.json"), "[]").unwrap();
    let ran = b.run_bridge(&[], json!({}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(ran.stderr.contains("rig1"));
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
}

#[test]
fn a_refused_hub_push_is_neither_forced_nor_forwarded() {
    // Catches a retry, a fetch of a stale ref, or a forge push after a refusal.
    let b = Bridge::new();
    let ran = b.pushing().run_bridge(
        &[],
        json!({"weforge": {format!("sql {PUSH}"): 1}}),
        &[("STUB_ERROR", "unknown push error; no common ancestor")],
    );
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(ran.stderr.contains("no common ancestor"));
    assert_eq!(
        b.declared_scopes(),
        [(
            "weforge".to_string(),
            "bd exited 1: unknown push error; no common ancestor".to_string()
        )]
    );
    let pushes = b
        .all_args("bd", &b.city)
        .iter()
        .filter(|a| *a == &["sql", PUSH])
        .count();
    assert_eq!(pushes, 1);
    assert!(
        b.all_args("git", &b.city)
            .iter()
            .all(|args| !args.iter().any(|arg| arg == "fetch" || arg == "push"))
    );
    assert!(b.calls(Some("forge"), None).is_empty());
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
}

#[test]
fn never_uses_the_commands_proxied_mode_refuses() {
    let b = Bridge::new();
    b.set_remote(&b.rig1, "", Some("git+file:///repository-forge"));
    b.pushing().ok(&[]);
    for call in b.calls(Some("bd"), None) {
        let args = args_of(&call);
        assert_ne!(args[..1.min(args.len())], ["sync"]);
        let head = &args[..2.min(args.len())];
        for refused in [["dolt", "push"], ["dolt", "remote"], ["dolt", "pull"]] {
            assert_ne!(head, refused);
        }
    }
    assert!(
        !b.calls(None, None)
            .iter()
            .any(|call| args_of(call).contains(&"--force"))
    );
    assert_eq!(b.forge_args(), vec![b.forge_push(&b.city)]);
}

#[test]
fn quotes_a_hub_path_in_sql() {
    let b = Bridge::new();
    let hubs = b.base.join("o'hubs");
    b.set_remote(&b.rig1, "", Some(""));
    let ran = b.bridge(
        &[
            "--city",
            &b.city.display().to_string(),
            "--hubs",
            &hubs.display().to_string(),
        ],
        json!({}),
        &[],
    );
    assert_eq!(ran.status, 0, "{}", ran.report());
    let wanted = format!(
        "CALL DOLT_REMOTE('add', 'origin', 'git+file://{}/o%27hubs/rig1.git')",
        b.base.display()
    );
    assert!(b.has("bd", &b.rig1, &["sql", &wanted]));
}

#[test]
fn uses_the_forge_on_path_by_name_and_reports_a_missing_one() {
    // The order runs under `sh -c` with the supervisor's PATH, so the forge is
    // found by name; WEFORGE_FORGE_CMD still overrides, and a missing forge
    // fails that scope alone.
    let b = Bridge::new();
    let mut env = b.env.clone();
    env.remove("WEFORGE_FORGE_CMD");
    env.insert("STUB_FAILURES".into(), "{}".into());
    let city = b.city.display().to_string();
    let hubs = b.hubs.display().to_string();
    b.pushing();
    let args = ["--city", &city, "--hubs", &hubs];
    let ran = b.launch(&args, &env);
    assert_eq!(ran.status, 0, "{}", ran.report());
    let forge = b.calls(Some("weforge-forge"), None);
    assert_eq!(forge.len(), 1);
    assert_eq!(args_of(&forge[0]), b.forge_push(&b.city));
    assert!(ran.stdout.contains("+ weforge-forge --repo "));

    fs::remove_file(&b.harness.log).unwrap();
    env.insert("PATH".into(), b.harness.bin.display().to_string());
    fs::remove_file(b.harness.bin.join("weforge-forge")).unwrap();
    let ran = b.launch(&args, &env);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(ran.stderr.contains("weforge-forge"), "{}", ran.stderr);
    assert!(ran.stderr.contains("weforge:"), "{}", ran.stderr);
    assert!(b.has("bd", &b.rig2, &["sql", PUSH]));
    assert!(b.calls(Some("weforge-forge"), None).is_empty());
}

#[test]
fn a_rig_whose_hq_is_null_is_a_rig() {
    // gc may list `"hq": null`; only a true value marks the city's alias.
    let mut b = Bridge::new();
    b.env.insert(
        "STUB_RIGS".into(),
        json!({"rigs": [
            {"name": "rig1", "path": b.rig1, "prefix": "r1", "hq": null},
            {"name": "rig2", "path": b.rig2, "prefix": "r2", "hq": false},
        ]})
        .to_string(),
    );
    b.ok(&[]);
    for root in [&b.city, &b.rig1, &b.rig2] {
        assert!(b.has("bd", root, &["sql", PUSH]), "{root:?} was skipped");
    }
}

/// A spool file Dolt left in `root`, last written an hour ago, or just now.
fn spool(root: &Path, name: &str, old: bool) -> PathBuf {
    let tmp = root.join(".beads/dolt/.dolt/tmp");
    fs::create_dir_all(&tmp).expect("tmp");
    let path = tmp.join(name);
    let file = fs::File::create(&path).expect("spool");
    if old {
        file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600))
            .expect("age");
    }
    path
}

#[test]
fn a_run_removes_the_idle_spools_its_push_leaves_and_asks_the_store_after() {
    let b = Bridge::new();
    let old = spool(&b.rig1, "nbs-spool-1", true);
    let young = spool(&b.rig1, "nbs-spool-2", false);
    let other = spool(&b.rig2, "nbs-spool-3", true);
    let ran = b.ok(&[]);
    assert!(!old.exists(), "{}", ran.report());
    assert!(young.exists(), "a file a push has just made stays");
    assert!(!other.exists(), "every scope is tidied");
    assert!(
        ran.stdout.contains("rig1: tidy removed 1 idle spool files"),
        "{}",
        ran.report()
    );
    assert!(b.has("bd", &b.rig1, &["sql", "SELECT 1"]));
    assert!(
        !b.has("bd", &b.city, &["sql", "SELECT 1"]),
        "a store nothing was removed from is not asked"
    );
}

#[test]
fn a_spool_that_a_process_holds_is_kept() {
    let b = Bridge::new();
    let held = spool(&b.rig1, "nbs-spool-1", true);
    let _open = fs::File::open(&held).expect("hold the spool");
    let ran = b.ok(&[]);
    assert!(held.exists(), "{}", ran.report());
}

#[test]
fn tidy_only_tidies_every_scope_and_publishes_none() {
    let b = Bridge::new();
    let old = spool(&b.rig2, "nbs-spool-9", true);
    let ran = b.run_bridge(&["--tidy-only"], json!({}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(!old.exists());
    assert!(
        b.calls(Some("bd"), None)
            .iter()
            .all(|call| args_of(call) != ["sql", PUSH]),
        "nothing is pushed"
    );
}

#[test]
fn no_line_publishes_no_store() {
    for text in [None, Some("[autonomy]\nmerge = \"factory\"\n")] {
        let b = Bridge::new();
        if let Some(text) = text {
            b.settings(text);
        }
        b.ok(&[]);
        assert!(b.forge_args().is_empty(), "{:?}", b.forge_args());
        // Every scope still syncs to its own hub.
        for root in [&b.city, &b.rig1, &b.rig2] {
            assert!(b.has("bd", root, &["sql", PUSH]));
        }
    }
}

#[test]
fn the_named_scopes_are_published() {
    let b = Bridge::new();
    b.settings("[autonomy]\npublish_stores = [\"rig1\", \"rig2\"]\n");
    b.ok(&[]);
    assert_eq!(
        b.forge_args(),
        vec![b.forge_push(&b.rig1), b.forge_push(&b.rig2)]
    );
}

#[test]
fn the_variable_and_the_argument_publish_nothing() {
    let b = Bridge::new();
    let ran = b.run_bridge(&[], json!({}), &[("WEFORGE_BRIDGE_PUSH", "weforge")]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    let ran = b.run_bridge(&["--push", "weforge"], json!({}), &[]);
    assert_eq!(ran.status, 2, "{}", ran.report());
    assert!(b.forge_args().is_empty(), "{:?}", b.forge_args());
}

#[test]
fn an_invalid_file_publishes_nothing_and_says_so() {
    let b = Bridge::new();
    b.settings("[autonomy]\npublish_stores = [\"weforge\"]\nmrege = 1\n");
    let ran = b.run_bridge(&[], json!({}), &[]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    assert!(b.forge_args().is_empty(), "{:?}", b.forge_args());
    assert_eq!(ran.stderr.matches("mrege").count(), 1, "{}", ran.report());
}

/// The arguments of each commit that started a hub.
fn first_commits(b: &Bridge) -> Vec<Vec<String>> {
    b.calls(Some("git"), None)
        .iter()
        .map(|call| args_of(call).iter().map(|arg| arg.to_string()).collect())
        .filter(|args: &Vec<String>| args.iter().any(|arg| arg == "Start the planning hub"))
        .collect()
}

#[test]
fn the_first_commit_is_the_person_s() {
    let b = Bridge::new();
    b.set_remote(&b.rig1, "", Some("git+file:///repository-forge"));
    let ran = b.run_bridge(&[], json!({}), &[("STUB_GIT_EMAIL", "person@example.test")]);
    assert_eq!(ran.status, 0, "{}", ran.report());
    let commits = first_commits(&b);
    assert!(!commits.is_empty());
    for args in commits {
        assert_eq!(args[0], "commit", "{args:?}");
        assert!(!args.iter().any(|arg| arg.starts_with("user.")), "{args:?}");
    }
}

#[test]
fn with_no_identity_the_first_commit_is_the_bridge_s() {
    let b = Bridge::new();
    b.set_remote(&b.rig1, "", Some("git+file:///repository-forge"));
    b.ok(&[]);
    let commits = first_commits(&b);
    assert!(!commits.is_empty());
    for args in commits {
        assert_eq!(
            args[..4],
            [
                "-c",
                "user.name=WeForge beads bridge",
                "-c",
                "user.email=beads-bridge@localhost.invalid"
            ],
            "{args:?}"
        );
    }
}

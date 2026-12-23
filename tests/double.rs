mod support;

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use support::Harness;
use weforge_method::process::{Output, run};

/// Run `<bin>/<tool> <args>` in `cwd` under `env`, allowing every status.
fn call(
    h: &Harness,
    tool: &str,
    args: &[&str],
    cwd: &Path,
    env: &HashMap<String, String>,
) -> Output {
    let env: HashMap<OsString, OsString> = env.iter().map(|(k, v)| (k.into(), v.into())).collect();
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let all: Vec<i32> = (1..=255).collect();
    run(h.bin.join(tool).as_os_str(), &args, cwd, &env, &all).expect("the double ran")
}

#[test]
fn answers_mode_pops_one_answer_per_call_and_logs_the_call() {
    let h = Harness::new();
    h.link("rad");
    let fixture = h.root.path().join("fixture.json");
    let key = serde_json::to_string(&json!(["rad", ["inspect", "--rid"]])).unwrap();
    fs::write(
        &fixture,
        json!({ key.clone(): [{"stdout": "rad:z123\n", "code": 0}] }).to_string(),
    )
    .unwrap();
    let mut env = h.env();
    env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
    env.insert("STUB_LOG".into(), h.log.display().to_string());
    env.insert("HOME".into(), "/home/stub".into());
    env.insert("RAD_HOME".into(), "/rad/stub".into());
    let cwd = h.root.path();

    let first = call(&h, "rad", &["inspect", "--rid"], cwd, &env);
    assert_eq!((first.status, first.stdout.as_str()), (0, "rad:z123\n"));
    let second = call(&h, "rad", &["inspect", "--rid"], cwd, &env);
    assert_eq!(second.status, 99);
    assert_eq!(second.stderr, format!("Unexpected command: {key}\n"));

    let calls = h.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0]["tool"], "rad");
    assert_eq!(calls[0]["argv"], json!(["inspect", "--rid"]));
    assert_eq!(
        calls[0]["cwd"],
        Value::String(cwd.canonicalize().unwrap().display().to_string())
    );
    assert_eq!(calls[0]["home"], "/home/stub");
    assert_eq!(calls[0]["rad_home"], "/rad/stub");
    // The answer was consumed and written back.
    let left: Value = serde_json::from_str(&fs::read_to_string(&fixture).unwrap()).unwrap();
    assert_eq!(left[&key], json!([]));
}

#[test]
fn a_credential_is_shown_without_being_logged() {
    let h = Harness::new();
    h.link("curl");
    let fixture = h.root.path().join("fixture.json");
    let key = json!(["curl", ["--config", "-"]]).to_string();
    fs::write(&fixture, json!({ &key: [{}] }).to_string()).unwrap();
    let mut env = h.env();
    env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
    env.insert("STUB_LOG".into(), h.log.display().to_string());
    env.insert("STUB_TOKEN".into(), "ghs_not-a-real-token".into());
    env.insert("GH_TOKEN".into(), "ghs_not-a-real-token".into());
    env.insert("STUB_SECRET_STDIN".into(), "1".into());
    env.insert("STUB_SECRETS".into(), "not-a-real-code".into());
    env.insert("GIT_TRACE".into(), "1".into());
    let env: HashMap<OsString, OsString> = env.iter().map(|(k, v)| (k.into(), v.into())).collect();
    let args: Vec<OsString> = ["--config", "-"].map(OsString::from).to_vec();
    weforge_method::process::run_bounded(
        h.bin.join("curl").as_os_str(),
        &args,
        h.root.path(),
        &env,
        &[],
        Some(b"url = \"https://example.invalid/not-a-real-code\"\n"),
        std::time::Duration::from_secs(30),
    )
    .expect("the double ran");
    let calls = h.calls();
    assert_eq!(calls[0]["auth"]["token_matches"], true);
    let others = calls[0]["auth"]["others"].as_array().unwrap();
    assert!(others.contains(&json!("GIT_TRACE")));
    assert_eq!(
        calls[0]["stdin"],
        "url = \"https://example.invalid/<secret>\"\n"
    );
    let log = fs::read_to_string(&h.log).unwrap();
    assert!(!log.contains("not-a-real-token") && !log.contains("not-a-real-code"));
}

#[test]
fn concurrent_calls_keep_each_log_record_whole() {
    let h = Harness::new();
    h.link("rad");
    let argument = "x".repeat(16_384);
    let key = json!(["rad", ["inspect", argument]]).to_string();
    let mut children = Vec::new();
    for n in 0..8 {
        // Each process consumes its own answers; only the call log is shared.
        let fixture = h.root.path().join(format!("fixture-{n}.json"));
        fs::write(&fixture, json!({ &key: [{}] }).to_string()).unwrap();
        children.push(
            std::process::Command::new(h.bin.join("rad"))
                .args(["inspect", &argument])
                .current_dir(h.root.path())
                .env_clear()
                .envs(h.env())
                .env("STUB_FIXTURE", &fixture)
                .env("STUB_LOG", &h.log)
                .spawn()
                .unwrap(),
        );
    }
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }
    let calls = h.calls();
    assert_eq!(calls.len(), 8);
    for call in calls {
        assert_eq!(call["tool"], "rad");
        assert_eq!(call["argv"], json!(["inspect", argument]));
    }
}

#[test]
fn answers_mode_prints_stderr_and_returns_the_recorded_code() {
    let h = Harness::new();
    h.link("git");
    let fixture = h.root.path().join("fixture.json");
    let key = serde_json::to_string(&json!(["git", ["status"]])).unwrap();
    fs::write(
        &fixture,
        json!({ key: [{"stderr": "boom\n", "code": 3}] }).to_string(),
    )
    .unwrap();
    let mut env = h.env();
    env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
    env.insert("STUB_LOG".into(), h.log.display().to_string());
    let out = call(&h, "git", &["status"], h.root.path(), &env);
    assert_eq!(
        (out.status, out.stdout.as_str(), out.stderr.as_str()),
        (3, "", "boom\n")
    );
}

#[test]
fn answers_mode_sleeps_before_an_answer_that_carries_sleep_secs() {
    let h = Harness::new();
    h.link("bd");
    let fixture = h.root.path().join("fixture.json");
    let key = serde_json::to_string(&json!(["bd", ["list"]])).unwrap();
    fs::write(
        &fixture,
        json!({ key: [
            {"stdout": "slow\n", "code": 0, "sleep_secs": 1},
            {"stdout": "quick\n", "code": 0},
        ] })
        .to_string(),
    )
    .unwrap();
    let mut env = h.env();
    env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
    env.insert("STUB_LOG".into(), h.log.display().to_string());

    let started = std::time::Instant::now();
    let slow = call(&h, "bd", &["list"], h.root.path(), &env);
    assert_eq!(slow.stdout, "slow\n");
    assert!(started.elapsed() >= std::time::Duration::from_secs(1));

    let started = std::time::Instant::now();
    let quick = call(&h, "bd", &["list"], h.root.path(), &env);
    assert_eq!(quick.stdout, "quick\n");
    assert!(started.elapsed() < std::time::Duration::from_secs(1));
}

#[test]
fn answers_mode_refuses_a_mail_sender_as_gc_does() {
    let h = Harness::new();
    h.link("gc");
    let fixture = h.root.path().join("fixture.json");
    let send = |from: &[&str]| -> Vec<String> {
        let mut args = vec!["mail", "send", "mayor"];
        args.extend(from);
        args.extend(["-s", "subject", "-m", "body"]);
        args.into_iter().map(String::from).collect()
    };
    let mut answers = serde_json::Map::new();
    for from in [
        &["--from", "controller"][..],
        &["--from=human"][..],
        &["--from", "controller/"][..],
        &[][..],
    ] {
        let key = serde_json::to_string(&json!(["gc", send(from)])).unwrap();
        answers.insert(key, json!([{"stdout": "Sent message to mayor\n"}]));
    }
    fs::write(&fixture, Value::Object(answers).to_string()).unwrap();
    let mut env = h.env();
    env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
    env.insert("STUB_LOG".into(), h.log.display().to_string());
    let run = |from: &[&str], env: &HashMap<String, String>| {
        let args = send(from);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = call(&h, "gc", &args, h.root.path(), env);
        (out.status, out.stderr)
    };

    // The two names gc reserves pass, and so does no --from outside a session.
    for from in [
        &["--from", "controller"][..],
        &["--from=human"][..],
        &["--from", "controller/"][..],
        &[][..],
    ] {
        assert_eq!(run(from, &env), (0, String::new()), "{from:?}");
    }
    // A name that is no session is refused with gc's own words.
    assert_eq!(
        run(&["--from", "weforge-wake"], &env),
        (
            1,
            "gc mail send: invalid sender \"\": session not found: \"weforge-wake\"\n".into()
        )
    );
    // So is a session's identity from the environment that names no session.
    env.insert("GC_ALIAS".into(), "gone".into());
    env.insert("GC_AGENT".into(), "worker".into());
    assert_eq!(
        run(&[], &env),
        (
            1,
            "gc mail send: no sender identity resolved (tried [gone worker])\n".into()
        )
    );
}

#[test]
fn answers_mode_replies_to_a_mail_send_as_gc_does_and_records_its_nudges() {
    let h = Harness::new();
    h.link("gc");
    let fixture = h.root.path().join("fixture.json");
    let nudges = h.root.path().join("nudges.jsonl");
    let send = |notify: bool| -> Vec<&str> {
        let mut args = vec!["mail", "send", "mayor"];
        if notify {
            args.push("--notify");
        }
        args.extend([
            "--from",
            "controller",
            "-s",
            "subject",
            "-m",
            "body",
            "--json",
        ]);
        args
    };
    let nudge = ["session", "nudge", "mayor", "You have mail from controller"];
    let mut answers = serde_json::Map::new();
    answers.insert(
        serde_json::to_string(&json!(["gc", send(true)])).unwrap(),
        json!([{}, {"already_done": true}, {"notified": false}, {"code": 1}]),
    );
    answers.insert(
        serde_json::to_string(&json!(["gc", send(false)])).unwrap(),
        json!([{"id": "notice-two"}]),
    );
    answers.insert(
        serde_json::to_string(&json!(["gc", nudge])).unwrap(),
        json!([{}]),
    );
    fs::write(&fixture, Value::Object(answers).to_string()).unwrap();
    let mut env = h.env();
    env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
    env.insert("STUB_LOG".into(), h.log.display().to_string());
    env.insert("STUB_NUDGES".into(), nudges.display().to_string());
    let reply = |args: &[&str]| -> Value {
        let out = call(&h, "gc", args, h.root.path(), &env);
        assert_eq!(out.status, 0, "{}", out.stderr);
        serde_json::from_str(&out.stdout).unwrap()
    };
    let recorded = || fs::read_to_string(&nudges).unwrap_or_default();

    let first = reply(&send(true));
    assert_eq!(first["id"], "notice-one");
    assert_eq!(first["notified"], true);
    assert!(first.get("already_done").is_none());
    assert_eq!(recorded(), "{\"to\":\"mayor\",\"by\":\"mail\"}\n");
    // A duplicate under --dedup is suppressed with no nudge, and so is a send
    // whose nudge failed; gc omits the flag that is false.
    let duplicate = reply(&send(true));
    assert_eq!(duplicate["already_done"], true);
    assert!(duplicate.get("notified").is_none());
    assert!(reply(&send(true)).get("notified").is_none());
    assert_eq!(call(&h, "gc", &send(true), h.root.path(), &env).status, 1);
    let quiet = reply(&send(false));
    assert_eq!(quiet["id"], "notice-two");
    assert!(quiet.get("notified").is_none());
    assert_eq!(recorded().lines().count(), 1);
    assert_eq!(call(&h, "gc", &nudge, h.root.path(), &env).status, 0);
    assert_eq!(
        recorded().lines().last(),
        Some("{\"to\":\"mayor\",\"by\":\"session\"}")
    );
}

struct Bridge {
    h: Harness,
    city: std::path::PathBuf,
    rig: std::path::PathBuf,
    env: HashMap<String, String>,
}

impl Bridge {
    fn new() -> Bridge {
        let h = Harness::new();
        for name in ["bd", "gc", "git", "forge"] {
            h.link(name);
        }
        let base = h.root.path().to_path_buf();
        let city = base.join("weforge");
        let rig = base.join("rig1");
        for root in [&city, &rig] {
            fs::create_dir_all(root.join(".beads")).unwrap();
        }
        let mut env = h.env();
        env.insert("GC_CITY".into(), city.display().to_string());
        env.insert("STUB_LOG".into(), h.log.display().to_string());
        env.insert(
            "STUB_RIGS".into(),
            json!({"rigs": [{"name": "rig1", "path": rig, "prefix": "r1", "hq": false}]})
                .to_string(),
        );
        Bridge { h, city, rig, env }
    }

    fn at(&self, root: &Path, tool: &str, args: &[&str]) -> Output {
        let mut env = self.env.clone();
        env.insert(
            "BEADS_DIR".into(),
            root.join(".beads").display().to_string(),
        );
        call(&self.h, tool, args, root, &env)
    }
}

#[test]
fn bridge_mode_models_bd_gc_git_and_forge() {
    let b = Bridge::new();
    let rig = b.rig.clone();

    // gc prints STUB_RIGS and insists on the exact argv.
    let rigs = b.at(
        &b.city,
        "gc",
        &[
            "--city",
            &b.city.display().to_string(),
            "rig",
            "list",
            "--json",
        ],
    );
    assert_eq!(rigs.status, 0);
    assert_eq!(rigs.stdout, format!("{}\n", b.env["STUB_RIGS"]));
    assert_ne!(b.at(&b.city, "gc", &["rig", "list"]).status, 0);

    // bd keeps sync.remote and the origin remote in <cwd>/.beads/stub.json.
    assert_eq!(
        b.at(&rig, "bd", &["config", "get", "sync.remote"]).stdout,
        "sync.remote (not set in config.yaml)\n"
    );
    b.at(
        &rig,
        "bd",
        &["config", "set", "sync.remote", "git+file:///hub.git"],
    );
    assert_eq!(
        b.at(&rig, "bd", &["config", "get", "sync.remote"]).stdout,
        "git+file:///hub.git\n"
    );
    let query = "SELECT url FROM dolt_remotes WHERE name = 'origin'";
    assert_eq!(b.at(&rig, "bd", &["sql", "--json", query]).stdout, "[]\n");
    let hub = b.h.root.path().join("hubs/rig1.git");
    let add = format!(
        "CALL DOLT_REMOTE('add', 'origin', 'git+file://{}')",
        hub.display()
    );
    assert_eq!(b.at(&rig, "bd", &["sql", &add]).status, 0);
    assert_eq!(
        serde_json::from_str::<Value>(&b.at(&rig, "bd", &["sql", "--json", query]).stdout).unwrap(),
        json!([{"url": format!("git+file://{}", hub.display())}])
    );
    let state: Value =
        serde_json::from_str(&fs::read_to_string(rig.join(".beads/stub.json")).unwrap()).unwrap();
    assert_eq!(state["sync.remote"], "git+file:///hub.git");
    // A second add is refused while origin exists.
    assert_ne!(b.at(&rig, "bd", &["sql", &add]).status, 0);
    // An unknown bd command fails.
    assert_ne!(b.at(&rig, "bd", &["nonsense"]).status, 0);

    // git creates a bare hub, seeds it once, and refuses to replace main.
    let hub_arg = hub.display().to_string();
    assert_eq!(
        b.at(&rig, "git", &["init", "--bare", "-b", "main", &hub_arg])
            .status,
        0
    );
    assert_eq!(
        fs::read_to_string(hub.join("HEAD")).unwrap(),
        "ref: refs/heads/main\n"
    );
    let work = b.h.root.path().join("seed");
    fs::create_dir(&work).unwrap();
    let w = work.display().to_string();
    assert_eq!(
        b.at(&rig, "git", &["-C", &w, "init", "-q", "-b", "main"])
            .status,
        0
    );
    assert_ne!(
        b.at(&rig, "git", &["-C", &w, "push", "-q", &hub_arg, "main"])
            .status,
        0,
        "pushing before the seed commit is refused"
    );
    let commit = [
        "-C",
        &w,
        "-c",
        "user.name=WeForge beads bridge",
        "-c",
        "user.email=beads-bridge@localhost.invalid",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "Start the planning hub",
    ];
    assert_eq!(b.at(&rig, "git", &commit).status, 0);
    assert_eq!(
        b.at(&rig, "git", &["-C", &w, "push", "-q", &hub_arg, "main"])
            .status,
        0
    );
    assert!(hub.join("refs/heads/main").is_file());
    assert_ne!(
        b.at(&rig, "git", &["-C", &w, "push", "-q", &hub_arg, "main"])
            .status,
        0
    );
    assert_eq!(
        b.at(
            &rig,
            "git",
            &[
                "-C",
                &hub_arg,
                "show-ref",
                "--verify",
                "--quiet",
                "refs/heads/main"
            ]
        )
        .status,
        0
    );
    assert_eq!(
        b.at(
            &rig,
            "git",
            &[
                "-C",
                &w,
                "show-ref",
                "--verify",
                "--quiet",
                "refs/heads/main"
            ]
        )
        .status,
        1
    );

    // DOLT_PUSH writes refs/dolt/data into an existing, seeded hub.
    assert_eq!(
        b.at(&rig, "bd", &["sql", "CALL DOLT_PUSH('origin', 'main')"])
            .status,
        0
    );
    assert_eq!(
        fs::read_to_string(hub.join("refs/dolt/data")).unwrap(),
        "dolt-history"
    );

    // forge insists on --repo <cwd> push-ref refs/dolt/data, with or without a
    // full-commit lease, and answers as the forge contract does by default.
    let rig_arg = rig.display().to_string();
    let pushed = b.at(
        &rig,
        "forge",
        &["--repo", &rig_arg, "push-ref", "refs/dolt/data"],
    );
    assert_eq!(pushed.stdout, "{\"announced\":true}\n");
    let lease = "3333333333333333333333333333333333333333";
    let leased = b.at(
        &rig,
        "forge",
        &[
            "--repo",
            &rig_arg,
            "push-ref",
            "refs/dolt/data",
            "--lease",
            lease,
        ],
    );
    assert_eq!(
        serde_json::from_str::<Value>(&leased.stdout).unwrap(),
        json!({"announced": true, "replaced": lease})
    );
    assert_ne!(
        b.at(
            &rig,
            "forge",
            &[
                "--repo",
                &rig_arg,
                "push-ref",
                "refs/dolt/data",
                "--lease",
                "abc"
            ]
        )
        .status,
        0
    );
    assert_ne!(
        b.at(
            &rig,
            "forge",
            &["--repo", "/elsewhere", "push-ref", "refs/dolt/data"]
        )
        .status,
        0
    );

    // The remote can be removed again.
    assert_eq!(
        b.at(&rig, "bd", &["sql", "CALL DOLT_REMOTE('remove', 'origin')"])
            .status,
        0
    );
    assert_eq!(b.at(&rig, "bd", &["sql", "--json", query]).stdout, "[]\n");

    // Every call was logged with program, args, cwd, BEADS_DIR and origin.
    let calls = b.h.calls();
    assert_eq!(calls[0]["program"], "gc");
    assert_eq!(calls[0]["cwd"], b.city.display().to_string());
    assert_eq!(
        calls[0]["beads"],
        b.city.join(".beads").display().to_string()
    );
    assert_eq!(calls[0]["origin"], Value::Null);
}

#[test]
fn bridge_mode_injects_failures_and_one_seed_push_failure() {
    let b = Bridge::new();
    let mut env = b.env.clone();
    env.insert(
        "STUB_FAILURES".into(),
        json!({"rig1": {"config get sync.remote": 7}}).to_string(),
    );
    env.insert("STUB_ERROR".into(), "hub unreachable".into());
    env.insert(
        "BEADS_DIR".into(),
        b.rig.join(".beads").display().to_string(),
    );
    let out = call(&b.h, "bd", &["config", "get", "sync.remote"], &b.rig, &env);
    assert_eq!((out.status, out.stderr.as_str()), (7, "hub unreachable\n"));
    // Other roots and other commands are unaffected.
    assert_eq!(
        b.at(&b.city, "bd", &["config", "get", "sync.remote"])
            .status,
        0
    );

    let hub = b.h.root.path().join("hub.git");
    let hub_arg = hub.display().to_string();
    b.at(&b.rig, "git", &["init", "--bare", "-b", "main", &hub_arg]);
    b.at(&b.rig, "git", &["init", "-q", "-b", "main"]);
    let commit = [
        "-c",
        "user.name=WeForge beads bridge",
        "-c",
        "user.email=beads-bridge@localhost.invalid",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "Start the planning hub",
    ];
    b.at(&b.rig, "git", &commit);
    let mut env = b.env.clone();
    env.insert("STUB_FAIL_SEED_ONCE".into(), hub_arg.clone());
    let push = ["push", "-q", hub_arg.as_str(), "main"];
    let first = call(&b.h, "git", &push, &b.rig, &env);
    assert_eq!(
        (first.status, first.stderr.as_str()),
        (1, "injected seed push failure\n")
    );
    assert_eq!(call(&b.h, "git", &push, &b.rig, &env).status, 0);
}

#[test]
fn publish_mode_answers_gc_show_and_forge_state() {
    let h = Harness::new();
    h.link("gc");
    h.link("forge stub");
    let proposal = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0";
    let fixture = h.root.path().join("fixture.json");
    let data = json!({
        "iteration": [{"id": "iteration", "metadata": {"gc.root_bead_id": "workflow"}}],
        "root": [{"id": "workflow", "metadata": {"weforge.forge.propose.id": proposal}}],
        "state": {"status": "merged", "ci": "none"},
    });
    fs::write(&fixture, data.to_string()).unwrap();
    let mut env = h.env();
    env.insert("FIXTURE".into(), fixture.display().to_string());
    env.insert("CALLS".into(), h.log.display().to_string());
    let cwd = h.root.path();

    let it = call(&h, "gc", &["bd", "show", "iteration", "--json"], cwd, &env);
    assert_eq!(
        serde_json::from_str::<Value>(&it.stdout).unwrap(),
        data["iteration"]
    );
    let root = call(&h, "gc", &["bd", "show", "workflow", "--json"], cwd, &env);
    assert_eq!(
        serde_json::from_str::<Value>(&root.stdout).unwrap(),
        data["root"]
    );
    assert_eq!(
        call(&h, "gc", &["bd", "show", "other", "--json"], cwd, &env).status,
        99
    );

    let state = call(
        &h,
        "forge stub",
        &["--repo", ".", "state", proposal],
        cwd,
        &env,
    );
    assert_eq!(state.status, 0);
    assert_eq!(
        serde_json::from_str::<Value>(&state.stdout).unwrap(),
        data["state"]
    );
    assert_eq!(
        call(
            &h,
            "forge stub",
            &["--repo", ".", "state", "bad"],
            cwd,
            &env
        )
        .status,
        99
    );

    // raw_state, gc_code and forge_code override the answers.
    let mut changed = data.clone();
    changed["raw_state"] = json!("not json");
    changed["forge_code"] = json!(3);
    changed["gc_code"] = json!(1);
    fs::write(&fixture, changed.to_string()).unwrap();
    let raw = call(
        &h,
        "forge stub",
        &["--repo", "/rig", "state", proposal],
        cwd,
        &env,
    );
    assert_eq!((raw.status, raw.stdout.as_str()), (3, "not json\n"));
    assert_eq!(
        call(&h, "gc", &["bd", "show", "iteration", "--json"], cwd, &env).status,
        1
    );

    // Every call is logged as [name, argv, cwd], including the refused ones.
    let calls = h.calls();
    assert_eq!(calls.len(), 7);
    assert_eq!(
        calls[0],
        json!([
            "gc",
            ["bd", "show", "iteration", "--json"],
            cwd.canonicalize().unwrap()
        ])
    );
    assert_eq!(calls[3][0], "forge stub");
    assert_eq!(calls[3][1], json!(["--repo", ".", "state", proposal]));
}

//! `gc weforge-method wait` records a proposal that waits for its owner, on the
//! bead the work belongs to. Each scenario runs through the launcher
//! `commands/wait/run.sh`, which finds the program by name, with the test
//! double standing in for `gc` (answers mode) and real `git` on a temporary
//! repository.
//!
//! The store's answers are reduced: `bd show` is the one-element array `bd
//! 1.3.2` prints.

mod support;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

const BEAD: &str = "part-1";
const PROPOSAL: &str = "proposal-1";
const NOW: &str = "2026-11-20T08:00:00Z";
const HEAD: &str = "1111111111111111111111111111111111111111";
const NEXT: &str = "2222222222222222222222222222222222222222";

struct Fixture {
    h: Harness,
    /// The repository the wait is recorded against, on `main`.
    repo: PathBuf,
    answers: Map<String, Value>,
    env: HashMap<String, String>,
}

impl Fixture {
    fn new() -> Fixture {
        let h = Harness::new();
        h.link("gc");
        let repo = h.root.path().canonicalize().unwrap().join("repo");
        fs::create_dir(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        let mut f = Fixture {
            h,
            repo,
            answers: Map::new(),
            env: HashMap::new(),
        };
        f.env.insert("WEFORGE_NOW".into(), NOW.into());
        f
    }

    fn expect(&mut self, tool: &str, args: &[String], stdout: &str, code: i64) {
        let key = serde_json::to_string(&json!([tool, args])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": stdout, "code": code}));
    }

    fn gc(&mut self, args: &[&str], stdout: &str, code: i64) {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        self.expect("gc", &args, stdout, code);
    }

    /// `gc bd show <bead> --json` answers `metadata` as bd prints it.
    fn show(&mut self, metadata: Value) {
        let shown = json!([{"id": BEAD, "metadata": metadata}]).to_string();
        self.gc(&["bd", "show", BEAD, "--json"], &shown, 0);
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_in(&self.repo, args)
    }

    fn run_in(&self, cwd: &Path, args: &[&str]) -> Output {
        let fixture = self.h.root.path().join("fixture.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        // The double's links come first; the directory the crate builds into
        // holds `weforge-wait`, found by the launcher on `PATH`.
        let bin = self.h.bin.display().to_string();
        let rest = std::env::var("PATH").unwrap_or_default();
        let built = option_env!("CARGO_BIN_EXE_weforge-wait")
            .map(|program| Path::new(program).parent().unwrap().display().to_string())
            .unwrap_or_default();
        env.insert("PATH".into(), format!("{bin}:{built}:{rest}"));
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        env.extend(self.env.clone());
        Command::new("sh")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/wait/run.sh"))
            .args(args)
            .current_dir(cwd)
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }

    /// The tool and arguments of every call the double logged, in order.
    fn calls(&self) -> Vec<(String, Vec<String>)> {
        self.h
            .calls()
            .iter()
            .map(|call| {
                let argv = call["argv"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|arg| arg.as_str().unwrap().to_string())
                    .collect();
                (call["tool"].as_str().unwrap().to_string(), argv)
            })
            .collect()
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=Wait Test", "-c", "user.email=wait@test"])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn stdout(output: &Output) -> Vec<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn call(tool: &str, args: &[&str]) -> (String, Vec<String>) {
    (
        tool.to_string(),
        args.iter().map(|arg| arg.to_string()).collect(),
    )
}

#[test]
fn a_bead_with_no_record_takes_the_proposal_the_repository_the_time_and_the_head() {
    let mut f = Fixture::new();
    f.show(json!({}));
    let repository = format!("weforge.wait.repository={}", f.repo.display());
    f.gc(
        &[
            "bd",
            "update",
            BEAD,
            "--set-metadata",
            &format!("weforge.wait.proposal={PROPOSAL}"),
            "--set-metadata",
            &repository,
            "--set-metadata",
            &format!("weforge.wait.since={NOW}"),
            "--set-metadata",
            &format!("weforge.wait.heads={HEAD}"),
        ],
        "",
        0,
    );
    let repo = f.repo.display().to_string();

    let output = f.run(&[
        BEAD,
        "--proposal",
        PROPOSAL,
        "--head",
        HEAD,
        "--repo",
        &repo,
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            "recorded: weforge.wait.proposal",
            "recorded: weforge.wait.repository",
            "recorded: weforge.wait.since",
            "recorded: weforge.wait.heads",
        ]
    );
    assert_eq!(
        f.calls(),
        [
            call("gc", &["bd", "show", BEAD, "--json"]),
            call(
                "gc",
                &[
                    "bd",
                    "update",
                    BEAD,
                    "--set-metadata",
                    &format!("weforge.wait.proposal={PROPOSAL}"),
                    "--set-metadata",
                    &format!("weforge.wait.repository={repo}"),
                    "--set-metadata",
                    &format!("weforge.wait.since={NOW}"),
                    "--set-metadata",
                    &format!("weforge.wait.heads={HEAD}"),
                ],
            ),
        ]
    );
}

/// A bead's metadata as the record leaves it after the first run.
fn recorded(repo: &Path, heads: &str) -> Value {
    json!({
        "weforge.wait.proposal": PROPOSAL,
        "weforge.wait.repository": repo.display().to_string(),
        "weforge.wait.since": "2026-11-19T08:00:00Z",
        "weforge.wait.heads": heads,
        "weforge.park.count": "1",
    })
}

#[test]
fn a_second_head_is_added_and_nothing_else_changes() {
    let mut f = Fixture::new();
    f.show(recorded(&f.repo, HEAD));
    f.gc(
        &[
            "bd",
            "update",
            BEAD,
            "--set-metadata",
            &format!("weforge.wait.heads={HEAD} {NEXT}"),
        ],
        "",
        0,
    );
    let repo = f.repo.display().to_string();

    let output = f.run(&[
        BEAD,
        "--proposal",
        PROPOSAL,
        "--head",
        NEXT,
        "--repo",
        &repo,
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), ["recorded: weforge.wait.heads"]);
    assert_eq!(f.calls().len(), 2);
}

#[test]
fn a_second_run_writes_nothing() {
    let mut f = Fixture::new();
    f.show(recorded(&f.repo, &format!("{HEAD} {NEXT}")));
    let repo = f.repo.display().to_string();

    let output = f.run(&[
        BEAD,
        "--proposal",
        PROPOSAL,
        "--head",
        NEXT,
        "--repo",
        &repo,
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("level: {BEAD}")]);
    assert_eq!(f.calls(), [call("gc", &["bd", "show", BEAD, "--json"])]);
}

#[test]
fn the_repository_defaults_to_the_main_checkout_from_a_worktree() {
    let mut f = Fixture::new();
    git(&f.repo, &["commit", "-q", "--allow-empty", "-m", "First"]);
    let worktree = f.h.root.path().canonicalize().unwrap().join("worktree");
    git(
        &f.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "change",
            worktree.to_str().unwrap(),
        ],
    );
    f.show(json!({}));
    let repository = format!("weforge.wait.repository={}", f.repo.display());
    f.gc(
        &[
            "bd",
            "update",
            BEAD,
            "--set-metadata",
            &format!("weforge.wait.proposal={PROPOSAL}"),
            "--set-metadata",
            &repository,
            "--set-metadata",
            &format!("weforge.wait.since={NOW}"),
            "--set-metadata",
            &format!("weforge.wait.heads={HEAD}"),
        ],
        "",
        0,
    );

    let output = f.run_in(&worktree, &[BEAD, "--proposal", PROPOSAL, "--head", HEAD]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output).len(), 4);
}

#[test]
fn a_record_of_another_proposal_is_refused_and_nothing_is_written() {
    let mut f = Fixture::new();
    f.show(recorded(&f.repo, HEAD));
    let repo = f.repo.display().to_string();

    let output = f.run(&[
        BEAD,
        "--proposal",
        "proposal-2",
        "--head",
        NEXT,
        "--repo",
        &repo,
    ]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), Vec::<String>::new());
    let message = stderr(&output);
    assert!(
        message.contains(PROPOSAL) && message.contains("proposal-2"),
        "{message}"
    );
    assert_eq!(f.calls(), [call("gc", &["bd", "show", BEAD, "--json"])]);
}

#[test]
fn a_short_head_or_a_blank_proposal_is_refused_before_any_write() {
    let f = Fixture::new();
    let repo = f.repo.display().to_string();

    for (proposal, head) in [(PROPOSAL, "abc123"), ("  ", HEAD), ("", HEAD)] {
        let output = f.run(&[
            BEAD,
            "--proposal",
            proposal,
            "--head",
            head,
            "--repo",
            &repo,
        ]);

        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert_eq!(stdout(&output), Vec::<String>::new());
    }
    assert_eq!(f.calls(), []);
}

// What a bead waits for: `--for` and `--for-none`. The city is one town with two
// rigs, and each bead is answered as `bd show --json` prints it.

const FOR: &str = "weforge.wait.for";

impl Fixture {
    /// `gc bd` for the store of `bead`, by its prefix, answered with `stdout`.
    fn store(&mut self, bead: &str, rest: &[&str], stdout: &str) {
        let city = self.h.root.path().join("city").display().to_string();
        let mut args = vec!["--city", &city, "bd"];
        match &bead[..2] {
            "al" => args.extend(["--rig", "alpha"]),
            "be" => args.extend(["--rig", "beta"]),
            _ => {}
        }
        args.extend(rest);
        self.gc(&args, stdout, 0);
    }

    /// An open bead with a blocking edge to each of `edges`.
    fn bead(&mut self, id: &str, edges: &[&str]) {
        let edges: Vec<Value> = edges
            .iter()
            .map(|on| json!({"id": on, "dependency_type": "blocks"}))
            .collect();
        let shown = json!([{"id": id, "status": "open", "dependencies": edges}]);
        self.store(id, &["show", id, "--json"], &shown.to_string());
    }

    /// Run `wait al-1 <rest...>` and give its status with the writes it made.
    fn order(&mut self, rest: &[&str]) -> (Option<i32>, Vec<String>) {
        let city = self.h.root.path().join("city").display().to_string();
        let rigs = json!({"rigs": [
            {"name": "town", "prefix": "ct", "hq": true},
            {"name": "alpha", "prefix": "al", "hq": false},
            {"name": "beta", "prefix": "be", "hq": false},
        ]});
        let list = ["--city", &city, "rig", "list", "--json"];
        self.gc(&list, &rigs.to_string(), 0);
        self.store("al-1", &["dep", "add", "al-1", "al-2"], "");
        for value in ["none", "be-1:closed al-2:merged"] {
            let set = format!("{FOR}={value}");
            self.store("al-1", &["update", "al-1", "--set-metadata", &set], "");
        }
        let output = self.run(&[&["al-1"], rest, &["--city", &city]].concat());
        let calls = self.calls().into_iter().filter_map(|(_, argv)| {
            let write = |arg: &String| arg == "update" || arg == "dep";
            Some(argv[argv.iter().position(write)?..].join(" "))
        });
        (output.status.code(), calls.collect())
    }
}

#[test]
fn a_close_in_the_same_scope_is_an_edge_and_every_other_wait_is_kept_in_the_key() {
    for (edges, waits, writes) in [
        (
            vec![],
            vec!["--for", "be-1:closed", "--for", "al-2:merged"],
            vec![format!(
                "update al-1 --set-metadata {FOR}=be-1:closed al-2:merged"
            )],
        ),
        (
            vec![],
            vec!["--for", "al-2:closed"],
            vec![
                "dep add al-1 al-2".to_string(),
                format!("update al-1 --set-metadata {FOR}=none"),
            ],
        ),
        // The edge is there already, and the order replaces the one before.
        (
            vec!["al-2"],
            vec!["--for", "al-2:closed"],
            vec![format!("update al-1 --set-metadata {FOR}=none")],
        ),
        (
            vec!["al-2"],
            vec!["--for-none"],
            vec![format!("update al-1 --set-metadata {FOR}=none")],
        ),
    ] {
        let mut f = Fixture::new();
        f.bead("al-1", &edges);
        f.bead("al-2", &[]);
        f.bead("be-1", &[]);

        assert_eq!(f.order(&waits), (Some(0), writes), "{waits:?}");
    }
}

#[test]
fn a_wait_that_names_no_other_bead_is_refused_before_any_write() {
    for wait in [
        "al-2",
        "al-2:done",
        "al-2:",
        ":merged",
        "al-1:closed",
        "zz-1:merged",
        "be-9:merged",
    ] {
        let mut f = Fixture::new();
        f.bead("al-1", &[]);
        f.bead("al-2", &[]);
        // bd answers for a part of an ID with the bead it found.
        f.store("be-9", &["show", "be-9", "--json"], r#"[{"id": "be-91"}]"#);

        let done = f.order(&["--for", "al-2:closed", "--for", wait]);

        assert_eq!(done, (Some(2), vec![]), "{wait}");
    }
}

const ON: &str = "weforge.wait.on";

#[test]
fn a_hand_s_wait_writes_only_its_key() {
    for on in ["owner", "liaison"] {
        let mut f = Fixture::new();
        f.show(json!({"weforge.park.count": "1"}));
        let set = format!("{ON}={on}");
        f.gc(&["bd", "update", BEAD, "--set-metadata", &set], "", 0);

        let output = f.run(&[BEAD, "--on", on]);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), [format!("recorded: {ON}")]);
        assert_eq!(
            f.calls(),
            [
                call("gc", &["bd", "show", BEAD, "--json"]),
                call("gc", &["bd", "update", BEAD, "--set-metadata", &set]),
            ]
        );
    }
}

#[test]
fn a_hand_s_wait_ends_by_removing_only_its_key() {
    let mut f = Fixture::new();
    f.show(json!({ON: "owner", "weforge.park.count": "1"}));
    f.gc(&["bd", "update", BEAD, "--unset-metadata", ON], "", 0);

    let output = f.run(&[BEAD, "--off"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("removed: {ON}")]);
    assert_eq!(
        f.calls(),
        [
            call("gc", &["bd", "show", BEAD, "--json"]),
            call("gc", &["bd", "update", BEAD, "--unset-metadata", ON]),
        ]
    );
}

#[test]
fn a_hand_s_wait_said_again_writes_nothing() {
    for (metadata, args) in [
        (json!({ON: "owner"}), vec![BEAD, "--on", "owner"]),
        (json!({}), vec![BEAD, "--off"]),
    ] {
        let mut f = Fixture::new();
        f.show(metadata);

        let output = f.run(&args);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), [format!("level: {BEAD}")]);
        assert_eq!(f.calls(), [call("gc", &["bd", "show", BEAD, "--json"])]);
    }
}

#[test]
fn an_ill_formed_wait_reads_as_absent_and_is_reported_once() {
    let mut f = Fixture::new();
    f.show(json!({ON: "somebody"}));
    let set = format!("{ON}=owner");
    f.gc(&["bd", "update", BEAD, "--set-metadata", &set], "", 0);

    let output = f.run(&[BEAD, "--on", "owner"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("recorded: {ON}")]);
    let errors = stderr(&output);
    assert_eq!(errors.lines().count(), 1, "{errors}");
    assert!(errors.contains(ON), "{errors}");
}

#[test]
fn a_hand_s_wait_refuses_every_other_form_before_any_call() {
    for args in [
        vec![BEAD, "--on", "owner", "--off"],
        vec![BEAD, "--on", "owner", "--proposal", PROPOSAL],
        vec![BEAD, "--on", "owner", "--head", HEAD],
        vec![BEAD, "--off", "--proposal", PROPOSAL, "--head", HEAD],
        vec![BEAD, "--off", "--head", HEAD],
        vec![BEAD, "--on", "owner", "--for-none"],
        vec![BEAD, "--off", "--repo", "/repository"],
        vec![BEAD, "--on", "mayor"],
    ] {
        let f = Fixture::new();

        let output = f.run(&args);

        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(f.calls().is_empty(), "{args:?}: {:?}", f.calls());
    }
}

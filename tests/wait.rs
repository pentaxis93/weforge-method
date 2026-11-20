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

//! `gc weforge-method close build` removes what a merged build left. Each
//! scenario runs through the launcher `commands/close/run.sh`, which finds the
//! program by name, with the test double standing in for `gc` and
//! `weforge-forge` (answers mode) and real `git` on a temporary repository
//! whose `origin` is a bare repository standing for the forge's storage.
//!
//! The store's answers are reduced: `bd show` is the one-element array `bd
//! 1.3.2` prints, and `convoy status --json` is the shape Gas City v1.5.1's
//! `writeConvoyStatusJSON` writes (`tests/fixtures/close/convoy-status.json`),
//! whose children carry no `work_dir`, so each member is shown for its own.

mod support;

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

const RIG: &str = "rig";
const ROOT: &str = "root-1";
const HELPER: &str = "helper-1";
const CONVOY: &str = "convoy-1";
const PART: &str = "part-1";
const PROPOSAL: &str = "proposal-1";
const MEMBERS: [&str; 2] = ["item-a", "item-b"];
const BRANCH: &str = "publish-clean-close";
const NOW: &str = "2026-11-20T08:00:00Z";

/// Real git in `dir`, with an identity so that commits work anywhere.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=Close Test", "-c", "user.email=close@test"])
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

struct Fixture {
    h: Harness,
    /// The rig's repository on `main`, `worktrees` a link into `store`.
    repo: PathBuf,
    /// The city.
    city: PathBuf,
    /// The bare repository standing for the forge's storage.
    forge: PathBuf,
    /// The delivery worktree on `BRANCH`, by the real path of its directory.
    delivery: PathBuf,
    /// The item worktrees, detached, in the convoy's order.
    items: Vec<PathBuf>,
    /// The build's working directory, `weforge-build.<slug>.<n>`.
    artifact_root: PathBuf,
    /// `main` before the build, the commit the proposal was tested at, and the
    /// commit the forge merged it as (a merge of the two).
    first: String,
    tested: String,
    merged: String,
    answers: Map<String, Value>,
    env: HashMap<String, String>,
}

impl Fixture {
    /// A delivery worktree with one commit past `main` on `BRANCH`, two item
    /// worktrees, a parked ref under the first, and the build's working
    /// directory holding a report; the forge's default branch has taken the
    /// delivery commit by a merge commit: a merged build.
    fn merged() -> Fixture {
        Fixture::build(false)
    }

    /// A merged build whose working directory is inside the checkout, holding
    /// a tracked file and an untracked report.
    fn inside_checkout() -> Fixture {
        Fixture::build(true)
    }

    fn build(inside: bool) -> Fixture {
        let h = Harness::new();
        h.link("gc");
        h.link("weforge-forge");
        let root = h.root.path().canonicalize().unwrap();
        let repo = root.join("repo");
        fs::create_dir(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        fs::write(repo.join("README.md"), "the repository\n").unwrap();
        fs::create_dir(repo.join("evidence")).unwrap();
        fs::write(repo.join("evidence/kept.md"), "tracked\n").unwrap();
        git(&repo, &["add", "README.md", "evidence/kept.md"]);
        git(&repo, &["commit", "-q", "-m", "First"]);
        let first = git(&repo, &["rev-parse", "HEAD"]);
        let store = root.join("store");
        fs::create_dir_all(store.join("repo")).unwrap();
        symlink(store.join("repo"), repo.join("worktrees")).unwrap();
        let city = root.join("city");
        fs::create_dir_all(city.join(".gc")).unwrap();

        let forge = root.join("forge.git");
        git(&root, &["init", "-q", "--bare", "-b", "main", "forge.git"]);
        git(&repo, &["remote", "add", "origin", forge.to_str().unwrap()]);

        let worktrees = store.join("repo");
        let delivery = worktrees.join("weforge-method.clean-close.1");
        git(
            &repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                BRANCH,
                delivery.to_str().unwrap(),
            ],
        );
        fs::write(delivery.join("work.txt"), "the build's work\n").unwrap();
        git(&delivery, &["add", "work.txt"]);
        git(&delivery, &["commit", "-q", "-m", "Second"]);
        let tested = git(&delivery, &["rev-parse", "HEAD"]);
        let merged = git(
            &repo,
            &[
                "commit-tree",
                &format!("{tested}^{{tree}}"),
                "-p",
                &first,
                "-p",
                &tested,
                "-m",
                "Merge",
            ],
        );
        git(&repo, &["push", "-q", "origin", "main", BRANCH]);
        git(
            &repo,
            &["push", "-q", "origin", &format!("{merged}:refs/heads/main")],
        );

        let items: Vec<PathBuf> = MEMBERS.iter().map(|id| worktrees.join(id)).collect();
        for item in &items {
            git(
                &repo,
                &["worktree", "add", "-q", "--detach", item.to_str().unwrap()],
            );
        }
        git(
            &repo,
            &[
                "update-ref",
                &format!("refs/weforge/parked/{}/stash", MEMBERS[0]),
                &first,
            ],
        );
        let artifact_root = if inside {
            repo.join("evidence")
        } else {
            worktrees.join("weforge-build.clean-close.1")
        };
        fs::create_dir_all(&artifact_root).unwrap();
        fs::write(artifact_root.join("report.md"), "evidence\n").unwrap();

        let mut f = Fixture {
            h,
            repo,
            city,
            forge,
            delivery,
            items,
            artifact_root,
            first,
            tested,
            merged,
            answers: Map::new(),
            env: HashMap::new(),
        };
        f.env.insert("WEFORGE_CLOSE_LOOK_AGAIN".into(), "1".into());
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
        let mut full = vec!["--city".to_string(), self.city.display().to_string()];
        full.extend(args.iter().map(|arg| arg.to_string()));
        self.expect("gc", &full, stdout, code);
    }

    fn forge(&mut self, args: &[&str], stdout: &str, code: i64) {
        let mut full = vec!["--repo".to_string(), self.repo.display().to_string()];
        full.extend(args.iter().map(|arg| arg.to_string()));
        self.expect("weforge-forge", &full, stdout, code);
    }

    /// `gc bd --rig rig show <id> --json` answers `metadata` as bd prints it.
    fn show(&mut self, id: &str, metadata: Value) {
        let shown = json!([{"id": id, "metadata": metadata}]).to_string();
        self.gc(&["bd", "--rig", RIG, "show", id, "--json"], &shown, 0);
    }

    /// The part as `bd show` prints it, its record `status`.
    fn show_part(&mut self, status: &str) {
        let shown = json!([{"id": PART, "status": status, "metadata": {}}]).to_string();
        self.gc(&["bd", "--rig", RIG, "show", PART, "--json"], &shown, 0);
    }

    /// The build root and the helper root as `bd show` prints them.
    fn read_records(&mut self) {
        self.show(ROOT, json!({"weforge.publish.helper_root": HELPER}));
        self.show(
            HELPER,
            json!({
                "weforge.forge.propose.id": PROPOSAL,
                "weforge.publish.tested_commit": self.tested,
                "weforge.publish.repository": self.repo.display().to_string(),
                "weforge.publish.worktree": self.delivery.display().to_string(),
                "weforge.publish.branch": BRANCH,
                "weforge.publish.part": PART,
                "weforge.publish.convoy": CONVOY,
                "weforge.publish.artifact_root": self.artifact_root.display().to_string(),
            }),
        );
    }

    /// The build root and the helper root of a build whose publish ended at
    /// `proposed`, as `bd show` prints them.
    fn read_proposed(&mut self) {
        self.show(ROOT, json!({"weforge.publish.helper_root": HELPER}));
        self.show(
            HELPER,
            json!({
                "gc.build.publish_reason": "proposed",
                "weforge.forge.propose.id": PROPOSAL,
                "weforge.publish.tested_commit": self.tested,
                "weforge.publish.repository": self.repo.display().to_string(),
                "weforge.publish.worktree": self.delivery.display().to_string(),
                "weforge.publish.branch": BRANCH,
                "weforge.publish.part": PART,
                "weforge.publish.convoy": CONVOY,
                "weforge.publish.artifact_root": self.artifact_root.display().to_string(),
            }),
        );
    }

    /// The part as `bd show` prints it for the record read: open, holding `metadata`.
    fn show_part_holding(&mut self, metadata: Value) {
        self.show(PART, metadata);
    }

    /// The arguments of the write of the wait's record on the part.
    fn record_args(set: &[(&str, String)]) -> Vec<String> {
        let mut args: Vec<String> = ["bd", "--rig", RIG, "update", PART]
            .iter()
            .map(|arg| arg.to_string())
            .collect();
        for (key, value) in set {
            args.push("--set-metadata".into());
            args.push(format!("{key}={value}"));
        }
        args
    }

    /// The write of the wait's record, answered done.
    fn expect_record(&mut self, set: &[(&str, String)]) {
        let args = Fixture::record_args(set);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        self.gc(&args, "", 0);
    }

    fn record_call(&self, set: &[(&str, String)]) -> (String, Vec<String>) {
        let args = Fixture::record_args(set);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        self.gc_call(&args)
    }

    /// Every key the record of a build that proposed is first written with, in
    /// the order Decision 5 lists them.
    fn full_record(&self) -> Vec<(&'static str, String)> {
        vec![
            ("weforge.wait.proposal", PROPOSAL.to_string()),
            ("weforge.wait.repository", self.repo.display().to_string()),
            ("weforge.wait.since", NOW.to_string()),
            ("weforge.wait.build", ROOT.to_string()),
            ("weforge.wait.heads", self.tested.clone()),
        ]
    }

    /// The calls up to the read of the proposal of a build that proposed.
    fn proposed_calls(&self) -> Vec<(String, Vec<String>)> {
        vec![
            self.gc_call(&["bd", "--rig", RIG, "show", ROOT, "--json"]),
            self.gc_call(&["bd", "--rig", RIG, "show", HELPER, "--json"]),
            self.gc_call(&["bd", "--rig", RIG, "show", PART, "--json"]),
        ]
    }

    /// The proposal's state, `status` and the merge commit when merged.
    fn state(&mut self, status: &str) {
        let state = json!({
            "status": status,
            "head": self.tested,
            "merged_commit": if status == "merged" { self.merged.as_str() } else { "" },
            "ci": "pass",
        })
        .to_string();
        self.forge(&["state", PROPOSAL], &state, 0);
    }

    fn default_branch(&mut self) {
        let head = json!({"branch": "main", "head": self.merged}).to_string();
        self.forge(&["default-branch"], &head, 0);
    }

    /// The convoy as `convoy status` prints it, `status` its record, and each
    /// member as `bd show` prints it.
    fn convoy(&mut self, status: &str) {
        let text = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/close/convoy-status.json"),
        )
        .unwrap();
        let mut answer: Value = serde_json::from_str(&text).unwrap();
        answer["convoy"]["status"] = json!(status);
        self.gc(
            &["convoy", "--rig", RIG, "status", CONVOY, "--json"],
            &answer.to_string(),
            0,
        );
        for (id, item) in MEMBERS.iter().zip(self.items.clone()) {
            self.show(id, json!({"work_dir": item.display().to_string()}));
        }
    }

    /// Every answer of a close that finds the build merged and everything
    /// there, in the order the program asks, the part's tasks all closed.
    fn whole_close(&mut self) {
        self.read_records();
        self.state("merged");
        self.default_branch();
        self.convoy("open");
        self.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
        self.show_part("open");
        self.list_part(&["closed", "closed"]);
        let reason = format!("Merged as {}", self.merged);
        self.gc(
            &["bd", "--rig", RIG, "close", PART, "--reason", &reason],
            "",
            0,
        );
    }

    /// `bd list --parent` for the part, its tasks with these statuses.
    fn list_part(&mut self, statuses: &[&str]) {
        let children: Vec<Value> = statuses
            .iter()
            .enumerate()
            .map(|(n, status)| json!({"id": format!("task-{n}"), "status": status}))
            .collect();
        self.gc(
            &[
                "bd", "--rig", RIG, "list", "--parent", PART, "--all", "--json", "-n", "0",
            ],
            &Value::Array(children).to_string(),
            0,
        );
    }

    fn city_arg(&self) -> String {
        self.city.display().to_string()
    }

    fn gc_call(&self, rest: &[&str]) -> (String, Vec<String>) {
        let city = self.city_arg();
        let mut args = vec!["--city", city.as_str()];
        args.extend(rest);
        call("gc", &args)
    }

    fn forge_call(&self, rest: &[&str]) -> (String, Vec<String>) {
        let repo = self.repo.display().to_string();
        let mut args = vec!["--repo", repo.as_str()];
        args.extend(rest);
        call("weforge-forge", &args)
    }

    /// The calls of a close up to and including the member worktrees' records.
    fn read_calls(&self) -> Vec<(String, Vec<String>)> {
        vec![
            self.gc_call(&["bd", "--rig", RIG, "show", ROOT, "--json"]),
            self.gc_call(&["bd", "--rig", RIG, "show", HELPER, "--json"]),
            self.forge_call(&["state", PROPOSAL]),
            self.forge_call(&["default-branch"]),
            self.gc_call(&["convoy", "--rig", RIG, "status", CONVOY, "--json"]),
            self.gc_call(&["bd", "--rig", RIG, "show", MEMBERS[0], "--json"]),
            self.gc_call(&["bd", "--rig", RIG, "show", MEMBERS[1], "--json"]),
        ]
    }

    /// The calls `whole_close` answers.
    fn whole_calls(&self) -> Vec<(String, Vec<String>)> {
        let reason = format!("Merged as {}", self.merged);
        let mut calls = self.read_calls();
        calls.extend([
            self.gc_call(&["convoy", "--rig", RIG, "close", CONVOY]),
            self.gc_call(&["bd", "--rig", RIG, "show", PART, "--json"]),
            self.gc_call(&[
                "bd", "--rig", RIG, "list", "--parent", PART, "--all", "--json", "-n", "0",
            ]),
            self.gc_call(&["bd", "--rig", RIG, "close", PART, "--reason", &reason]),
        ]);
        calls
    }

    fn run(&self, args: &[&str]) -> Output {
        let fixture = self.h.root.path().join("fixture.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        // The double's links come first; the directory the crate builds into
        // holds `weforge-close`, found by the launcher on `PATH`, and also the
        // real `weforge-forge`, which must not shadow the double's.
        let bin = self.h.bin.display().to_string();
        let rest = std::env::var("PATH").unwrap_or_default();
        let built = option_env!("CARGO_BIN_EXE_weforge-close")
            .map(|program| Path::new(program).parent().unwrap().display().to_string())
            .unwrap_or_default();
        env.insert("PATH".into(), format!("{bin}:{built}:{rest}"));
        env.insert("GC_CITY".into(), self.city.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        env.extend(self.env.clone());
        Command::new("sh")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/close/run.sh"))
            .args(args)
            .current_dir(self.h.root.path())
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

    fn branches(&self) -> Vec<String> {
        git(&self.repo, &["branch", "--format=%(refname:short)"])
            .lines()
            .map(String::from)
            .collect()
    }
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

/// The index of the line `wanted` in `lines`, failing the test when it is absent.
fn line_at(lines: &[String], wanted: &str) -> usize {
    lines
        .iter()
        .position(|line| line == wanted)
        .unwrap_or_else(|| panic!("no line {wanted:?} in {lines:#?}"))
}

#[test]
fn a_merged_build_leaves_nothing() {
    let mut f = Fixture::merged();
    f.whole_close();

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let parked = format!("refs/weforge/parked/{}/stash", MEMBERS[0]);
    let order = [
        format!(
            "moved: {} {}..{}",
            f.repo.display(),
            &f.first[..12],
            &f.merged[..12]
        ),
        format!("removed: worktree {}", f.delivery.display()),
        format!("removed: branch {BRANCH}"),
        format!("removed: worktree {}", f.items[0].display()),
        format!("removed: parked-ref {parked}"),
        format!("removed: worktree {}", f.items[1].display()),
        format!("removed: working-directory {}", f.artifact_root.display()),
        format!("closed: convoy {CONVOY}"),
        format!("closed: part {PART}"),
    ];
    let at: Vec<usize> = order.iter().map(|line| line_at(&lines, line)).collect();
    assert!(
        at.windows(2).all(|pair| pair[0] < pair[1]),
        "the steps ran out of order: {lines:#?}"
    );

    // The only calls are the ones the steps make, the member worktrees read
    // one by one because the convoy's answer does not carry them.
    assert_eq!(f.calls(), f.whole_calls());

    // Every worktree and the working directory are gone, and git lists none.
    for path in [&f.delivery, &f.items[0], &f.items[1], &f.artifact_root] {
        assert!(!path.exists(), "{} remains", path.display());
    }
    let listed = git(&f.repo, &["worktree", "list", "--porcelain"]);
    assert_eq!(listed.matches("worktree ").count(), 1, "{listed}");
    // The delivery branch and the parked ref are deleted.
    assert_eq!(f.branches(), ["main"]);
    assert_eq!(git(&f.repo, &["for-each-ref", "refs/weforge/parked"]), "");
    // The checkout is level with the merged commit, and the forge's storage
    // is as the test left it.
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.merged);
    assert_eq!(git(&f.forge, &["rev-parse", "refs/heads/main"]), f.merged);
}

#[test]
fn an_unmerged_build_is_refused_and_nothing_changes() {
    let mut f = Fixture::merged();
    f.read_records();
    f.state("open");

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), Vec::<String>::new());
    let message = stderr(&output);
    assert!(message.contains(PROPOSAL), "{message}");
    assert!(message.contains(&f.tested), "{message}");
    assert_eq!(f.calls(), f.read_calls()[..3].to_vec());
    for path in [&f.delivery, &f.items[0], &f.items[1], &f.artifact_root] {
        assert!(path.exists(), "{} is gone", path.display());
    }
    assert_eq!(f.branches(), ["main", BRANCH]);
    assert_ne!(
        git(&f.repo, &["for-each-ref", "refs/weforge/parked"]),
        "",
        "the parked ref was removed"
    );
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.first);
}

#[test]
fn a_part_with_an_open_task_records_the_merge_and_stays_open() {
    let mut f = Fixture::merged();
    f.read_records();
    f.state("merged");
    f.default_branch();
    f.convoy("open");
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
    f.show_part("open");
    f.list_part(&["closed", "open"]);
    let commit = format!("weforge.close.merged_commit={}", f.merged);
    f.gc(
        &[
            "bd",
            "--rig",
            RIG,
            "update",
            PART,
            "--set-metadata",
            &commit,
            "--set-metadata",
            "weforge.close.merged_at=2026-11-15T01:02:03Z",
        ],
        "",
        0,
    );
    f.env
        .insert("WEFORGE_NOW".into(), "2026-11-15T01:02:03Z".into());

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!("recorded: part {PART} weforge.close.merged_commit"),
    );
    line_at(&lines, &format!("closed: convoy {CONVOY}"));
    assert!(
        !lines.iter().any(|line| line.starts_with("closed: part")),
        "{lines:#?}"
    );
    // No close of the part was asked for: the double fails an unexpected call.
    let calls = f.calls();
    assert!(
        !calls.iter().any(
            |(_, args)| args.contains(&"close".to_string()) && args.contains(&PART.to_string())
        ),
        "{calls:#?}"
    );
}

#[test]
fn a_delivery_branch_at_another_tip_is_left() {
    let mut f = Fixture::merged();
    f.whole_close();
    fs::write(f.delivery.join("later.txt"), "after the test\n").unwrap();
    git(&f.delivery, &["add", "later.txt"]);
    git(&f.delivery, &["commit", "-q", "-m", "Later"]);
    let tip = git(&f.delivery, &["rev-parse", "HEAD"]);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: branch {BRANCH}: its tip {} is not the tested commit",
            &tip[..12]
        ),
    );
    line_at(
        &lines,
        &format!("removed: worktree {}", f.delivery.display()),
    );
    assert!(!f.delivery.exists());
    assert_eq!(f.branches(), ["main", BRANCH]);
    assert_eq!(git(&f.repo, &["rev-parse", BRANCH]), tip);
}

#[test]
fn an_artifact_root_inside_the_checkout_loses_only_untracked_files() {
    let mut f = Fixture::inside_checkout();
    fs::write(f.artifact_root.join("report.md"), "evidence\n").unwrap();
    fs::create_dir(f.artifact_root.join("nested")).unwrap();
    fs::write(f.artifact_root.join("nested/ignored.log"), "x\n").unwrap();
    fs::write(f.repo.join(".gitignore"), "*.log\n").unwrap();
    f.whole_close();

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "removed: report {}",
            f.artifact_root.join("report.md").display()
        ),
    );
    assert!(
        !lines
            .iter()
            .any(|line| line.starts_with("removed: working-directory")),
        "{lines:#?}"
    );
    assert!(f.artifact_root.join("kept.md").is_file());
    assert!(!f.artifact_root.join("report.md").exists());
    assert!(!f.artifact_root.join("nested").exists());
    assert_eq!(
        git(&f.repo, &["status", "--porcelain", "--untracked-files=no"]),
        ""
    );
}

#[test]
fn an_item_worktree_with_uncommitted_files_is_removed() {
    let mut f = Fixture::merged();
    f.whole_close();
    fs::write(f.items[0].join("scratch.txt"), "untracked\n").unwrap();
    fs::write(f.items[1].join("staged.txt"), "staged\n").unwrap();
    git(&f.items[1], &["add", "staged.txt"]);
    fs::write(f.items[1].join("README.md"), "changed\n").unwrap();

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!("removed: worktree {}", f.items[0].display()),
    );
    line_at(
        &lines,
        &format!("removed: worktree {}", f.items[1].display()),
    );
    assert!(!f.items[0].exists() && !f.items[1].exists());
}

#[test]
fn a_failed_step_does_not_stop_the_rest() {
    let mut f = Fixture::merged();
    f.read_records();
    f.state("merged");
    f.default_branch();
    // The first member's record cannot be read.
    let status = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/close/convoy-status.json"),
    )
    .unwrap();
    f.gc(
        &["convoy", "--rig", RIG, "status", CONVOY, "--json"],
        &status,
        0,
    );
    f.gc(&["bd", "--rig", RIG, "show", MEMBERS[0], "--json"], "", 1);
    f.show(
        MEMBERS[1],
        json!({"work_dir": f.items[1].display().to_string()}),
    );
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
    f.show_part("open");
    f.list_part(&["closed"]);
    let reason = format!("Merged as {}", f.merged);
    f.gc(
        &["bd", "--rig", RIG, "close", PART, "--reason", &reason],
        "",
        0,
    );

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stderr(&output).contains(MEMBERS[0]), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!("removed: worktree {}", f.items[1].display()),
    );
    line_at(&lines, &format!("closed: convoy {CONVOY}"));
    line_at(&lines, &format!("closed: part {PART}"));
    assert!(f.items[0].exists(), "the unread member's worktree is kept");
    assert!(!f.items[1].exists());
}

#[test]
fn a_failed_default_branch_read_fails_the_checkout_step_alone() {
    let mut f = Fixture::merged();
    f.read_records();
    f.state("merged");
    f.forge(&["default-branch"], "", 1);
    f.convoy("open");
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
    f.show_part("open");
    f.list_part(&["closed", "closed"]);
    let reason = format!("Merged as {}", f.merged);
    f.gc(
        &["bd", "--rig", RIG, "close", PART, "--reason", &reason],
        "",
        0,
    );

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("close build: checkout:"),
        "{}",
        stderr(&output)
    );
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!("removed: worktree {}", f.delivery.display()),
    );
    line_at(&lines, &format!("closed: convoy {CONVOY}"));
    line_at(&lines, &format!("closed: part {PART}"));
    assert!(!f.delivery.exists());
    assert!(f.items.iter().all(|item| !item.exists()));
}

#[test]
fn a_second_run_reports_the_rest_as_gone() {
    let mut f = Fixture::merged();
    f.whole_close();
    let first = f.run(&["build", ROOT, "--rig", RIG]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    let before = f.calls().len();

    f.answers.clear();
    f.read_records();
    f.state("merged");
    f.default_branch();
    f.convoy("closed");
    f.show_part("closed");

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    for wanted in [
        format!("gone: worktree {}", f.delivery.display()),
        format!("gone: branch {BRANCH}"),
        format!("gone: worktree {}", f.items[0].display()),
        format!("gone: worktree {}", f.items[1].display()),
        format!("gone: working-directory {}", f.artifact_root.display()),
        format!("gone: convoy {CONVOY}"),
        format!("gone: part {PART}"),
    ] {
        line_at(&lines, &wanted);
    }
    assert!(
        !lines
            .iter()
            .any(|line| line.starts_with("removed:") || line.starts_with("closed:")),
        "{lines:#?}"
    );
    let mut expected = f.read_calls();
    expected.push(f.gc_call(&["bd", "--rig", RIG, "show", PART, "--json"]));
    assert_eq!(f.calls()[before..].to_vec(), expected);
}

#[test]
fn discard_withdraws_the_proposal_and_leaves_the_part() {
    let mut f = Fixture::merged();
    f.read_records();
    f.state("open");
    f.forge(
        &["delete", PROPOSAL],
        &json!({"deleted": true}).to_string(),
        0,
    );
    f.default_branch();
    f.convoy("open");
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
    // The delivery branch is at a tip that is not the tested commit.
    fs::write(f.delivery.join("later.txt"), "unmerged\n").unwrap();
    git(&f.delivery, &["add", "later.txt"]);
    git(&f.delivery, &["commit", "-q", "-m", "Later"]);

    let output = f.run(&["build", ROOT, "--rig", RIG, "--discard"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let withdrawn = line_at(&lines, &format!("removed: proposal {PROPOSAL}"));
    let worktree = line_at(
        &lines,
        &format!("removed: worktree {}", f.delivery.display()),
    );
    line_at(&lines, &format!("removed: branch {BRANCH}"));
    line_at(&lines, &format!("closed: convoy {CONVOY}"));
    line_at(
        &lines,
        &format!("left: part {PART}: discarded work; the part is the Mayor's"),
    );
    assert!(withdrawn < worktree, "{lines:#?}");
    // The withdrawal is the third call: before the head is read or anything is removed.
    let calls = f.calls();
    assert_eq!(calls[2], f.forge_call(&["state", PROPOSAL]));
    assert_eq!(calls[3], f.forge_call(&["delete", PROPOSAL]));
    assert!(
        !calls.iter().any(|(_, args)| args.contains(&"list".to_string())
            && args.contains(&PART.to_string())),
        "{calls:#?}"
    );
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn a_checkout_past_the_forge_s_head_is_left_with_its_reason_under_discard() {
    let mut f = Fixture::merged();
    f.read_records();
    f.state("open");
    f.forge(
        &["delete", PROPOSAL],
        &json!({"deleted": true}).to_string(),
        0,
    );
    f.default_branch();
    f.convoy("open");
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
    // The target is the forge's head, which the checkout already holds, with
    // a commit of its own past it.
    git(&f.repo, &["merge", "-q", "--ff-only", &f.merged]);
    git(&f.repo, &["commit", "-q", "--allow-empty", "-m", "Local"]);
    let local = git(&f.repo, &["rev-parse", "HEAD"]);

    let output = f.run(&["build", ROOT, "--rig", RIG, "--discard"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: checkout {}: it has commits past {}",
            f.repo.display(),
            &f.merged[..12]
        ),
    );
    assert!(
        !lines.iter().any(|line| line.starts_with("moved:")),
        "{lines:#?}"
    );
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), local);
}

#[test]
fn a_checkout_past_the_merged_commit_holds_it_and_nothing_is_said() {
    let mut f = Fixture::merged();
    f.whole_close();
    // Another merge landed first: the checkout is a commit past this build's.
    git(&f.repo, &["merge", "-q", "--ff-only", &f.merged]);
    git(&f.repo, &["commit", "-q", "--allow-empty", "-m", "Later"]);
    let later = git(&f.repo, &["rev-parse", "HEAD"]);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let checkout = f.repo.display().to_string();
    assert!(
        !lines
            .iter()
            .any(|line| line.contains(&checkout) && !line.starts_with("removed:")),
        "{lines:#?}"
    );
    line_at(&lines, &format!("closed: part {PART}"));
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), later);
}

#[test]
fn a_checkout_with_a_tracked_change_is_left() {
    let mut f = Fixture::merged();
    f.whole_close();
    fs::write(f.repo.join("README.md"), "an unsaved edit\n").unwrap();

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: checkout {}: it has changes to tracked files",
            f.repo.display()
        ),
    );
    // The later steps ran, and the edit is untouched at the old commit.
    line_at(&lines, &format!("closed: part {PART}"));
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.first);
    assert_eq!(
        fs::read_to_string(f.repo.join("README.md")).unwrap(),
        "an unsaved edit\n"
    );
}

fn waits_line() -> String {
    format!("waits: part {PART}: proposal {PROPOSAL}")
}

#[test]
fn an_open_proposed_build_writes_the_record_and_removes_nothing() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_proposed();
    f.show_part_holding(json!({}));
    let record = f.full_record();
    f.expect_record(&record);
    f.state("open");

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [waits_line()]);
    // The record is written from the helper's values before the forge is read,
    // and nothing else is asked: no convoy, no member, no default branch.
    let mut expected = f.proposed_calls();
    expected.push(f.record_call(&record));
    expected.push(f.forge_call(&["state", PROPOSAL]));
    assert_eq!(f.calls(), expected);
    for path in [&f.delivery, &f.items[0], &f.items[1], &f.artifact_root] {
        assert!(path.exists(), "{} is gone", path.display());
    }
    assert_eq!(f.branches(), ["main", BRANCH]);
    assert_ne!(
        git(&f.repo, &["for-each-ref", "refs/weforge/parked"]),
        "",
        "the parked ref was removed"
    );
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.first);
}

#[test]
fn run_again_it_writes_nothing_and_says_the_same() {
    let mut f = Fixture::merged();
    f.env
        .insert("WEFORGE_NOW".into(), "2026-11-20T09:00:00Z".into());
    f.read_proposed();
    // The record the first run wrote, with its own `since`.
    f.show_part_holding(json!({
        "weforge.wait.proposal": PROPOSAL,
        "weforge.wait.repository": f.repo.display().to_string(),
        "weforge.wait.since": NOW,
        "weforge.wait.build": ROOT,
        "weforge.wait.heads": f.tested,
    }));
    f.state("open");

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [waits_line()]);
    let mut expected = f.proposed_calls();
    expected.push(f.forge_call(&["state", PROPOSAL]));
    assert_eq!(f.calls(), expected);
}

#[test]
fn a_proposal_merged_before_the_close_keeps_its_record_and_closes() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_proposed();
    f.show_part_holding(json!({}));
    let record = f.full_record();
    f.expect_record(&record);
    f.state("merged");
    f.default_branch();
    f.convoy("open");
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
    f.show_part("open");
    f.list_part(&["closed", "closed"]);
    let reason = format!("Merged as {}", f.merged);
    f.gc(
        &["bd", "--rig", RIG, "close", PART, "--reason", &reason],
        "",
        0,
    );

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    assert!(
        !lines.iter().any(|line| line.starts_with("waits:")),
        "{lines:#?}"
    );
    line_at(&lines, &format!("closed: part {PART}"));
    // The close is today's, with the record written first and never removed.
    let mut expected = f.whole_calls();
    expected.splice(
        2..2,
        [
            f.gc_call(&["bd", "--rig", RIG, "show", PART, "--json"]),
            f.record_call(&record),
        ],
    );
    assert_eq!(f.calls(), expected);
    assert!(!f.delivery.exists());
}

#[test]
fn an_unreadable_forge_still_leaves_the_record() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_proposed();
    f.show_part_holding(json!({}));
    let record = f.full_record();
    f.expect_record(&record);
    f.forge(&["state", PROPOSAL], "", 1);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), Vec::<String>::new());
    let mut expected = f.proposed_calls();
    expected.push(f.record_call(&record));
    expected.push(f.forge_call(&["state", PROPOSAL]));
    assert_eq!(f.calls(), expected);
    for path in [&f.delivery, &f.items[0], &f.items[1], &f.artifact_root] {
        assert!(path.exists(), "{} is gone", path.display());
    }
}

#[test]
fn an_open_proposal_not_proposed_is_refused_as_today() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.show(ROOT, json!({"weforge.publish.helper_root": HELPER}));
    f.show(
        HELPER,
        json!({
            "gc.build.publish_reason": "merged",
            "weforge.forge.propose.id": PROPOSAL,
            "weforge.publish.tested_commit": f.tested,
            "weforge.publish.repository": f.repo.display().to_string(),
            "weforge.publish.worktree": f.delivery.display().to_string(),
            "weforge.publish.branch": BRANCH,
            "weforge.publish.part": PART,
            "weforge.publish.convoy": CONVOY,
            "weforge.publish.artifact_root": f.artifact_root.display().to_string(),
        }),
    );
    f.state("open");

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), Vec::<String>::new());
    let message = stderr(&output);
    assert!(message.contains(PROPOSAL), "{message}");
    assert!(message.contains(&f.tested), "{message}");
    // No part is read and no record written.
    assert_eq!(f.calls(), f.read_calls()[..3].to_vec());
}

#[test]
fn a_part_with_a_record_keeps_its_other_keys() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_proposed();
    // A hand recorded the wait first: its proposal, repository, time and head.
    let earlier = "1111111111111111111111111111111111111111";
    f.show_part_holding(json!({
        "weforge.wait.proposal": PROPOSAL,
        "weforge.wait.repository": f.repo.display().to_string(),
        "weforge.wait.since": "2026-11-19T01:00:00Z",
        "weforge.wait.heads": earlier,
    }));
    // Only what is missing is written: the build, and the tested commit added
    // to the heads the hand held.
    let missing = vec![
        ("weforge.wait.build", ROOT.to_string()),
        ("weforge.wait.heads", format!("{earlier} {}", f.tested)),
    ];
    f.expect_record(&missing);
    f.state("open");

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [waits_line()]);
    let mut expected = f.proposed_calls();
    expected.push(f.record_call(&missing));
    expected.push(f.forge_call(&["state", PROPOSAL]));
    assert_eq!(f.calls(), expected);
}

#[test]
fn a_discard_writes_no_record() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_proposed();
    f.state("open");
    f.forge(
        &["delete", PROPOSAL],
        &json!({"deleted": true}).to_string(),
        0,
    );
    f.default_branch();
    f.convoy("open");
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);

    let output = f.run(&["build", ROOT, "--rig", RIG, "--discard"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("removed: proposal {PROPOSAL}"));
    assert!(
        !lines.iter().any(|line| line.starts_with("waits:")),
        "{lines:#?}"
    );
    // The part is neither read nor written: the withdrawal follows the helper
    // at once, as it does for a build that recorded no reason.
    let calls = f.calls();
    assert_eq!(calls[2], f.forge_call(&["state", PROPOSAL]));
    assert_eq!(calls[3], f.forge_call(&["delete", PROPOSAL]));
    assert!(
        !calls
            .iter()
            .any(|(tool, args)| tool == "gc" && args.contains(&"update".to_string())),
        "{calls:#?}"
    );
}

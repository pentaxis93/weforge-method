//! `gc weforge-method close build` removes what a merged build left. Each
//! scenario runs through the launcher `commands/close/run.sh`, which finds the
//! program by name, with the test double standing in for `gc` and
//! `weforge-forge` (answers mode) and real `git` on a temporary repository
//! whose `origin` is a bare repository standing for the forge's storage.
//!
//! The store's answers are reduced: `bd show` is the one-element array `bd
//! 1.3.2` prints, and a convoy's is the shape it prints for one
//! (`tests/fixtures/close/convoy-show.json`), each bead the convoy tracks
//! given whole among its dependencies, so that its `work_dir` is read there.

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

    /// The proposal's state, `status` and the merge commit when merged, as the
    /// close reads it: with `--fetch`, so that the head is in the repository.
    fn state(&mut self, status: &str) {
        let state = self.state_answer(status);
        self.forge(&["state", PROPOSAL, "--fetch"], &state, 0);
    }

    /// The same state as a `--discard` reads it: the status alone, no fetch.
    fn state_discarded(&mut self, status: &str) {
        let state = self.state_answer(status);
        self.forge(&["state", PROPOSAL], &state, 0);
    }

    fn state_answer(&self, status: &str) -> String {
        json!({
            "status": status,
            "head": self.tested,
            "merged_commit": if status == "merged" { self.merged.as_str() } else { "" },
            "ci": "pass",
        })
        .to_string()
    }

    fn default_branch(&mut self) {
        let head = json!({"branch": "main", "head": self.merged}).to_string();
        self.forge(&["default-branch"], &head, 0);
    }

    /// A commit on `base` that adds the file `name`, made in a scratch worktree
    /// that is removed again; the commit stays in the repository.
    fn commit_on(&self, base: &str, name: &str) -> String {
        let dir = self.h.root.path().join(format!("scratch-{name}"));
        git(
            &self.repo,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                dir.to_str().unwrap(),
                base,
            ],
        );
        fs::write(dir.join(name), format!("{name}\n")).unwrap();
        git(&dir, &["add", name]);
        git(&dir, &["commit", "-q", "-m", name]);
        let commit = git(&dir, &["rev-parse", "HEAD"]);
        git(
            &self.repo,
            &["worktree", "remove", "--force", dir.to_str().unwrap()],
        );
        commit
    }

    /// A commit with the tree of `tree_from` and these parents, which the
    /// forge's default branch takes in place of what it held.
    fn land(&self, tree_from: &str, parents: &[&str]) -> String {
        let tree = format!("{tree_from}^{{tree}}");
        let mut args = vec!["commit-tree", tree.as_str()];
        for parent in parents {
            args.extend(["-p", parent]);
        }
        args.extend(["-m", "Landed"]);
        let commit = git(&self.repo, &args);
        git(
            &self.repo,
            &[
                "push",
                "-q",
                "-f",
                "origin",
                &format!("{commit}:refs/heads/main"),
            ],
        );
        commit
    }

    /// The forge says the proposal merged with this `head` as `merge`, and the
    /// default branch is at `default`.
    fn merged_as(&mut self, head: &str, merge: &str, default: &str) {
        let state = json!({
            "status": "merged",
            "head": head,
            "merged_commit": merge,
            "ci": "pass",
        })
        .to_string();
        self.forge(&["state", PROPOSAL, "--fetch"], &state, 0);
        let answer = json!({"branch": "main", "head": default}).to_string();
        self.forge(&["default-branch"], &answer, 0);
    }

    /// The rest of a close that finds the merge: the part as `bd show` prints
    /// it holding `held`, the convoy, nobody at work, the record written, and
    /// the part's tasks; the part is closed where `closes`.
    fn rest_of_close(
        &mut self,
        held: Value,
        record: &[(&str, String)],
        tasks: &[&str],
        closes: bool,
    ) {
        self.env.insert("WEFORGE_NOW".into(), NOW.into());
        let shown = json!([{"id": PART, "status": "open", "metadata": held}]).to_string();
        self.gc(&["bd", "--rig", RIG, "show", PART, "--json"], &shown, 0);
        self.convoy("open");
        self.nobody_works();
        self.expect_record(record);
        self.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
        self.list_part(tasks);
        if closes {
            let reason = format!("Merged as {}", self.merged_commit_of(record));
            self.gc(
                &["bd", "--rig", RIG, "close", PART, "--reason", &reason],
                "",
                0,
            );
        }
    }

    /// The merged commit a record names.
    fn merged_commit_of(&self, record: &[(&str, String)]) -> String {
        record
            .iter()
            .find(|(key, _)| *key == "weforge.close.merged_commit")
            .map(|(_, value)| value.clone())
            .unwrap()
    }

    /// The facts of a merge as the close writes them.
    fn merge_facts(merge: &str, head: &str, as_tested: &str) -> Vec<(&'static str, String)> {
        vec![
            ("weforge.close.merged_commit", merge.to_string()),
            ("weforge.close.merged_at", NOW.to_string()),
            ("weforge.close.merged_head", head.to_string()),
            ("weforge.close.as_tested", as_tested.to_string()),
        ]
    }

    /// The owner pushed a commit onto the proposal before merging it: a commit
    /// on the tested commit, and the merge of that with `main`, which the
    /// forge's default branch takes instead of `merged`. Returns the owner's
    /// commit and the merge.
    fn owner_pushed(&mut self) -> (String, String) {
        fs::write(self.delivery.join("owner.txt"), "the owner's change\n").unwrap();
        git(&self.delivery, &["add", "owner.txt"]);
        git(&self.delivery, &["commit", "-q", "-m", "Owner"]);
        let owner = git(&self.delivery, &["rev-parse", "HEAD"]);
        let merge = git(
            &self.repo,
            &[
                "commit-tree",
                &format!("{owner}^{{tree}}"),
                "-p",
                &self.first,
                "-p",
                &owner,
                "-m",
                "Merge",
            ],
        );
        git(
            &self.repo,
            &[
                "push",
                "-q",
                "-f",
                "origin",
                &format!("{merge}:refs/heads/main"),
            ],
        );
        // The delivery branch is the build's own: it stays at the tested commit.
        git(&self.delivery, &["reset", "-q", "--hard", &self.tested]);
        (owner, merge)
    }

    /// The convoy as `bd show` prints it, `status` its record, with each
    /// member's `work_dir` its item worktree.
    fn convoy(&mut self, status: &str) {
        let answer = convoy_show(status, &self.items);
        self.gc(
            &["bd", "--rig", RIG, "show", CONVOY, "--json"],
            &answer.to_string(),
            0,
        );
    }

    /// What the guard reads at a merge: no open session and no open bead.
    fn nobody_works(&mut self) {
        self.gc(
            &["session", "list", "--json"],
            &json!({"sessions": []}).to_string(),
            0,
        );
        for scope in [vec!["bd", "--rig", RIG], vec!["bd"]] {
            let mut args = scope;
            args.extend([
                "list",
                "--json",
                "-n",
                "0",
                "--status",
                "open,in_progress,blocked",
            ]);
            self.gc(&args, "[]", 0);
        }
    }

    /// The calls `nobody_works` answers.
    fn guard_calls(&self) -> Vec<(String, Vec<String>)> {
        vec![
            self.gc_call(&["session", "list", "--json"]),
            self.gc_call(&[
                "bd",
                "--rig",
                RIG,
                "list",
                "--json",
                "-n",
                "0",
                "--status",
                "open,in_progress,blocked",
            ]),
            self.gc_call(&[
                "bd",
                "list",
                "--json",
                "-n",
                "0",
                "--status",
                "open,in_progress,blocked",
            ]),
        ]
    }

    /// The record of a merge of the tested commit as the factory's merge makes
    /// it: the merge, its time, the merged head, and `yes`.
    fn merge_record(&self) -> Vec<(&'static str, String)> {
        vec![
            ("weforge.close.merged_commit", self.merged.clone()),
            ("weforge.close.merged_at", NOW.to_string()),
            ("weforge.close.merged_head", self.tested.clone()),
            ("weforge.close.as_tested", "yes".to_string()),
        ]
    }

    /// Every answer of a close that finds the build merged and everything
    /// there, in the order the program asks, the part's tasks all closed.
    fn whole_close(&mut self) {
        self.env.insert("WEFORGE_NOW".into(), NOW.into());
        self.read_records();
        self.state("merged");
        self.default_branch();
        self.show_part("open");
        self.convoy("open");
        self.nobody_works();
        let record = self.merge_record();
        self.expect_record(&record);
        self.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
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

    /// The calls of a close up to and including the merge's record.
    fn read_calls(&self) -> Vec<(String, Vec<String>)> {
        let mut calls = vec![
            self.gc_call(&["bd", "--rig", RIG, "show", ROOT, "--json"]),
            self.gc_call(&["bd", "--rig", RIG, "show", HELPER, "--json"]),
            self.forge_call(&["state", PROPOSAL, "--fetch"]),
            self.forge_call(&["default-branch"]),
            self.gc_call(&["bd", "--rig", RIG, "show", PART, "--json"]),
            self.gc_call(&["bd", "--rig", RIG, "show", CONVOY, "--json"]),
        ];
        calls.extend(self.guard_calls());
        calls.push(self.record_call(&self.merge_record()));
        calls
    }

    /// The calls `whole_close` answers.
    fn whole_calls(&self) -> Vec<(String, Vec<String>)> {
        let reason = format!("Merged as {}", self.merged);
        let mut calls = self.read_calls();
        calls.extend([
            self.gc_call(&["convoy", "--rig", RIG, "close", CONVOY]),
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

/// The convoy as `bd show` prints it (`tests/fixtures/close/convoy-show.json`),
/// `status` its record, each member's `work_dir` the item worktree at its place.
fn convoy_show(status: &str, items: &[PathBuf]) -> Value {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/close/convoy-show.json"),
    )
    .unwrap();
    let mut answer: Value = serde_json::from_str(&text).unwrap();
    answer[0]["status"] = json!(status);
    for (member, item) in answer[0]["dependencies"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .zip(items)
    {
        member["metadata"]["work_dir"] = json!(item.display().to_string());
    }
    answer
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
fn a_round_s_open_task_leaves_the_part_open() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_records();
    f.state("merged");
    f.default_branch();
    f.show_part("open");
    f.convoy("open");
    f.nobody_works();
    // The merge is recorded before the removals, the part still open.
    let record = f.merge_record();
    f.expect_record(&record);
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
    f.list_part(&["closed", "open"]);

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
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_records();
    f.state("merged");
    f.default_branch();
    f.show_part("open");
    f.convoy("open");
    f.nobody_works();
    let record = f.merge_record();
    f.expect_record(&record);
    // The convoy cannot be closed.
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 1);
    f.list_part(&["closed"]);
    let reason = format!("Merged as {}", f.merged);
    f.gc(
        &["bd", "--rig", RIG, "close", PART, "--reason", &reason],
        "",
        0,
    );

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let said = stderr(&output);
    assert!(
        said.contains(&format!("close build: convoy {CONVOY} of part {PART}: ")),
        "{said}"
    );
    let lines = stdout(&output);
    for item in &f.items {
        line_at(&lines, &format!("removed: worktree {}", item.display()));
        assert!(!item.exists());
    }
    assert!(!lines.contains(&format!("closed: convoy {CONVOY}")));
    line_at(&lines, &format!("closed: part {PART}"));
}

#[test]
fn a_failed_default_branch_read_fails_the_checkout_step_alone() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_records();
    f.state("merged");
    f.forge(&["default-branch"], "", 1);
    f.show_part("open");
    f.convoy("open");
    f.nobody_works();
    // The default branch cannot be read: the merge is recorded as unread and
    // the factory's merge of the tested commit is still the proposal's own.
    f.expect_record(&[
        ("weforge.close.merged_commit", f.merged.clone()),
        ("weforge.close.merged_at", NOW.to_string()),
        ("weforge.close.merged_head", f.tested.clone()),
        ("weforge.close.as_tested", "unread".to_string()),
    ]);
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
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
    // The part is closed and holds the record the first run wrote.
    let record = f.merge_record();
    let held: Map<String, Value> = record
        .iter()
        .map(|(key, value)| (key.to_string(), json!(value)))
        .collect();
    let shown = json!([{"id": PART, "status": "closed", "metadata": held}]).to_string();
    f.gc(&["bd", "--rig", RIG, "show", PART, "--json"], &shown, 0);
    f.convoy("closed");
    f.nobody_works();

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
    // Nothing is written the second time: the record is the one already there.
    let mut expected = f.read_calls();
    expected.retain(|call| *call != f.record_call(&record));
    assert_eq!(f.calls()[before..].to_vec(), expected);
}

/// A second run of a merged build's close, with the part closed and holding
/// its record, up to the convoy, whose `bd show` answers `convoy` and whose
/// bead `bd list --id` lists as `listed`.
fn convoy_unread(f: &mut Fixture, convoy: Value, listed: Value) {
    f.read_records();
    f.state("merged");
    f.default_branch();
    let record = f.merge_record();
    let held: Map<String, Value> = record
        .iter()
        .map(|(key, value)| (key.to_string(), json!(value)))
        .collect();
    let shown = json!([{"id": PART, "status": "closed", "metadata": held}]).to_string();
    f.gc(&["bd", "--rig", RIG, "show", PART, "--json"], &shown, 0);
    let mut full = vec!["--city".to_string(), f.city.display().to_string()];
    full.extend(
        ["bd", "--rig", RIG, "show", CONVOY, "--json"]
            .iter()
            .map(|arg| arg.to_string()),
    );
    let key = serde_json::to_string(&json!(["gc", full])).unwrap();
    f.answers
        .entry(key)
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .unwrap()
        .push(convoy);
    f.nobody_works();
    f.gc(
        &[
            "bd", "--rig", RIG, "list", "--id", CONVOY, "--all", "--json", "-n", "0",
        ],
        &listed.to_string(),
        0,
    );
}

#[test]
fn a_convoy_whose_bead_is_gone_is_reported_gone() {
    let mut f = Fixture::merged();
    f.whole_close();
    let first = f.run(&["build", ROOT, "--rig", RIG]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));

    f.answers.clear();
    let missing = json!({"stdout": "", "stderr": "Issue convoy-1 not found\n", "code": 1});
    convoy_unread(&mut f, missing, json!([]));

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    let lines = stdout(&output);
    line_at(&lines, &format!("gone: convoy {CONVOY}"));
    line_at(&lines, &format!("gone: part {PART}"));
}

#[test]
fn a_convoy_that_cannot_be_read_is_named_with_its_part() {
    let mut f = Fixture::merged();
    f.whole_close();
    let first = f.run(&["build", ROOT, "--rig", RIG]);
    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));

    // The record names a bead that is there and is no convoy.
    f.answers.clear();
    let task = json!([{"id": CONVOY, "issue_type": "task", "status": "closed"}]);
    let shown = json!({"stdout": task.to_string(), "stderr": "", "code": 0});
    convoy_unread(&mut f, shown, task);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let said = stderr(&output);
    assert!(
        said.contains(&format!("close build: convoy {CONVOY} of part {PART}: ")),
        "{said}"
    );
    assert!(said.contains("is not a convoy"), "{said}");
    line_at(&stdout(&output), &format!("gone: part {PART}"));
}

#[test]
fn discard_withdraws_the_proposal_and_leaves_the_part() {
    let mut f = Fixture::merged();
    f.read_records();
    f.state_discarded("open");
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
    f.state_discarded("open");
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
    expected.push(f.forge_call(&["state", PROPOSAL, "--fetch"]));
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
    expected.push(f.forge_call(&["state", PROPOSAL, "--fetch"]));
    assert_eq!(f.calls(), expected);
}

#[test]
fn a_part_closed_with_no_record_takes_none_again() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_proposed();
    // The wait has ended: the part is closed and its record removed. A build's
    // root closing late must not write the record back.
    f.show_part("closed");
    f.state("open");

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let mut expected = f.proposed_calls();
    expected.push(f.forge_call(&["state", PROPOSAL, "--fetch"]));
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
    f.nobody_works();
    let merge = f.merge_record();
    f.expect_record(&merge);
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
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
    // The part is read once, for the record and for the close.
    let mut expected = f.whole_calls();
    expected.remove(4);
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
    f.forge(&["state", PROPOSAL, "--fetch"], "", 1);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), Vec::<String>::new());
    let mut expected = f.proposed_calls();
    expected.push(f.record_call(&record));
    expected.push(f.forge_call(&["state", PROPOSAL, "--fetch"]));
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
    expected.push(f.forge_call(&["state", PROPOSAL, "--fetch"]));
    assert_eq!(f.calls(), expected);
}

#[test]
fn a_discard_writes_no_record() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_proposed();
    f.state_discarded("open");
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

#[test]
fn a_merge_at_an_owner_commit_records_pushed() {
    let mut f = Fixture::merged();
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    let (owner, merge) = f.owner_pushed();
    f.read_records();
    // The forge says the proposal merged at the owner's commit, which holds the
    // tested commit and is none of the factory's heads (the part records none,
    // so the tested commit alone is the head), and checks that do not matter.
    let state = json!({
        "status": "merged",
        "head": owner,
        "merged_commit": merge,
        "ci": "fail",
    })
    .to_string();
    f.forge(&["state", PROPOSAL, "--fetch"], &state, 0);
    let head = json!({"branch": "main", "head": merge}).to_string();
    f.forge(&["default-branch"], &head, 0);
    // The part is read once, for its heads and its status.
    f.show_part("open");
    f.convoy("open");
    f.nobody_works();
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
    f.list_part(&["closed", "closed"]);
    let record = [
        ("weforge.close.merged_commit", merge.clone()),
        ("weforge.close.merged_at", NOW.to_string()),
        ("weforge.close.merged_head", owner.clone()),
        ("weforge.close.as_tested", "pushed".to_string()),
    ];
    f.expect_record(&record);
    let reason = format!("Merged as {merge}");
    f.gc(
        &["bd", "--rig", RIG, "close", PART, "--reason", &reason],
        "",
        0,
    );

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("closed: part {PART}"));
    // Nothing is kept by a ref: the merged head holds the tested commit.
    assert!(
        !lines.iter().any(|line| line.starts_with("kept:")),
        "{lines:#?}"
    );
    assert_eq!(git(&f.repo, &["for-each-ref", "refs/weforge/replaced"]), "");
    // The merge is recorded on the part, before the part closes.
    let calls = f.calls();
    let recorded = calls
        .iter()
        .position(|call| *call == f.record_call(&record))
        .unwrap_or_else(|| panic!("the merge was not recorded: {calls:#?}"));
    let closed = calls
        .iter()
        .position(|call| {
            *call == f.gc_call(&["bd", "--rig", RIG, "close", PART, "--reason", &reason])
        })
        .unwrap_or_else(|| panic!("the part was not closed: {calls:#?}"));
    assert!(recorded < closed, "{calls:#?}");
    for path in [&f.delivery, &f.items[0], &f.items[1], &f.artifact_root] {
        assert!(!path.exists(), "{} remains", path.display());
    }
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), merge);
}

#[test]
fn an_owner_s_pushed_head_is_fetched_and_proves_the_tested_commit() {
    let mut f = Fixture::merged();
    let (owner, merge) = f.owner_pushed();
    f.read_records();
    f.merged_as(&owner, &merge, &merge);
    let record = Fixture::merge_facts(&merge, &owner, "pushed");
    f.rest_of_close(json!({}), &record, &["closed", "closed"], true);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(&stdout(&output), &format!("closed: part {PART}"));
    // The one read of the proposal brings its head into the repository, and
    // is made before the default branch's read and before any proof: the
    // owner's revision is there for `holds`.
    let forge_calls: Vec<_> = f
        .calls()
        .into_iter()
        .filter(|(tool, _)| tool == "weforge-forge")
        .collect();
    assert_eq!(
        forge_calls,
        [
            f.forge_call(&["state", PROPOSAL, "--fetch"]),
            f.forge_call(&["default-branch"]),
        ]
    );
}

#[test]
fn on_radicle_no_branch_is_deleted() {
    let mut f = Fixture::merged();
    f.whole_close();

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    // The close asks the forge for the proposal and the default branch and
    // nothing else: no branch is listed, and none is deleted, since a
    // patch's branch is the patch's.
    for (tool, args) in f.calls() {
        if tool != "weforge-forge" {
            continue;
        }
        for verb in ["branches", "delete-ref", "delete", "push-ref"] {
            assert!(!args.contains(&verb.to_string()), "{verb}: {tool} {args:?}");
        }
    }
    assert!(
        !stdout(&output)
            .iter()
            .any(|line| line.contains("forge-branch")),
        "{:#?}",
        stdout(&output)
    );
}

#[test]
fn a_merge_of_the_tested_commit_closes_as_today() {
    let mut f = Fixture::merged();
    f.whole_close();

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    // The lines are the lines of the close before the merged rule widened, and
    // no line is added for the record or the proof.
    let parked = format!("refs/weforge/parked/{}/stash", MEMBERS[0]);
    assert_eq!(
        stdout(&output),
        [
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
        ]
    );
    let calls = f.calls();
    assert!(
        calls.contains(&f.record_call(&f.merge_record())),
        "{calls:#?}"
    );
}

#[test]
fn a_squash_of_the_tested_commit_is_proven_by_the_head() {
    let mut f = Fixture::merged();
    // The forge squashed the proposal onto `main`: the tested commit is not on
    // the default branch, the merged head is the tested commit.
    let squash = f.land(&f.tested.clone(), &[&f.first.clone()]);
    f.read_records();
    let tested = f.tested.clone();
    f.merged_as(&tested, &squash, &squash);
    let record = Fixture::merge_facts(&squash, &tested, "yes");
    f.rest_of_close(json!({}), &record, &["closed", "closed"], true);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("closed: part {PART}"));
    assert!(
        !lines.iter().any(|line| line.starts_with("kept:")),
        "{lines:#?}"
    );
    assert_eq!(git(&f.repo, &["for-each-ref", "refs/weforge/replaced"]), "");
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), squash);
}

#[test]
fn a_merge_after_the_target_moved_records_moved() {
    let mut f = Fixture::merged();
    // `main` moved while the proposal waited: the merge's tree holds a file the
    // tested commit lacks.
    let other = f.commit_on(&f.tested.clone(), "elsewhere.txt");
    let merge = f.land(&other, &[&f.first.clone(), &f.tested.clone()]);
    f.read_records();
    let tested = f.tested.clone();
    f.merged_as(&tested, &merge, &merge);
    let record = Fixture::merge_facts(&merge, &tested, "moved");
    f.rest_of_close(json!({}), &record, &["closed", "closed"], true);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(&stdout(&output), &format!("closed: part {PART}"));
}

#[test]
fn a_radicle_merge_commit_is_found_on_the_default_branch() {
    let mut f = Fixture::merged();
    // On Radicle the merged commit is the revision's, and the default branch
    // took it by a merge commit; later commits sit above that.
    let tested = f.tested.clone();
    let merge = f.land(&tested, &[&f.first.clone(), &tested]);
    let later = f.commit_on(&merge, "later.txt");
    git(
        &f.repo,
        &[
            "push",
            "-q",
            "-f",
            "origin",
            &format!("{later}:refs/heads/main"),
        ],
    );
    f.read_records();
    f.merged_as(&tested, &tested, &later);
    // The tree read is the merge commit's, not the default branch's head's.
    let record = Fixture::merge_facts(&tested, &tested, "yes");
    f.rest_of_close(json!({}), &record, &["closed", "closed"], true);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(&stdout(&output), &format!("closed: part {PART}"));
}

#[test]
fn a_default_branch_that_lacks_the_merge_records_unread() {
    let mut f = Fixture::merged();
    f.read_records();
    let (tested, merged, first) = (f.tested.clone(), f.merged.clone(), f.first.clone());
    f.merged_as(&tested, &merged, &first);
    let record = Fixture::merge_facts(&merged, &tested, "unread");
    f.rest_of_close(json!({}), &record, &["closed", "closed"], true);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("closed: part {PART}"));
    // The tested commit is the merged head, so the work is proven and kept by
    // no ref.
    assert!(
        !lines.iter().any(|line| line.starts_with("kept:")),
        "{lines:#?}"
    );
}

#[test]
fn a_default_branch_that_lacks_the_merge_leaves_the_checkout() {
    let mut f = Fixture::merged();
    f.read_records();
    let (tested, merged, first) = (f.tested.clone(), f.merged.clone(), f.first.clone());
    f.merged_as(&tested, &merged, &first);
    let record = Fixture::merge_facts(&merged, &tested, "unread");
    f.rest_of_close(json!({}), &record, &["closed", "closed"], true);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: checkout {}: the default branch does not hold the merge",
            f.repo.display()
        ),
    );
    assert!(
        !lines.iter().any(|line| line.starts_with("moved:")),
        "{lines:#?}"
    );
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), first);
}

#[test]
fn the_checkout_is_levelled_with_the_merged_commit_as_today() {
    let mut f = Fixture::merged();
    let (owner, merge) = f.owner_pushed();
    f.read_records();
    let first = f.first.clone();
    f.merged_as(&owner, &merge, &merge);
    let record = Fixture::merge_facts(&merge, &owner, "pushed");
    f.rest_of_close(json!({}), &record, &["closed", "closed"], true);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "moved: {} {}..{}",
            f.repo.display(),
            &first[..12],
            &merge[..12]
        ),
    );
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), merge);
}

#[test]
fn replaced_history_is_kept_by_a_ref_before_anything_is_removed() {
    let mut f = Fixture::merged();
    // The owner replaced the history: the merged head holds none of the
    // heads, and the default branch lacks the tested commit.
    let theirs = f.commit_on(&f.first.clone(), "theirs.txt");
    let merge = f.land(&theirs, &[&f.first.clone(), &theirs]);
    f.read_records();
    let tested = f.tested.clone();
    f.merged_as(&theirs, &merge, &merge);
    let name = format!("refs/weforge/replaced/{PART}");
    let mut record = vec![("weforge.close.replaced", name.clone())];
    record.extend(Fixture::merge_facts(&merge, &theirs, "pushed"));
    f.rest_of_close(json!({}), &record, &["closed", "closed"], true);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let kept = line_at(&lines, &format!("kept: ref {name}"));
    let first_removal = lines
        .iter()
        .position(|line| line.starts_with("removed:"))
        .unwrap();
    assert!(kept < first_removal, "{lines:#?}");
    line_at(&lines, &format!("closed: part {PART}"));
    // The ref holds the newest head, which the delivery branch's removal
    // would otherwise have lost.
    assert_eq!(git(&f.repo, &["rev-parse", &name]), tested);
    assert!(!f.branches().contains(&BRANCH.to_string()));
}

#[test]
fn a_merge_of_an_earlier_head_leaves_the_part_open() {
    let mut f = Fixture::merged();
    // The factory's heads are two: an earlier one and the tested commit. The
    // owner merged the earlier one.
    let earlier = f.commit_on(&f.first.clone(), "round-one.txt");
    let merge = f.land(&earlier, &[&f.first.clone(), &earlier]);
    f.read_records();
    f.merged_as(&earlier, &merge, &merge);
    let name = format!("refs/weforge/replaced/{PART}");
    let mut record = vec![("weforge.close.replaced", name.clone())];
    record.extend(Fixture::merge_facts(&merge, &earlier, "yes"));
    let heads = format!("{earlier} {}", f.tested);
    f.rest_of_close(
        json!({"weforge.wait.heads": heads}),
        &record,
        &["closed", "closed"],
        false,
    );

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("kept: ref {name}"));
    line_at(
        &lines,
        &format!("recorded: part {PART} weforge.close.merged_commit"),
    );
    assert!(
        !lines.iter().any(|line| line.starts_with("closed: part")),
        "{lines:#?}"
    );
    assert_eq!(git(&f.repo, &["rev-parse", &name]), f.tested);
}

#[test]
fn a_merge_of_the_newest_head_closes_the_part() {
    let mut f = Fixture::merged();
    let earlier = f.commit_on(&f.first.clone(), "round-one.txt");
    f.read_records();
    let (tested, merged) = (f.tested.clone(), f.merged.clone());
    f.merged_as(&tested, &merged, &merged);
    let record = Fixture::merge_facts(&merged, &tested, "yes");
    f.rest_of_close(
        json!({"weforge.wait.heads": format!("{earlier} {tested}")}),
        &record,
        &["closed", "closed"],
        true,
    );

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("closed: part {PART}"));
    assert!(
        !lines.iter().any(|line| line.starts_with("kept:")),
        "{lines:#?}"
    );
}

/// A close of the merged build that finds `sessions` and `beads` at work.
fn guarded(f: &mut Fixture, sessions: Value, beads: Value) {
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_records();
    f.state("merged");
    f.default_branch();
    f.show_part("open");
    f.convoy("open");
    f.gc(
        &["session", "list", "--json"],
        &json!({"sessions": sessions}).to_string(),
        0,
    );
    f.gc(
        &[
            "bd",
            "--rig",
            RIG,
            "list",
            "--json",
            "-n",
            "0",
            "--status",
            "open,in_progress,blocked",
        ],
        &beads.to_string(),
        0,
    );
    f.gc(
        &[
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--status",
            "open,in_progress,blocked",
        ],
        "[]",
        0,
    );
    let record = f.merge_record();
    f.expect_record(&record);
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
    f.list_part(&["closed", "closed"]);
    let reason = format!("Merged as {}", f.merged);
    f.gc(
        &["bd", "--rig", RIG, "close", PART, "--reason", &reason],
        "",
        0,
    );
}

#[test]
fn a_worktree_an_open_session_names_is_left() {
    let mut f = Fixture::merged();
    let sessions = json!([
        {"id": "s1", "closed": false, "work_dir": f.delivery.display().to_string()},
    ]);
    guarded(&mut f, sessions, json!([]));

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: worktree {}: an open session names it",
            f.delivery.display()
        ),
    );
    line_at(
        &lines,
        &format!("left: branch {BRANCH}: its worktree is left"),
    );
    assert!(f.delivery.exists());
    assert!(f.branches().contains(&BRANCH.to_string()));
    // What nobody names is removed.
    assert!(!f.items[0].exists() && !f.items[1].exists());
}

#[test]
fn a_worktree_an_open_task_names_is_left() {
    let mut f = Fixture::merged();
    let beads = json!([
        {"id": "round-task", "status": "in_progress",
         "metadata": {"work_dir": f.items[1].display().to_string()}},
    ]);
    guarded(&mut f, json!([]), beads);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: worktree {}: an open task names it",
            f.items[1].display()
        ),
    );
    assert!(f.items[1].exists());
    assert!(!f.items[0].exists() && !f.delivery.exists());
}

#[test]
fn the_pointer_s_own_session_and_beads_guard_nothing() {
    let mut f = Fixture::merged();
    // The close runs inside the build's session, and the build's root, a step
    // of it and its convoy's members are open and name the worktrees.
    f.env.insert("GC_SESSION_ID".into(), "s-own".into());
    let sessions = json!([
        {"id": "s-own", "closed": false, "work_dir": f.delivery.display().to_string(),
         "worker_dir": f.artifact_root.display().to_string()},
    ]);
    let beads = json!([
        {"id": ROOT, "status": "in_progress",
         "metadata": {"work_dir": f.delivery.display().to_string()}},
        {"id": "step-1", "status": "open",
         "metadata": {"gc.root_bead_id": ROOT, "work_dir": f.artifact_root.display().to_string()}},
        {"id": MEMBERS[0], "status": "in_progress",
         "metadata": {"work_dir": f.items[0].display().to_string()}},
        {"id": MEMBERS[1], "status": "open",
         "metadata": {"work_dir": f.items[1].display().to_string()}},
    ]);
    guarded(&mut f, sessions, beads);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    assert!(
        !lines.iter().any(|line| line.starts_with("left:")),
        "{lines:#?}"
    );
    for path in [&f.delivery, &f.items[0], &f.items[1], &f.artifact_root] {
        assert!(!path.exists(), "{} remains", path.display());
    }
    line_at(&lines, &format!("closed: part {PART}"));
}

#[test]
fn another_build_s_worktrees_and_its_base_are_untouched() {
    let mut f = Fixture::merged();
    // A second build's convoy in the same rig: its delivery and item worktrees,
    // its open tasks, and the commit it started from.
    let base = f.commit_on(&f.first.clone(), "other-base.txt");
    let worktrees = f.repo.join("worktrees");
    let other_delivery = worktrees.join("weforge-method.other.1");
    git(
        &f.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "publish-other",
            other_delivery.to_str().unwrap(),
            &base,
        ],
    );
    let other_items: Vec<PathBuf> = ["other-a", "other-b"]
        .iter()
        .map(|name| worktrees.join(name))
        .collect();
    for item in &other_items {
        git(
            &f.repo,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                item.to_str().unwrap(),
                &base,
            ],
        );
    }
    git(
        &f.repo,
        &["update-ref", "refs/weforge/parked/other-a/stash", &base],
    );
    let beads = json!([
        {"id": "other-a", "status": "in_progress",
         "metadata": {"work_dir": other_items[0].display().to_string()}},
        {"id": "other-b", "status": "open",
         "metadata": {"work_dir": other_items[1].display().to_string()}},
    ]);
    guarded(&mut f, json!([]), beads);

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    // This build is gone; the other is as it was.
    assert!(!f.delivery.exists() && !f.items[0].exists() && !f.items[1].exists());
    for path in other_items.iter().chain([&other_delivery]) {
        assert!(path.exists(), "{} is gone", path.display());
    }
    assert!(f.branches().contains(&"publish-other".to_string()));
    assert_eq!(git(&other_delivery, &["rev-parse", "HEAD"]), base);
    assert_eq!(
        git(&f.repo, &["rev-parse", "refs/weforge/parked/other-a/stash"]),
        base
    );
    let listed = git(&f.repo, &["worktree", "list", "--porcelain"]);
    assert_eq!(listed.matches("worktree ").count(), 4, "{listed}");
}

/// A close of a merged build whose forge names the proposal's branch: the
/// forge lists `listing` and, where `delete` is given, answers the deletion at
/// the tested commit with it.
fn close_naming_a_branch(
    f: &mut Fixture,
    listing: Value,
    delete: Option<(Value, i64)>,
) -> Vec<String> {
    f.env.insert("WEFORGE_NOW".into(), NOW.into());
    f.read_records();
    let mut state: Value = serde_json::from_str(&f.state_answer("merged")).unwrap();
    state["branch"] = json!("clean-close");
    f.forge(&["state", PROPOSAL, "--fetch"], &state.to_string(), 0);
    f.default_branch();
    f.show_part("open");
    f.convoy("open");
    f.nobody_works();
    let record = f.merge_record();
    f.expect_record(&record);
    f.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
    f.list_part(&["closed", "closed"]);
    let reason = format!("Merged as {}", f.merged);
    f.gc(
        &["bd", "--rig", RIG, "close", PART, "--reason", &reason],
        "",
        0,
    );
    f.forge(&["branches"], &json!({"branches": listing}).to_string(), 0);
    if let Some((answer, code)) = delete {
        let tested = f.tested.clone();
        f.forge(
            &["delete-ref", "refs/heads/clean-close", "--lease", &tested],
            &answer.to_string(),
            code,
        );
    }

    let output = f.run(&["build", ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    // The later steps run whatever became of the branch.
    line_at(&lines, &format!("closed: part {PART}"));
    lines
}

fn deletions(f: &Fixture) -> usize {
    f.calls()
        .iter()
        .filter(|(_, args)| args.iter().any(|arg| arg == "delete-ref"))
        .count()
}

#[test]
fn the_branch_a_merge_left_is_deleted_under_the_merged_head() {
    let mut f = Fixture::merged();
    let listing = json!([{"name": "clean-close", "head": f.tested}]);
    let deleted = json!({"deleted": true, "announced": true});
    let lines = close_naming_a_branch(&mut f, listing, Some((deleted, 0)));
    line_at(&lines, "removed: forge-branch clean-close");
    assert_eq!(deletions(&f), 1);
}

#[test]
fn a_branch_already_gone_is_said_gone() {
    let mut f = Fixture::merged();
    let lines = close_naming_a_branch(&mut f, json!([]), None);
    line_at(&lines, "gone: forge-branch clean-close");
    assert_eq!(deletions(&f), 0);
}

#[test]
fn a_branch_that_moved_is_left() {
    let mut f = Fixture::merged();
    let other = "3".repeat(40);
    let listing = json!([{"name": "clean-close", "head": other}]);
    let lines = close_naming_a_branch(&mut f, listing, None);
    line_at(
        &lines,
        "left: forge-branch clean-close: its head 333333333333 is not merged",
    );
    assert_eq!(deletions(&f), 0);

    // Moved between the listing and the deletion: the lease is refused.
    let mut f = Fixture::merged();
    let listing = json!([{"name": "clean-close", "head": f.tested}]);
    let refused = json!({"refused": "stale-lease", "held": other});
    let lines = close_naming_a_branch(&mut f, listing, Some((refused, 3)));
    line_at(&lines, "left: forge-branch clean-close: stale-lease");
}

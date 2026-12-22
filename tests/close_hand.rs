//! `gc weforge-method close hand` removes what a hand's merged work left. Each
//! scenario runs through the launcher `commands/close/run.sh`, which finds the
//! program by name, with the test double standing in for `gc` and
//! `weforge-forge` (answers mode) and real `git` on a temporary repository
//! whose `origin` is a bare repository standing for the forge's storage.

mod support;

use std::collections::HashMap;
use std::fs;
use std::os::fd::AsRawFd;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use support::Harness;

const SLUG: &str = "x";
const ALIAS: &str = "rig/weforge-method.x";

/// What the release removes, in the program's order.
const RELEASE_KEYS: [&str; 9] = [
    "gc.routed_to",
    "gc.run_target",
    "gc.work_branch",
    "gc.work_dir",
    "gc.session_id",
    "gc.session_name",
    "gc.claimed_at",
    "gc.continuation_group",
    "gc.session_affinity",
];

/// The release's one write of a bead the alias holds in `status`: back to
/// open and unassigned, every route and claim key removed, or nothing.
fn release(id: &str, status: &str) -> Vec<String> {
    let mut args: Vec<String> = [
        "update",
        id,
        "--status",
        "open",
        "--assignee",
        "",
        "--if-assignee",
        ALIAS,
        "--if-status",
        status,
    ]
    .map(String::from)
    .to_vec();
    for key in RELEASE_KEYS {
        args.extend(["--unset-metadata".to_string(), key.to_string()]);
    }
    args
}

fn strs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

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
    /// The hand's worktree, by the real path of its directory.
    worktree: PathBuf,
    /// `main` before the hand's work, and the hand's tip.
    first: String,
    tip: String,
    /// The forge's default branch's head.
    head: String,
    answers: Map<String, Value>,
    env: HashMap<String, String>,
}

impl Fixture {
    /// A hand with one commit past `main` on `x`, pushed to the forge, whose
    /// default branch has since taken that commit: a merged change.
    fn merged() -> Fixture {
        Fixture::build(true)
    }

    /// A hand that committed nothing: its branch is at the default branch's head.
    fn uncommitted() -> Fixture {
        Fixture::build(false)
    }

    fn build(commit: bool) -> Fixture {
        let h = Harness::new();
        h.link("gc");
        h.link("weforge-forge");
        let root = h.root.path().canonicalize().unwrap();
        let repo = root.join("repo");
        fs::create_dir(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        git(&repo, &["commit", "-q", "--allow-empty", "-m", "First"]);
        let first = git(&repo, &["rev-parse", "HEAD"]);
        let store = root.join("store");
        fs::create_dir_all(store.join("repo")).unwrap();
        symlink(store.join("repo"), repo.join("worktrees")).unwrap();
        let city = root.join("city");
        fs::create_dir_all(city.join(".gc")).unwrap();

        let forge = root.join("forge.git");
        git(&root, &["init", "-q", "--bare", "-b", "main", "forge.git"]);
        git(&repo, &["remote", "add", "origin", forge.to_str().unwrap()]);

        let worktree = store.join("repo").join(format!("weforge-method.{SLUG}"));
        git(
            &repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                SLUG,
                worktree.to_str().unwrap(),
            ],
        );
        if commit {
            fs::write(worktree.join("work.txt"), "the hand's work\n").unwrap();
            fs::create_dir(worktree.join(".claude")).unwrap();
            fs::write(worktree.join(".claude/tracked.md"), "kept\n").unwrap();
            git(&worktree, &["add", "work.txt", ".claude/tracked.md"]);
            git(&worktree, &["commit", "-q", "-m", "Second"]);
        }
        let tip = git(&worktree, &["rev-parse", "HEAD"]);
        // The remote-tracking refs exist as after a push, then the forge's
        // default branch takes the hand's commit.
        git(&repo, &["push", "-q", "origin", "main", SLUG]);
        git(&forge, &["update-ref", "refs/heads/main", &tip]);

        let mut f = Fixture {
            h,
            repo,
            city,
            forge,
            worktree,
            first,
            head: tip.clone(),
            tip,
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

    fn rigs(&mut self) {
        let rigs = json!({"rigs": [
            {"name": "hq", "path": self.city.display().to_string(), "hq": true},
            {"name": "rig", "path": self.repo.display().to_string(), "hq": false},
        ]});
        self.gc(&["rig", "list", "--json"], &rigs.to_string(), 0);
    }

    fn default_branch(&mut self) {
        let answer = json!({"branch": "main", "head": self.head}).to_string();
        self.forge(&["default-branch"], &answer, 0);
    }

    fn open_session(&mut self) {
        let listing = json!({
            "ok": true,
            "schema_version": "1",
            "sessions": [{
                "id": "s-1",
                "alias": ALIAS,
                "template": "rig/weforge-method.hand",
                "state": "active",
                "closed": false,
                "work_dir": self.worktree.display().to_string(),
                "title": SLUG,
                "session_name": "s-hand",
            }],
            "summary": {},
            "filters": {},
        });
        self.gc(
            &["session", "list", "--json", "--state", "all"],
            &listing.to_string(),
            0,
        );
    }

    /// The watch's look for a session under the alias: none is open.
    fn quiet_watch(&mut self) {
        let listing = json!({"ok": true, "schema_version": "1", "sessions": [],
            "summary": {}, "filters": {}});
        self.gc(
            &["session", "list", "--json", "--state", "all"],
            &listing.to_string(),
            0,
        );
    }

    /// The check's read of a released bead, as `bd show --json` gives it.
    fn shown(&mut self, rig: bool, id: &str, bead: Value) {
        self.bd(rig, &["show", id, "--json"], &json!([bead]).to_string(), 0);
    }

    /// A released bead read back as the release left it.
    fn shown_clean(&mut self, rig: bool, id: &str) {
        self.shown(
            rig,
            id,
            json!({"id": id, "status": "open", "assignee": "", "metadata": {}}),
        );
    }

    /// The forge's default branch has not taken the hand's commit.
    fn unmerge(&mut self) {
        git(&self.forge, &["update-ref", "refs/heads/main", &self.first]);
        self.head = self.first.clone();
    }

    fn city_arg(&self) -> String {
        self.city.display().to_string()
    }

    fn repo_arg(&self) -> String {
        self.repo.display().to_string()
    }

    /// Every answer of a close that finds the work merged and everything
    /// there, in the order the program asks.
    fn whole_close(&mut self) {
        self.rigs();
        self.default_branch();
        self.open_session();
        self.gc(&["session", "close", ALIAS], "", 0);
        self.no_beads();
        self.quiet_watch();
        self.forge_tail();
    }

    /// The forge's branch of the slug, then its deletion at the tip.
    fn forge_tail(&mut self) {
        let listing = json!({"branches": [{"name": SLUG, "head": self.tip}]}).to_string();
        self.forge(&["branches"], &listing, 0);
        let tip = self.tip.clone();
        self.forge(
            &["delete-ref", &format!("refs/heads/{SLUG}"), "--lease", &tip],
            &json!({"deleted": true}).to_string(),
            0,
        );
    }

    /// The calls `whole_close` answers.
    fn whole_calls(&self) -> Vec<(String, Vec<String>)> {
        let city = self.city_arg();
        let repo = self.repo_arg();
        vec![
            call("gc", &["--city", &city, "rig", "list", "--json"]),
            call("weforge-forge", &["--repo", &repo, "default-branch"]),
            call(
                "gc",
                &[
                    "--city", &city, "session", "list", "--json", "--state", "all",
                ],
            ),
            call("gc", &["--city", &city, "session", "close", ALIAS]),
            self.list_call(true),
            self.list_call(false),
            call(
                "gc",
                &[
                    "--city", &city, "session", "list", "--json", "--state", "all",
                ],
            ),
            call("weforge-forge", &["--repo", &repo, "branches"]),
            call(
                "weforge-forge",
                &[
                    "--repo",
                    &repo,
                    "delete-ref",
                    &format!("refs/heads/{SLUG}"),
                    "--lease",
                    &self.tip,
                ],
            ),
        ]
    }

    /// The arguments after `--city <city>` of a `gc bd` call in the rig's
    /// scope or the city's.
    fn bd_args(rig: bool, rest: &[&str]) -> Vec<String> {
        let mut args = vec!["bd".to_string()];
        if rig {
            args.extend(["--rig".to_string(), "rig".to_string()]);
        }
        args.extend(rest.iter().map(|arg| arg.to_string()));
        args
    }

    /// The release's listing of the beads assigned to the alias.
    const LIST: [&str; 8] = [
        "list",
        "--assignee",
        ALIAS,
        "--status",
        "open,in_progress",
        "--json",
        "-n",
        "0",
    ];

    /// The call that lists the alias's beads in the rig's scope or the city's.
    fn list_call(&self, rig: bool) -> (String, Vec<String>) {
        self.bd_call(rig, &Self::LIST)
    }

    /// A `gc bd` call in the rig's scope or the city's.
    fn bd_call(&self, rig: bool, rest: &[&str]) -> (String, Vec<String>) {
        let mut args = vec!["--city".to_string(), self.city_arg()];
        args.extend(Self::bd_args(rig, rest));
        ("gc".to_string(), args)
    }

    /// Answer a `gc bd` call in the rig's scope or the city's.
    fn bd(&mut self, rig: bool, rest: &[&str], stdout: &str, code: i64) {
        let args = Self::bd_args(rig, rest);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        self.gc(&args, stdout, code);
    }

    /// The beads assigned to the alias in the rig's scope or the city's.
    fn assigned(&mut self, rig: bool, beads: Value) {
        self.bd(rig, &Self::LIST, &beads.to_string(), 0);
    }

    /// No bead is assigned to the alias in either scope.
    fn no_beads(&mut self) {
        self.assigned(true, json!([]));
        self.assigned(false, json!([]));
    }

    /// The calls of a close that stopped after reading the head.
    fn head_calls(&self) -> Vec<(String, Vec<String>)> {
        self.whole_calls().into_iter().take(2).collect()
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_in(self.h.root.path(), args)
    }

    /// Run the command with `dir` as its working directory.
    fn run_in(&self, dir: &Path, args: &[&str]) -> Output {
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
            .current_dir(dir)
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

    /// Answer the close's mail to the Mayor, whatever it says.
    fn mail_mayor(&mut self, code: i64) {
        self.gc(
            &[
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                "controller",
                "-s",
                "*",
                "-m",
                "*",
            ],
            "",
            code,
        );
    }

    /// The subject and body of each mail sent.
    fn mails(&self) -> Vec<(String, String)> {
        let after = |args: &[String], flag: &str| {
            let at = args.iter().position(|arg| arg == flag).unwrap();
            args[at + 1].clone()
        };
        self.calls()
            .iter()
            .filter(|(_, args)| args.contains(&"mail".to_string()))
            .map(|(_, args)| (after(args, "-s"), after(args, "-m")))
            .collect()
    }

    /// Run the close as the session itself and wait for the run it hands on
    /// to end: that run's log.
    fn close_as_the_session(&mut self) -> String {
        as_the_session(self);
        let output = self.run_in(&self.worktree.clone(), &["hand", "rig", SLUG]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let lines = stdout(&output);
        wait_for_end(lines.last().unwrap().strip_prefix("detached: ").unwrap());
        fs::read_to_string(
            self.city
                .join(".gc/runtime/packs/weforge-method/close-hand-x.log"),
        )
        .unwrap()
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
fn a_merged_hand_is_closed_whole() {
    let mut f = Fixture::merged();
    f.whole_close();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let closed = line_at(&lines, &format!("closed: session {ALIAS}"));
    let worktree = line_at(
        &lines,
        &format!("removed: worktree {}", f.worktree.display()),
    );
    let branch = line_at(&lines, &format!("removed: branch {SLUG}"));
    let forge_branch = line_at(&lines, &format!("removed: forge-branch {SLUG}"));
    let moved = line_at(
        &lines,
        &format!(
            "moved: {} {}..{}",
            f.repo.display(),
            &f.first[..12],
            &f.tip[..12]
        ),
    );
    assert!(
        closed < worktree && worktree < branch && branch < forge_branch && forge_branch < moved,
        "the steps ran out of order: {lines:#?}"
    );

    // The session is closed before the forge is asked about the branch, and
    // the only calls are the ones the steps make.
    assert_eq!(f.calls(), f.whole_calls());

    // The worktree and its directory are gone, and git no longer lists it.
    assert!(!f.worktree.exists(), "{} remains", f.worktree.display());
    let listed = git(&f.repo, &["worktree", "list", "--porcelain"]);
    assert!(!listed.contains("weforge-method.x"), "{listed}");
    // The local branch and its remote-tracking ref are deleted.
    assert_eq!(f.branches(), ["main"]);
    assert_eq!(git(&f.repo, &["for-each-ref", "refs/remotes/origin/x"]), "");
    // The main checkout is level with the forge's head.
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.tip);
}

#[test]
fn a_session_that_returns_under_the_alias_is_closed_and_its_beads_released_again() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    // The watch's look finds a session open under the alias again, which has
    // claimed a bead in the city's scope.
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.assigned(true, json!([]));
    f.assigned(
        false,
        json!([{
            "id": "wm-c3",
            "status": "in_progress",
            "assignee": ALIAS,
            "metadata": {"gc.work_branch": SLUG, "gc.session_name": "s-hand"},
        }]),
    );
    f.bd(false, &strs(&release("wm-c3", "in_progress")), "", 0);
    f.shown_clean(false, "wm-c3");
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let worktree = line_at(
        &lines,
        &format!("removed: worktree {}", f.worktree.display()),
    );
    let returned = lines
        .iter()
        .position(|line| line.starts_with(&format!("returned: session {ALIAS} at ")))
        .unwrap_or_else(|| panic!("no returned session in {lines:#?}"));
    let closed: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| **line == format!("closed: session {ALIAS}"))
        .map(|(at, _)| at)
        .collect();
    let released = line_at(&lines, "released: bead wm-c3");
    assert_eq!(closed.len(), 2, "{lines:#?}");
    assert!(
        worktree < returned && returned < closed[1] && closed[1] < released,
        "{lines:#?}"
    );
}

#[test]
fn no_bead_is_left_routed_to_the_hand_agent_after_a_close() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.assigned(true, json!([]));
    f.assigned(
        false,
        json!([{"id": "wm-c1", "status": "in_progress", "assignee": ALIAS, "metadata": {}}]),
    );
    f.bd(false, &strs(&release("wm-c1", "in_progress")), "", 0);
    f.quiet_watch();
    // Read back, the bead has come to carry a route to the hand agent and a
    // session's name while it stood open and unassigned.
    f.shown(
        false,
        "wm-c1",
        json!({"id": "wm-c1", "status": "open", "assignee": "", "metadata": {
            "gc.routed_to": "rig/weforge-method.hand",
            "gc.session_name": "s-hand-3",
        }}),
    );
    let mut clear: Vec<String> = [
        "update",
        "wm-c1",
        "--if-assignee",
        "",
        "--if-status",
        "open",
    ]
    .map(String::from)
    .to_vec();
    for key in RELEASE_KEYS {
        clear.extend(["--unset-metadata".to_string(), key.to_string()]);
    }
    f.bd(false, &strs(&clear), "", 0);
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let released = line_at(&lines, "released: bead wm-c1");
    let unrouted = line_at(&lines, "unrouted: bead wm-c1");
    assert!(released < unrouted, "{lines:#?}");
    // The close's last write on the bead is the clearing one, after its read.
    let writes: Vec<_> = f
        .calls()
        .into_iter()
        .filter(|call| call.1.contains(&"wm-c1".to_string()))
        .collect();
    assert_eq!(
        writes,
        [
            f.bd_call(false, &strs(&release("wm-c1", "in_progress"))),
            f.bd_call(false, &["show", "wm-c1", "--json"]),
            f.bd_call(false, &strs(&clear)),
        ]
    );
}

#[test]
fn a_released_bead_someone_claimed_since_is_left_to_them() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.assigned(true, json!([]));
    f.assigned(
        false,
        json!([{"id": "wm-c1", "status": "in_progress", "assignee": ALIAS, "metadata": {}}]),
    );
    f.bd(false, &strs(&release("wm-c1", "in_progress")), "", 0);
    f.quiet_watch();
    f.shown(
        false,
        "wm-c1",
        json!({"id": "wm-c1", "status": "in_progress", "assignee": "s-other",
            "metadata": {"gc.session_name": "s-other"}}),
    );
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(&stdout(&output), "left: bead wm-c1 held by another");
    assert_eq!(bd_calls(&f, false, "update").len(), 1, "{:#?}", f.calls());
}

#[test]
fn the_close_releases_the_alias_s_beads_in_both_scopes() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    // One open bead in the rig's scope, with the hand's mark of the charge,
    // and one in progress in the city's, with what a claim leaves.
    f.assigned(
        true,
        json!([{
            "id": "wm-r1",
            "status": "open",
            "assignee": ALIAS,
        }]),
    );
    f.assigned(
        false,
        json!([{
            "id": "wm-c1",
            "status": "in_progress",
            "assignee": ALIAS,
            "metadata": {
                "gc.work_branch": SLUG,
                "gc.work_dir": "/w",
                "gc.session_id": "s-1",
                "gc.session_name": "s-hand",
                "gc.claimed_at": "2026-11-18T09:00:00Z",
            },
        }]),
    );
    f.bd(true, &strs(&release("wm-r1", "open")), "", 0);
    f.bd(false, &strs(&release("wm-c1", "in_progress")), "", 0);
    f.quiet_watch();
    f.shown_clean(true, "wm-r1");
    f.shown_clean(false, "wm-c1");
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let closed = line_at(&lines, &format!("closed: session {ALIAS}"));
    let rig_bead = line_at(&lines, "released: bead wm-r1");
    let city_bead = line_at(&lines, "released: bead wm-c1");
    let worktree = line_at(
        &lines,
        &format!("removed: worktree {}", f.worktree.display()),
    );
    assert!(
        closed < rig_bead && rig_bead < city_bead && city_bead < worktree,
        "the release ran out of order: {lines:#?}"
    );

    // Each bead is released by one write that returns it to open and unassigned
    // and removes its routes and claim keys in the same write, so no moment
    // exists in which it is open, unassigned and still carries a work branch
    // and a session's name.
    let calls = f.calls();
    let from = calls
        .iter()
        .position(|call| *call == f.list_call(true))
        .unwrap_or_else(|| panic!("no listing of the rig's scope in {calls:#?}"));
    let to = from
        + calls[from..]
            .iter()
            .position(|(_, args)| args.last().map(String::as_str) == Some("branches"))
            .unwrap();
    assert_eq!(
        calls[from..to],
        [
            f.list_call(true),
            f.bd_call(true, &strs(&release("wm-r1", "open"))),
            f.list_call(false),
            f.bd_call(false, &strs(&release("wm-c1", "in_progress"))),
            call(
                "gc",
                &[
                    "--city",
                    &f.city_arg(),
                    "session",
                    "list",
                    "--json",
                    "--state",
                    "all"
                ]
            ),
            f.bd_call(true, &["show", "wm-r1", "--json"]),
            f.bd_call(false, &["show", "wm-c1", "--json"]),
        ]
    );
    assert!(
        !f.calls()
            .iter()
            .any(|call| call.1.contains(&"release-if-current".to_string())),
        "{:#?}",
        f.calls()
    );
}

/// The calls of `verb` in the rig's scope or the city's, without that
/// scope's listing.
fn bd_calls(f: &Fixture, rig: bool, verb: &str) -> Vec<(String, Vec<String>)> {
    f.calls()
        .into_iter()
        .filter(|call| {
            *call != f.list_call(rig)
                && call.1.get(2).map(String::as_str) == Some("bd")
                && call.1.contains(&verb.to_string())
                && call.1.contains(&"--rig".to_string()) == rig
        })
        .collect()
}

#[test]
fn the_release_waits_for_the_session() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "stuck", 1);
    f.quiet_watch();
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!("left: beads of {ALIAS}, its session did not close"),
    );
    assert!(
        !f.calls().iter().any(|call| call.1.contains(&"bd".into())),
        "the beads were read before the session closed: {:#?}",
        f.calls()
    );
}

#[test]
fn a_lost_lease_is_left() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.assigned(true, json!([]));
    f.assigned(
        false,
        json!([{
            "id": "wm-c1",
            "status": "in_progress",
            "assignee": ALIAS,
        }]),
    );
    f.bd(false, &strs(&release("wm-c1", "in_progress")), "", 13);
    f.quiet_watch();
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, "left: bead wm-c1 held by another");
    assert!(
        !lines.iter().any(|line| line.starts_with("released:")),
        "{lines:#?}"
    );
    assert_eq!(bd_calls(&f, false, "update").len(), 1, "{:#?}", f.calls());
}

#[test]
fn a_bead_another_holds_is_left() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.assigned(
        true,
        json!([{
            "id": "wm-r1",
            "status": "open",
            "assignee": ALIAS,
        }]),
    );
    f.assigned(false, json!([]));
    f.bd(true, &strs(&release("wm-r1", "open")), "", 13);
    f.quiet_watch();
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, "left: bead wm-r1 held by another");
    assert!(
        !lines.iter().any(|line| line.starts_with("released:")),
        "{lines:#?}"
    );
    // Only the one write was tried.
    assert_eq!(bd_calls(&f, true, "update").len(), 1, "{:#?}", f.calls());
}

#[test]
fn a_failed_release_is_printed_and_the_close_goes_on() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.bd(true, &Fixture::LIST, "the store is down", 1);
    f.quiet_watch();
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("close hand: beads: rig rig: list:"),
        "{}",
        stderr(&output)
    );
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!("removed: worktree {}", f.worktree.display()),
    );
    line_at(&lines, &format!("removed: branch {SLUG}"));
    line_at(&lines, &format!("removed: forge-branch {SLUG}"));
    assert_eq!(f.branches(), ["main"]);
    // Whoever ran it read the failure: no mail.
    assert_eq!(f.mails(), []);
}

#[test]
fn a_failed_release_write_names_the_bead_and_the_close_goes_on() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.assigned(
        true,
        json!([{
            "id": "wm-r1",
            "status": "open",
            "assignee": ALIAS,
        }]),
    );
    f.bd(
        true,
        &strs(&release("wm-r1", "open")),
        "the store is down",
        1,
    );
    f.quiet_watch();
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let error = stderr(&output);
    assert!(
        error.contains("close hand: beads: bead wm-r1: release:"),
        "{error}"
    );
    line_at(
        &stdout(&output),
        &format!("removed: worktree {}", f.worktree.display()),
    );
}

#[test]
fn discard_releases_too() {
    let mut f = Fixture::merged();
    f.unmerge();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.assigned(true, json!([]));
    f.assigned(
        false,
        json!([{"id": "wm-c2", "status": "open", "assignee": ALIAS, "metadata": {}}]),
    );
    f.bd(false, &strs(&release("wm-c2", "open")), "", 0);
    f.quiet_watch();
    f.shown_clean(false, "wm-c2");
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG, "--discard"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let closed = line_at(&lines, &format!("closed: session {ALIAS}"));
    let released = line_at(&lines, "released: bead wm-c2");
    let worktree = line_at(
        &lines,
        &format!("removed: worktree {}", f.worktree.display()),
    );
    assert!(closed < released && released < worktree, "{lines:#?}");
    // The one write, whatever the bead carries.
    assert_eq!(bd_calls(&f, false, "update").len(), 1, "{:#?}", f.calls());
}

#[test]
fn a_city_hand_s_release_reads_one_scope() {
    let mut f = Fixture::merged();
    // A hand at the city: its worktree is the city's, so the rig's worktree
    // the fixture made is not this hand's, and the session is gone.
    git(
        &f.repo,
        &["worktree", "remove", f.worktree.to_str().unwrap()],
    );
    let city_alias = format!("weforge-method.{SLUG}");
    f.default_branch();
    f.gc(
        &["session", "list", "--json", "--state", "all"],
        &json!({"ok": true, "schema_version": "1", "sessions": [], "summary": {}, "filters": {}})
            .to_string(),
        0,
    );
    let list = [
        "list",
        "--assignee",
        city_alias.as_str(),
        "--status",
        "open,in_progress",
        "--json",
        "-n",
        "0",
    ];
    f.bd(false, &list, "[]", 0);
    f.forge_tail();

    let repo = f.repo_arg();
    let output = f.run(&["hand", "city", SLUG, "--repo", &repo]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lists: Vec<_> = f
        .calls()
        .into_iter()
        .filter(|call| call.1.get(2).map(String::as_str) == Some("bd"))
        .collect();
    assert_eq!(lists, [f.bd_call(false, &list)], "{:#?}", f.calls());
}

#[test]
fn a_hand_that_committed_nothing_closes() {
    let mut f = Fixture::uncommitted();
    f.whole_close();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!("removed: worktree {}", f.worktree.display()),
    );
    line_at(&lines, &format!("removed: branch {SLUG}"));
    line_at(&lines, &format!("removed: forge-branch {SLUG}"));
    assert!(
        !lines.iter().any(|line| line.starts_with("moved:")),
        "{lines:#?}"
    );
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn an_unmerged_commit_is_refused_and_nothing_changes() {
    let mut f = Fixture::merged();
    f.unmerge();
    f.rigs();
    f.default_branch();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), Vec::<String>::new());
    let message = stderr(&output);
    assert!(message.contains(&f.tip), "{message}");
    assert!(message.contains(&f.first), "{message}");
    assert_eq!(f.calls(), f.head_calls().into_iter().collect::<Vec<_>>());
    assert!(f.worktree.is_dir());
    assert_eq!(f.branches(), ["main", "x"]);
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.first);
}

#[test]
fn a_dirty_worktree_is_refused() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    fs::write(f.worktree.join("work.txt"), "changed after the commit\n").unwrap();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), Vec::<String>::new());
    assert!(stderr(&output).contains("work.txt"), "{}", stderr(&output));
    assert_eq!(f.calls(), f.head_calls());
    assert!(f.worktree.join("work.txt").is_file());
    assert_eq!(f.branches(), ["main", "x"]);
}

#[test]
fn an_untracked_file_that_is_not_litter_is_refused() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    fs::write(f.worktree.join("notes.md"), "mine\n").unwrap();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("notes.md"), "{}", stderr(&output));
    assert!(f.worktree.join("notes.md").is_file());
}

#[test]
fn the_session_s_litter_is_not_dirt() {
    let mut f = Fixture::merged();
    f.whole_close();
    for (directory, file) in [
        (".gc/tmp", "skill-catalog.b64"),
        (".agents/skills", "one.md"),
        (".codex", "state.json"),
    ] {
        fs::create_dir_all(f.worktree.join(directory)).unwrap();
        fs::write(f.worktree.join(directory).join(file), "written\n").unwrap();
    }

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!f.worktree.exists());
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn a_tracked_change_under_a_litter_name_is_dirt() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    fs::write(f.worktree.join(".claude/tracked.md"), "changed\n").unwrap();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains(".claude/tracked.md"),
        "{}",
        stderr(&output)
    );
    assert!(f.worktree.is_dir());
}

#[test]
fn a_path_through_the_link_is_the_same_worktree() {
    // The rig's `worktrees` is a link to the store, so git lists the real
    // path; the program compares and prints that one.
    let mut f = Fixture::merged();
    f.whole_close();
    let linked = f.repo.join("worktrees").join("weforge-method.x");
    assert!(linked.is_dir(), "the link reaches the worktree");

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!("removed: worktree {}", f.worktree.display()),
    );
    assert!(
        !lines.iter().any(|line| line.contains("/repo/worktrees/")),
        "{lines:#?}"
    );
    assert!(!linked.exists());
}

/// Write `files` under `path` when it is gone, after the program has finished
/// with the directory and while it is looking again.
fn write_when_gone(
    path: PathBuf,
    files: &'static [(&'static str, &'static str)],
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let start = Instant::now();
        while path.exists() {
            if start.elapsed() > Duration::from_secs(20) {
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        thread::sleep(Duration::from_millis(400));
        for (name, text) in files {
            let file = path.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
    })
}

#[test]
fn a_late_write_of_litter_is_removed_again() {
    let mut f = Fixture::merged();
    f.whole_close();
    f.env.insert("WEFORGE_CLOSE_LOOK_AGAIN".into(), "2".into());
    let writer = write_when_gone(f.worktree.clone(), &[(".gc/tmp/late.b64", "late\n")]);

    let output = f.run(&["hand", "rig", SLUG]);
    writer.join().unwrap();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let path = f.worktree.display();
    let removed = line_at(&lines, &format!("removed: worktree {path}"));
    let waiting = line_at(
        &lines,
        &format!("waiting: {path} for Gas City's last write"),
    );
    let returned = lines
        .iter()
        .position(|line| {
            line.starts_with(&format!("returned: {path} at "))
                && line.contains(", its newest file written at ")
                && line.ends_with(": .gc")
        })
        .unwrap_or_else(|| panic!("no returned line in {lines:#?}"));
    let again = line_at(&lines, &format!("removed: directory {path}"));
    assert!(
        removed < waiting && waiting < returned && returned < again,
        "{lines:#?}"
    );
    assert!(!f.worktree.exists());
}

#[test]
fn a_late_write_of_anything_else_is_left() {
    let mut f = Fixture::merged();
    f.whole_close();
    f.env.insert("WEFORGE_CLOSE_LOOK_AGAIN".into(), "2".into());
    let writer = write_when_gone(
        f.worktree.clone(),
        &[(".gc/tmp/late.b64", "late\n"), ("notes.md", "not litter\n")],
    );

    let output = f.run(&["hand", "rig", SLUG]);
    writer.join().unwrap();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let path = f.worktree.display();
    let returned = lines
        .iter()
        .position(|line| line.starts_with(&format!("returned: {path} at ")))
        .unwrap_or_else(|| panic!("no returned line in {lines:#?}"));
    let left = line_at(
        &lines,
        &format!("left: directory {path}: it holds notes.md"),
    );
    assert!(returned < left, "{lines:#?}");
    assert!(f.worktree.join("notes.md").is_file());
}

/// The session's own environment, as Gas City gives it to a hand: its names,
/// and its worktree as its directory.
fn as_the_session(f: &mut Fixture) {
    for (name, value) in [
        ("GC_ALIAS", ALIAS.to_string()),
        ("GC_AGENT", ALIAS.to_string()),
        ("GC_SESSION_ID", "s-1".to_string()),
        ("GC_SESSION_NAME", "s-hand".to_string()),
        ("GC_DIR", f.worktree.display().to_string()),
    ] {
        f.env.insert(name.into(), value);
    }
}

/// Wait until the process `pid` has ended.
fn wait_for_end(pid: &str) {
    let start = Instant::now();
    loop {
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        if stat.is_empty() || stat.contains(") Z ") {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(20), "{pid} runs on");
        thread::sleep(Duration::from_millis(50));
    }
}

/// What the Mayor is mailed when the run a session's own close handed on
/// ended `how`.
fn report(how: &str) -> (String, String) {
    report_with(how, "")
}

/// [`report`] of a close that was given `flags`.
fn report_with(how: &str, flags: &str) -> (String, String) {
    report_of("rig", ALIAS, how, flags)
}

/// [`report_with`] of the hand `alias` of `target`.
fn report_of(target: &str, alias: &str, how: &str, flags: &str) -> (String, String) {
    (
        format!("close hand {target} {SLUG} did not finish"),
        format!(
            "The close that {alias} ran on itself {how}. Its lines are in \
             .gc/runtime/packs/weforge-method/close-hand-{SLUG}.log under the city. \
             Finish it from the city with `gc weforge-method close hand {target} {SLUG}{flags}`."
        ),
    )
}

#[test]
fn a_session_s_own_close_that_is_refused_tells_the_mayor() {
    let mut f = Fixture::merged();
    // The parent finds the work merged; by the run it hands on, the default
    // branch no longer holds it.
    f.rigs();
    f.default_branch();
    f.open_session();
    f.rigs();
    f.head = f.first.clone();
    f.default_branch();
    f.mail_mayor(0);

    let log = f.close_as_the_session();

    assert!(log.contains("close hand: the branch x is at "), "{log}");
    assert_eq!(f.mails(), [report("was refused and removed nothing")]);
    assert!(f.worktree.exists());
}

#[test]
fn a_session_s_own_refusal_is_in_the_log_before_the_mail_is_tried() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.rigs();
    f.head = f.first.clone();
    f.default_branch();
    f.mail_mayor(1);

    let log = f.close_as_the_session();

    let refused = log.find("close hand: the branch x is at ");
    let unmailed = log.find("close hand: the Mayor was not mailed: ");
    assert!(refused.is_some() && refused < unmailed, "{log}");
}

#[test]
fn a_session_s_own_discard_that_fails_names_the_command_it_was_given() {
    let mut f = Fixture::merged();
    f.unmerge();
    f.rigs();
    f.default_branch();
    f.forge(
        &["state", "p1"],
        &json!({"status": "open", "head": f.tip, "merged_commit": null, "ci": "none"}).to_string(),
        0,
    );
    f.forge(&["delete", "p1"], &json!({"deleted": true}).to_string(), 0);
    f.open_session();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "the city is down", 1);
    f.quiet_watch();
    f.forge_tail();
    f.mail_mayor(0);
    as_the_session(&mut f);

    let output = f.run_in(
        &f.worktree.clone(),
        &["hand", "rig", SLUG, "--proposal", "p1", "--discard"],
    );

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    wait_for_end(lines.last().unwrap().strip_prefix("detached: ").unwrap());
    // The withdrawal is done, so the command leaves the proposal out.
    assert_eq!(
        f.mails(),
        [report_with(
            "had a step fail and left the beads",
            " --discard"
        )]
    );
}

#[test]
fn a_session_s_own_close_with_a_failed_step_tells_the_mayor() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "the city is down", 1);
    f.quiet_watch();
    f.forge_tail();
    f.mail_mayor(0);

    f.close_as_the_session();

    assert_eq!(f.mails(), [report("had a step fail and left the beads")]);
}

#[test]
fn a_session_s_own_close_that_leaves_a_branch_tells_the_mayor_or_says_it_could_not() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    f.quiet_watch();
    let listing = json!({"branches": [{"name": SLUG, "head": "1".repeat(40)}]}).to_string();
    f.forge(&["branches"], &listing, 0);
    // The mail fails too: the log says so.
    f.mail_mayor(1);

    let log = f.close_as_the_session();

    assert_eq!(f.mails(), [report("left the forge branch")]);
    assert!(
        log.contains("close hand: the Mayor was not mailed: "),
        "{log}"
    );
}

#[test]
fn a_close_from_inside_detaches_first() {
    let mut f = Fixture::merged();
    // The detached run proves again from the start: the parent's three
    // calls, then the whole close.
    f.rigs();
    f.default_branch();
    f.open_session();
    f.whole_close();
    as_the_session(&mut f);
    let log = f
        .city
        .join(".gc/runtime/packs/weforge-method/close-hand-x.log");

    let output = f.run_in(&f.worktree.clone(), &["hand", "rig", SLUG]);

    // The parent says where the child went and is gone before the child
    // closes the session: the child polls every 100 ms for its parent's exit.
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    assert_eq!(lines.len(), 1, "{lines:#?}");
    let pid = lines[0]
        .strip_prefix("detached: ")
        .unwrap_or_else(|| panic!("{lines:#?}"));
    assert!(pid.parse::<u32>().unwrap() > 0);
    let close = call("gc", &["--city", &f.city_arg(), "session", "close", ALIAS]);
    assert!(
        !f.calls().contains(&close),
        "the session was closed before the parent exited"
    );

    // The child's log says it ended with the last step.
    let start = Instant::now();
    let text = loop {
        let text = fs::read_to_string(&log).unwrap_or_default();
        if text.lines().any(|line| line.starts_with("moved: ")) {
            break text;
        }
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "the child's log: {text}"
        );
        thread::sleep(Duration::from_millis(50));
    };
    let lines: Vec<String> = text.lines().map(String::from).collect();
    line_at(&lines, &format!("closed: session {ALIAS}"));
    line_at(
        &lines,
        &format!("removed: worktree {}", f.worktree.display()),
    );
    line_at(&lines, &format!("removed: branch {SLUG}"));
    line_at(&lines, &format!("removed: forge-branch {SLUG}"));
    assert!(
        !text.contains("close hand:"),
        "a step failed in the child: {text}"
    );
    // A close that finished mails no one.
    wait_for_end(pid);
    let mut wanted = f.head_calls();
    wanted.push(f.whole_calls()[2].clone());
    wanted.extend(f.whole_calls());
    assert_eq!(f.calls(), wanted);
    assert!(!f.worktree.exists());
    assert!(!f.branches().contains(&SLUG.to_string()));

    // Gas City's sweep of the process table ends a process whose environment
    // names a closed session, as the session's own did: the process that
    // runs the steps is started with none of the session's names, from the
    // city, which the close does not remove.
    let logged = f.h.calls();
    let (parent, child) = logged.split_at(3);
    for call in parent {
        assert_ne!(call["caller"]["pid"].to_string(), pid, "{call}");
    }
    for call in child {
        assert_eq!(call["caller"]["pid"].to_string(), pid, "{call}");
        let names = call["caller"]["gc_names"].as_array().unwrap();
        for name in [
            "GC_SESSION_ID",
            "GC_SESSION_NAME",
            "GC_ALIAS",
            "GC_AGENT",
            "GC_DIR",
        ] {
            assert!(!names.contains(&json!(name)), "{name} in {call}");
        }
        assert!(names.contains(&json!("GC_CITY")), "{call}");
        if call["tool"] == "gc" {
            assert_eq!(call["cwd"], json!(f.city_arg()), "{call}");
        }
    }
}

#[test]
fn a_city_named_through_the_worktree_is_reached_after_the_worktree_goes() {
    let mut f = Fixture::merged();
    f.whole_close();
    // From the worktree, `store/repo/weforge-method.x`, up to the fixture's
    // root and down to the city.
    f.env.insert("GC_CITY".into(), "../../../city".into());

    let output = f.run_in(&f.worktree.clone(), &["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    assert_eq!(f.calls(), f.whole_calls());
    for call in
        f.h.calls()
            .iter()
            .skip(1)
            .filter(|call| call["tool"] == "gc")
    {
        assert_eq!(call["cwd"], json!(f.city_arg()), "{call}");
    }
}

#[test]
fn a_close_from_inside_the_worktree_runs_its_steps_from_the_city() {
    let mut f = Fixture::merged();
    f.whole_close();

    let output = f.run_in(&f.worktree.clone(), &["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    assert_eq!(f.calls(), f.whole_calls());
    assert!(!f.worktree.exists());
    // Every call to gc of the steps, the watch's after the worktree is gone
    // among them, runs from the city; only the rigs' listing runs from where
    // the close was called.
    for call in
        f.h.calls()
            .iter()
            .skip(1)
            .filter(|call| call["tool"] == "gc")
    {
        assert_eq!(call["cwd"], json!(f.city_arg()), "{call}");
    }
}

#[test]
fn a_forge_branch_at_another_tip_is_left() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    f.quiet_watch();
    let elsewhere = "1".repeat(40);
    let listing = json!({"branches": [{"name": SLUG, "head": elsewhere}]}).to_string();
    f.forge(&["branches"], &listing, 0);

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: forge-branch {SLUG}: its head {} is not merged",
            &elsewhere[..12]
        ),
    );
    assert!(
        !f.calls()
            .iter()
            .any(|(_, args)| args.contains(&"delete-ref".to_string())),
        "{:#?}",
        f.calls()
    );
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn a_second_run_finishes_what_the_first_left() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    f.quiet_watch();
    let listing = json!({"branches": [{"name": SLUG, "head": f.tip}]}).to_string();
    f.forge(&["branches"], &listing, 0);
    let delete = [
        "delete-ref",
        &format!("refs/heads/{SLUG}"),
        "--lease",
        &f.tip.clone(),
    ];
    f.forge(&delete, "stale", 1);

    let first = f.run(&["hand", "rig", SLUG]);

    assert_eq!(first.status.code(), Some(1), "{}", stderr(&first));
    let lines = stdout(&first);
    line_at(
        &lines,
        &format!("removed: worktree {}", f.worktree.display()),
    );
    line_at(&lines, &format!("removed: branch {SLUG}"));
    line_at(
        &lines,
        &format!(
            "moved: {} {}..{}",
            f.repo.display(),
            &f.first[..12],
            &f.tip[..12]
        ),
    );
    assert!(
        !lines
            .iter()
            .any(|line| line.starts_with("removed: forge-branch"))
    );
    assert_eq!(f.branches(), ["main"]);

    // The local branch is gone, so the proof is of the forge branch's tip.
    // A remote-tracking ref is back, as when a person deleted the local
    // branch and left it: the second run takes it too.
    git(&f.repo, &["update-ref", "refs/remotes/origin/x", &f.tip]);
    f.answers = Map::new();
    fs::remove_file(&f.h.log).unwrap();
    f.rigs();
    f.default_branch();
    f.forge(&["branches"], &listing, 0);
    f.gc(
        &["session", "list", "--json", "--state", "all"],
        &json!({"ok": true, "schema_version": "1", "sessions": [], "summary": {}, "filters": {}})
            .to_string(),
        0,
    );
    f.no_beads();
    f.forge(&["branches"], &listing, 0);
    f.forge(&delete, &json!({"deleted": true}).to_string(), 0);

    let second = f.run(&["hand", "rig", SLUG]);

    assert_eq!(second.status.code(), Some(0), "{}", stderr(&second));
    assert_eq!(
        stdout(&second),
        [
            format!("gone: session {ALIAS}"),
            format!("gone: worktree {}", f.worktree.display()),
            format!("gone: branch {SLUG}"),
            format!("removed: branch refs/remotes/origin/{SLUG}"),
            format!("removed: forge-branch {SLUG}"),
        ]
    );
    assert_eq!(git(&f.repo, &["for-each-ref", "refs/remotes/origin/x"]), "");
}

#[test]
fn a_proposal_that_reads_merged_at_the_tip_proves_it() {
    // The forge squashed the change: the default branch does not hold the tip,
    // but the proposal reads merged at it.
    let mut f = Fixture::merged();
    f.unmerge();
    f.rigs();
    f.default_branch();
    let state = json!({
        "status": "merged",
        "head": f.tip,
        "merged_commit": "2".repeat(40),
        "ci": "none",
    });
    f.forge(&["state", "p1", "--fetch"], &state.to_string(), 0);
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    f.quiet_watch();
    let listing = json!({"branches": [{"name": SLUG, "head": f.tip}]}).to_string();
    f.forge(&["branches"], &listing, 0);
    let tip = f.tip.clone();
    f.forge(
        &["delete-ref", &format!("refs/heads/{SLUG}"), "--lease", &tip],
        &json!({"deleted": true}).to_string(),
        0,
    );

    let output = f.run(&["hand", "rig", SLUG, "--proposal", "p1"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("removed: branch {SLUG}"));
    line_at(&lines, &format!("removed: forge-branch {SLUG}"));
    assert_eq!(f.branches(), ["main"]);
}

/// A commit on the hand's tip, made in the repository without a checkout: what
/// an owner's merge of the hand's work, with a commit of their own, leaves.
fn on_the_tip(f: &Fixture) -> String {
    let tree = format!("{}^{{tree}}", f.tip);
    git(
        &f.repo,
        &["commit-tree", &tree, "-p", &f.tip, "-m", "The owner's own"],
    )
}

#[test]
fn a_tip_the_merged_head_descends_from_is_proven() {
    // The owner merged the hand's work with a commit of their own: the merged
    // head is not the tip, and the default branch does not hold it.
    let mut f = Fixture::merged();
    f.unmerge();
    f.rigs();
    f.default_branch();
    let state = json!({
        "status": "merged",
        "head": on_the_tip(&f),
        "merged_commit": "2".repeat(40),
        "ci": "fail",
    });
    f.forge(&["state", "p1", "--fetch"], &state.to_string(), 0);
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    f.quiet_watch();
    let listing = json!({"branches": [{"name": SLUG, "head": f.tip}]}).to_string();
    f.forge(&["branches"], &listing, 0);
    let tip = f.tip.clone();
    f.forge(
        &["delete-ref", &format!("refs/heads/{SLUG}"), "--lease", &tip],
        &json!({"deleted": true}).to_string(),
        0,
    );

    let output = f.run(&["hand", "rig", SLUG, "--proposal", "p1"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("removed: branch {SLUG}"));
    line_at(&lines, &format!("removed: forge-branch {SLUG}"));
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn a_hand_whose_owner_pushed_on_top_is_proven() {
    // The owner pushed a commit on the hand's tip before merging: the proof
    // needs that commit in the repository, so the close reads the proposal
    // with `--fetch`, once, and asks for nothing else of the forge's state.
    let mut f = Fixture::merged();
    f.unmerge();
    f.rigs();
    f.default_branch();
    let state = json!({
        "status": "merged",
        "head": on_the_tip(&f),
        "merged_commit": "2".repeat(40),
        "ci": "fail",
    });
    f.forge(&["state", "p1", "--fetch"], &state.to_string(), 0);
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    f.quiet_watch();
    let listing = json!({"branches": [{"name": SLUG, "head": f.tip}]}).to_string();
    f.forge(&["branches"], &listing, 0);
    let tip = f.tip.clone();
    f.forge(
        &["delete-ref", &format!("refs/heads/{SLUG}"), "--lease", &tip],
        &json!({"deleted": true}).to_string(),
        0,
    );

    let output = f.run(&["hand", "rig", SLUG, "--proposal", "p1"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(&stdout(&output), &format!("removed: branch {SLUG}"));
    let reads: Vec<_> = f
        .calls()
        .into_iter()
        .filter(|(tool, args)| tool == "weforge-forge" && args.contains(&"state".to_string()))
        .map(|(_, args)| args[2..].to_vec())
        .collect();
    assert_eq!(reads, [["state", "p1", "--fetch"]]);
}

#[test]
fn a_tip_the_merged_head_does_not_hold_is_refused() {
    // The owner replaced the hand's commits: the merged head is the first
    // commit, which the tip descends from and not the other way round.
    let mut f = Fixture::merged();
    f.unmerge();
    f.rigs();
    f.default_branch();
    let state = json!({
        "status": "merged",
        "head": f.first,
        "merged_commit": "2".repeat(40),
        "ci": "none",
    });
    f.forge(&["state", "p1", "--fetch"], &state.to_string(), 0);

    let output = f.run(&["hand", "rig", SLUG, "--proposal", "p1"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), Vec::<String>::new());
    assert!(stderr(&output).contains(&f.tip), "{}", stderr(&output));
    assert!(f.worktree.is_dir());
    assert_eq!(f.branches(), ["main", "x"]);
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.first);
}

#[test]
fn discard_without_proposal_leaves_an_open_proposal_and_its_branch() {
    // A round not made: the hand's work goes, and the proposal the owner has
    // open is neither read, withdrawn nor changed, nor is its branch.
    let mut f = Fixture::merged();
    f.unmerge();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    f.quiet_watch();
    let listing = json!({"branches": [
        {"name": SLUG, "head": f.tip},
        {"name": "proposal-branch", "head": f.first},
    ]})
    .to_string();
    f.forge(&["branches"], &listing, 0);
    let tip = f.tip.clone();
    f.forge(
        &["delete-ref", &format!("refs/heads/{SLUG}"), "--lease", &tip],
        &json!({"deleted": true}).to_string(),
        0,
    );

    let output = f.run(&["hand", "rig", SLUG, "--discard"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("removed: branch {SLUG}"));
    line_at(&lines, &format!("removed: forge-branch {SLUG}"));
    assert!(
        !lines.iter().any(|line| line.contains("proposal")),
        "{lines:#?}"
    );
    let calls = f.calls();
    for verb in ["state", "delete"] {
        assert!(
            !calls
                .iter()
                .any(|(tool, args)| tool == "weforge-forge" && args.contains(&verb.to_string())),
            "{verb}: {calls:#?}"
        );
    }
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn discard_withdraws_an_open_proposal_before_removing_anything_and_removes_any_tip() {
    let mut f = Fixture::merged();
    f.unmerge();
    f.rigs();
    f.default_branch();
    f.forge(
        &["state", "p1"],
        &json!({"status": "open", "head": f.tip, "merged_commit": null, "ci": "none"}).to_string(),
        0,
    );
    f.forge(&["delete", "p1"], &json!({"deleted": true}).to_string(), 0);
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    f.quiet_watch();
    let listing = json!({"branches": [{"name": SLUG, "head": f.tip}]}).to_string();
    f.forge(&["branches"], &listing, 0);
    let tip = f.tip.clone();
    f.forge(
        &["delete-ref", &format!("refs/heads/{SLUG}"), "--lease", &tip],
        &json!({"deleted": true}).to_string(),
        0,
    );

    let output = f.run(&["hand", "rig", SLUG, "--proposal", "p1", "--discard"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let withdrawn = line_at(&lines, "removed: proposal p1");
    assert!(
        withdrawn < line_at(&lines, &format!("closed: session {ALIAS}")),
        "{lines:#?}"
    );
    assert!(
        withdrawn
            < line_at(
                &lines,
                &format!("removed: worktree {}", f.worktree.display())
            ),
        "{lines:#?}"
    );
    line_at(&lines, &format!("removed: branch {SLUG}"));
    line_at(&lines, &format!("removed: forge-branch {SLUG}"));
    // The unmerged commit is not asked about: no ancestry proof, no state read
    // beyond the withdrawal's.
    let calls = f.calls();
    assert_eq!(
        calls
            .iter()
            .filter(|(_, args)| args.contains(&"state".to_string()))
            .count(),
        1
    );
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn a_session_s_own_discard_withdraws_once_and_its_detached_run_finishes() {
    let mut f = Fixture::merged();
    f.unmerge();
    // The parent: the rigs, the head, the withdrawal, the session.
    f.rigs();
    f.default_branch();
    f.forge(
        &["state", "p1"],
        &json!({"status": "open", "head": f.tip, "merged_commit": null, "ci": "none"}).to_string(),
        0,
    );
    f.forge(&["delete", "p1"], &json!({"deleted": true}).to_string(), 0);
    f.open_session();
    // The run it hands on: no second read of the withdrawn proposal.
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    f.quiet_watch();
    f.forge_tail();
    as_the_session(&mut f);
    let log = f
        .city
        .join(".gc/runtime/packs/weforge-method/close-hand-x.log");

    let output = f.run_in(
        &f.worktree.clone(),
        &["hand", "rig", SLUG, "--proposal", "p1", "--discard"],
    );

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, "removed: proposal p1");
    assert!(
        lines.last().unwrap().starts_with("detached: "),
        "{lines:#?}"
    );
    // The main checkout is level already: the forge's branch is the last line.
    let start = Instant::now();
    let text = loop {
        let text = fs::read_to_string(&log).unwrap_or_default();
        if text
            .lines()
            .any(|line| line.starts_with("removed: forge-branch "))
        {
            break text;
        }
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "the child's log: {text}"
        );
        thread::sleep(Duration::from_millis(50));
    };
    assert!(!text.contains("close hand:"), "a step failed: {text}");
    let lines: Vec<String> = text.lines().map(String::from).collect();
    line_at(&lines, &format!("removed: branch {SLUG}"));
    line_at(&lines, &format!("removed: forge-branch {SLUG}"));
    let states = f
        .calls()
        .iter()
        .filter(|(_, args)| args.contains(&"state".to_string()))
        .count();
    assert_eq!(states, 1);
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn a_dirty_worktree_is_refused_under_discard_too() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    fs::write(f.worktree.join("work.txt"), "changed after the commit\n").unwrap();

    let output = f.run(&["hand", "rig", SLUG, "--discard"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(f.calls(), f.head_calls());
    assert!(f.worktree.join("work.txt").is_file());
}

#[test]
fn a_checkout_on_another_branch_is_left_with_its_reason() {
    let mut f = Fixture::merged();
    git(&f.repo, &["checkout", "-q", "-b", "other"]);
    f.whole_close();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: checkout {}: it is on other, not main",
            f.repo.display()
        ),
    );
    assert!(
        !lines.iter().any(|line| line.starts_with("moved:")),
        "{lines:#?}"
    );
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.first);
}

#[test]
fn a_checkout_with_a_commit_past_the_forge_s_head_is_left_with_its_reason() {
    let mut f = Fixture::merged();
    // The checkout holds the merged commit and one of its own past it.
    git(&f.repo, &["merge", "-q", "--ff-only", &f.tip]);
    git(&f.repo, &["commit", "-q", "--allow-empty", "-m", "Local"]);
    let local = git(&f.repo, &["rev-parse", "HEAD"]);
    f.whole_close();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: checkout {}: it has commits past {}",
            f.repo.display(),
            &f.head[..12]
        ),
    );
    assert!(
        !lines.iter().any(|line| line.starts_with("moved:")),
        "{lines:#?}"
    );
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), local);
}

#[test]
fn a_commit_only_the_worktree_s_head_holds_is_refused() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    // The branch is merged and the tree is clean, but the worktree's own HEAD
    // is one commit past it, on no branch: removing the worktree would lose it.
    git(&f.worktree, &["checkout", "-q", "--detach"]);
    git(
        &f.worktree,
        &["commit", "-q", "--allow-empty", "-m", "Past"],
    );
    let held = git(&f.worktree, &["rev-parse", "HEAD"]);

    for extra in [&[][..], &["--discard"][..]] {
        let mut args = vec!["hand", "rig", SLUG];
        args.extend(extra);
        let output = f.run(&args);

        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert_eq!(stdout(&output), Vec::<String>::new());
        assert!(stderr(&output).contains(&held), "{}", stderr(&output));
        assert!(f.worktree.is_dir());
        assert_eq!(f.branches(), ["main", "x"]);
    }
}

#[test]
fn a_worktree_detached_at_a_merged_commit_closes() {
    let mut f = Fixture::merged();
    f.whole_close();
    git(&f.worktree, &["checkout", "-q", "--detach"]);

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!f.worktree.exists());
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn a_forge_branch_that_is_not_merged_refuses_when_the_local_branch_is_gone() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    git(&f.worktree, &["checkout", "-q", "--detach"]);
    git(&f.repo, &["branch", "-D", SLUG]);
    let elsewhere = "1".repeat(40);
    let listing = json!({"branches": [{"name": SLUG, "head": elsewhere}]}).to_string();
    f.forge(&["branches"], &listing, 0);

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), Vec::<String>::new());
    assert!(stderr(&output).contains(&elsewhere), "{}", stderr(&output));
    let mut wanted = f.head_calls();
    wanted.push(call(
        "weforge-forge",
        &["--repo", &f.repo_arg(), "branches"],
    ));
    assert_eq!(f.calls(), wanted);
    assert!(f.worktree.is_dir());
}

/// The record of a hand's kind, in a city of the new shape.
const KIND_TABLE: &str = r#"dir = "state"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"

[classes.premium]
claude = { id = "claude-fable-5-2", name = "Fable", effort = "high" }
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }
[classes.lightweight]
claude = { id = "claude-haiku-5-5", name = "Haiku", effort = "high" }

[policy]
speed = "standard"
second = "none"
"#;

#[test]
fn the_close_removes_the_hands_kind_record_and_leaves_the_others() {
    let mut f = Fixture::merged();
    fs::write(f.city.join("capacity.toml"), KIND_TABLE).unwrap();
    fs::create_dir_all(f.city.join("state")).unwrap();
    let entry = |kind: &str| json!({"kind": kind, "provider": "claude", "move": null, "at": "2026-11-20T00:00:00Z"});
    fs::write(
        f.city.join("state/hands.json"),
        json!({ALIAS: entry("implement"), "rig/weforge-method.y": entry("plan")}).to_string(),
    )
    .unwrap();
    f.whole_close();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let closed = line_at(&lines, &format!("closed: session {ALIAS}"));
    let released = line_at(&lines, "released: kind record");
    let worktree = line_at(
        &lines,
        &format!("removed: worktree {}", f.worktree.display()),
    );
    assert!(closed < released && released < worktree, "{lines:#?}");
    let record: Value =
        serde_json::from_str(&fs::read_to_string(f.city.join("state/hands.json")).unwrap())
            .unwrap();
    assert!(record.get(ALIAS).is_none(), "{record}");
    assert_eq!(record["rig/weforge-method.y"]["kind"], "plan", "{record}");
}

#[test]
fn a_close_with_no_record_prints_no_release_line() {
    let mut f = Fixture::merged();
    fs::write(f.city.join("capacity.toml"), KIND_TABLE).unwrap();
    f.whole_close();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        !stdout(&output)
            .iter()
            .any(|line| line.starts_with("released: kind")),
        "{:#?}",
        stdout(&output)
    );
}

#[test]
fn a_rebased_or_squashed_branch_is_proven_by_its_proposal() {
    // The default branch holds the change's tree in a commit of the forge's
    // own, which the tip is no ancestor of; the merged proposal's head is the
    // tip, and the branch the merge left is deleted at it.
    let mut f = Fixture::merged();
    f.unmerge();
    let tree = format!("{}^{{tree}}", f.tip);
    let squash = git(
        &f.repo,
        &["commit-tree", &tree, "-p", &f.first, "-m", "Squashed"],
    );
    let refspec = format!("{squash}:refs/heads/main");
    git(&f.repo, &["push", "-q", "origin", &refspec]);
    f.head = squash.clone();
    f.rigs();
    f.default_branch();
    let state = json!({
        "status": "merged",
        "head": f.tip,
        "merged_commit": squash,
        "ci": "pass",
        "branch": SLUG,
    });
    f.forge(&["state", "7", "--fetch"], &state.to_string(), 0);
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    f.quiet_watch();
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG, "--proposal", "7"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("removed: branch {SLUG}"));
    line_at(&lines, &format!("removed: forge-branch {SLUG}"));
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn the_mayor_s_command_is_quoted_for_a_shell() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "the city is down", 1);
    f.quiet_watch();
    f.forge_tail();
    f.mail_mayor(0);
    as_the_session(&mut f);

    // The branch is merged, so the proposal is never read.
    let output = f.run_in(
        &f.worktree.clone(),
        &["hand", "rig", SLUG, "--proposal", "it's; $1"],
    );

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    wait_for_end(lines.last().unwrap().strip_prefix("detached: ").unwrap());
    assert_eq!(
        f.mails(),
        [report_with(
            "had a step fail and left the beads",
            r" --proposal 'it'\''s; $1'"
        )]
    );
}

#[test]
fn a_city_hand_s_relative_repo_is_resolved_before_its_worktree_goes() {
    let mut f = Fixture::merged();
    git(
        &f.repo,
        &["worktree", "remove", f.worktree.to_str().unwrap()],
    );
    let worktrees = f.city.join(".gc/worktrees");
    fs::create_dir_all(&worktrees).unwrap();
    let worktree = worktrees.join(format!("weforge-method.{SLUG}"));
    git(
        &f.repo,
        &["worktree", "add", "-q", worktree.to_str().unwrap(), SLUG],
    );
    let alias = format!("weforge-method.{SLUG}");
    let open = json!({"ok": true, "schema_version": "1", "summary": {}, "filters": {},
        "sessions": [{"id": "s-1", "alias": alias, "closed": false,
            "work_dir": worktree.display().to_string()}]})
    .to_string();
    let list = ["session", "list", "--json", "--state", "all"];
    // The parent, then the run it hands on.
    f.default_branch();
    f.gc(&list, &open, 0);
    f.default_branch();
    f.gc(&list, &open, 0);
    f.gc(&["session", "close", &alias], "the city is down", 1);
    f.quiet_watch();
    f.forge_tail();
    f.mail_mayor(0);
    f.env.insert("GC_ALIAS".into(), alias.clone());
    f.env.insert("GC_SESSION_ID".into(), "s-1".into());

    // Through the directory the close removes.
    let output = f.run_in(
        &worktree,
        &["hand", "city", SLUG, "--repo", "../../../../repo"],
    );

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    wait_for_end(lines.last().unwrap().strip_prefix("detached: ").unwrap());
    let repo = f.repo_arg();
    assert_eq!(
        f.mails(),
        [report_of(
            "city",
            &alias,
            "had a step fail and left the beads",
            &format!(" --repo {repo}")
        )]
    );
    assert!(!worktree.exists());
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn a_run_that_cannot_start_mails_without_the_start_lock() {
    let mut f = Fixture::merged();
    fs::write(f.city.join("capacity.toml"), KIND_TABLE).unwrap();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.mail_mayor(0);
    as_the_session(&mut f);
    // A copy of the program, removed while it runs, so that it cannot be run
    // again; made by another process, so that no child of this one holds it
    // open for writing.
    let copies = f.h.root.path().join("copy");
    fs::create_dir(&copies).unwrap();
    let program = copies.join("weforge-close");
    assert!(
        Command::new("cp")
            .arg(env!("CARGO_BIN_EXE_weforge-close"))
            .arg(&program)
            .status()
            .unwrap()
            .success()
    );
    let path = format!(
        "{}:{}:{}",
        f.h.bin.display(),
        copies.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    f.env.insert("PATH".into(), path);
    let slow = |f: &mut Fixture, word: &str, secs: u64| {
        let (_, answers) = f
            .answers
            .iter_mut()
            .find(|(key, _)| key.contains(word))
            .unwrap();
        answers[0]["sleep_secs"] = json!(secs);
    };
    slow(&mut f, "\"rig\",\"list\"", 2);
    slow(&mut f, "\"mail\"", 8);
    let lock = f
        .city
        .join("state/hand-sessions/rig/weforge-method.x/session.lock");

    let output = thread::scope(|scope| {
        let close = scope.spawn(|| f.run_in(&f.worktree.clone(), &["hand", "rig", SLUG]));
        let start = Instant::now();
        while f.calls().is_empty() {
            assert!(start.elapsed() < Duration::from_secs(20), "no call");
            thread::sleep(Duration::from_millis(20));
        }
        fs::remove_file(&program).unwrap();
        close.join().unwrap()
    });
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let child = lines.last().unwrap().strip_prefix("detached: ").unwrap();
    let start = Instant::now();
    while f.mails().is_empty() {
        assert!(start.elapsed() < Duration::from_secs(20), "no mail");
        thread::sleep(Duration::from_millis(50));
    }

    // While the mail is under way, the lock is free.
    let file = fs::File::open(&lock).unwrap();
    // SAFETY: the file owns the descriptor for the call.
    let taken = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    assert_eq!(taken, 0, "the start lock is held while the mail is sent");
    drop(file);
    wait_for_end(child);
    assert_eq!(
        f.mails(),
        [report("could not start the run that does its steps")]
    );
    let log = fs::read_to_string(
        f.city
            .join(".gc/runtime/packs/weforge-method/close-hand-x.log"),
    )
    .unwrap();
    assert!(log.contains("close hand: "), "{log}");
    assert!(f.worktree.exists());
}

#[test]
fn a_proposal_that_begins_with_a_hyphen_reaches_the_detached_run_and_the_mail() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "the city is down", 1);
    f.quiet_watch();
    f.forge_tail();
    f.mail_mayor(0);
    as_the_session(&mut f);

    let output = f.run_in(
        &f.worktree.clone(),
        &["hand", "rig", SLUG, "--proposal=-p1"],
    );

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    wait_for_end(lines.last().unwrap().strip_prefix("detached: ").unwrap());
    assert_eq!(
        f.mails(),
        [report_with(
            "had a step fail and left the beads",
            " --proposal=-p1"
        )]
    );
}

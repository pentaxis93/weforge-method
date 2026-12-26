//! `gc weforge-method close sweep` removes and closes what merged work already
//! left in the city and its rigs. Each scenario runs through the launcher
//! `commands/close/run.sh`, which finds the program by name, with the test
//! double standing in for `gc` and `weforge-forge` (answers mode: an answer
//! the program does not ask for is harmless, a call with no answer fails the
//! run) and real `git` on temporary repositories whose `origin` is a bare
//! repository standing for the forge's storage.
//!
//! The store's answers are reduced as `tests/close_build.rs` reduces them: `bd
//! show` is the one-element array `bd 1.3.2` prints, `bd list --json` an
//! array, and a convoy's `bd show` the shape it prints for one
//! (`tests/fixtures/close/convoy-show.json`), each tracked bead given whole.

mod support;

use std::collections::HashMap;
use std::fs;
use std::os::fd::AsRawFd;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Map, Value, json};
use support::Harness;

const RIG: &str = "rig";
const ROOT: &str = "root-1";
const HELPER: &str = "helper-1";
const CONVOY: &str = "convoy-1";
const PART: &str = "part-1";
const MEMBERS: [&str; 2] = ["item-a", "item-b"];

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

/// The build the fixture's rig repository holds.
struct Build {
    /// The delivery worktree, by the real path of its directory.
    delivery: PathBuf,
    /// The item worktrees, detached, in the convoy's order.
    items: Vec<PathBuf>,
    /// The build's working directory, `weforge-build.<slug>.<n>`.
    artifact_root: PathBuf,
    /// The commit the build was tested at, and the commit the forge merged it
    /// as (a merge of `first` and it).
    tested: String,
    merged: String,
}

struct Fixture {
    h: Harness,
    /// The rig's repository on `main`, `worktrees` a link into `store`.
    repo: PathBuf,
    /// The rig's worktrees directory, by the real path the link names.
    worktrees: PathBuf,
    /// The city: a repository on `main` with a `.gc` directory.
    city: PathBuf,
    /// The city repository's head.
    city_head: String,
    /// The repository's first commit, on `main` before anything else.
    first: String,
    /// The head of the forge's default branch.
    head: String,
    build: Option<Build>,
    /// The rig's builds, as `bd list` prints them; its open beads; the open
    /// sessions; the rig's branches on the forge.
    builds: Vec<Value>,
    open: Vec<Value>,
    sessions: Vec<Value>,
    /// The sessions a later read gives, where they are not the first's.
    later_sessions: Option<Vec<Value>>,
    /// The rig's and the city's open beads a later read gives, where they are
    /// not the first's.
    later_open: Option<Vec<Value>>,
    later_city_open: Vec<Value>,
    forge_branches: Vec<Value>,
    /// Beads returned by `bd list --all --json -n 0 --has-metadata-key work_dir`,
    /// present only when the test registers a worktree lookup.
    work_dir_tasks: Option<Vec<Value>>,
    answers: Map<String, Value>,
    env: HashMap<String, String>,
}

impl Fixture {
    /// A city of one rig and nothing else: the rig's repository and the city's
    /// are on `main`, their checkouts level with the forge's head; no build,
    /// no worktree, no session and no open bead.
    fn base() -> Fixture {
        let h = Harness::new();
        h.link("gc");
        h.link("weforge-forge");
        let root = h.root.path().canonicalize().unwrap();
        let repo = root.join("repo");
        fs::create_dir(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        fs::write(repo.join("README.md"), "the repository\n").unwrap();
        git(&repo, &["add", "README.md"]);
        git(&repo, &["commit", "-q", "-m", "First"]);
        let first = git(&repo, &["rev-parse", "HEAD"]);
        let worktrees = root.join("store/repo");
        fs::create_dir_all(&worktrees).unwrap();
        symlink(&worktrees, repo.join("worktrees")).unwrap();

        let city = root.join("city");
        fs::create_dir_all(city.join(".gc")).unwrap();
        git(&city, &["init", "-q", "-b", "main"]);
        fs::write(city.join("city.toml"), "[city]\n").unwrap();
        git(&city, &["add", "city.toml"]);
        git(&city, &["commit", "-q", "-m", "City"]);
        let city_head = git(&city, &["rev-parse", "HEAD"]);

        let forge = root.join("forge.git");
        git(&root, &["init", "-q", "--bare", "-b", "main", "forge.git"]);
        git(&repo, &["remote", "add", "origin", forge.to_str().unwrap()]);
        git(&repo, &["push", "-q", "origin", "main"]);

        let mut f = Fixture {
            h,
            repo,
            worktrees,
            city,
            city_head,
            head: first.clone(),
            first,
            build: None,
            builds: Vec::new(),
            open: Vec::new(),
            sessions: Vec::new(),
            later_sessions: None,
            later_open: None,
            later_city_open: Vec::new(),
            forge_branches: Vec::new(),
            work_dir_tasks: None,
            answers: Map::new(),
            env: HashMap::new(),
        };
        f.env.insert("WEFORGE_CLOSE_LOOK_AGAIN".into(), "1".into());
        f
    }

    /// A city of one rig whose repository holds a confirmed merged build: a
    /// delivery worktree with one commit past `main`, two item worktrees, a
    /// parked ref under the first and the build's working directory holding a
    /// report; the forge's default branch has taken the delivery commit by a
    /// merge commit.
    fn merged_build() -> Fixture {
        let mut f = Fixture::base();
        let worktrees = f.worktrees.clone();
        let delivery = worktrees.join("weforge-method.clean-close.1");
        git(
            &f.repo,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                delivery.to_str().unwrap(),
            ],
        );
        fs::write(delivery.join("work.txt"), "the build's work\n").unwrap();
        git(&delivery, &["add", "work.txt"]);
        git(&delivery, &["commit", "-q", "-m", "Second"]);
        let tested = git(&delivery, &["rev-parse", "HEAD"]);
        let merged = git(
            &f.repo,
            &[
                "commit-tree",
                &format!("{tested}^{{tree}}"),
                "-p",
                &f.first,
                "-p",
                &tested,
                "-m",
                "Merge",
            ],
        );
        git(
            &f.repo,
            &["push", "-q", "origin", &format!("{merged}:refs/heads/main")],
        );

        let items: Vec<PathBuf> = MEMBERS.iter().map(|id| worktrees.join(id)).collect();
        for item in &items {
            git(
                &f.repo,
                &["worktree", "add", "-q", "--detach", item.to_str().unwrap()],
            );
        }
        git(
            &f.repo,
            &[
                "update-ref",
                &format!("refs/weforge/parked/{}/stash", MEMBERS[0]),
                &f.first,
            ],
        );
        let artifact_root = worktrees.join("weforge-build.clean-close.1");
        fs::create_dir_all(&artifact_root).unwrap();
        fs::write(artifact_root.join("report.md"), "evidence\n").unwrap();

        f.builds = vec![json!({"id": ROOT, "metadata": {"weforge.publish.helper_root": HELPER}})];
        f.head = merged.clone();
        f.build = Some(Build {
            delivery,
            items,
            artifact_root,
            tested,
            merged,
        });
        f
    }

    fn build(&self) -> &Build {
        self.build.as_ref().expect("a fixture with a build")
    }

    /// A linked worktree of the rig's repository in its worktrees directory,
    /// detached at `commit` (the first commit when none).
    fn worktree(&self, name: &str, commit: Option<&str>) -> PathBuf {
        let path = self.worktrees.join(name);
        git(
            &self.repo,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                path.to_str().unwrap(),
                commit.unwrap_or(&self.first),
            ],
        );
        path
    }

    /// A commit in `worktree` that no default branch holds.
    fn commit_off_the_default(&self, worktree: &Path) -> String {
        fs::write(worktree.join("off.txt"), "work in progress\n").unwrap();
        git(worktree, &["add", "off.txt"]);
        git(worktree, &["commit", "-q", "-m", "Off the default branch"]);
        git(worktree, &["rev-parse", "HEAD"])
    }

    /// Put the rig's worktrees directory inside the city's, as a city lays it
    /// out: `city/.gc/worktrees/rig`.
    fn relink_into_city(&mut self) {
        fs::remove_file(self.repo.join("worktrees")).unwrap();
        self.worktrees = self.city.join(".gc/worktrees/rig");
        fs::create_dir_all(&self.worktrees).unwrap();
        symlink(&self.worktrees, self.repo.join("worktrees")).unwrap();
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

    fn forge(&mut self, repo: &Path, args: &[&str], stdout: &str, code: i64) {
        let mut full = vec!["--repo".to_string(), repo.display().to_string()];
        full.extend(args.iter().map(|arg| arg.to_string()));
        self.expect("weforge-forge", &full, stdout, code);
    }

    /// `gc bd --rig rig show <id> --json` answers `metadata` as bd prints it.
    fn show(&mut self, id: &str, metadata: Value) {
        let shown = json!([{"id": id, "metadata": metadata}]).to_string();
        self.gc(&["bd", "--rig", RIG, "show", id, "--json"], &shown, 0);
    }

    /// What the sweep reads of the city before it removes anything: the rigs,
    /// the sessions, each scope's builds and open work, and each repository's
    /// default branch and branches.
    fn reads(&mut self) {
        let rigs = json!({
            "city_name": "scratch", "city_path": self.city.display().to_string(),
            "ok": true, "schema_version": "1",
            "rigs": [
                {"name": "hq", "path": self.city.display().to_string(), "hq": true},
                {"name": RIG, "path": self.repo.display().to_string(), "hq": false},
            ],
            "summary": {"total": 2, "suspended": 0, "running": 1},
        });
        self.gc(&["rig", "list", "--json"], &rigs.to_string(), 0);
        // The sessions are read once with the rest, and again just before
        // each removal: an answer the sweep does not ask for is harmless.
        let sessions = json!({"sessions": self.sessions});
        self.gc(&["session", "list", "--json"], &sessions.to_string(), 0);
        let later = self.later_sessions.as_ref().unwrap_or(&self.sessions);
        let later = json!({"sessions": later}).to_string();
        for _ in 0..16 {
            self.gc(&["session", "list", "--json"], &later, 0);
        }
        let builds = Value::Array(self.builds.clone()).to_string();
        self.gc(
            &[
                "bd",
                "--rig",
                RIG,
                "list",
                "--all",
                "--json",
                "-n",
                "0",
                "--metadata-field",
                "gc.kind=workflow",
            ],
            &builds,
            0,
        );
        // Each scope's open beads are read once with the rest, and again
        // just before each removal, as the sessions are.
        let list = [
            "list",
            "--json",
            "-n",
            "0",
            "--status",
            "open,in_progress,blocked,deferred",
        ];
        let rig_list: Vec<&str> = ["bd", "--rig", RIG].into_iter().chain(list).collect();
        let city_list: Vec<&str> = ["bd"].into_iter().chain(list).collect();
        let open = Value::Array(self.open.clone()).to_string();
        self.gc(&rig_list, &open, 0);
        self.gc(&city_list, "[]", 0);
        let later = Value::Array(self.later_open.as_ref().unwrap_or(&self.open).clone());
        let later_city = Value::Array(self.later_city_open.clone()).to_string();
        for _ in 0..16 {
            self.gc(&rig_list, &later.to_string(), 0);
            self.gc(&city_list, &later_city, 0);
        }
        // The rig's default branch is read once for the sweep, which a build's
        // steps take for the checkout they bring level; a second answer, for a
        // build in another repository, is harmless where unused.
        let head = json!({"branch": "main", "head": self.head}).to_string();
        let city_head = json!({"branch": "main", "head": self.city_head}).to_string();
        let branches = json!({"branches": self.forge_branches}).to_string();
        let repo = self.repo.clone();
        let city = self.city.clone();
        self.forge(&repo, &["default-branch"], &head, 0);
        self.forge(&repo, &["default-branch"], &head, 0);
        self.forge(&repo, &["branches"], &branches, 0);
        self.forge(&city, &["default-branch"], &city_head, 0);
        self.forge(&city, &["branches"], r#"{"branches": []}"#, 0);
    }

    /// The helper root as `bd show` prints it: the build's records, and the
    /// merge it confirms.
    fn helper(&mut self) {
        let records = self.helper_records();
        self.show(HELPER, records);
    }

    /// The helper root's records: the build's, and the merge it confirms.
    fn helper_records(&self) -> Value {
        let (merged, tested) = (self.build().merged.clone(), self.build().tested.clone());
        let delivery = self.build().delivery.display().to_string();
        let artifact_root = self.build().artifact_root.display().to_string();
        json!({
                "gc.build.publish_status": "published",
                "weforge.forge.merge.merged_commit": merged,
                "weforge.forge.propose.id": "proposal-1",
                "weforge.publish.tested_commit": tested,
                "weforge.publish.repository": self.repo.display().to_string(),
                "weforge.publish.worktree": delivery,
                "weforge.publish.part": PART,
                "weforge.publish.convoy": CONVOY,
                "weforge.publish.artifact_root": artifact_root,
        })
    }

    /// The steps `close build` takes for the confirmed build, with every task
    /// of the part closed: its convoy, the members' records, the convoy's and
    /// the part's close. A dry run takes the reads and none of the closes. The
    /// helper root, read to confirm the merge, is not read again.
    fn build_steps(&mut self, dry: bool) {
        let text = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/close/convoy-show.json"),
        )
        .unwrap();
        let mut convoy: Value = serde_json::from_str(&text).unwrap();
        for (member, item) in convoy[0]["dependencies"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .zip(self.build().items.clone())
        {
            member["metadata"]["work_dir"] = json!(item.display().to_string());
        }
        self.gc(
            &["bd", "--rig", RIG, "show", CONVOY, "--json"],
            &convoy.to_string(),
            0,
        );
        if !dry {
            self.gc(&["convoy", "--rig", RIG, "close", CONVOY], "", 0);
        }
        let part = json!([{"id": PART, "status": "open", "metadata": {}}]).to_string();
        self.gc(&["bd", "--rig", RIG, "show", PART, "--json"], &part, 0);
        let tasks = json!([
            {"id": "task-0", "status": "closed"},
            {"id": "task-1", "status": "closed"},
        ]);
        self.gc(
            &[
                "bd", "--rig", RIG, "list", "--parent", PART, "--all", "--json", "-n", "0",
            ],
            &tasks.to_string(),
            0,
        );
        if !dry {
            let reason = format!("Merged as {}", self.build().merged);
            self.gc(
                &["bd", "--rig", RIG, "close", PART, "--reason", &reason],
                "",
                0,
            );
        }
    }

    /// The sweep's own closing calls: Gas City's check of the convoys and its
    /// prune of the pack cache under its own guard.
    fn closing_calls(&mut self) {
        self.gc(&["convoy", "--rig", RIG, "check"], "", 0);
        self.gc(&["import", "prune", "--apply"], "", 0);
    }

    /// `bd list --has-metadata-key work_dir` holds no task for `path`.
    fn no_task_in(&mut self, _path: &Path) {
        self.work_dir_tasks.get_or_insert_with(Vec::new);
    }

    /// Add `answer` (a JSON array of beads) to the rig's `work_dir` listing,
    /// stamping `metadata.work_dir = path` where not already set.
    fn task_in(&mut self, path: &Path, answer: &str) {
        let mut beads: Vec<Value> = serde_json::from_str(answer).unwrap();
        let dir = path.display().to_string();
        for bead in &mut beads {
            let meta = bead
                .as_object_mut()
                .unwrap()
                .entry("metadata")
                .or_insert_with(|| json!({}));
            meta.as_object_mut()
                .unwrap()
                .entry("work_dir")
                .or_insert_with(|| json!(dir));
        }
        self.work_dir_tasks
            .get_or_insert_with(Vec::new)
            .extend(beads);
    }

    /// The file the sweep reads as the environment's workspace configuration.
    fn workspace(&self) -> PathBuf {
        self.h.root.path().join("workspace.toml")
    }

    fn run(&self, args: &[&str]) -> Output {
        let fixture = self.h.root.path().join("fixture.json");
        let mut answers = self.answers.clone();
        if let Some(tasks) = &self.work_dir_tasks {
            let key = serde_json::to_string(&json!([
                "gc",
                [
                    "--city",
                    self.city.display().to_string(),
                    "bd",
                    "--rig",
                    RIG,
                    "list",
                    "--all",
                    "--json",
                    "-n",
                    "0",
                    "--has-metadata-key",
                    "work_dir",
                ]
            ]))
            .unwrap();
            answers.entry(key).or_insert_with(
                || json!([{"stdout": Value::Array(tasks.clone()).to_string(), "code": 0}]),
            );
        }
        fs::write(&fixture, Value::Object(answers).to_string()).unwrap();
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
        // The environment's workspace configuration, absent unless a test
        // writes it, so that no run reads the account's own.
        env.insert(
            "WEFORGE_WORKSPACE_SETTINGS".into(),
            self.workspace().display().to_string(),
        );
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

    /// Fail unless the lines of a dry run say nothing was done, and the calls
    /// it has made so far changed neither the store, the forge nor the cache.
    /// The call log is the fixture's whole log, so a dry run is read before
    /// any acting run.
    fn assert_nothing_acted(&self, lines: &[String]) {
        assert!(
            !lines.iter().any(
                |line| ["removed:", "closed:", "moved:", "recorded:", "gone:"]
                    .iter()
                    .any(|kind| line.starts_with(kind))
            ),
            "{lines:#?}"
        );
        for (tool, args) in self.calls() {
            let verbs = [
                "close",
                "update",
                "delete-ref",
                "delete",
                "check",
                "--apply",
            ];
            assert!(
                !args.iter().any(|arg| verbs.contains(&arg.as_str())),
                "{tool} {args:?}"
            );
        }
    }

    /// `sweep --dry-run` over the fixture as it stands: it succeeds and acts on
    /// nothing, and its lines are returned. The caller checks the state the
    /// run must have left alone; an acting run on the same fixture follows.
    fn dry_run(&mut self) -> Vec<String> {
        // Gas City's prune is a dry run without `--apply`.
        self.gc(&["import", "prune"], "", 0);
        let output = self.run(&["sweep", "--dry-run"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let lines = stdout(&output);
        self.assert_nothing_acted(&lines);
        lines
    }

    /// A hand's worktree on a new branch `slug` at the default branch's head.
    fn hand(&self, slug: &str) -> PathBuf {
        let path = self.worktrees.join(format!("weforge-method.{slug}"));
        git(
            &self.repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                slug,
                path.to_str().unwrap(),
                &self.first,
            ],
        );
        path
    }

    fn session_list_key(&self) -> String {
        serde_json::to_string(&json!([
            "gc",
            [
                "--city",
                self.city.display().to_string(),
                "session",
                "list",
                "--json"
            ]
        ]))
        .unwrap()
    }

    fn session_lists(&self) -> usize {
        self.calls()
            .iter()
            .filter(|(tool, args)| {
                tool == "gc" && args.ends_with(&["session", "list", "--json"].map(String::from))
            })
            .count()
    }

    /// The sweep, with `act` run while the look just before its first removal
    /// reads the sessions, which takes three seconds here.
    fn sweep_with_the_late_look_slow(&mut self, act: impl FnOnce(&Fixture)) -> Output {
        let key = self.session_list_key();
        self.answers.get_mut(&key).unwrap()[1]["sleep_secs"] = json!(3);
        let f = &*self;
        thread::scope(|scope| {
            let sweep = scope.spawn(|| f.run(&["sweep"]));
            let start = Instant::now();
            while f.session_lists() < 2 {
                assert!(start.elapsed() < Duration::from_secs(20), "no late look");
                thread::sleep(Duration::from_millis(20));
            }
            act(f);
            sweep.join().unwrap()
        })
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

/// The lines that say the worktree or directory `path` is left.
fn left_lines(lines: &[String], path: &Path) -> Vec<String> {
    let mine = [
        format!("left: worktree {}: ", path.display()),
        format!("left: directory {}: ", path.display()),
    ];
    lines
        .iter()
        .filter(|line| mine.iter().any(|start| line.starts_with(start)))
        .cloned()
        .collect()
}

/// The index of the line `wanted` in `lines`, failing the test when it is absent.
fn line_at(lines: &[String], wanted: &str) -> usize {
    lines
        .iter()
        .position(|line| line == wanted)
        .unwrap_or_else(|| panic!("no line {wanted:?} in {lines:#?}"))
}

#[test]
fn a_build_is_closed_from_the_listing_and_the_sweep_s_own_reads() {
    // The helper root is a workflow root, so the listing gives its records,
    // and the default branch the sweep read for the rig serves the build: no
    // read of the helper's own, and one of the forge's default branch.
    let mut f = Fixture::merged_build();
    let records = f.helper_records();
    f.builds.push(json!({"id": HELPER, "metadata": records}));
    f.reads();
    f.build_steps(false);
    f.closing_calls();
    // A caller that bounds the sweep's time is told what it reads.
    f.env.insert("WEFORGE_CLOSE_WITHIN".into(), "600".into());

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(&stdout(&output), &format!("closed: part {PART}"));
    let said: Vec<String> = stderr(&output).lines().map(String::from).collect();
    let at = [
        "reading: the builds".to_string(),
        format!("reading: the build {ROOT} of {RIG}"),
        "reading: the scratch".to_string(),
    ]
    .map(|line| line_at(&said, &line));
    assert!(at[0] < at[1] && at[1] < at[2], "{said:#?}");
    assert!(
        said.iter().all(|line| line.starts_with("reading: ")),
        "{said:#?}"
    );
    let calls = f.calls();
    assert!(
        !calls
            .iter()
            .any(|(_, args)| args.iter().any(|arg| arg == HELPER) && args.contains(&"show".into())),
        "{calls:#?}"
    );
    let repo = f.repo.display().to_string();
    let reads = calls
        .iter()
        .filter(|(tool, args)| {
            tool == "weforge-forge" && args[1] == repo && args[2] == "default-branch"
        })
        .count();
    assert_eq!(reads, 1, "{calls:#?}");
}

#[test]
fn a_bounded_sweep_out_of_time_stops_and_says_what_it_was_reading() {
    // The convoy's read takes two seconds of the sweep's one.
    let mut f = Fixture::merged_build();
    f.reads();
    f.helper();
    f.build_steps(true);
    let key = serde_json::to_string(&json!([
        "gc",
        [
            "--city",
            f.city.display().to_string(),
            "bd",
            "--rig",
            RIG,
            "show",
            CONVOY,
            "--json"
        ]
    ]))
    .unwrap();
    f.answers.get_mut(&key).unwrap()[0]["sleep_secs"] = json!(2);
    f.env.insert("WEFORGE_CLOSE_WITHIN".into(), "1".into());

    let output = f.run(&["sweep", "--dry-run"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let said = stderr(&output);
    let last = said.lines().last().unwrap_or_default();
    assert_eq!(
        last,
        format!("close sweep: out of time after 1s, reading the build {ROOT} of {RIG}"),
        "{said}"
    );
    // It stops there: no later step runs.
    assert!(!said.contains("reading: the item worktrees"), "{said}");
}

#[test]
fn a_bounded_sweep_out_of_time_in_its_first_read_says_so() {
    // The rig list takes two seconds of the sweep's one, and then fails.
    let mut f = Fixture::merged_build();
    let mut full = vec!["--city".to_string(), f.city.display().to_string()];
    full.extend(["rig", "list", "--json"].map(String::from));
    let key = serde_json::to_string(&json!(["gc", full])).unwrap();
    f.answers
        .insert(key, json!([{"stdout": "", "code": 1, "sleep_secs": 2}]));
    f.env.insert("WEFORGE_CLOSE_WITHIN".into(), "1".into());

    let output = f.run(&["sweep", "--dry-run"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let said = stderr(&output);
    assert_eq!(
        said.lines().last().unwrap_or_default(),
        "close sweep: out of time after 1s, reading the city, its rigs, sessions and open work",
        "{said}"
    );
}

#[test]
fn a_merged_build_s_leavings_are_removed() {
    let mut f = Fixture::merged_build();
    f.reads();
    // The sweep confirms the merge from the helper root, then takes the steps
    // `close build` takes.
    f.helper();
    f.build_steps(false);
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let build = f.build();
    let parked = format!("refs/weforge/parked/{}/stash", MEMBERS[0]);
    let order = [
        format!(
            "moved: {} {}..{}",
            f.repo.display(),
            &f.first[..12],
            &build.merged[..12]
        ),
        format!("removed: worktree {}", build.delivery.display()),
        format!("removed: worktree {}", build.items[0].display()),
        format!("removed: parked-ref {parked}"),
        format!("removed: worktree {}", build.items[1].display()),
        format!(
            "removed: working-directory {}",
            build.artifact_root.display()
        ),
        format!("closed: convoy {CONVOY}"),
        format!("closed: part {PART}"),
    ];
    let at: Vec<usize> = order.iter().map(|line| line_at(&lines, line)).collect();
    assert!(
        at.windows(2).all(|pair| pair[0] < pair[1]),
        "the steps ran out of order: {lines:#?}"
    );

    // Every worktree and the working directory are gone, and git lists none
    // but the checkout.
    for path in [
        &build.delivery,
        &build.items[0],
        &build.items[1],
        &build.artifact_root,
    ] {
        assert!(!path.exists(), "{} remains", path.display());
    }
    // Git lists the checkout alone; the parked ref is deleted, and the checkout
    // is level with the merged commit.
    let listed = git(&f.repo, &["worktree", "list", "--porcelain"]);
    assert_eq!(listed.matches("worktree ").count(), 1, "{listed}");
    assert_eq!(f.branches(), ["main"]);
    assert_eq!(git(&f.repo, &["for-each-ref", "refs/weforge/parked"]), "");
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), build.merged);
}

#[test]
fn an_item_worktree_of_a_closed_task_of_a_merged_part_is_removed() {
    // The build itself is no longer in the store. The worktree holds a commit
    // the default branch lacks and an untracked file; its task is closed and
    // its part records the merge.
    let mut f = Fixture::base();
    let item = f.worktree("item-z", None);
    f.commit_off_the_default(&item);
    fs::write(item.join("scratch.txt"), "untracked\n").unwrap();
    git(
        &f.repo,
        &["update-ref", "refs/weforge/parked/task-z/stash", &f.first],
    );
    f.reads();
    f.task_in(
        &item,
        r#"[{"id": "task-z", "status": "closed", "parent": "part-z"}]"#,
    );
    f.show("part-z", json!({"weforge.close.merged_commit": f.head}));
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("removed: worktree {}", item.display()));
    line_at(
        &lines,
        "removed: parked-ref refs/weforge/parked/task-z/stash",
    );
    assert!(!item.exists());
    assert_eq!(git(&f.repo, &["for-each-ref", "refs/weforge/parked"]), "");
}

#[test]
fn an_item_worktree_of_an_open_task_is_not_taken_for_a_merged_one() {
    // Its task is closed but its part records no merge: the worktree holds a
    // commit the default branch lacks, so it is left.
    let mut f = Fixture::base();
    let item = f.worktree("item-y", None);
    let off = f.commit_off_the_default(&item);
    f.reads();
    f.task_in(
        &item,
        r#"[{"id": "task-y", "status": "closed", "parent": "part-y"}]"#,
    );
    f.show("part-y", json!({}));
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "left: worktree {}: its head {} is not on the default branch",
            item.display(),
            &off[..12]
        ),
    );
    assert!(item.exists());
}

#[test]
fn a_merged_hand_s_worktree_and_branch_are_removed() {
    let mut f = Fixture::base();
    let hand = f.worktrees.join("weforge-method.hand-slug");
    git(
        &f.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "hand-slug",
            hand.to_str().unwrap(),
        ],
    );
    // A session's litter is no change.
    fs::create_dir_all(hand.join(".gc/tmp")).unwrap();
    fs::write(hand.join(".gc/tmp/skill.b64"), "x").unwrap();
    f.reads();
    f.no_task_in(&hand);
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let at = [
        line_at(&lines, &format!("removed: worktree {}", hand.display())),
        line_at(&lines, "removed: branch hand-slug"),
    ];
    assert!(at[0] < at[1], "{lines:#?}");
    assert!(!hand.exists());
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn a_forge_branch_on_the_default_is_deleted_and_another_left() {
    let mut f = Fixture::base();
    let off = git(
        &f.repo,
        &[
            "commit-tree",
            &format!("{}^{{tree}}", f.first),
            "-p",
            &f.first,
            "-m",
            "Off",
        ],
    );
    f.forge_branches = vec![
        json!({"name": "merged-feature", "head": f.first}),
        json!({"name": "ahead", "head": off}),
    ];
    f.reads();
    let repo = f.repo.clone();
    let first = f.first.clone();
    f.forge(
        &repo,
        &["delete-ref", "refs/heads/merged-feature", "--lease", &first],
        r#"{"deleted": true, "announced": false}"#,
        0,
    );
    f.closing_calls();

    // The dry run says what it would delete and deletes nothing.
    let dry = f.dry_run();
    line_at(&dry, "would-remove: forge-branch merged-feature");
    line_at(
        &dry,
        &format!(
            "left: forge-branch ahead: its head {} is not on the default branch",
            &off[..12]
        ),
    );

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, "removed: forge-branch merged-feature");
    line_at(
        &lines,
        &format!(
            "left: forge-branch ahead: its head {} is not on the default branch",
            &off[..12]
        ),
    );
    // Only the branch on the default is deleted, leased to its head.
    let deletes: Vec<_> = f
        .calls()
        .into_iter()
        .filter(|(tool, args)| tool == "weforge-forge" && args.contains(&"delete-ref".to_string()))
        .collect();
    assert_eq!(deletes.len(), 1, "{deletes:#?}");
    assert!(
        deletes[0]
            .1
            .contains(&"refs/heads/merged-feature".to_string())
    );
    assert!(deletes[0].1.contains(&first));
}

#[test]
fn an_open_session_s_worktree_is_left() {
    let mut f = Fixture::base();
    // Each is clean and its head is on the default branch.
    let session = f.worktree("session-wt", None);
    let task = f.worktree("task-wt", None);
    // A pool worker's `work_dir` is its agent's home; the process works in a
    // directory below the worktree, named by `worker_dir`.
    let pool = f.worktree("pool-wt", None);
    let below = pool.join("sub");
    fs::create_dir(&below).unwrap();
    f.sessions = vec![
        json!({"id": "s1", "closed": false, "work_dir": session.display().to_string()}),
        json!({
            "id": "s2", "closed": false,
            "work_dir": f.city.display().to_string(),
            "worker_dir": below.display().to_string(),
        }),
    ];
    f.open = vec![json!({"id": "t1", "metadata": {"work_dir": task.display().to_string()}})];
    f.reads();
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: worktree {}: an open session names it",
            session.display()
        ),
    );
    line_at(
        &lines,
        &format!("left: worktree {}: an open task names it", task.display()),
    );
    line_at(
        &lines,
        &format!(
            "left: worktree {}: an open session names it",
            pool.display()
        ),
    );
    assert!(session.exists() && task.exists() && pool.exists());
    // No store query was made for either: an open session or task decides.
    assert!(
        !f.calls()
            .iter()
            .any(|(_, args)| args.iter().any(|arg| arg.contains("work_dir"))),
        "{:#?}",
        f.calls()
    );
}

#[test]
fn a_worktree_with_an_unmerged_commit_is_left() {
    let mut f = Fixture::base();
    let branch = f.worktrees.join("feature-wt");
    git(
        &f.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "feature",
            branch.to_str().unwrap(),
        ],
    );
    let off = f.commit_off_the_default(&branch);
    f.reads();
    f.no_task_in(&branch);
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: worktree {}: its head {} is not on the default branch",
            branch.display(),
            &off[..12]
        ),
    );
    // Its branch is held by the worktree, so nothing else is said or done.
    assert!(branch.exists());
    assert_eq!(f.branches(), ["feature", "main"]);
}

#[test]
fn a_directory_of_litter_and_an_unnamed_empty_one_are_removed() {
    let mut f = Fixture::base();
    f.relink_into_city();
    let root = f.city.join(".gc/worktrees");
    // Removed: empty and named by no link, holding only litter, and holding
    // only litter inside the rig's own directory.
    fs::create_dir_all(root.join("stale")).unwrap();
    fs::create_dir_all(root.join("leftover/.gc/tmp")).unwrap();
    fs::write(root.join("leftover/.gc/tmp/x"), "x").unwrap();
    fs::create_dir_all(f.worktrees.join("gone-hand/.claude")).unwrap();
    // Kept: work, a `.git` file naming no worktree git lists, and the rig's
    // own directory the link names.
    fs::create_dir_all(root.join("keep")).unwrap();
    fs::write(root.join("keep/notes.md"), "work").unwrap();
    fs::create_dir_all(root.join("stray")).unwrap();
    fs::write(root.join("stray/.git"), "gitdir: /nowhere/else\n").unwrap();
    f.reads();
    f.closing_calls();
    let doomed = [
        root.join("stale"),
        root.join("leftover"),
        f.worktrees.join("gone-hand"),
    ];

    // The dry run names each directory and removes none.
    let dry = f.dry_run();
    for gone in &doomed {
        line_at(&dry, &format!("would-remove: directory {}", gone.display()));
        assert!(gone.exists(), "{} was removed by a dry run", gone.display());
    }
    assert!(root.join("leftover/.gc/tmp/x").exists());

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    for gone in doomed {
        line_at(&lines, &format!("removed: directory {}", gone.display()));
        assert!(!gone.exists(), "{} remains", gone.display());
    }
    assert!(root.join("keep/notes.md").exists());
    assert!(f.worktrees.is_dir(), "the link's own directory was removed");
    // What it leaves it says, with the reason.
    line_at(
        &lines,
        &format!(
            "left: directory {}: it holds more than a session's litter",
            root.join("keep").display()
        ),
    );
    line_at(
        &lines,
        &format!(
            "left: directory {}: its .git names a path git does not list",
            root.join("stray").display()
        ),
    );
    assert!(root.join("stray/.git").exists());
}

#[test]
fn a_removed_rig_s_store_processes_are_stopped_and_no_other() {
    let mut f = Fixture::base();
    let root = f.h.root.path().canonicalize().unwrap();
    let gone = root.join("gone-rig");
    // The removed rig's repository still has a hand's worktree in the city's
    // worktrees directory, which the sweep reads as a repository of its own;
    // that does not make the rig current.
    fs::create_dir(&gone).unwrap();
    git(&gone, &["init", "-q", "-b", "main"]);
    git(&gone, &["commit", "-q", "--allow-empty", "-m", "Gone"]);
    let gone_head = git(&gone, &["rev-parse", "HEAD"]);
    let leftover = f.city.join(".gc/worktrees/gone-rig.hand");
    git(
        &gone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            leftover.to_str().unwrap(),
        ],
    );
    // The journal names the city, the rig and a scope that is neither.
    let scope = |path: &Path| json!({"scope_path": path.display().to_string()});
    let journal = json!({"version": 1, "scopes": {
        "city": scope(&f.city), "rig:rig": scope(&f.repo), "path:gone": scope(&gone),
    }});
    fs::write(f.city.join(".gc/scope-ownership.json"), journal.to_string()).unwrap();
    // Real children stand for the processes; the process table is a directory
    // naming each one's arguments, so no other process is read or signalled.
    let spawn = || {
        Command::new("sleep")
            .arg("60")
            .spawn()
            .expect("a child to stop")
    };
    let (mut proxy, mut server, mut live) = (spawn(), spawn(), spawn());
    // A watchdog of a sibling directory whose name begins as the removed
    // scope's watchdog path does: it is not matched by a prefix of the string.
    let mut decoy = spawn();
    // A server that stopped after the table was read: it is reaped, so a signal
    // to it finds no such process.
    let mut stopped = Command::new("true").spawn().expect("a child to stop");
    stopped.wait().unwrap();
    let proc = root.join("proc");
    let table = |child: &std::process::Child, argv: Vec<String>| {
        let dir = proc.join(child.id().to_string());
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("cmdline"), argv.join("\0") + "\0").unwrap();
    };
    let words = |list: &[&str]| list.iter().map(|word| word.to_string()).collect::<Vec<_>>();
    let dolt = |scope: &Path| scope.join(".beads/dolt").display().to_string();
    table(
        &proxy,
        [
            words(&["bd", "db-proxy-child", "--root"]),
            vec![dolt(&gone)],
        ]
        .concat(),
    );
    table(
        &server,
        [
            words(&["dolt", "sql-server", "--config"]),
            vec![format!("{}/config.yaml", dolt(&gone))],
        ]
        .concat(),
    );
    table(
        &live,
        [
            words(&["dolt", "sql-server", "--config"]),
            vec![format!("{}/config.yaml", dolt(&f.repo))],
        ]
        .concat(),
    );
    table(
        &decoy,
        words(&["gc", "__gc-managed-dolt-scope-watchdog"])
            .into_iter()
            .chain([format!("{}/.gc/runtime/packs/dolt-other/x", gone.display())])
            .collect(),
    );
    table(
        &stopped,
        [
            words(&["dolt", "sql-server", "--config"]),
            vec![format!("{}/config.yaml", dolt(&gone))],
        ]
        .concat(),
    );
    f.env
        .insert("WEFORGE_CLOSE_PROC".into(), proc.display().to_string());
    f.reads();
    f.forge(
        &gone,
        &["default-branch"],
        &json!({"branch": "main", "head": gone_head}).to_string(),
        0,
    );
    f.closing_calls();
    let gone_root = gone.display();

    // The dry run names the processes and signals none.
    let dry = f.dry_run();
    for pid in [proxy.id(), server.id()] {
        line_at(
            &dry,
            &format!("would-remove: store-process {pid} {gone_root}"),
        );
    }
    for child in [&mut proxy, &mut server, &mut live, &mut decoy] {
        assert!(child.try_wait().unwrap().is_none(), "a dry run signalled");
    }

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let at = [
        line_at(
            &lines,
            &format!("removed: store-process {} {gone_root}", proxy.id()),
        ),
        line_at(
            &lines,
            &format!("removed: store-process {} {gone_root}", server.id()),
        ),
    ];
    // What restarts the server is stopped first.
    assert!(at[0] < at[1], "{lines:#?}");
    // A process that is already gone is said to be gone, not a failure.
    line_at(
        &lines,
        &format!("gone: store-process {} {gone_root}", stopped.id()),
    );
    use std::os::unix::process::ExitStatusExt;
    assert_eq!(proxy.wait().unwrap().signal(), Some(15));
    assert_eq!(server.wait().unwrap().signal(), Some(15));
    // The live rig's server is neither listed nor signalled, and nor is a
    // process whose path only begins as the watchdog's does.
    assert!(live.try_wait().unwrap().is_none());
    assert!(decoy.try_wait().unwrap().is_none());
    assert!(
        !lines
            .iter()
            .any(|line| line.contains(&decoy.id().to_string())),
        "{lines:#?}"
    );
    decoy.kill().unwrap();
    decoy.wait().unwrap();
    assert!(
        !lines
            .iter()
            .any(|line| line.contains(&live.id().to_string())),
        "{lines:#?}"
    );
    live.kill().unwrap();
    live.wait().unwrap();
}

#[test]
fn a_confirmed_build_s_worktrees_under_an_open_session_or_task_are_left() {
    let mut f = Fixture::merged_build();
    let build = f.build();
    let (delivery, artifact_root) = (build.delivery.clone(), build.artifact_root.clone());
    let (kept_item, removed_item) = (build.items[0].clone(), build.items[1].clone());
    // An open session works in the delivery worktree, another in the build's
    // working directory; an open task names an item
    // worktree. The confirmed merge proves the work in them, not that no one
    // is using them.
    let session = |dir: &Path| json!({"closed": false, "work_dir": dir.display().to_string()});
    f.sessions = vec![session(&delivery), session(&artifact_root)];
    f.open = vec![json!({"id": "t1", "metadata": {"work_dir": kept_item.display().to_string()}})];
    f.reads();
    f.helper();
    f.build_steps(false);
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let session_names = "an open session names it";
    let once = |wanted: String| {
        line_at(&lines, &wanted);
        assert_eq!(
            lines.iter().filter(|line| **line == wanted).count(),
            1,
            "{wanted}: {lines:#?}"
        );
    };
    once(format!(
        "left: worktree {}: {session_names}",
        delivery.display()
    ));
    once(format!(
        "left: worktree {}: an open task names it",
        kept_item.display()
    ));
    once(format!(
        "left: working-directory {}: {session_names}",
        artifact_root.display()
    ));
    for kept in [&delivery, &kept_item, &artifact_root] {
        assert!(kept.exists(), "{} was removed", kept.display());
    }
    // The rest of the build is still closed: the other item worktree and the
    // parked ref, the convoy and the part.
    line_at(
        &lines,
        &format!("removed: worktree {}", removed_item.display()),
    );
    line_at(
        &lines,
        &format!(
            "removed: parked-ref refs/weforge/parked/{}/stash",
            MEMBERS[0]
        ),
    );
    line_at(&lines, &format!("closed: convoy {CONVOY}"));
    line_at(&lines, &format!("closed: part {PART}"));
    assert!(!removed_item.exists());
    assert_eq!(f.branches(), ["main"]);
}

#[test]
fn a_report_a_build_names_is_not_called_unnamed() {
    // The confirmed build's reports are inside the checkout, and so are those
    // of a build under way, which has no merge to confirm. A dry run lists the
    // first as removed and neither as unnamed; a file no build names is left.
    let mut f = Fixture::merged_build();
    let repo = f.repo.clone();
    let reports = repo.join("reports");
    let drafts = repo.join("drafts");
    let stray = repo.join("stray.md");
    fs::remove_dir_all(&f.build().artifact_root).unwrap();
    f.build.as_mut().unwrap().artifact_root = reports.clone();
    // Git quotes a path with a space unless it is read as `-z`; a build names
    // such a file too.
    for (dir, file) in [(&reports, "final report.md"), (&drafts, "rough draft.md")] {
        fs::create_dir(dir).unwrap();
        fs::write(dir.join(file), "evidence\n").unwrap();
    }
    fs::write(&stray, "who wrote this\n").unwrap();
    f.builds
        .push(json!({"id": "root-2", "metadata": {"weforge.publish.helper_root": "helper-2"}}));
    f.reads();
    f.helper();
    f.show(
        "helper-2",
        json!({
            "weforge.publish.repository": repo.display().to_string(),
            "weforge.publish.artifact_root": drafts.display().to_string(),
        }),
    );
    f.build_steps(true);
    f.gc(&["import", "prune"], "0 referenced, 0 unreferenced\n", 0);

    let output = f.run(&["sweep", "--dry-run"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!("would-remove: report {}", reports.display()),
    );
    line_at(
        &lines,
        &format!("left: report {}: no build names it", stray.display()),
    );
    let unnamed: Vec<_> = lines
        .iter()
        .filter(|line| line.starts_with("left: report "))
        .collect();
    assert_eq!(unnamed.len(), 1, "{lines:#?}");
}

#[test]
fn a_part_that_records_a_merge_is_closed_when_nothing_beneath_it_is_open() {
    fn children(part: &str) -> [&str; 10] {
        [
            "bd", "--rig", RIG, "list", "--parent", part, "--all", "--json", "-n", "0",
        ]
    }
    let mut f = Fixture::base();
    let merged = json!({"weforge.close.merged_commit": f.head});
    f.open = vec![
        json!({"id": "part-y", "status": "open", "metadata": merged}),
        json!({"id": "part-w", "status": "open", "metadata": merged}),
    ];
    f.reads();
    f.gc(
        &children("part-y"),
        r#"[{"id": "task-y", "status": "closed"}]"#,
        0,
    );
    f.gc(
        &children("part-w"),
        r#"[{"id": "task-w", "status": "in_progress"}]"#,
        0,
    );
    let reason = format!("Merged as {}", f.head);
    f.gc(
        &["bd", "--rig", RIG, "close", "part-y", "--reason", &reason],
        "",
        0,
    );
    f.closing_calls();

    // The dry run says it would close the part and closes nothing.
    let dry = f.dry_run();
    line_at(&dry, "would-close: part part-y");
    assert!(!dry.iter().any(|line| line.contains("part-w")), "{dry:#?}");

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, "closed: part part-y");
    assert!(
        !lines.iter().any(|line| line.contains("part-w")),
        "{lines:#?}"
    );
    let closes: Vec<_> = f
        .calls()
        .into_iter()
        .filter(|(tool, args)| tool == "gc" && args.contains(&"close".to_string()))
        .collect();
    assert_eq!(closes.len(), 1, "{closes:#?}");
}

#[test]
fn a_merged_local_branch_is_removed_and_a_failed_removal_does_not_stop_the_rest() {
    let mut f = Fixture::base();
    let off = git(
        &f.repo,
        &[
            "commit-tree",
            &format!("{}^{{tree}}", f.first),
            "-p",
            &f.first,
            "-m",
            "Off",
        ],
    );
    for name in ["merged-a", "merged-b", "merged-c"] {
        git(&f.repo, &["branch", name, &f.first]);
    }
    git(&f.repo, &["update-ref", "refs/heads/ahead", &off]);
    // A lock on one branch's ref makes its removal fail.
    fs::write(f.repo.join(".git/refs/heads/merged-b.lock"), "").unwrap();
    f.reads();
    f.closing_calls();

    let dry = f.dry_run();
    for name in ["merged-a", "merged-b", "merged-c"] {
        line_at(&dry, &format!("would-remove: branch {name}"));
    }
    assert_eq!(
        f.branches(),
        ["ahead", "main", "merged-a", "merged-b", "merged-c"]
    );

    let output = f.run(&["sweep"]);

    // The failure is said and the exit is 1, after the later branch went.
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("close sweep: branch merged-b"),
        "{}",
        stderr(&output)
    );
    let lines = stdout(&output);
    line_at(&lines, "removed: branch merged-a");
    line_at(&lines, "removed: branch merged-c");
    line_at(
        &lines,
        &format!(
            "left: branch ahead: its tip {} is not on the default branch",
            &off[..12]
        ),
    );
    assert_eq!(f.branches(), ["ahead", "main", "merged-b"]);
}

#[test]
fn the_exclusion_is_written_once() {
    let mut f = Fixture::base();
    // A session's files show as untracked until the exclusion is written.
    fs::create_dir_all(f.repo.join(".gc")).unwrap();
    fs::write(f.repo.join(".gc/session.log"), "x").unwrap();
    f.reads();
    f.closing_calls();

    let first = f.run(&["sweep"]);
    let second = f.run(&["sweep"]);

    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    assert_eq!(second.status.code(), Some(0), "{}", stderr(&second));
    for repo in [&f.repo, &f.city] {
        let file = repo.join(".git/info/exclude");
        let text = fs::read_to_string(&file).unwrap();
        assert_eq!(
            text.matches("# weforge-close: a session's files").count(),
            1
        );
        for name in ["/.gc/", "/.claude/", "/.agents/", "/.codex/", "/.gemini/"] {
            assert_eq!(
                text.lines().filter(|line| *line == name).count(),
                1,
                "{text}"
            );
        }
        line_at(
            &stdout(&first),
            &format!("recorded: exclude {}", file.display()),
        );
    }
    assert!(
        !stdout(&second)
            .iter()
            .any(|line| line.starts_with("recorded:")),
        "{:#?}",
        stdout(&second)
    );
    assert_eq!(git(&f.repo, &["status", "--porcelain"]), "?? worktrees");
}

#[test]
fn an_existing_exclusion_missing_a_litter_name_is_brought_level_once() {
    let mut f = Fixture::base();
    let old = "# weforge-close: a session's files\n/.gc/\n/.claude/\n/.agents/\n/.codex/\n";
    for repo in [&f.repo, &f.city] {
        fs::write(repo.join(".git/info/exclude"), old).unwrap();
    }
    fs::create_dir_all(f.repo.join(".gemini/skills")).unwrap();
    fs::write(f.repo.join(".gemini/skills/one.md"), "x").unwrap();
    f.reads();
    f.closing_calls();

    let first = f.run(&["sweep"]);
    let second = f.run(&["sweep"]);

    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    assert_eq!(second.status.code(), Some(0), "{}", stderr(&second));
    for repo in [&f.repo, &f.city] {
        let file = repo.join(".git/info/exclude");
        let text = fs::read_to_string(&file).unwrap();
        assert_eq!(
            text.matches("# weforge-close: a session's files").count(),
            1,
            "{text}"
        );
        for name in ["/.gc/", "/.claude/", "/.agents/", "/.codex/", "/.gemini/"] {
            assert_eq!(
                text.lines().filter(|line| *line == name).count(),
                1,
                "{text}"
            );
        }
        line_at(
            &stdout(&first),
            &format!("recorded: exclude {}", file.display()),
        );
    }
    assert!(
        !stdout(&second)
            .iter()
            .any(|line| line.starts_with("recorded:")),
        "{:#?}",
        stdout(&second)
    );
    assert_eq!(git(&f.repo, &["status", "--porcelain"]), "?? worktrees");
}

#[test]
fn the_dry_run_changes_nothing() {
    let mut f = Fixture::merged_build();
    fs::create_dir_all(f.repo.join(".gc")).unwrap();
    fs::write(f.repo.join(".gc/session.log"), "x").unwrap();
    f.reads();
    f.helper();
    f.build_steps(true);
    // Gas City's prune is a dry run without `--apply`.
    f.gc(
        &["import", "prune"],
        "1 referenced, 1 unreferenced (3 KB) [dry-run]\n  old-clone 3 KB\n",
        0,
    );

    let output = f.run(&["sweep", "--dry-run"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let build = f.build();
    let order = [
        format!(
            "would-move: {} {}..{}",
            f.repo.display(),
            &f.first[..12],
            &build.merged[..12]
        ),
        format!("would-remove: worktree {}", build.delivery.display()),
        format!("would-remove: worktree {}", build.items[0].display()),
        format!(
            "would-remove: parked-ref refs/weforge/parked/{}/stash",
            MEMBERS[0]
        ),
        format!("would-remove: worktree {}", build.items[1].display()),
        format!(
            "would-remove: working-directory {}",
            build.artifact_root.display()
        ),
        format!("would-close: convoy {CONVOY}"),
        format!("would-close: part {PART}"),
    ];
    let at: Vec<usize> = order.iter().map(|line| line_at(&lines, line)).collect();
    assert!(
        at.windows(2).all(|pair| pair[0] < pair[1]),
        "the steps ran out of order: {lines:#?}"
    );
    line_at(&lines, "would-remove: pack-clone old-clone");
    line_at(
        &lines,
        &format!("untracked: {} .gc/session.log", f.repo.display()),
    );
    // Nothing was acted on and nothing was said as done.
    f.assert_nothing_acted(&lines);
    for path in [
        &build.delivery,
        &build.items[0],
        &build.items[1],
        &build.artifact_root,
    ] {
        assert!(path.exists(), "{} was removed", path.display());
    }
    assert_eq!(f.branches(), ["main"]);
    assert_ne!(git(&f.repo, &["for-each-ref", "refs/weforge/parked"]), "");
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.first);
    assert!(
        !fs::read_to_string(f.repo.join(".git/info/exclude"))
            .unwrap()
            .contains("weforge-close"),
    );
}

#[test]
fn a_checkout_that_cannot_move_is_left_with_its_reason_in_both_runs() {
    for case in ["a commit past the head", "another branch"] {
        let mut f = Fixture::base();
        let reason = if case == "another branch" {
            git(&f.repo, &["checkout", "-q", "-b", "other"]);
            git(&f.repo, &["commit", "-q", "--allow-empty", "-m", "Other"]);
            "it is on other, not main".to_string()
        } else {
            git(&f.repo, &["commit", "-q", "--allow-empty", "-m", "Local"]);
            format!("it has commits past {}", &f.head[..12])
        };
        let before = git(&f.repo, &["rev-parse", "HEAD"]);
        f.reads();
        f.closing_calls();
        let wanted = format!("left: checkout {}: {reason}", f.repo.display());

        let dry = f.dry_run();
        line_at(&dry, &wanted);
        assert!(
            !dry.iter().any(|line| line.contains("behind")),
            "{case}: {dry:#?}"
        );

        let output = f.run(&["sweep"]);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let lines = stdout(&output);
        line_at(&lines, &wanted);
        assert!(
            !lines.iter().any(|line| line.starts_with("moved:")),
            "{case}: {lines:#?}"
        );
        assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), before, "{case}");
    }
}

#[test]
fn a_checkout_past_a_confirmed_build_s_merged_commit_is_level() {
    // A later merge landed: the forge's head and the checkout are both past
    // this build's merged commit. The build holds nothing to move.
    let mut f = Fixture::merged_build();
    let merged = f.build().merged.clone();
    git(&f.repo, &["merge", "-q", "--ff-only", &merged]);
    git(&f.repo, &["commit", "-q", "--allow-empty", "-m", "Later"]);
    let later = git(&f.repo, &["rev-parse", "HEAD"]);
    git(
        &f.repo,
        &["push", "-q", "origin", &format!("{later}:refs/heads/main")],
    );
    f.head = later;
    f.reads();
    f.helper();
    f.build_steps(true);

    let lines = f.dry_run();

    let checkout = f.repo.display().to_string();
    assert!(
        !lines.iter().any(|line| line.starts_with("would-move:")
            || (line.starts_with("left: checkout") && line.contains(&checkout))),
        "{lines:#?}"
    );
    line_at(&lines, &format!("would-close: part {PART}"));
}

impl Fixture {
    /// Have the environment keep scratch at `<root>/scratch`, and answer the
    /// sweep's read of the change epics, the city's `city` and the rig's `rig`,
    /// once. The directory is returned by its real path.
    fn scratch(&mut self, city: &Value, rig: &Value) -> PathBuf {
        let scratch = self.h.root.path().canonicalize().unwrap().join("scratch");
        fs::create_dir_all(&scratch).unwrap();
        fs::write(
            self.workspace(),
            format!(
                "format_version = 1\nscratch = \"{}\"\nworktrees = \"/elsewhere\"\n",
                scratch.display()
            ),
        )
        .unwrap();
        let epics = [
            "list",
            "--json",
            "-n",
            "0",
            "--type",
            "epic",
            "--no-parent",
            "--all",
        ];
        let mut in_rig = vec!["bd", "--rig", RIG];
        in_rig.extend(epics);
        self.gc(&in_rig, &rig.to_string(), 0);
        let mut in_city = vec!["bd"];
        in_city.extend(epics);
        self.gc(&in_city, &city.to_string(), 0);
        scratch
    }
}

fn epic(id: &str, status: &str, labels: &[&str]) -> Value {
    json!({"id": id, "status": status, "labels": labels, "parent": null})
}

#[test]
fn a_closed_change_s_scratch_is_removed_and_no_other() {
    let mut f = Fixture::base();
    let city = json!([
        epic("e-1", "closed", &["old-feature"]),
        epic("e-2", "open", &["live-change"]),
        epic("e-3", "closed", &["split-change"]),
        epic("e-4", "closed", &["held-change"]),
        epic("e-5", "closed", &["task-change"]),
        epic("e-7", "closed", &["named-change"]),
        // An open change whose slug begins as a closed one's does, and a
        // closed epic's one-word label, which is no slug.
        epic("e-6", "open", &["old-feature-two"]),
        epic("e-8", "closed", &["archive", "build-cache"]),
    ]);
    let rig = json!([]);
    // A part of `split-change` is open in the rig's scope, beneath its closed
    // epic; its member label is no slug.
    f.open
        .push(json!({"id": "p-1", "status": "open", "parent": "e-3",
        "labels": ["split-change", "member:repo"], "metadata": {}}));
    // An open hand works under its own slug, which begins as a closed
    // change's.
    f.sessions.push(json!({"id": "s-1", "closed": false,
        "alias": "rig/weforge-method.old-feature-probe", "work_dir": "/elsewhere"}));
    let root = f.h.root.path().canonicalize().unwrap();
    let scratch = root.join("scratch");
    let make = |name: &str| {
        let dir = scratch.join(name);
        fs::create_dir_all(dir.join("deep")).unwrap();
        fs::write(dir.join("deep/file"), "kept work\n").unwrap();
        dir
    };
    let removed = [
        make("old-feature"),
        make("old-feature-plan"),
        scratch.join("old-feature.log"),
    ];
    fs::write(&removed[2], "a log\n").unwrap();
    // The publish evidence of a closed feature, of an open one, of a publish
    // still under way whose slug continues a closed one's, and of one that
    // began after the sweep did.
    let evidence = f.city.join(".gc/runtime/packs/weforge-method/evidence");
    let publish = [
        "held-change",
        "live-change",
        "old-feature-mend",
        "named-change",
    ]
    .map(|slug| evidence.join(slug));
    for dir in &publish {
        fs::create_dir_all(dir.join("deep")).unwrap();
        fs::write(dir.join("deep/file"), "what was proved\n").unwrap();
    }
    fs::File::open(&publish[3])
        .and_then(|dir| dir.set_modified(SystemTime::now() + Duration::from_secs(3600)))
        .unwrap();
    let kept = [
        make("old-features"),
        make("old-feature-two"),
        make("old-feature-two-notes"),
        make("old-feature-probe"),
        make("live-change"),
        make("split-change"),
        make("archive"),
        make("member:repo"),
    ];
    let held = make("held-change");
    let named = make("named-change");
    let tasked = make("task-change");
    // A process works below `held-change`; the table names its directory.
    let proc = root.join("proc");
    fs::create_dir_all(proc.join("4242")).unwrap();
    fs::write(proc.join("4242/cmdline"), "measure\0").unwrap();
    symlink(held.join("deep"), proc.join("4242/cwd")).unwrap();
    // Another names a file below `named-change` as an option's value.
    fs::create_dir_all(proc.join("4343")).unwrap();
    let option = format!("serve\0--config={}\0", named.join("deep/file").display());
    fs::write(proc.join("4343/cmdline"), option).unwrap();
    f.env
        .insert("WEFORGE_CLOSE_PROC".into(), proc.display().to_string());
    // An open task works below `task-change`.
    f.open.push(json!({"id": "t-1", "status": "open",
        "metadata": {"work_dir": tasked.join("deep").display().to_string()}}));
    // The publish has recorded its slug, and not yet where its evidence is.
    f.open.push(json!({"id": "t-2", "status": "open",
        "metadata": {"weforge.publish.slug": "old-feature-mend"}}));

    f.reads();
    f.scratch(&city, &rig);
    let lines = f.dry_run();
    for path in &removed {
        line_at(&lines, &format!("would-remove: scratch {}", path.display()));
        assert!(path.exists(), "{} was removed", path.display());
    }

    f.reads();
    f.scratch(&city, &rig);
    f.closing_calls();
    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    for path in &removed {
        line_at(&lines, &format!("removed: scratch {}", path.display()));
        assert!(!path.exists(), "{} was kept", path.display());
    }
    line_at(
        &lines,
        &format!("left: scratch {}: a process works in it", held.display()),
    );
    line_at(
        &lines,
        &format!("left: scratch {}: a process works in it", named.display()),
    );
    line_at(
        &lines,
        &format!("left: scratch {}: an open task names it", tasked.display()),
    );
    line_at(
        &lines,
        &format!(
            "left: scratch {}: it changed during this sweep",
            publish[3].display()
        ),
    );
    line_at(
        &lines,
        &format!("removed: scratch {}", publish[0].display()),
    );
    assert!(!publish[0].exists());
    for path in kept
        .iter()
        .chain([&held, &named, &tasked])
        .chain(&publish[1..])
    {
        assert!(
            path.join("deep/file").exists(),
            "{} was removed",
            path.display()
        );
    }
    // An entry no rule removes is not named: only the closed changes' are.
    let said: Vec<&String> = lines
        .iter()
        .filter(|line| line.contains("scratch "))
        .collect();
    assert_eq!(said.len(), 8, "{said:#?}");
}

#[test]
fn without_a_scratch_directory_no_epic_is_read() {
    let mut f = Fixture::base();
    // A configuration that names only the worktrees.
    fs::write(
        f.workspace(),
        "format_version = 1\nworktrees = \"/elsewhere\"\n",
    )
    .unwrap();
    f.reads();
    f.closing_calls();
    let output = f.run(&["sweep"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        !f.calls()
            .iter()
            .any(|(_, args)| args.iter().any(|arg| arg == "epic")),
        "{:?}",
        f.calls()
    );
}

#[test]
fn a_configuration_that_breaks_the_format_fails_the_sweep_after_its_steps() {
    let mut f = Fixture::base();
    fs::write(f.workspace(), "format_version = 2\nscratch = \"/s\"\n").unwrap();
    f.reads();
    f.closing_calls();
    let output = f.run(&["sweep"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("close sweep: scratch: "),
        "{}",
        stderr(&output)
    );
    // The other steps ran: Gas City's prune was asked for.
    assert!(
        f.calls()
            .iter()
            .any(|(_, args)| args.iter().any(|arg| arg == "--apply")),
        "{:?}",
        f.calls()
    );
}

/// A confirmed merged build of a project on GitHub, merged by a squash, whose
/// forge names the proposal's branch `clean-close` and lists `listing`.
fn squashed_on_github(listed: bool) -> Fixture {
    let mut f = Fixture::merged_build();
    fs::create_dir_all(f.repo.join(".weforge")).unwrap();
    fs::write(
        f.repo.join(".weforge/config.toml"),
        "[forge]\nname = \"github\"\n",
    )
    .unwrap();
    let tested = f.build().tested.clone();
    let tree = format!("{tested}^{{tree}}");
    let squash = git(
        &f.repo,
        &["commit-tree", &tree, "-p", &f.first, "-m", "Squashed"],
    );
    let refspec = format!("+{squash}:refs/heads/main");
    git(&f.repo, &["push", "-q", "origin", &refspec]);
    f.head = squash.clone();
    f.build.as_mut().unwrap().merged = squash.clone();
    if listed {
        f.forge_branches = vec![json!({"name": "clean-close", "head": tested})];
    }
    f
}

/// What the build's own step reads of the forge: the proposal, then the
/// branches again.
fn step_reads(f: &mut Fixture, proposal: &str) {
    let repo = f.repo.clone();
    let state = json!({
        "status": "merged",
        "head": f.build().tested,
        "merged_commit": f.build().merged,
        "ci": "none",
        "branch": "clean-close",
    });
    f.forge(&repo, &["state", proposal], &state.to_string(), 0);
    let branches = json!({"branches": f.forge_branches}).to_string();
    f.forge(&repo, &["branches"], &branches, 0);
}

fn deletions(f: &Fixture) -> Vec<Vec<String>> {
    f.calls()
        .into_iter()
        .filter(|(_, args)| args.iter().any(|arg| arg == "delete-ref"))
        .map(|(_, args)| args)
        .collect()
}

#[test]
fn a_deletion_that_failed_is_completed_by_the_sweep_after_a_squash() {
    let mut f = squashed_on_github(true);
    f.reads();
    f.helper();
    f.build_steps(false);
    f.closing_calls();
    step_reads(&mut f, "proposal-1");
    let repo = f.repo.clone();
    let tested = f.build().tested.clone();
    f.forge(
        &repo,
        &["delete-ref", "refs/heads/clean-close", "--lease", &tested],
        r#"{"deleted": true, "announced": true}"#,
        0,
    );

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, "removed: forge-branch clean-close");
    assert_eq!(deletions(&f).len(), 1);
    // The sweep's own step takes it up no more.
    assert!(
        !lines
            .iter()
            .any(|line| line.starts_with("left: forge-branch clean-close")),
        "{lines:#?}"
    );
}

#[test]
fn a_numbered_proposal_s_branch_is_all_a_build_has_left_and_the_sweep_takes_it() {
    let mut f = squashed_on_github(true);
    // Everything else the build left is gone, so only its recorded proposal
    // says that the forge may still hold its branch.
    let delivery = f.build().delivery.display().to_string();
    git(&f.repo, &["worktree", "remove", "--force", &delivery]);
    fs::remove_dir_all(&f.build().artifact_root).unwrap();
    for parked in git(
        &f.repo,
        &["for-each-ref", "--format=%(refname)", "refs/weforge/parked"],
    )
    .lines()
    {
        git(&f.repo, &["update-ref", "-d", parked]);
    }
    git(&f.repo, &["fetch", "-q", "origin"]);
    git(&f.repo, &["merge", "-q", "--ff-only", "origin/main"]);
    f.reads();
    let mut records = f.helper_records();
    records["weforge.forge.propose.id"] = json!(18);
    f.show(HELPER, records);
    f.build_steps(false);
    f.closing_calls();
    step_reads(&mut f, "18");
    let repo = f.repo.clone();
    let tested = f.build().tested.clone();
    f.forge(
        &repo,
        &["delete-ref", "refs/heads/clean-close", "--lease", &tested],
        r#"{"deleted": true, "announced": true}"#,
        0,
    );

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(&stdout(&output), "removed: forge-branch clean-close");
}

#[test]
fn a_dry_run_removes_no_branch_on_the_forge() {
    let mut f = squashed_on_github(true);
    f.reads();
    f.helper();
    f.build_steps(true);
    f.gc(&["import", "prune"], "0 unreferenced [dry-run]\n", 0);
    step_reads(&mut f, "proposal-1");

    let output = f.run(&["sweep", "--dry-run"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(&stdout(&output), "would-remove: forge-branch clean-close");
    assert!(deletions(&f).is_empty());
}

#[test]
fn an_owner_s_branch_on_the_default_line_is_left() {
    // A branch the owner made, the build's name among them, is not listed, and
    // nothing not listed is deleted, wherever its head lies.
    let mut f = squashed_on_github(false);
    f.reads();
    f.helper();
    f.build_steps(false);
    f.closing_calls();
    step_reads(&mut f, "proposal-1");

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(&stdout(&output), "gone: forge-branch clean-close");
    assert!(deletions(&f).is_empty());
}

/// A live process, killed when the test ends.
struct Live(Child);

impl Live {
    /// A process working in `dir`, holding `open` as its standard input.
    fn new(dir: &Path, open: Option<&Path>) -> Live {
        let stdin = open.map_or_else(Stdio::null, |file| fs::File::open(file).unwrap().into());
        Live(
            Command::new("sleep")
                .arg("120")
                .current_dir(dir)
                .stdin(stdin)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        )
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_worktree_a_live_process_works_in_or_holds_open_is_left() {
    let mut f = Fixture::base();
    // Each is clean and its head is on the default branch, so that only the
    // process keeps it.
    let worked = f.worktree("worked-wt", None);
    fs::create_dir(worked.join("sub")).unwrap();
    let opened = f.worktree("opened-wt", None);
    let hand = f.hand("hand-slug");
    let litter = f.worktrees.join("litter");
    fs::create_dir_all(litter.join(".gc")).unwrap();
    let free = f.worktree("free-wt", None);
    let elsewhere = f.h.root.path().to_path_buf();
    let _working = Live::new(&worked.join("sub"), None);
    let _holding = Live::new(&elsewhere, Some(&opened.join("README.md")));
    let _in_hand = Live::new(&hand, None);
    let _in_litter = Live::new(&litter.join(".gc"), None);
    for path in [&worked, &opened, &hand, &free] {
        f.no_task_in(path);
    }
    let left = [
        format!("left: worktree {}: a process works in it", worked.display()),
        format!("left: worktree {}: a process works in it", opened.display()),
        format!("left: worktree {}: a process works in it", hand.display()),
        format!(
            "left: directory {}: a process works in it",
            litter.display()
        ),
    ];

    f.reads();
    let lines = f.dry_run();
    for line in &left {
        assert_eq!(
            lines.iter().filter(|said| *said == line).count(),
            1,
            "{line:?} in {lines:#?}"
        );
    }
    let would: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("would-remove: "))
        .collect();
    assert_eq!(
        would,
        [&format!("would-remove: worktree {}", free.display())],
        "{lines:#?}"
    );

    for path in [&worked, &opened, &hand, &free] {
        f.no_task_in(path);
    }
    f.reads();
    f.closing_calls();
    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    for line in &left {
        assert_eq!(
            lines.iter().filter(|said| *said == line).count(),
            1,
            "{line:?} in {lines:#?}"
        );
    }
    line_at(&lines, &format!("removed: worktree {}", free.display()));
    assert!(worked.join("sub").exists());
    assert!(opened.join("README.md").exists());
    assert!(hand.join("README.md").exists());
    assert!(litter.exists());
    assert!(!free.exists());
    // The hand's branch stays with its worktree.
    assert!(f.branches().contains(&"hand-slug".to_string()));
}

#[test]
fn an_item_worktree_a_process_works_in_is_left_with_its_parked_refs() {
    let mut f = Fixture::base();
    let item = f.worktree("item-z", None);
    f.commit_off_the_default(&item);
    git(
        &f.repo,
        &["update-ref", "refs/weforge/parked/task-z/stash", &f.first],
    );
    let _live = Live::new(&item, None);
    f.reads();
    f.task_in(
        &item,
        r#"[{"id": "task-z", "status": "closed", "parent": "part-z"}]"#,
    );
    f.show("part-z", json!({"weforge.close.merged_commit": f.head}));
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    assert_eq!(
        left_lines(&lines, &item),
        [format!(
            "left: worktree {}: a process works in it",
            item.display()
        )],
        "{lines:#?}"
    );
    assert!(item.exists());
    assert_ne!(git(&f.repo, &["for-each-ref", "refs/weforge/parked"]), "");
}

#[test]
fn a_confirmed_build_s_worktree_a_process_works_in_is_left() {
    let mut f = Fixture::merged_build();
    let delivery = f.build().delivery.clone();
    let _live = Live::new(&delivery, None);
    f.reads();
    f.helper();
    f.build_steps(false);
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    assert_eq!(
        left_lines(&lines, &delivery),
        [format!(
            "left: worktree {}: a process works in it",
            delivery.display()
        )],
        "{lines:#?}"
    );
    assert!(delivery.join("work.txt").exists());
}

#[test]
fn a_worktree_made_while_the_sweep_runs_is_left() {
    let mut f = Fixture::base();
    f.reads();
    f.closing_calls();
    // The hand command makes the worktree while the sweep is reading, and no
    // session names it yet.
    let hand = f.worktrees.join("weforge-method.fresh-hand");
    f.no_task_in(&hand);
    let key = serde_json::to_string(&json!([
        "gc",
        [
            "--city",
            f.city.display().to_string(),
            "session",
            "list",
            "--json"
        ]
    ]))
    .unwrap();
    f.answers.get_mut(&key).unwrap()[0]["sleep_secs"] = json!(3);

    let output = thread::scope(|scope| {
        let sweep = scope.spawn(|| f.run(&["sweep"]));
        let start = Instant::now();
        while !f.calls().iter().any(|(_, args)| {
            args.iter().any(|arg| arg == "session") && args.iter().any(|arg| arg == "list")
        }) {
            assert!(start.elapsed() < Duration::from_secs(20), "no session list");
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(f.hand("fresh-hand"), hand);
        sweep.join().unwrap()
    });

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: worktree {}: it was made during this sweep",
            hand.display()
        ),
    );
    assert!(hand.join("README.md").exists());
    assert!(f.branches().contains(&"fresh-hand".to_string()));
}

#[test]
fn a_session_opened_after_the_first_read_keeps_its_worktree() {
    let mut f = Fixture::base();
    let hand = f.hand("late-hand");
    let item = f.worktree("plain-wt", None);
    f.later_sessions = Some(vec![
        json!({"id": "s1", "closed": false, "work_dir": hand.display().to_string()}),
        json!({"id": "s2", "closed": false, "work_dir": item.display().to_string()}),
    ]);
    f.no_task_in(&hand);
    f.no_task_in(&item);
    f.reads();
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    for path in [&hand, &item] {
        line_at(
            &lines,
            &format!(
                "left: worktree {}: an open session names it",
                path.display()
            ),
        );
        assert!(path.exists(), "{}", path.display());
    }
    assert!(f.branches().contains(&"late-hand".to_string()));
}

#[test]
fn a_worktree_an_open_bead_claims_by_its_gc_work_dir_is_left() {
    let mut f = Fixture::base();
    let hand = f.hand("claimed-hand");
    f.open = vec![json!({"id": "t1", "status": "in_progress",
        "metadata": {"gc.work_dir": hand.display().to_string()}})];
    f.no_task_in(&hand);
    f.reads();
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!("left: worktree {}: an open task names it", hand.display()),
    );
    assert!(hand.exists());
}

#[test]
fn a_hand_s_worktree_waits_for_the_hand_command_s_start() {
    let mut f = Fixture::base();
    let hand = f.hand("starting-hand");
    f.no_task_in(&hand);
    fs::write(
        f.city.join("capacity.toml"),
        include_str!("fixtures/close/capacity.toml"),
    )
    .unwrap();
    // The lock `gc weforge-method hand` holds from before it makes the
    // worktree until its session is made.
    let dir = f
        .city
        .join("state/hand-sessions/rig/weforge-method.starting-hand");
    fs::create_dir_all(&dir).unwrap();
    let lock = fs::File::create(dir.join("session.lock")).unwrap();
    // SAFETY: the file owns the descriptor for both calls.
    assert_eq!(unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) }, 0);
    f.reads();
    f.closing_calls();

    let output = thread::scope(|scope| {
        let sweep = scope.spawn(|| f.run(&["sweep"]));
        thread::sleep(Duration::from_secs(3));
        assert!(hand.exists(), "removed while its hand was starting");
        assert!(!sweep.is_finished(), "the sweep did not wait");
        // Only the first read: a session made while the sweep waited is among
        // those the late look reads.
        assert_eq!(f.session_lists(), 1);
        // SAFETY: as above.
        assert_eq!(unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_UN) }, 0);
        sweep.join().unwrap()
    });

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!("removed: worktree {}", hand.display()),
    );
}

#[test]
fn a_process_that_enters_while_the_sessions_are_read_keeps_the_worktree() {
    let mut f = Fixture::base();
    let entered = f.worktree("entered-wt", None);
    f.no_task_in(&entered);
    f.reads();
    f.closing_calls();
    let mut live = None;

    let output = f.sweep_with_the_late_look_slow(|_| live = Some(Live::new(&entered, None)));

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "left: worktree {}: a process works in it",
            entered.display()
        ),
    );
    assert!(entered.exists());
}

#[test]
fn a_hand_s_worktree_edited_before_its_removal_is_left() {
    let mut f = Fixture::base();
    let hand = f.hand("edited-hand");
    f.no_task_in(&hand);
    f.reads();
    f.closing_calls();

    let output = f.sweep_with_the_late_look_slow(|_| {
        fs::write(hand.join("README.md"), "edited meanwhile\n").unwrap();
    });

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    assert_eq!(
        left_lines(&lines, &hand),
        [format!(
            "left: worktree {}: it changed during this sweep",
            hand.display()
        )],
        "{lines:#?}"
    );
    assert!(hand.join("README.md").exists());
    assert!(f.branches().contains(&"edited-hand".to_string()));
}

#[test]
fn a_worktree_committed_to_before_its_removal_is_left() {
    let mut f = Fixture::base();
    let plain = f.worktree("committed-wt", None);
    f.no_task_in(&plain);
    f.reads();
    f.closing_calls();

    let output = f.sweep_with_the_late_look_slow(|f| {
        f.commit_off_the_default(&plain);
    });

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "left: worktree {}: it changed during this sweep",
            plain.display()
        ),
    );
    assert!(plain.exists());
}

#[test]
fn a_directory_written_to_before_its_removal_is_left() {
    let mut f = Fixture::base();
    let litter = f.worktrees.join("litter");
    fs::create_dir_all(litter.join(".gc")).unwrap();
    f.reads();
    f.closing_calls();

    let output = f.sweep_with_the_late_look_slow(|_| {
        fs::write(litter.join("notes.txt"), "written meanwhile\n").unwrap();
    });

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "left: directory {}: it changed during this sweep",
            litter.display()
        ),
    );
    assert!(litter.join("notes.txt").exists());
}

#[test]
fn a_start_lock_that_cannot_be_taken_fails_the_sweep() {
    let mut f = Fixture::base();
    let hand = f.hand("unlockable-hand");
    f.no_task_in(&hand);
    fs::write(
        f.city.join("capacity.toml"),
        include_str!("fixtures/close/capacity.toml"),
    )
    .unwrap();
    // A file where the locks' directory goes.
    fs::create_dir_all(f.city.join("state")).unwrap();
    fs::write(f.city.join("state/hand-sessions"), "").unwrap();
    f.reads();
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "left: worktree {}: its start lock could not be taken",
            hand.display()
        ),
    );
    assert!(
        stderr(&output).contains("close sweep: start lock: cannot create session directory"),
        "{}",
        stderr(&output)
    );
    assert!(hand.exists());
}

/// The lock `gc weforge-method hand` holds for `alias` while it makes the
/// worktree and starts the session, held until it is dropped or unlocked.
fn hold_start_lock(f: &Fixture, alias: &str) -> fs::File {
    fs::write(
        f.city.join("capacity.toml"),
        include_str!("fixtures/close/capacity.toml"),
    )
    .unwrap();
    let dir = f.city.join("state/hand-sessions").join(alias);
    fs::create_dir_all(&dir).unwrap();
    let lock = fs::File::create(dir.join("session.lock")).unwrap();
    // SAFETY: the file owns the descriptor for the call.
    assert_eq!(unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) }, 0);
    lock
}

#[test]
fn a_rig_hand_s_directory_waits_for_the_rig_hand_s_start() {
    let mut f = Fixture::base();
    let litter = f.worktrees.join("weforge-method.starting-hand");
    fs::create_dir_all(litter.join(".gc")).unwrap();
    let lock = hold_start_lock(&f, "rig/weforge-method.starting-hand");
    f.reads();
    f.closing_calls();

    let output = thread::scope(|scope| {
        let sweep = scope.spawn(|| f.run(&["sweep"]));
        thread::sleep(Duration::from_secs(3));
        assert!(litter.exists(), "removed while its hand was starting");
        assert!(!sweep.is_finished(), "the sweep did not wait");
        drop(lock);
        sweep.join().unwrap()
    });

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!("removed: directory {}", litter.display()),
    );
}

#[test]
fn a_hand_that_keeps_its_start_lock_is_left_and_the_sweep_passes() {
    let mut f = Fixture::base();
    let hand = f.hand("closing-hand");
    f.no_task_in(&hand);
    // A close watches under the lock for minutes.
    let _lock = hold_start_lock(&f, "rig/weforge-method.closing-hand");
    f.reads();
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "left: worktree {}: its hand is starting or closing",
            hand.display()
        ),
    );
    assert!(hand.exists());
}

#[test]
fn a_directory_made_while_the_sweep_runs_is_left() {
    let mut f = Fixture::base();
    let other = f.worktree("other-wt", None);
    f.no_task_in(&other);
    f.reads();
    f.closing_calls();
    let fresh = f.worktrees.join("fresh-directory");

    let output = f.sweep_with_the_late_look_slow(|_| {
        fs::create_dir_all(fresh.join(".gc")).unwrap();
    });

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "left: directory {}: it changed during this sweep",
            fresh.display()
        ),
    );
    assert!(fresh.exists());
}

#[test]
fn a_worktree_that_cannot_be_asked_again_fails_the_sweep() {
    let mut f = Fixture::base();
    let broken = f.worktree("broken-wt", None);
    f.no_task_in(&broken);
    f.reads();
    f.closing_calls();

    let output = f.sweep_with_the_late_look_slow(|_| {
        fs::write(broken.join(".git"), "gitdir: /nowhere\n").unwrap();
    });

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "left: worktree {}: it could not be read again",
            broken.display()
        ),
    );
    assert!(broken.exists());
}

#[test]
fn a_worktree_removed_by_another_while_the_sweep_looks_is_gone() {
    let mut f = Fixture::base();
    let taken = f.worktree("taken-wt", None);
    f.no_task_in(&taken);
    f.reads();
    f.closing_calls();

    let output = f.sweep_with_the_late_look_slow(|f| {
        git(&f.repo, &["worktree", "remove", taken.to_str().unwrap()]);
    });

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!("gone: worktree {}", taken.display()),
    );
}

#[test]
fn a_bead_that_claims_a_worktree_after_the_first_read_keeps_it() {
    let mut f = Fixture::base();
    // One is claimed in the rig's store, one in the city's.
    let hand = f.hand("claimed-late");
    let plain = f.worktree("plain-wt", None);
    f.later_open = Some(vec![json!({"id": "t1", "status": "in_progress",
        "metadata": {"gc.work_dir": hand.display().to_string()}})]);
    f.later_city_open = vec![json!({"id": "c1", "status": "open",
        "metadata": {"work_dir": plain.display().to_string()}})];
    f.no_task_in(&hand);
    f.no_task_in(&plain);
    f.reads();
    f.closing_calls();

    let output = f.run(&["sweep"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    for path in [&hand, &plain] {
        line_at(
            &lines,
            &format!("left: worktree {}: an open task names it", path.display()),
        );
        assert!(path.exists(), "{}", path.display());
    }
}

#[test]
fn a_prunable_worktree_registration_is_one_entry_and_the_rest_goes_on() {
    let mut f = Fixture::base();
    // A prunable registration whose directory was deleted, one locked with its
    // directory deleted, one prunable at an unmerged commit, and a merged
    // worktree listed after them.
    let prunable_merged = f.worktree("a-prunable-merged", None);
    let locked_gone = f.worktree("b-locked-gone", None);
    git(
        &f.repo,
        &["worktree", "lock", locked_gone.to_str().unwrap()],
    );
    let prunable_unmerged = f.worktree("c-prunable-unmerged", None);
    let off = f.commit_off_the_default(&prunable_unmerged);
    let normal_merged = f.worktree("d-normal-merged", None);
    for gone in [&prunable_merged, &locked_gone, &prunable_unmerged] {
        fs::remove_dir_all(gone).unwrap();
    }
    f.no_task_in(&normal_merged);
    f.no_task_in(&normal_merged);
    f.reads();
    f.reads();
    f.closing_calls();

    let dry = f.dry_run();
    line_at(
        &dry,
        &format!("would-remove: worktree {}", prunable_merged.display()),
    );
    line_at(
        &dry,
        &format!(
            "left: worktree {}: its directory is gone",
            locked_gone.display()
        ),
    );
    line_at(
        &dry,
        &format!(
            "left: worktree {}: its head {} is not on the default branch",
            prunable_unmerged.display(),
            &off[..12]
        ),
    );
    line_at(
        &dry,
        &format!("would-remove: worktree {}", normal_merged.display()),
    );

    let output = f.run(&["sweep"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!("removed: worktree {}", prunable_merged.display()),
    );
    line_at(
        &lines,
        &format!(
            "left: worktree {}: its directory is gone",
            locked_gone.display()
        ),
    );
    line_at(
        &lines,
        &format!(
            "left: worktree {}: its head {} is not on the default branch",
            prunable_unmerged.display(),
            &off[..12]
        ),
    );
    line_at(
        &lines,
        &format!("removed: worktree {}", normal_merged.display()),
    );
    let listed = git(&f.repo, &["worktree", "list", "--porcelain"]);
    assert!(
        !listed.contains(&prunable_merged.display().to_string()),
        "{listed}"
    );
    assert!(
        !listed.contains(&normal_merged.display().to_string()),
        "{listed}"
    );
    assert!(
        listed.contains(&locked_gone.display().to_string()),
        "{listed}"
    );
    assert!(
        listed.contains(&prunable_unmerged.display().to_string()),
        "{listed}"
    );
}

/// Run a sweep dry run against `count` already-closed merged builds (each with
/// two closed convoy members, gone delivery and working directory, and the
/// checkout past every merge) plus `inside_worktrees` linked worktrees under
/// the worktrees directory and one outside it, each belonging to no build, and
/// return `(store_calls, git_calls)`.
fn dry_run_counts_for_clean_merged_builds(count: usize, inside_worktrees: usize) -> (usize, usize) {
    let mut f = Fixture::base();
    let mut merged_commits = Vec::with_capacity(count);
    for i in 0..count {
        git(
            &f.repo,
            &["commit", "-q", "--allow-empty", "-m", &format!("Merge {i}")],
        );
        merged_commits.push(git(&f.repo, &["rev-parse", "HEAD"]));
    }
    let head = merged_commits
        .last()
        .cloned()
        .unwrap_or_else(|| f.first.clone());
    git(
        &f.repo,
        &["push", "-q", "origin", &format!("{head}:refs/heads/main")],
    );
    f.head = head;

    for (i, merged) in merged_commits.iter().enumerate() {
        let root_id = format!("root-{i}");
        let helper_id = format!("helper-{i}");
        let convoy_id = format!("convoy-{i}");
        let part_id = format!("part-{i}");
        let delivery = f.worktrees.join(format!("weforge-method.done-{i}.1"));
        let artifact = f.worktrees.join(format!("weforge-build.done-{i}.1"));
        f.builds.push(json!({
            "id": root_id,
            "metadata": {"weforge.publish.helper_root": helper_id},
        }));
        f.builds.push(json!({
            "id": helper_id,
            "metadata": {
                "gc.build.publish_status": "published",
                "weforge.forge.merge.merged_commit": merged,
                "weforge.forge.propose.id": format!("proposal-{i}"),
                "weforge.publish.tested_commit": merged,
                "weforge.publish.repository": f.repo.display().to_string(),
                "weforge.publish.worktree": delivery.display().to_string(),
                "weforge.publish.part": part_id,
                "weforge.publish.convoy": convoy_id,
                "weforge.publish.artifact_root": artifact.display().to_string(),
            },
        }));
        // Supply closed convoy and part answers in case the sweep reads them.
        let convoy = json!([{
            "id": convoy_id,
            "status": "closed",
            "issue_type": "convoy",
            "dependencies": [
                {
                    "id": format!("item-{i}-a"),
                    "status": "closed",
                    "dependency_type": "tracks",
                    "metadata": {"work_dir": f.worktrees.join(format!("item-{i}-a")).display().to_string()},
                },
                {
                    "id": format!("item-{i}-b"),
                    "status": "closed",
                    "dependency_type": "tracks",
                    "metadata": {"work_dir": f.worktrees.join(format!("item-{i}-b")).display().to_string()},
                },
            ],
        }]);
        f.gc(
            &["bd", "--rig", RIG, "show", &convoy_id, "--json"],
            &convoy.to_string(),
            0,
        );
        let part = json!([{"id": part_id, "status": "closed", "metadata": {}}]);
        f.gc(
            &["bd", "--rig", RIG, "show", &part_id, "--json"],
            &part.to_string(),
            0,
        );
    }
    for i in 0..inside_worktrees {
        let wt = f.worktree(&format!("unowned-wt-{i}"), None);
        f.no_task_in(&wt);
    }
    // A linked worktree outside the worktrees directories that belongs to no
    // build shares the rig's single work_dir listing and never scales with
    // merged builds or worktrees.
    let outside =
        f.h.root
            .path()
            .canonicalize()
            .unwrap()
            .join("outside-trial");
    git(
        &f.repo,
        &[
            "worktree",
            "add",
            "--detach",
            outside.to_str().unwrap(),
            "HEAD",
        ],
    );
    f.no_task_in(&outside);
    f.reads();
    f.gc(&["import", "prune"], "", 0);

    // Wrap real git so every git invocation is counted without changing behavior.
    let git_log = f.h.root.path().join("git-calls.log");
    let real_git = String::from_utf8(
        Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let real_git = real_git.trim();
    support::stand_in(
        &f.h.bin.join("git"),
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
            git_log.display(),
            real_git
        ),
    );

    let output = f.run(&["sweep", "--dry-run"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        outside.exists()
            && !stdout(&output)
                .iter()
                .any(|line| line.contains(&outside.display().to_string())),
        "{:#?}",
        stdout(&output)
    );
    let store_calls = f
        .calls()
        .iter()
        .filter(|(tool, _)| tool == "gc" || tool == "bd")
        .count();
    let git_calls = fs::read_to_string(&git_log)
        .unwrap_or_default()
        .lines()
        .count();
    (store_calls, git_calls)
}

#[test]
fn a_dry_run_s_store_and_git_calls_do_not_grow_with_merged_builds() {
    let (store_one_wt, _) = dry_run_counts_for_clean_merged_builds(1, 1);
    let (store_one, git_one) = dry_run_counts_for_clean_merged_builds(1, 5);
    let (store_hundred, git_hundred) = dry_run_counts_for_clean_merged_builds(100, 5);
    assert_eq!(
        store_one, store_one_wt,
        "5 worktrees made {store_one} store calls vs 1 worktree ({store_one_wt} store calls)"
    );
    assert_eq!(
        (store_hundred, git_hundred),
        (store_one, git_one),
        "100 builds made ({store_hundred} store, {git_hundred} git) vs 1 build ({store_one} store, {git_one} git)"
    );
    assert_eq!(store_hundred, 7);
}

#[test]
fn a_build_with_anything_left_among_clean_merged_builds_is_still_found() {
    // Five clean merged builds plus one with each kind of leftover: an open
    // part, a delivery worktree, an untracked report under an in-checkout
    // artifact root, and a leftover item worktree whose convoy and part are
    // already closed. Only the builds with something left are opened.
    let mut f = Fixture::base();
    let mut commits = Vec::new();
    for i in 0..9 {
        git(
            &f.repo,
            &["commit", "-q", "--allow-empty", "-m", &format!("Merge {i}")],
        );
        commits.push(git(&f.repo, &["rev-parse", "HEAD"]));
    }
    let head = commits.last().unwrap().clone();
    git(
        &f.repo,
        &["push", "-q", "origin", &format!("{head}:refs/heads/main")],
    );
    f.head = head;

    let add_build = |f: &mut Fixture, i: usize, merged: &str, delivery: &Path, artifact: &Path| {
        let root_id = format!("root-{i}");
        let helper_id = format!("helper-{i}");
        let convoy_id = format!("convoy-{i}");
        let part_id = format!("part-{i}");
        f.builds.push(json!({
            "id": root_id,
            "metadata": {"weforge.publish.helper_root": helper_id},
        }));
        f.builds.push(json!({
            "id": helper_id,
            "metadata": {
                "gc.build.publish_status": "published",
                "weforge.forge.merge.merged_commit": merged,
                "weforge.forge.propose.id": format!("proposal-{i}"),
                "weforge.publish.tested_commit": merged,
                "weforge.publish.repository": f.repo.display().to_string(),
                "weforge.publish.worktree": delivery.display().to_string(),
                "weforge.publish.part": part_id,
                "weforge.publish.convoy": convoy_id,
                "weforge.publish.artifact_root": artifact.display().to_string(),
            },
        }));
    };

    // 0..5: completely clean (no convoy/part show answers supplied; reading
    // any of them would fail the strict double).
    for (i, merged) in commits[..5].iter().enumerate() {
        let delivery = f.worktrees.join(format!("weforge-method.clean-{i}.1"));
        let artifact = f.worktrees.join(format!("weforge-build.clean-{i}.1"));
        add_build(&mut f, i, merged, &delivery, &artifact);
    }

    // 5: open part.
    let d5 = f.worktrees.join("weforge-method.open-part.1");
    let a5 = f.worktrees.join("weforge-build.open-part.1");
    add_build(&mut f, 5, &commits[5], &d5, &a5);
    f.open
        .push(json!({"id": "part-5", "status": "open", "metadata": {}}));
    f.gc(
        &["bd", "--rig", RIG, "show", "convoy-5", "--json"],
        &json!([{"id": "convoy-5", "status": "closed", "issue_type": "convoy", "dependencies": []}]).to_string(),
        0,
    );
    f.gc(
        &["bd", "--rig", RIG, "show", "part-5", "--json"],
        &json!([{"id": "part-5", "status": "open", "metadata": {}}]).to_string(),
        0,
    );
    f.gc(
        &[
            "bd", "--rig", RIG, "list", "--parent", "part-5", "--all", "--json", "-n", "0",
        ],
        &json!([{"id": "t5", "status": "closed"}]).to_string(),
        0,
    );

    // 6: delivery worktree still on disk.
    let d6 = f.worktree("weforge-method.left-delivery.1", Some(&commits[6]));
    let a6 = f.worktrees.join("weforge-build.left-delivery.1");
    add_build(&mut f, 6, &commits[6], &d6, &a6);
    f.gc(
        &["bd", "--rig", RIG, "show", "convoy-6", "--json"],
        &json!([{"id": "convoy-6", "status": "closed", "issue_type": "convoy", "dependencies": []}]).to_string(),
        0,
    );
    f.gc(
        &["bd", "--rig", RIG, "show", "part-6", "--json"],
        &json!([{"id": "part-6", "status": "closed", "metadata": {}}]).to_string(),
        0,
    );

    // 7: untracked report inside an in-checkout artifact directory.
    let d7 = f.worktrees.join("weforge-method.left-report.1");
    let a7 = f.repo.join("reports-7");
    fs::create_dir(&a7).unwrap();
    fs::write(a7.join("extra.md"), "leftover\n").unwrap();
    add_build(&mut f, 7, &commits[7], &d7, &a7);
    f.gc(
        &["bd", "--rig", RIG, "show", "convoy-7", "--json"],
        &json!([{"id": "convoy-7", "status": "closed", "issue_type": "convoy", "dependencies": []}]).to_string(),
        0,
    );
    f.gc(
        &["bd", "--rig", RIG, "show", "part-7", "--json"],
        &json!([{"id": "part-7", "status": "closed", "metadata": {}}]).to_string(),
        0,
    );

    // 8: convoy and part closed, delivery and artifact gone, but an item
    // worktree remains on disk (caught by step 2 via merged_parts without
    // reading build 8's convoy).
    let d8 = f.worktrees.join("weforge-method.left-item.1");
    let a8 = f.worktrees.join("weforge-build.left-item.1");
    let item8 = f.worktree("item-8", Some(&commits[8]));
    add_build(&mut f, 8, &commits[8], &d8, &a8);
    f.task_in(
        &item8,
        &json!([{
            "id": "task-8",
            "status": "closed",
            "parent": "part-8",
            "metadata": {"work_dir": item8.display().to_string()},
        }])
        .to_string(),
    );

    f.reads();
    f.gc(&["import", "prune"], "", 0);
    let output = f.run(&["sweep", "--dry-run"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, "would-close: part part-5");
    line_at(&lines, &format!("would-remove: worktree {}", d6.display()));
    line_at(&lines, &format!("would-remove: report {}", a7.display()));
    line_at(
        &lines,
        &format!("would-remove: worktree {}", item8.display()),
    );
}

#[test]
fn an_unmerged_worktree_is_left_without_running_git_status_and_a_dirty_hand_is_checked_once() {
    let mut f = Fixture::base();
    let unmerged = f.worktree("unmerged-wt", None);
    let off = f.commit_off_the_default(&unmerged);
    let dirty_hand = f.hand("dirty-hand");
    fs::write(dirty_hand.join("notes.md"), "untracked\n").unwrap();
    f.no_task_in(&unmerged);
    f.no_task_in(&dirty_hand);
    f.reads();
    f.gc(&["import", "prune"], "", 0);

    let git_log = f.h.root.path().join("git-calls.log");
    let real_git = String::from_utf8(
        Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    support::stand_in(
        &f.h.bin.join("git"),
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
            git_log.display(),
            real_git.trim()
        ),
    );

    let output = f.run(&["sweep", "--dry-run"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        &format!(
            "left: worktree {}: its head {} is not on the default branch",
            unmerged.display(),
            &off[..12]
        ),
    );
    line_at(
        &lines,
        &format!(
            "left: worktree {}: it has an untracked file, notes.md",
            dirty_hand.display()
        ),
    );
    let git_lines: Vec<String> = fs::read_to_string(&git_log)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let status_of = |dir: &Path| {
        let marker = format!("-C {} status", dir.display());
        git_lines
            .iter()
            .filter(|line| line.starts_with(&marker))
            .count()
    };
    assert_eq!(status_of(&unmerged), 0, "{git_lines:#?}");
    assert_eq!(status_of(&dirty_hand), 1, "{git_lines:#?}");
}

#[test]
fn a_shortened_unheld_commit_and_nested_repo_artifact_are_not_passed_over() {
    // Case 1: a build recording a shortened commit ahead of HEAD must not be
    // treated as held when rev-list prints the full 40-char object name.
    let mut f = Fixture::base();
    let wt = f.worktree("ahead-wt", None);
    let ahead = f.commit_off_the_default(&wt);
    git(
        &f.repo,
        &["worktree", "remove", "--force", wt.to_str().unwrap()],
    );
    git(
        &f.repo,
        &["push", "-q", "origin", &format!("{ahead}:refs/heads/main")],
    );
    f.head = ahead.clone();

    let short_ahead = &ahead[..12];
    f.builds.push(json!({
        "id": "root-short",
        "metadata": {"weforge.publish.helper_root": "helper-short"},
    }));
    f.builds.push(json!({
        "id": "helper-short",
        "metadata": {
            "gc.build.publish_status": "published",
            "weforge.forge.merge.merged_commit": short_ahead,
            "weforge.publish.repository": f.repo.display().to_string(),
            "weforge.publish.worktree": f.worktrees.join("gone-0").display().to_string(),
            "weforge.publish.part": "part-short",
            "weforge.publish.convoy": "convoy-short",
            "weforge.publish.artifact_root": f.worktrees.join("art-0").display().to_string(),
        },
    }));
    f.gc(
        &["bd", "--rig", RIG, "show", "convoy-short", "--json"],
        &json!([{"id": "convoy-short", "status": "closed", "issue_type": "convoy", "dependencies": []}]).to_string(),
        0,
    );
    f.gc(
        &["bd", "--rig", RIG, "show", "part-short", "--json"],
        &json!([{"id": "part-short", "status": "closed", "metadata": {}}]).to_string(),
        0,
    );
    f.reads();
    f.gc(&["import", "prune"], "", 0);
    let output = f.run(&["sweep", "--dry-run"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "would-move: {} {}..{}",
            f.repo.display(),
            &f.first[..12],
            short_ahead
        ),
    );

    // Case 2: a separate fixture with a full held commit, whose in-checkout
    // artifact directory holds a nested git repository (and another build with
    // an ignored file). `ls-files --others -z` sees both, so neither is passed
    // over.
    let mut f2 = Fixture::base();
    fs::write(f2.repo.join(".gitignore"), "*.log\n").unwrap();
    git(&f2.repo, &["add", ".gitignore"]);
    git(&f2.repo, &["commit", "-q", "-m", "Ignore logs"]);
    let head2 = git(&f2.repo, &["rev-parse", "HEAD"]);
    git(
        &f2.repo,
        &["push", "-q", "origin", &format!("{head2}:refs/heads/main")],
    );
    f2.head = head2.clone();

    let nested_art = f2.repo.join("nested-art");
    let nested_repo = nested_art.join("sub");
    fs::create_dir_all(&nested_repo).unwrap();
    git(&nested_repo, &["init", "-q", "-b", "main"]);
    let ignored_art = f2.repo.join("ignored-art");
    fs::create_dir_all(&ignored_art).unwrap();
    fs::write(ignored_art.join("trace.log"), "ignored\n").unwrap();

    for (name, art) in [("nested", &nested_art), ("ignored", &ignored_art)] {
        let root_id = format!("root-{name}");
        let helper_id = format!("helper-{name}");
        let convoy_id = format!("convoy-{name}");
        let part_id = format!("part-{name}");
        f2.builds.push(json!({
            "id": root_id,
            "metadata": {"weforge.publish.helper_root": helper_id},
        }));
        f2.builds.push(json!({
            "id": helper_id,
            "metadata": {
                "gc.build.publish_status": "published",
                "weforge.forge.merge.merged_commit": head2,
                "weforge.publish.repository": f2.repo.display().to_string(),
                "weforge.publish.worktree": f2.worktrees.join(format!("gone-{name}")).display().to_string(),
                "weforge.publish.part": part_id,
                "weforge.publish.convoy": convoy_id,
                "weforge.publish.artifact_root": art.display().to_string(),
            },
        }));
        f2.gc(
            &["bd", "--rig", RIG, "show", &convoy_id, "--json"],
            &json!([{"id": convoy_id, "status": "closed", "issue_type": "convoy", "dependencies": []}]).to_string(),
            0,
        );
        f2.gc(
            &["bd", "--rig", RIG, "show", &part_id, "--json"],
            &json!([{"id": part_id, "status": "closed", "metadata": {}}]).to_string(),
            0,
        );
    }
    f2.reads();
    f2.gc(&["import", "prune"], "", 0);
    let output2 = f2.run(&["sweep", "--dry-run"]);
    assert_eq!(output2.status.code(), Some(0), "{}", stderr(&output2));
    line_at(
        &stdout(&output2),
        &format!("would-remove: report {}", ignored_art.display()),
    );
    let calls2 = f2.calls();
    assert!(
        calls2
            .iter()
            .any(|(_, args)| args.iter().any(|arg| arg == "convoy-nested")),
        "nested-repo build was passed over: {calls2:#?}"
    );
}

#[test]
fn an_outside_worktree_of_a_merged_build_is_removed_and_no_other() {
    let mut f = Fixture::base();
    let mut commits = Vec::new();
    for i in 0..3 {
        git(
            &f.repo,
            &["commit", "-q", "--allow-empty", "-m", &format!("Merge {i}")],
        );
        commits.push(git(&f.repo, &["rev-parse", "HEAD"]));
    }
    let head = commits.last().unwrap().clone();
    git(
        &f.repo,
        &["push", "-q", "origin", &format!("{head}:refs/heads/main")],
    );
    f.head = head;

    for (i, merged) in commits.iter().enumerate() {
        let root_id = format!("root-{i}");
        let helper_id = format!("helper-{i}");
        let convoy_id = format!("convoy-{i}");
        let part_id = format!("part-{i}");
        let delivery = f.worktrees.join(format!("weforge-method.out-{i}.1"));
        let artifact = f.worktrees.join(format!("weforge-build.out-{i}.1"));
        f.builds.push(json!({
            "id": root_id,
            "metadata": {"weforge.publish.helper_root": helper_id},
        }));
        f.builds.push(json!({
            "id": helper_id,
            "metadata": {
                "gc.build.publish_status": "published",
                "weforge.forge.merge.merged_commit": merged,
                "weforge.publish.repository": f.repo.display().to_string(),
                "weforge.publish.worktree": delivery.display().to_string(),
                "weforge.publish.part": part_id,
                "weforge.publish.convoy": convoy_id,
                "weforge.publish.artifact_root": artifact.display().to_string(),
            },
        }));
    }

    // Build 2 owns an item worktree outside the worktrees directories. Builds 0
    // and 1 have no show answers supplied, so reading them fails the double.
    let scratch = f.h.root.path().canonicalize().unwrap().join("outside");
    fs::create_dir_all(&scratch).unwrap();
    let mine = scratch.join("mine");
    let other_merged = scratch.join("other-merged");
    let unowned = scratch.join("unowned");
    for path in [&mine, &other_merged, &unowned] {
        git(
            &f.repo,
            &[
                "worktree",
                "add",
                "--detach",
                path.to_str().unwrap(),
                "HEAD",
            ],
        );
    }
    f.task_in(
        &mine,
        &json!([{
            "id": "item-2",
            "status": "closed",
            "parent": "part-2",
            "metadata": {"work_dir": mine.display().to_string()},
        }])
        .to_string(),
    );
    // An outside worktree whose task is closed and whose part was merged in
    // some other way (no confirmed build) is left alone.
    f.task_in(
        &other_merged,
        &json!([{
            "id": "item-other",
            "status": "closed",
            "parent": "part-other",
            "metadata": {"work_dir": other_merged.display().to_string()},
        }])
        .to_string(),
    );
    f.no_task_in(&unowned);
    f.gc(
        &["bd", "--rig", RIG, "show", "convoy-2", "--json"],
        &json!([{
            "id": "convoy-2",
            "status": "closed",
            "issue_type": "convoy",
            "dependencies": [{
                "id": "item-2",
                "status": "closed",
                "dependency_type": "tracks",
                "metadata": {"work_dir": mine.display().to_string()},
            }],
        }])
        .to_string(),
        0,
    );
    f.gc(
        &["bd", "--rig", RIG, "show", "part-2", "--json"],
        &json!([{"id": "part-2", "status": "closed", "metadata": {}}]).to_string(),
        0,
    );
    f.reads();
    f.closing_calls();
    f.gc(&["import", "prune"], "", 0);

    let dry_out = f.run(&["sweep", "--dry-run"]);
    assert_eq!(dry_out.status.code(), Some(0), "{}", stderr(&dry_out));
    let dry = stdout(&dry_out);
    line_at(&dry, &format!("would-remove: worktree {}", mine.display()));
    assert!(
        !dry.iter()
            .any(|line| line.contains(&other_merged.display().to_string())
                || line.contains(&unowned.display().to_string())),
        "{dry:#?}"
    );
    assert!(mine.exists(), "dry run must not remove mine");

    let output = f.run(&["sweep"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(&lines, &format!("removed: worktree {}", mine.display()));
    assert!(!mine.exists(), "mine should be removed");
    assert!(other_merged.exists(), "other_merged should be left alone");
    assert!(unowned.exists(), "unowned should be left alone");
}

#[test]
fn a_single_build_s_parked_ref_or_bad_commit_does_not_open_other_clean_builds() {
    let mut f = Fixture::base();
    let mut commits = Vec::new();
    for i in 0..5 {
        git(
            &f.repo,
            &["commit", "-q", "--allow-empty", "-m", &format!("Merge {i}")],
        );
        commits.push(git(&f.repo, &["rev-parse", "HEAD"]));
    }
    let head = commits.last().unwrap().clone();
    git(
        &f.repo,
        &["push", "-q", "origin", &format!("{head}:refs/heads/main")],
    );
    f.head = head;

    let absent = "0".repeat(40);
    let build_commits = [
        commits[0].as_str(),
        commits[1].as_str(),
        commits[2].as_str(),
        &commits[3][..12],
        absent.as_str(),
    ];
    for (i, merged) in build_commits.iter().enumerate() {
        let root_id = format!("root-{i}");
        let helper_id = format!("helper-{i}");
        let convoy_id = format!("convoy-{i}");
        let part_id = format!("part-{i}");
        let delivery = f.worktrees.join(format!("weforge-method.mix-{i}.1"));
        let artifact = f.worktrees.join(format!("weforge-build.mix-{i}.1"));
        f.builds.push(json!({
            "id": root_id,
            "metadata": {"weforge.publish.helper_root": helper_id},
        }));
        f.builds.push(json!({
            "id": helper_id,
            "metadata": {
                "gc.build.publish_status": "published",
                "weforge.forge.merge.merged_commit": merged,
                "weforge.publish.repository": f.repo.display().to_string(),
                "weforge.publish.worktree": delivery.display().to_string(),
                "weforge.publish.part": part_id,
                "weforge.publish.convoy": convoy_id,
                "weforge.publish.artifact_root": artifact.display().to_string(),
            },
        }));
    }

    // Parked ref of an active build's open task (resolved from open beads with
    // no extra show call), and a leftover parked ref of build 2's closed task.
    f.open.push(json!({
        "id": "active-task",
        "status": "in_progress",
        "parent": "part-active",
        "metadata": {},
    }));
    git(
        &f.repo,
        &[
            "update-ref",
            "refs/weforge/parked/active-task/stash",
            &commits[0],
        ],
    );
    git(
        &f.repo,
        &[
            "update-ref",
            "refs/weforge/parked/item-2/stash",
            &commits[2],
        ],
    );
    // Build 2's closed task is resolved from the rig's single work_dir listing
    // without calling `bd show item-2`.
    let gone_item_2 = f.worktrees.join("gone-item-2");
    f.task_in(
        &gone_item_2,
        &json!([{"id": "item-2", "status": "closed", "parent": "part-2"}]).to_string(),
    );
    // Only builds 2 (parked ref), 3 (short commit), and 4 (absent commit) get
    // show answers; opening builds 0 or 1 fails the strict double.
    f.gc(
        &["bd", "--rig", RIG, "show", "convoy-2", "--json"],
        &json!([{
            "id": "convoy-2",
            "status": "closed",
            "issue_type": "convoy",
            "dependencies": [{
                "id": "item-2",
                "status": "closed",
                "dependency_type": "tracks",
                "metadata": {"work_dir": f.worktrees.join("gone-item-2").display().to_string()},
            }],
        }])
        .to_string(),
        0,
    );
    f.gc(
        &["bd", "--rig", RIG, "show", "part-2", "--json"],
        &json!([{"id": "part-2", "status": "closed", "metadata": {}}]).to_string(),
        0,
    );
    for i in [3, 4] {
        let convoy_id = format!("convoy-{i}");
        let part_id = format!("part-{i}");
        f.gc(
            &["bd", "--rig", RIG, "show", &convoy_id, "--json"],
            &json!([{"id": convoy_id, "status": "closed", "issue_type": "convoy", "dependencies": []}]).to_string(),
            0,
        );
        f.gc(
            &["bd", "--rig", RIG, "show", &part_id, "--json"],
            &json!([{"id": part_id, "status": "closed", "metadata": {}}]).to_string(),
            0,
        );
    }
    f.reads();
    f.gc(&["import", "prune"], "", 0);

    let output = f.run(&["sweep", "--dry-run"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    line_at(
        &lines,
        "would-remove: parked-ref refs/weforge/parked/item-2/stash",
    );
    assert!(
        !lines.iter().any(|line| line.contains("active-task")),
        "{lines:#?}"
    );
    let calls = f.calls();
    for id in ["convoy-2", "convoy-3", "convoy-4"] {
        assert!(
            calls
                .iter()
                .any(|(_, args)| args.iter().any(|arg| arg == id)),
            "{id} should have been checked: {calls:#?}"
        );
    }
}

#[test]
fn a_failed_work_dir_listing_leaves_and_names_each_worktree() {
    let mut f = Fixture::base();
    let plain = f.worktree("plain-clean", None);
    let hand = f.hand("merged-hand");
    f.reads();
    f.closing_calls();
    f.gc(&["import", "prune"], "", 0);
    f.gc(
        &[
            "bd",
            "--rig",
            RIG,
            "list",
            "--all",
            "--json",
            "-n",
            "0",
            "--has-metadata-key",
            "work_dir",
        ],
        "store down",
        1,
    );

    for args in [&["sweep", "--dry-run"][..], &["sweep"][..]] {
        let output = f.run(args);
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        let err = stderr(&output);
        let out = stdout(&output);
        for path in [&plain, &hand] {
            assert!(
                err.contains(&format!("close sweep: task of {}", path.display())),
                "{args:?}: {err}"
            );
            assert!(
                !out.iter()
                    .any(|line| line.contains(&path.display().to_string())
                        && (line.starts_with("would-remove:") || line.starts_with("removed:"))),
                "{args:?}: {out:#?}"
            );
            assert!(path.exists(), "{args:?}: {} was removed", path.display());
        }
    }
    let list_calls = f
        .calls()
        .into_iter()
        .filter(|(_, args)| args.iter().any(|arg| arg == "--has-metadata-key"))
        .count();
    assert_eq!(list_calls, 2, "expected one call per sweep run");
}

#[test]
fn work_dir_listing_matches_paths_exactly() {
    // A bead whose work_dir has a trailing slash does not match the listed
    // worktree path, keeping the store's own exact comparison.
    let mut f = Fixture::base();
    let item = f.worktree("item-exact", None);
    let off = f.commit_off_the_default(&item);
    let with_slash = format!("{}/", item.display());
    f.task_in(
        &item,
        &json!([{
            "id": "task-slash",
            "status": "closed",
            "parent": "part-slash",
            "metadata": {"work_dir": with_slash},
        }])
        .to_string(),
    );
    f.reads();
    f.closing_calls();

    let output = f.run(&["sweep"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!(
            "left: worktree {}: its head {} is not on the default branch",
            item.display(),
            &off[..12]
        ),
    );
    assert!(item.exists());
}

#[test]
fn a_deferred_hand_s_worktree_and_branch_are_left() {
    let mut f = Fixture::base();
    let hand = f.hand("set-down");
    f.open = vec![json!({
        "id": "t-def",
        "status": "deferred",
        "metadata": {"gc.work_dir": hand.display().to_string()},
    })];
    f.no_task_in(&hand);
    f.reads();
    let dry = f.dry_run();
    line_at(
        &dry,
        &format!("left: worktree {}: an open task names it", hand.display()),
    );
    assert!(hand.exists());
    assert!(f.branches().contains(&"set-down".to_string()));

    f.reads();
    f.closing_calls();
    let output = f.run(&["sweep"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(
        &stdout(&output),
        &format!("left: worktree {}: an open task names it", hand.display()),
    );
    assert!(hand.exists());
    assert!(f.branches().contains(&"set-down".to_string()));
    assert!(
        f.calls().iter().any(|(tool, args)| {
            tool == "gc"
                && args
                    .windows(2)
                    .any(|pair| pair == ["--status", "open,in_progress,blocked,deferred"])
        }),
        "sweep did not ask for deferred beads: {:#?}",
        f.calls()
    );
}

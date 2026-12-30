//! `weforge-pin` brings the city's pin level with the pack whenever the pack's
//! programs are installed. Each scenario runs the program as a city's own
//! order of it does, with the test double
//! standing in for `gc` and `weforge-forge` (answers mode) and real `git` on
//! temporary repositories: a city, the checkout the city imports the pack from,
//! and the installed `weforge-forge`, a script that prints its build's commit.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

use regex::Regex;
use serde_json::{Map, Value, json};
use support::{Harness, Supervisor};
use weforge_method::pin::{
    ROUTE_PROGRAM_PATHS, check_failed_description, check_failed_title, mail_body,
    merge_refused_description, merge_refused_title, on_route, route_audit_description,
    route_audit_title, waiting_description, waiting_title,
};

const DATE: &str = "2026-11-14T12:00:00+0000";
const GASCITY: &str = "0b0d96250f661a1e4f22bd9c89227dcbe58e4adc";

/// Real git in `dir`, with an identity and dates so that commits are the same
/// wherever and whenever they are made.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=Pin Test", "-c", "user.email=pin@test"])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env("GIT_AUTHOR_DATE", DATE)
        .env("GIT_COMMITTER_DATE", DATE)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn short(commit: &str) -> &str {
    &commit[..12]
}

/// The checkout's history, by index: the base, a change to documents alone, a
/// change to a formula (the route), and a change to a program.
const BASE: usize = 0;
const DOCS: usize = 1;
const ROUTE: usize = 2;
const SRC: usize = 3;

struct Fixture {
    h: Harness,
    root: PathBuf,
    /// The city's repository: `pack.toml`, `city.toml`, `packs.lock`.
    city: PathBuf,
    /// The checkout the city imports the pack from, on `main`.
    checkout: PathBuf,
    /// The checkout's four commits.
    commits: Vec<String>,
    /// The commit the pin names, the forge's head and the installed build.
    pin: String,
    head: String,
    /// The city's head, which the move's copy starts from.
    city_head: String,
    answers: Map<String, Value>,
    /// The process table the move reads, when a test fills one.
    proc_dir: Option<PathBuf>,
    /// The supervisor's API, which says the city is ready unless a test says
    /// it is starting.
    supervisor: Supervisor,
    /// Whether the run is given a file to declare its outcome in. A call in
    /// the copy inherits nothing of the order's, and most tests look at that.
    declares: bool,
    /// The run is by hand: its environment names no city.
    by_hand: bool,
    /// The date git reads in the program's environment. The pack's commits
    /// are made at `DATE`.
    clock: &'static str,
}

impl Fixture {
    /// A city whose pin, the forge's head and the installed build are the
    /// checkout's last commit.
    fn new() -> Fixture {
        Fixture::with(SRC, SRC, SRC)
    }

    fn with(pin: usize, head: usize, installed: usize) -> Fixture {
        let h = Harness::new();
        h.link("gc");
        h.link("weforge-forge");
        let root = h.root.path().canonicalize().unwrap();

        let checkout = root.join("weforge-method");
        fs::create_dir_all(checkout.join("src")).unwrap();
        fs::create_dir_all(checkout.join("formulas")).unwrap();
        fs::create_dir_all(checkout.join("docs")).unwrap();
        git(&checkout, &["init", "-q", "-b", "main"]);
        let mut commits = Vec::new();
        for (file, text) in [
            ("src/lib.rs", "a"),
            ("docs/a.md", "b"),
            ("formulas/f.toml", "b"),
            ("src/lib.rs", "b"),
        ] {
            if commits.is_empty() {
                // The base holds all three directories.
                fs::write(checkout.join("src/lib.rs"), "a").unwrap();
                fs::write(checkout.join("docs/a.md"), "a").unwrap();
                fs::write(checkout.join("formulas/f.toml"), "a").unwrap();
                git(&checkout, &["add", "."]);
            } else {
                fs::write(checkout.join(file), text).unwrap();
                git(&checkout, &["add", file]);
            }
            git(
                &checkout,
                &["commit", "-q", "-m", &format!("Change {file}")],
            );
            commits.push(git(&checkout, &["rev-parse", "HEAD"]));
        }
        git(&checkout, &["reset", "-q", "--hard", &commits[head]]);

        let city = root.join("city");
        fs::create_dir(&city).unwrap();
        git(&city, &["init", "-q", "-b", "main"]);
        git(&city, &["config", "user.name", "Pin Test"]);
        git(&city, &["config", "user.email", "pin@test"]);

        let supervisor = Supervisor::new(&root);
        let mut fixture = Fixture {
            h,
            root,
            city,
            checkout,
            pin: commits[pin].clone(),
            head: commits[head].clone(),
            commits,
            city_head: String::new(),
            answers: Map::new(),
            proc_dir: None,
            supervisor,
            declares: false,
            by_hand: false,
            clock: DATE,
        };
        fixture.write_city(&fixture.pin.clone());
        git(
            &fixture.city,
            &["add", "pack.toml", "city.toml", "packs.lock"],
        );
        git(&fixture.city, &["commit", "-q", "-m", "The city"]);
        fixture.city_head = git(&fixture.city, &["rev-parse", "HEAD"]);
        fixture.installed_build(&fixture.commits[installed].clone());
        let head = fixture.head.clone();
        fixture.forge_head(&head);
        // What a finished move asks of the pack cache.
        fixture.gc(&["import", "prune", "--apply"], "", 0);
        fixture
    }

    fn source(&self) -> String {
        format!("file://{}", self.checkout.display())
    }

    fn pack_toml(&self, sha: &str) -> String {
        let source = self.source();
        format!(
            "[imports.gascity]\nsource = \"https://github.com/gastownhall/gascity-packs/tree/main/gascity\"\nversion = \"sha:{GASCITY}\"\n\
             [imports.weforge-method]\nsource = \"{source}\"\nversion = \"sha:{sha}\"\n\
             [imports.weforge-superpowers]\nsource = \"{source}//methodologies/superpowers\"\nversion = \"sha:{sha}\"\n"
        )
    }

    fn city_toml(&self, sha: &str) -> String {
        let source = self.source();
        let method = format!("source = \"{source}\"\nversion = \"sha:{sha}\"\n");
        let superpowers =
            format!("source = \"{source}//methodologies/superpowers\"\nversion = \"sha:{sha}\"\n");
        format!(
            "[other]\nversion = \"keep\"\n\n\
             [defaults.rig.imports.weforge-method]\n{method}\n\
             [defaults.rig.imports.weforge-superpowers]\n{superpowers}\n\
             [[rigs]]\nname = \"a\"\n\n\
             [rigs.imports.weforge-method]\n{method}\n\
             [rigs.imports.weforge-superpowers]\n{superpowers}"
        )
    }

    fn packs_lock(&self, sha: &str) -> String {
        let source = self.source();
        format!(
            "schema = 1\n\n[packs.\"{source}\"]\nversion = \"sha:{sha}\"\ncommit = \"{sha}\"\n\
             fetched = \"2026-11-10T08:00:00Z\"\n\n\
             [packs.\"https://github.com/gastownhall/gascity-packs/tree/main/gascity\"]\nversion = \"sha:{GASCITY}\"\ncommit = \"{GASCITY}\"\n\
             fetched = \"2026-11-02T21:30:35Z\"\n"
        )
    }

    /// The city's three files with the pin at `sha`.
    fn write_city(&self, sha: &str) {
        fs::write(self.city.join("pack.toml"), self.pack_toml(sha)).unwrap();
        fs::write(self.city.join("city.toml"), self.city_toml(sha)).unwrap();
        fs::write(self.city.join("packs.lock"), self.packs_lock(sha)).unwrap();
    }

    /// The running city's `.gc/site.toml`, two rigs.
    fn site(&self) {
        fs::create_dir_all(self.city.join(".gc")).unwrap();
        fs::write(
            self.city.join(".gc/site.toml"),
            "[[rig]]\nname = \"a\"\npath = \"/rigs/a\"\n\n[[rig]]\nname = \"b\"\npath = \"/rigs/b\"\n",
        )
        .unwrap();
    }

    /// The installed `weforge-forge`, a script outside `PATH` that prints
    /// `commit` as its build.
    fn installed_build(&self, commit: &str) {
        let dir = self.root.join("installed");
        fs::create_dir_all(&dir).unwrap();
        support::stand_in(
            &dir.join("weforge-forge"),
            &format!("#!/bin/sh\necho \"weforge-forge {commit}\"\n"),
        );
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

    /// Give the last answer queued for the call a further effect of the double's.
    fn effect(&mut self, tool: &str, args: &[String], name: &str, value: Value) {
        let key = serde_json::to_string(&json!([tool, args])).unwrap();
        let queued = self.answers[&key].as_array().unwrap().len();
        self.answers[&key][queued - 1][name] = value;
    }

    fn gc_in(&mut self, city: &Path, args: &[&str], stdout: &str, code: i64) {
        let mut full = vec!["--city".to_string(), city.display().to_string()];
        full.extend(args.iter().map(|arg| arg.to_string()));
        self.expect("gc", &full, stdout, code);
    }

    fn gc(&mut self, args: &[&str], stdout: &str, code: i64) {
        let city = self.city.clone();
        self.gc_in(&city, args, stdout, code);
    }

    /// The record in `repo` that a program made the proposal's change, and no
    /// session read it.
    fn forge_unread(&mut self, repo: &Path, proposal: &str, head: &str, stdout: &str, code: i64) {
        let to = self.head.clone();
        let args = ["unread", proposal, "--head", head, "--to", &to];
        self.forge_at(repo, &args, stdout, code);
    }

    /// `weforge-forge state <proposal> --wait` in `repo`, which a merge waits
    /// behind; `ci` is how the checks then stand.
    fn forge_wait(&mut self, repo: &Path, proposal: &str, head: &str, ci: &str) {
        let answer = json!({"status": "open", "head": head, "ci": ci}).to_string();
        self.forge_at(repo, &["state", proposal, "--wait"], &answer, 0);
    }

    /// `weforge-forge merge <proposal>` in `repo`, after the wait, naming the commit proposed
    /// and the city. A merge that goes through is first refused `unreviewed`
    /// and then told the change was not read, as a forge that holds reviews has
    /// it.
    fn forge_merge(&mut self, repo: &Path, proposal: &str, head: &str, answer: &Value, code: i64) {
        self.forge_wait(repo, proposal, head, "none");
        if code == 0 {
            self.merge_answers(repo, proposal, head, &json!({"refused": "unreviewed"}), 3);
            self.forge_unread(repo, proposal, head, r#"{"announced": true}"#, 0);
        }
        self.merge_answers(repo, proposal, head, answer, code);
    }

    fn merge_answers(
        &mut self,
        repo: &Path,
        proposal: &str,
        head: &str,
        answer: &Value,
        code: i64,
    ) {
        let city = self.city.display().to_string();
        let args = ["merge", proposal, "--head", head, "--city", &city];
        self.forge_at(repo, &args, &answer.to_string(), code);
    }

    fn forge_at(&mut self, repo: &Path, rest: &[&str], stdout: &str, code: i64) {
        let mut args = vec!["--repo".to_string(), repo.display().to_string()];
        args.extend(rest.iter().map(|arg| arg.to_string()));
        self.expect("weforge-forge", &args, stdout, code);
    }

    /// `weforge-forge default-branch` in the import checkout answers `head`.
    fn forge_head(&mut self, head: &str) {
        let checkout = self.checkout.clone();
        let answer = json!({"branch": "main", "head": head}).to_string();
        self.forge_at(&checkout, &["default-branch"], &answer, 0);
    }

    /// The city's open `weforge-pin` tasks, as `bd list` answers them.
    fn tasks(&mut self, tasks: Value) {
        self.gc(
            &[
                "bd",
                "list",
                "--label",
                "weforge-pin",
                "--status",
                "open",
                "--json",
            ],
            &tasks.to_string(),
            0,
        );
    }

    /// A task of the pin as `bd list` shows it.
    fn task(&self, id: &str, case: &str, head: &str) -> Value {
        json!({"id": id, "metadata": {"weforge.pin.case": case, "weforge.pin.head": head}})
    }

    /// The `bd create` and the mail of a task, in that order.
    fn creates(&mut self, title: &str, description: &str, case: &str, labels: &str) {
        let metadata = if case == "waiting" || case == "check-failed" {
            json!({
                "weforge.pin.case": case,
                "weforge.pin.head": self.head,
                "weforge.pin.installed": self.installed(),
            })
        } else {
            json!({"weforge.pin.case": case, "weforge.pin.head": self.head})
        };
        self.gc(
            &[
                "bd",
                "create",
                "--title",
                title,
                "--labels",
                labels,
                "--description",
                description,
                "--metadata",
                &metadata.to_string(),
                "--json",
            ],
            "{}",
            0,
        );
        self.mails(case, title);
    }

    fn mails(&mut self, case: &str, title: &str) {
        let key = format!("weforge.pin.{case}.{}", short(&self.head));
        let body = mail_body(&self.city, case);
        self.gc(
            &[
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                "controller",
                "--dedup",
                &key,
                "-s",
                title,
                "-m",
                &body,
            ],
            "",
            0,
        );
    }

    /// The commit the installed script prints.
    fn installed(&self) -> String {
        let script = fs::read_to_string(support::stand_in_script(
            &self.root.join("installed/weforge-forge"),
        ))
        .unwrap();
        script
            .split_whitespace()
            .nth(3)
            .unwrap()
            .trim_end_matches('"')
            .to_string()
    }

    fn copy(&self) -> PathBuf {
        self.city
            .join(format!(".gc/worktrees/weforge-pin.{}", short(&self.head)))
    }

    fn subject(&self) -> String {
        format!("Move the WeForge packs' pin to {}", short(&self.head))
    }

    /// The commit the move makes in the copy: the city's three files with the
    /// pin at the head, made in a clone with the same identity and dates.
    fn move_commit(&self) -> String {
        let clone = self.root.join("expected");
        if !clone.exists() {
            git(
                &self.root,
                &["clone", "-q", self.city.to_str().unwrap(), "expected"],
            );
        }
        fs::write(clone.join("pack.toml"), self.pack_toml(&self.head)).unwrap();
        fs::write(clone.join("city.toml"), self.city_toml(&self.head)).unwrap();
        git(&clone, &["add", "pack.toml", "city.toml", "packs.lock"]);
        git(&clone, &["commit", "-q", "-m", &self.subject()]);
        git(&clone, &["rev-parse", "HEAD"])
    }

    /// The move's commit where the copy's install writes the lock: the entries
    /// it moved carry the head's date, not the run's.
    fn move_commit_with_lock(&self) -> String {
        git(
            &self.root,
            &["clone", "-q", self.city.to_str().unwrap(), "expected"],
        );
        let stamped = lock_fetched(self, "2026-11-14T12:00:00Z");
        fs::write(self.root.join("expected/packs.lock"), stamped).unwrap();
        self.move_commit()
    }

    /// Have the copy's `gc import install` write the lock, in a run at
    /// `fetched`.
    fn copy_installs(&mut self, fetched: &str) {
        let copy = self.copy();
        let args = ["--city", copy.to_str().unwrap(), "import", "install"].map(String::from);
        let lock = copy.join("packs.lock").display().to_string();
        let written = json!({ lock: lock_fetched(self, fetched) });
        self.effect("gc", &args, "writes", written);
    }

    /// The branch a move proposes from.
    fn pin_branch(&self) -> String {
        format!("pin-{}", short(&self.head))
    }

    /// The calls of a move that passes its checks, from the city's default
    /// branch to the install in the running city.
    fn move_calls(&mut self, commit: &str, proposal: &str) {
        let (city, copy) = (self.city.clone(), self.copy());
        let answer = json!({"branch": "main", "head": self.city_head}).to_string();
        self.forge_at(&city, &["default-branch"], &answer, 0);
        self.checks(&copy, None);
        self.proposes(commit, proposal);
    }

    /// The three checks in the copy; the one named fails with `output`.
    fn checks(&mut self, copy: &Path, failing: Option<(&str, &str)>) {
        let copy_arg = copy.display().to_string();
        let checks: [(&str, Vec<&str>); 3] = [
            ("import install", vec!["import", "install"]),
            ("lint", vec!["lint", &copy_arg]),
            (
                "doctor",
                vec![
                    "doctor",
                    "--check-timeout",
                    "5m",
                    "--check",
                    "weforge-method:formulas-win",
                    "--check",
                    "weforge-superpowers:formulas-win",
                ],
            ),
        ];
        for (name, args) in checks {
            match failing {
                Some((failed, output)) if failed == name => {
                    self.gc_in(copy, &args, output, 1);
                    return;
                }
                _ => self.gc_in(copy, &args, "", 0),
            }
        }
    }

    /// One `propose` in the copy, and what it answers.
    fn propose_answers(&mut self, commit: &str, stdout: &str, code: i64) {
        let copy = self.copy();
        let body = copy.join(".gc/weforge-pin-body.md").display().to_string();
        let (base, subject) = (self.city_head.clone(), self.subject());
        let branch = self.pin_branch();
        let city = self.city.display().to_string();
        self.forge_at(
            &copy,
            &[
                "propose",
                "--head",
                commit,
                "--base",
                &base,
                "--title",
                &subject,
                "--body-file",
                &body,
                "--branch",
                &branch,
                "--city",
                &city,
            ],
            stdout,
            code,
        );
    }

    fn proposes(&mut self, commit: &str, proposal: &str) {
        let copy = self.copy();
        self.propose_answers(commit, &json!({"id": proposal}).to_string(), 0);
        self.forge_merge(
            &copy,
            proposal,
            commit,
            &json!({"merged_commit": commit}),
            0,
        );
        self.gc(&["import", "install"], "", 0);
    }

    fn command(&self, args: &[&str]) -> Output {
        let fixture = self.root.join("fixture.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        let built = Path::new(env!("CARGO_BIN_EXE_weforge-test-double"))
            .parent()
            .unwrap();
        // The double's links come first; the built directory holds the
        // program under test and the real `weforge-forge`, which must not
        // shadow them.
        let bin = self.h.bin.display().to_string();
        let rest = std::env::var("PATH").unwrap_or_default();
        env.insert("PATH".into(), format!("{bin}:{}:{rest}", built.display()));
        env.insert(
            "WEFORGE_PIN_INSTALLED_FORGE".into(),
            self.root
                .join("installed/weforge-forge")
                .display()
                .to_string(),
        );
        if let Some(proc) = &self.proc_dir {
            env.insert("WEFORGE_PIN_PROC".into(), proc.display().to_string());
        }
        // What an order's run holds, and a call in the copy must not inherit.
        let city = self.city.display().to_string();
        if !self.by_hand {
            env.insert("GC_CITY".into(), city.clone());
            env.insert("GC_CITY_PATH".into(), city);
        }
        env.insert("GC_RIG".into(), "a".into());
        env.insert("GC_SESSION_ID".into(), "s-1".into());
        // The directory gc names for a pack pinned by a version, by the
        // cache's hash: each move of the pin changes it.
        env.insert(
            "GC_PACK_STATE_DIR".into(),
            self.city
                .join(".gc/runtime/packs")
                .join("e".repeat(64))
                .display()
                .to_string(),
        );
        env.insert("BEADS_DIR".into(), "/elsewhere/.beads".into());
        env.insert("GC_DOLT_PORT".into(), "3307".into());
        env.insert("GC_HOME".into(), self.supervisor.home.display().to_string());
        if self.declares {
            env.insert(
                "GC_ORDER_OUTCOME_FILE".into(),
                self.root.join("outcome.json").display().to_string(),
            );
        }
        env.insert("GIT_AUTHOR_DATE".into(), self.clock.into());
        env.insert("GIT_COMMITTER_DATE".into(), self.clock.into());
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        env.insert("STUB_READ".into(), ".gc/site.toml".into());
        Command::new(env!("CARGO_BIN_EXE_weforge-pin"))
            .args(args)
            .current_dir(self.city.as_path())
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }

    fn run(&self, args: &[&str]) -> Output {
        let city = self.city.display().to_string();
        let mut all = vec!["--city", city.as_str()];
        all.extend(args);
        self.command(&all)
    }

    /// The double's log lines for `gc` and `weforge-forge`, in order.
    fn log(&self) -> Vec<Value> {
        self.h.calls()
    }

    /// Each call as a short name: `gc city bd list`, `gc copy lint`,
    /// `forge checkout default-branch`, `forge copy propose`.
    fn names(&self) -> Vec<String> {
        let (city, checkout) = (
            self.city.display().to_string(),
            self.checkout.display().to_string(),
        );
        self.log()
            .iter()
            .map(|call| {
                let argv: Vec<&str> = call["argv"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|arg| arg.as_str().unwrap())
                    .collect();
                match call["tool"].as_str().unwrap() {
                    "gc" => {
                        let place = if argv[1] == city { "city" } else { "copy" };
                        let words = if ["bd", "mail", "import"].contains(&argv[2]) {
                            2
                        } else {
                            1
                        };
                        format!("gc {place} {}", argv[2..2 + words].join(" "))
                    }
                    _ => {
                        let place = if argv[1] == checkout {
                            "checkout"
                        } else if argv[1] == city {
                            "city"
                        } else {
                            "copy"
                        };
                        format!("forge {place} {}", argv[2])
                    }
                }
            })
            .collect()
    }

    fn progress_file(&self) -> PathBuf {
        self.city.join(".gc/runtime/packs/weforge-method/pin.json")
    }

    fn worktrees(&self) -> usize {
        git(&self.city, &["worktree", "list", "--porcelain"])
            .matches("worktree ")
            .count()
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The reads every run begins with.
const READS: [&str; 2] = ["forge checkout default-branch", "gc city bd list"];

#[test]
fn a_level_pin_does_nothing() {
    let mut f = Fixture::new();
    f.tasks(json!([]));
    let before = fs::read_to_string(f.city.join("packs.lock")).unwrap();

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim(),
        format!("level: pin {} is the head", short(&f.head))
    );
    assert_eq!(f.names(), READS);
    assert_eq!(
        fs::read_to_string(f.city.join("packs.lock")).unwrap(),
        before
    );
    assert!(!f.city.join(".gc").exists(), "no copy, no pin.json");
    assert_eq!(f.worktrees(), 1);
}

#[test]
fn a_pin_run_removes_only_the_leftover_beads_shim() {
    let mut f = Fixture::new();
    f.tasks(json!([]));
    let copies = f.city.join(".gc/worktrees");
    let orphan = copies.join("weforge-pin.012345abcdef");
    let kept = copies.join("weforge-pin.fedcba543210");
    for path in [&orphan, &kept] {
        let scripts = path.join(".gc/scripts");
        fs::create_dir_all(&scripts).unwrap();
        fs::write(
            scripts.join("gc-beads-bd.sh"),
            "#!/bin/sh\n# Generated by gc — do not edit. Stable entrypoint for the bundled bd\n",
        )
        .unwrap();
    }
    fs::write(kept.join(".gc/note"), "keep this").unwrap();

    let check = f.run(&["--check"]);
    assert!(check.status.success(), "{}", stderr(&check));
    assert!(
        orphan.exists(),
        "--check must leave the city as it found it"
    );

    let run = f.run(&[]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(!orphan.exists(), "a late Beads shim kept the empty copy");
    assert!(kept.join(".gc/note").exists());
    assert!(kept.join(".gc/scripts/gc-beads-bd.sh").exists());
}

#[test]
fn the_installed_build_is_read_from_its_path_not_path() {
    // `PATH` holds a `weforge-forge` that answers `--version` unknown; the
    // installed script, named by `WEFORGE_PIN_INSTALLED_FORGE`, prints the head.
    let mut f = Fixture::new();
    f.expect(
        "weforge-forge",
        &["--version".to_string()],
        "weforge-forge unknown\n",
        0,
    );
    f.tasks(json!([]));

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).starts_with("level:"), "{}", stdout(&output));
    assert!(
        !f.names().iter().any(|name| name.contains("--version")),
        "{:?}",
        f.names()
    );
}

#[test]
fn unknown_programs_wait() {
    let mut f = Fixture::new();
    f.installed_build("unknown");
    f.tasks(json!([]));
    let (title, description) = (
        waiting_title(&f.head),
        waiting_description(
            &f.pin,
            &f.head,
            "unknown",
            "every program path, since the installed build names no commit",
        ),
    );
    f.creates(&title, &description, "waiting", "weforge-pin");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim(),
        format!(
            "waiting: programs unknown differ from the head {} in every program path, since the installed build names no commit",
            short(&f.head)
        )
    );
}

#[test]
fn differing_programs_wait_with_one_task_and_one_mail() {
    let mut f = Fixture::with(SRC, SRC, BASE);
    f.tasks(json!([]));
    let (title, description) = (
        waiting_title(&f.head),
        waiting_description(&f.pin, &f.head, &f.commits[BASE], "src/lib.rs"),
    );
    f.creates(&title, &description, "waiting", "weforge-pin");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim(),
        format!(
            "waiting: programs {} differ from the head {} in src/lib.rs",
            short(&f.commits[BASE]),
            short(&f.head)
        )
    );
    let names = f.names();
    assert_eq!(
        names
            .iter()
            .filter(|name| *name == "gc city bd create")
            .count(),
        1
    );
    assert_eq!(
        names
            .iter()
            .filter(|name| *name == "gc city mail send")
            .count(),
        1
    );
    assert!(!names.iter().any(|name| name.contains("copy")), "{names:?}");
    assert_eq!(f.worktrees(), 1);
}

#[test]
fn a_moved_head_rewrites_the_task_and_mails_nothing() {
    let mut f = Fixture::with(SRC, SRC, BASE);
    let older = f.commits[ROUTE].clone();
    let waiting = f.task("t1", "waiting", &older);
    f.tasks(json!([waiting]));
    let (title, description) = (
        waiting_title(&f.head),
        waiting_description(&f.pin, &f.head, &f.commits[BASE], "src/lib.rs"),
    );
    let (head, installed) = (
        format!("weforge.pin.head={}", f.head),
        format!("weforge.pin.installed={}", f.commits[BASE]),
    );
    f.gc(
        &[
            "bd",
            "update",
            "t1",
            "--title",
            &title,
            "--description",
            &description,
            "--set-metadata",
            &head,
            "--set-metadata",
            &installed,
            "--set-metadata",
            "weforge.pin.overrides=",
        ],
        "",
        0,
    );

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).starts_with("waiting:"),
        "{}",
        stdout(&output)
    );
    let names = f.names();
    assert!(
        names.contains(&"gc city bd update".to_string()),
        "{names:?}"
    );
    assert!(
        !names
            .iter()
            .any(|name| name.contains("mail") || name.contains("create"))
    );
}

#[test]
fn level_programs_close_the_waiting_task() {
    let mut f = Fixture::new();
    let older = f.commits[ROUTE].clone();
    let waiting = f.task("t1", "waiting", &older);
    f.tasks(json!([waiting]));
    let reason = format!("Level at {}: already the head", short(&f.head));
    f.gc(&["bd", "close", "t1", "--reason", &reason], "", 0);

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).starts_with("level:"), "{}", stdout(&output));
    assert!(f.names().contains(&"gc city bd close".to_string()));
}

#[test]
fn an_override_keeps_the_waiting_task_open() {
    let mut f = Fixture::new();
    let older = f.commits[ROUTE].clone();
    let waiting = f.task("t1", "waiting", &older);
    f.tasks(json!([waiting]));
    let mut city_toml = fs::read_to_string(f.city.join("city.toml")).unwrap();
    city_toml.push_str(
        "\n[[orders.overrides]]\nname = \"bridge\"\n[orders.overrides.env]\nWEFORGE_X = \"1\"\n\n\
         [[orders.overrides]]\nname = \"wake-sweep\"\n[orders.overrides.env]\nPATH = \"/fast/bin\"\n",
    );
    fs::write(f.city.join("city.toml"), city_toml).unwrap();

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(
        text.contains("left: override wake-sweep sets PATH"),
        "{text}"
    );
    assert!(!text.contains("bridge"), "{text}");
    assert_eq!(f.names(), READS, "nothing was closed");
}

/// An open waiting task already at the current head.
fn waiting_at_head(f: &mut Fixture, overrides: Option<&str>) {
    let mut waiting = f.task("t1", "waiting", &f.head.clone());
    if let Some(names) = overrides {
        waiting["metadata"]["weforge.pin.overrides"] = json!(names);
    }
    f.tasks(json!([waiting]));
}

fn set_path_override(f: &Fixture, name: &str) {
    let mut city_toml = fs::read_to_string(f.city.join("city.toml")).unwrap();
    city_toml.push_str(&format!(
        "\n[[orders.overrides]]\nname = \"{name}\"\n[orders.overrides.env]\nPATH = \"/fast/bin\"\n"
    ));
    fs::write(f.city.join("city.toml"), city_toml).unwrap();
}

#[test]
fn a_new_override_is_recorded_on_a_waiting_task_at_the_same_head() {
    let mut f = Fixture::with(SRC, SRC, BASE);
    waiting_at_head(&mut f, None);
    set_path_override(&f, "wake-sweep");
    f.gc(
        &[
            "bd",
            "update",
            "t1",
            "--set-metadata",
            "weforge.pin.overrides=wake-sweep",
        ],
        "",
        0,
    );

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let names = f.names();
    assert!(
        names.contains(&"gc city bd update".to_string()),
        "{names:?}"
    );
    assert!(
        !names
            .iter()
            .any(|name| name.contains("mail") || name.contains("create"))
    );
}

#[test]
fn a_removed_override_is_cleared_from_a_waiting_task_at_the_same_head() {
    let mut f = Fixture::with(SRC, SRC, BASE);
    waiting_at_head(&mut f, Some("wake-sweep"));
    f.gc(
        &[
            "bd",
            "update",
            "t1",
            "--set-metadata",
            "weforge.pin.overrides=",
        ],
        "",
        0,
    );

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(f.names().contains(&"gc city bd update".to_string()));
}

#[test]
fn a_waiting_task_that_records_the_overrides_is_left_alone() {
    let mut f = Fixture::with(SRC, SRC, BASE);
    waiting_at_head(&mut f, Some("wake-sweep"));
    set_path_override(&f, "wake-sweep");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        !f.names().contains(&"gc city bd update".to_string()),
        "{:?}",
        f.names()
    );
}

#[test]
fn a_pin_behind_with_level_programs_moves_through_the_copy() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.site();
    f.tasks(json!([]));
    // The checkout is behind the forge: its `main` is the base, the head is
    // in its objects only.
    git(
        &f.checkout,
        &["reset", "-q", "--hard", &f.commits[BASE].clone()],
    );
    let commit = f.move_commit();
    f.move_calls(&commit, "p1");
    // Processes the checks started: the copy's watchdog and server, and a
    // server of another scope that must be left.
    let proc = f.root.join("proc");
    let copy = f.copy();
    let mut children = Vec::new();
    for (name, argv) in [
        (
            "watchdog",
            vec![
                "gc".to_string(),
                "__gc-managed-dolt-scope-watchdog".to_string(),
                format!("{}/.gc/runtime/packs/dolt/x", copy.display()),
            ],
        ),
        (
            "server",
            vec![
                "dolt".to_string(),
                "sql-server".to_string(),
                "--config".to_string(),
                format!("{}/.gc/runtime/packs/dolt/dolt-config.yaml", copy.display()),
            ],
        ),
        (
            "other",
            vec![
                "dolt".to_string(),
                "sql-server".to_string(),
                "--config".to_string(),
                "/elsewhere/.gc/runtime/packs/dolt/dolt-config.yaml".to_string(),
            ],
        ),
    ] {
        let child: Child = Command::new("sleep")
            .arg("60")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let entry = proc.join(child.id().to_string());
        fs::create_dir_all(&entry).unwrap();
        fs::write(entry.join("cmdline"), argv.join("\0") + "\0").unwrap();
        children.push((name, child));
    }
    f.proc_dir = Some(proc);

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim(),
        format!("moved: pin {}..{}", short(&f.commits[BASE]), short(&f.head))
    );
    assert_eq!(
        f.names(),
        [
            "forge checkout default-branch",
            "gc city bd list",
            "forge city default-branch",
            "gc copy import install",
            "gc copy lint",
            "gc copy doctor",
            "forge copy propose",
            "forge copy state",
            "forge copy merge",
            "forge copy unread",
            "forge copy merge",
            "gc city import install",
            "gc city import prune",
        ]
    );
    // The checkout moved to the head; the copy is gone.
    assert_eq!(git(&f.checkout, &["rev-parse", "HEAD"]), f.head);
    assert!(!f.copy().exists());
    assert_eq!(f.worktrees(), 1);
    // The running city holds the commit, and only the version lines changed.
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), commit);
    for name in ["pack.toml", "city.toml"] {
        let before = git(&f.city, &["show", &format!("{}:{name}", f.city_head)]);
        let after = fs::read_to_string(f.city.join(name)).unwrap();
        let changed: Vec<(&str, &str)> = before
            .lines()
            .zip(after.lines())
            .filter(|(old, new)| old != new)
            .collect();
        assert!(!changed.is_empty(), "{name} changed nothing");
        for (old, new) in changed {
            assert!(
                old.starts_with("version = \"sha:")
                    && new == format!("version = \"sha:{}\"", f.head),
                "{name}: {old} -> {new}"
            );
        }
        assert_eq!(before.lines().count(), after.lines().count());
    }
    assert!(
        fs::read_to_string(f.city.join("city.toml"))
            .unwrap()
            .contains("[other]\nversion = \"keep\"")
    );
    assert!(!f.progress_file().exists());
    // The first call in the copy saw the running city's rigs bound to empty
    // directories inside the copy, and an environment naming no city.
    let log = f.log();
    let first = log
        .iter()
        .find(|call| call["argv"][1] == copy.to_str().unwrap() && call["tool"] == "gc")
        .expect("a call in the copy");
    let site: toml::Table = first["read"].as_str().unwrap().parse().unwrap();
    for rig in site["rig"].as_array().unwrap() {
        let path = rig["path"].as_str().unwrap();
        assert!(
            path.starts_with(&format!("{}/.gc/weforge-pin-rigs/", copy.display())),
            "{path}"
        );
    }
    for call in log
        .iter()
        .filter(|call| call["tool"] == "gc" && call["argv"][1] == copy.to_str().unwrap())
    {
        let env = call["gc_env"].as_object().unwrap();
        let names: Vec<&String> = env.keys().collect();
        assert_eq!(names, ["GC_HOME"], "{call}");
    }
    // The route did not change: no audit.
    assert!(!f.names().iter().any(|name| name.contains("create")));
    // The copy's processes were stopped and the other scope's was not.
    for (name, mut child) in children {
        std::thread::sleep(std::time::Duration::from_millis(100));
        let gone = child.try_wait().unwrap().is_some();
        if name == "other" {
            assert!(!gone, "the other scope's server was stopped");
            child.kill().unwrap();
        } else {
            assert!(gone, "the copy's {name} was not stopped");
        }
        let _ = child.wait();
    }
}

#[test]
fn a_documents_only_move_opens_none() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.site();
    f.tasks(json!([]));
    let commit = f.move_commit();
    f.move_calls(&commit, "p1");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).starts_with("moved:"), "{}", stdout(&output));
    assert!(!stdout(&output).contains("opened:"));
    assert!(!f.names().iter().any(|name| name.contains("create")));
}

/// A documents-only move in a city whose `capacity.toml` is `table`, with the
/// double standing in for `weforge-policy` and answering `apply`.
fn moved_with_table(table: &str) -> (Fixture, Output) {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.h.link("weforge-policy");
    fs::write(f.city.join("capacity.toml"), table).unwrap();
    let city = f.city.display().to_string();
    f.expect(
        "weforge-policy",
        &["apply".into(), "--city".into(), city],
        "wrote: routes.toml\nreloaded: soft\n",
        0,
    );
    f.site();
    f.tasks(json!([]));
    let commit = f.move_commit();
    f.move_calls(&commit, "p1");
    let output = f.run(&[]);
    (f, output)
}

/// The tools the run called, in order.
fn tools(f: &Fixture) -> Vec<String> {
    f.log()
        .iter()
        .map(|call| call["tool"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_move_in_a_city_of_the_new_shape_runs_policy_apply_after_it() {
    let (f, output) = moved_with_table("[policy]\nspeed = \"standard\"\nsecond = \"none\"\n");

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    // The apply is a step of the move, so the move is said after it.
    assert!(
        stdout(&output).starts_with("policy: applied\nmoved:"),
        "{}",
        stdout(&output)
    );
    let tools = tools(&f);
    assert_eq!(
        tools
            .iter()
            .filter(|tool| *tool == "weforge-policy")
            .count(),
        1,
        "{tools:?}"
    );
    // After the move's last call: the move lands in the running city first.
    let at = tools
        .iter()
        .position(|tool| tool == "weforge-policy")
        .unwrap();
    assert!(
        tools[..at].iter().filter(|tool| *tool == "gc").count() >= 2,
        "{tools:?}"
    );
    let call = &f.log()[at];
    let city = f.city.display().to_string();
    assert_eq!(call["argv"], json!(["apply", "--city", city]));
}

#[test]
fn a_move_in_a_city_without_policy_does_not_run_policy_apply() {
    let (f, output) = moved_with_table("");
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).starts_with("moved:"), "{}", stdout(&output));
    assert!(!stdout(&output).contains("policy:"));
    assert!(!tools(&f).iter().any(|tool| tool == "weforge-policy"));
}

#[test]
fn a_policy_apply_that_fails_stops_the_move_until_a_run_applies_it() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.h.link("weforge-policy");
    fs::write(
        f.city.join("capacity.toml"),
        "[policy]\nspeed = \"standard\"\nsecond = \"none\"\n",
    )
    .unwrap();
    let city = f.city.display().to_string();
    f.expect(
        "weforge-policy",
        &["apply".into(), "--city".into(), city],
        "",
        1,
    );
    f.site();
    f.tasks(json!([]));
    let commit = f.move_commit();
    f.move_calls(&commit, "p1");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("policy: apply failed"),
        "{}",
        stderr(&output)
    );
    assert!(!stdout(&output).contains("moved:"), "{}", stdout(&output));
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), commit);
    let progress = fs::read_to_string(f.progress_file()).unwrap();
    assert!(progress.contains("\"step\":\"level\""), "{progress}");
}

#[test]
fn the_route_is_a_formula_a_prompt_a_check_or_the_worker_role() {
    for path in [
        "formulas/publish.toml",
        "assets/workflows/publish/propose.md",
        "assets/scripts/checks/merged.sh",
        "doctor/strays/run.sh",
        "agents/liaison/agent.toml",
        "methodologies/superpowers/formulas/superpowers-build-from-convoy.formula.toml",
        "methodologies/superpowers/assets/workflows/superpowers-development/implement.md",
        "methodologies/superpowers/template-fragments/gc-role-worker.template.md",
    ] {
        assert!(on_route(path), "{path} is the route");
    }
    for path in [
        "docs/delivery.md",
        "src/pin.rs",
        "src/wake.rs",
        "src/close/sweep.rs",
        "skills/ship/SKILL.md",
        "template-fragments/weforge-method-mayor.template.md",
        "methodologies/superpowers/README.md",
    ] {
        assert!(!on_route(path), "{path} is not the route");
    }
}

#[test]
fn the_route_audit_says_it_holds_nothing_back() {
    let description = route_audit_description(
        &["formulas/f.toml".to_string()],
        "old-pin",
        "new-pin",
        GASCITY,
    )
    .split_whitespace()
    .collect::<Vec<_>>()
    .join(" ")
    .to_lowercase();

    assert!(
        description.contains("information for the mayor"),
        "{description}"
    );
    assert!(
        description.contains("builds can start and continue"),
        "{description}"
    );
    assert!(!description.contains("unproven"), "{description}");
}

#[test]
fn a_route_change_opens_one_audit_before_the_commit() {
    let mut f = Fixture::with(DOCS, ROUTE, ROUTE);
    f.site();
    f.tasks(json!([]));
    let commit = f.move_commit();
    let (city, copy) = (f.city.clone(), f.copy());
    let answer = json!({"branch": "main", "head": f.city_head}).to_string();
    f.forge_at(&city, &["default-branch"], &answer, 0);
    f.checks(&copy, None);
    let (title, description) = (
        route_audit_title(&f.head),
        route_audit_description(&["formulas/f.toml".to_string()], &f.pin, &f.head, GASCITY),
    );
    f.creates(
        &title,
        &description,
        "route-audit",
        "weforge-pin,route-audit",
    );
    f.proposes(&commit, "p1");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(&format!("opened: route-audit for {}", short(&f.head))),
        "{}",
        stdout(&output)
    );
    let names = f.names();
    let position = |wanted: &str| names.iter().position(|name| name == wanted).unwrap();
    assert_eq!(
        names
            .iter()
            .filter(|name| *name == "gc city bd create")
            .count(),
        1
    );
    assert!(
        position("gc city bd create") < position("forge copy propose"),
        "{names:?}"
    );
    assert!(
        position("gc copy doctor") < position("gc city bd create"),
        "{names:?}"
    );
}

#[test]
fn a_city_not_yet_ready_ends_skipped() {
    let mut f = Fixture::with(SRC - 1, SRC, SRC);
    f.declares = true;
    f.supervisor.starting();
    let output = f.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let declared: Value =
        serde_json::from_slice(&fs::read(f.root.join("outcome.json")).unwrap()).unwrap();
    assert_eq!(declared["outcome"], "skipped", "{declared}");
    assert!(
        declared["reason"]
            .as_str()
            .is_some_and(|why| !why.is_empty())
    );
    assert_eq!(declared["scopes"], json!([]));
    // Only the readiness question was asked: no gc or forge call.
    assert_eq!(f.log(), Vec::<Value>::new());
    assert_eq!(f.supervisor.asked(), vec![Supervisor::health("city")]);
}

#[test]
fn no_answer_is_not_a_city_starting() {
    let mut f = Fixture::new();
    f.declares = true;
    f.supervisor.gone();
    // The double has no answer for the run's first read, so the run ends; what
    // matters is that it went on to make it, and declared no skip.
    f.run(&[]);
    assert!(!f.root.join("outcome.json").exists());
    assert!(!f.log().is_empty(), "the run went on");
}

#[test]
fn a_failed_check_records_mails_once_and_holds_that_head() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.site();
    f.tasks(json!([]));
    let (city, copy) = (f.city.clone(), f.copy());
    let answer = json!({"branch": "main", "head": f.city_head}).to_string();
    f.forge_at(&city, &["default-branch"], &answer, 0);
    let output_lines: String = (1..=45).map(|n| format!("line {n}\n")).collect();
    f.checks(&copy, Some(("doctor", &output_lines)));
    let (title, description) = (
        check_failed_title(&f.head),
        check_failed_description("doctor", &f.head, &output_lines),
    );
    assert!(description.contains("line 45") && !description.contains("line 5\n"));
    f.creates(&title, &description, "check-failed", "weforge-pin");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim(),
        format!("failed: doctor at {}", short(&f.head))
    );
    let names = f.names();
    assert_eq!(
        names
            .iter()
            .filter(|name| *name == "gc city mail send")
            .count(),
        1
    );
    assert!(
        !names.iter().any(|name| name.contains("propose")),
        "{names:?}"
    );
    assert!(!f.copy().exists());
    assert_eq!(f.worktrees(), 1);
    assert_eq!(
        fs::read_to_string(f.city.join("pack.toml")).unwrap(),
        f.pack_toml(&f.pin)
    );

    // The next run finds the open task for the same head and does nothing.
    let before = f.names().len();
    f.answers.clear();
    let head = f.head.clone();
    f.forge_head(&head);
    let held = f.task("t9", "check-failed", &head);
    f.tasks(json!([held]));
    let output = f.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim(),
        format!("held: the check failed at {}", short(&f.head))
    );
    assert_eq!(f.names()[before..], READS);
}

#[test]
fn an_import_checkout_that_cannot_move_blocks_the_run() {
    for case in [
        "another branch",
        "a tracked change",
        "a commit past the head",
    ] {
        let mut f = Fixture::with(BASE, DOCS, DOCS);
        f.tasks(json!([]));
        let reason = match case {
            "another branch" => {
                git(
                    &f.checkout,
                    &["checkout", "-q", "-b", "other", &f.commits[BASE].clone()],
                );
                "it is on other, not main".to_string()
            }
            "a tracked change" => {
                git(
                    &f.checkout,
                    &["reset", "-q", "--hard", &f.commits[BASE].clone()],
                );
                fs::write(f.checkout.join("docs/a.md"), "edited").unwrap();
                "it has changes to tracked files".to_string()
            }
            _ => {
                fs::write(f.checkout.join("docs/a.md"), "local").unwrap();
                git(&f.checkout, &["commit", "-q", "-am", "Local"]);
                format!("it has commits past {}", short(&f.head))
            }
        };

        let output = f.run(&[]);

        assert_eq!(output.status.code(), Some(1), "{case}: {}", stderr(&output));
        assert_eq!(
            stdout(&output).trim(),
            format!("blocked: {}: {reason}", f.checkout.display()),
            "{case}"
        );
        assert_eq!(f.names(), READS, "{case}: it changed nothing");
        assert!(!f.city.join(".gc").exists(), "{case}");
    }
}

/// A commit in the city on a side branch that holds the move: the city's three
/// files with the pin at the head, as a merged proposal would give.
fn merged_move(f: &Fixture) -> String {
    git(&f.city, &["checkout", "-q", "-b", "move"]);
    f.write_city(&f.head);
    git(&f.city, &["add", "pack.toml", "city.toml", "packs.lock"]);
    git(&f.city, &["commit", "-q", "-m", "Move the pin"]);
    let commit = git(&f.city, &["rev-parse", "HEAD"]);
    git(&f.city, &["checkout", "-q", "main"]);
    commit
}

fn write_progress(f: &Fixture, step: &str, merged: &str, city_commit: &str) {
    let file = f.progress_file();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(
        file,
        json!({
            "head": f.head,
            "branch": "main",
            "city_commit": city_commit,
            "proposal": "p1",
            "merged_commit": merged,
            "step": step,
        })
        .to_string(),
    )
    .unwrap();
}

#[test]
fn an_unfinished_move_is_resumed_and_never_proposed_twice() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    let commit = merged_move(&f);
    write_progress(&f, "proposed", "", &commit);
    let city = f.city.clone();
    f.forge_merge(&city, "p1", &commit, &json!({"merged_commit": commit}), 0);
    city_default(&mut f, &commit);
    f.gc(&["import", "install"], "", 0);
    f.tasks(json!([]));

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        f.names(),
        [
            "forge city state",
            "forge city merge",
            "forge city unread",
            "forge city merge",
            "forge city default-branch",
            "gc city import install",
            "gc city import prune",
            "forge checkout default-branch",
            "gc city bd list",
        ]
    );
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), commit);
    assert!(!f.progress_file().exists());
    assert!(
        stdout(&output).contains(&format!("level: pin {} is the head", short(&f.head))),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_move_finished_by_resuming_runs_policy_apply_after_the_install() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.h.link("weforge-policy");
    fs::write(
        f.city.join("capacity.toml"),
        "[policy]\nspeed = \"standard\"\nsecond = \"none\"\n",
    )
    .unwrap();
    let city_arg = f.city.display().to_string();
    f.expect(
        "weforge-policy",
        &["apply".into(), "--city".into(), city_arg],
        "wrote: routes.toml\nreloaded: soft\n",
        0,
    );
    let commit = merged_move(&f);
    write_progress(&f, "proposed", "", &commit);
    let city = f.city.clone();
    f.forge_merge(&city, "p1", &commit, &json!({"merged_commit": commit}), 0);
    city_default(&mut f, &commit);
    f.gc(&["import", "install"], "", 0);
    f.tasks(json!([]));

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).contains("moved: resumed the move"));
    assert!(stdout(&output).contains("policy: applied"));
    let tools = tools(&f);
    let at = tools
        .iter()
        .position(|tool| tool == "weforge-policy")
        .unwrap_or_else(|| panic!("apply was not run: {tools:?}"));
    // The install is the call before it, so the new pack's agents are the
    // ones the fragment is written from.
    assert_eq!(f.log()[at - 1]["tool"], "gc", "{tools:?}");
    let install = f.log()[at - 1]["argv"].clone();
    assert_eq!(
        install.as_array().unwrap()[2..],
        [json!("import"), json!("install")]
    );
    assert_eq!(
        f.log()[at]["argv"],
        json!(["apply", "--city", f.city.display().to_string()])
    );
}

#[test]
fn an_unfinished_install_keeps_the_pin_from_reading_level() {
    // The merge is done and the checkout is level, but the install in the
    // running city is not: the run installs before it reads any commit.
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    let commit = merged_move(&f);
    git(&f.city, &["merge", "-q", "--ff-only", &commit]);
    write_progress(&f, "level", &commit, &commit);
    f.gc(&["import", "install"], "", 0);
    f.tasks(json!([]));

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        f.names(),
        [
            "gc city import install",
            "gc city import prune",
            "forge checkout default-branch",
            "gc city bd list",
        ]
    );
    assert!(!f.progress_file().exists());
}

#[test]
fn the_check_names_each_of_the_three_that_is_behind() {
    // The pin is behind; the programs are level.
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.tasks(json!([]));
    let output = f.run(&["--check"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim(),
        format!(
            "behind: the pin {} is not the head {}",
            short(&f.commits[BASE]),
            short(&f.head)
        )
    );
    assert_eq!(f.names(), READS, "--check changes nothing");

    // The installed programs are behind, and no task records it, then one does.
    for recorded in [false, true] {
        let mut f = Fixture::with(SRC, SRC, BASE);
        let tasks = if recorded {
            vec![f.task("t1", "waiting", &f.head.clone())]
        } else {
            Vec::new()
        };
        f.tasks(json!(tasks));
        let output = f.run(&["--check"]);
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        let text = stdout(&output);
        assert!(
            text.contains(&format!(
                "behind: the installed programs {} differ from the head {} in src/lib.rs",
                short(&f.commits[BASE]),
                short(&f.head)
            )),
            "{text}"
        );
        assert!(
            text.contains(if recorded {
                "recorded: a waiting task"
            } else {
                "unrecorded:"
            }),
            "{text}"
        );
    }

    // A move is unfinished.
    let mut f = Fixture::new();
    write_progress(&f, "proposed", "", &f.head.clone());
    f.tasks(json!([]));
    let output = f.run(&["--check"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("behind: a move to"),
        "{}",
        stdout(&output)
    );

    // Level.
    let mut f = Fixture::new();
    f.tasks(json!([]));
    let output = f.run(&["--check"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).starts_with("level:"));

    // The commits cannot be read.
    let mut f = Fixture::new();
    f.tasks(json!([]));
    fs::remove_file(f.city.join("packs.lock")).unwrap();
    let output = f.run(&["--check"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn the_check_names_each_of_the_three_and_an_override() {
    let check = |f: &Fixture| f.run(&["--check"]);

    let mut f = Fixture::new();
    f.tasks(json!([]));
    let output = check(&f);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).contains("level:"), "{}", stdout(&output));

    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.tasks(json!([]));
    let output = check(&f);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("behind: the pin"),
        "{}",
        stdout(&output)
    );

    let mut f = Fixture::with(SRC, SRC, BASE);
    f.tasks(json!([]));
    let output = check(&f);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("behind: the installed programs"), "{text}");
    assert!(text.contains("unrecorded:"), "{text}");

    // An override that sets PATH is named and leaves the status alone; one
    // that sets another variable is not named.
    let mut f = Fixture::new();
    f.tasks(json!([]));
    let mut city_toml = fs::read_to_string(f.city.join("city.toml")).unwrap();
    city_toml.push_str(
        "\n[[orders.overrides]]\nname = \"bridge\"\n[orders.overrides.env]\nWEFORGE_X = \"1\"\n\n\
         [[orders.overrides]]\nname = \"wake-sweep\"\n[orders.overrides.env]\nPATH = \"/fast/bin\"\n",
    );
    fs::write(f.city.join("city.toml"), city_toml).unwrap();
    let output = check(&f);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("override: wake-sweep sets PATH"), "{text}");
    assert!(!text.contains("override: bridge"), "{text}");

    // The commits cannot be read: an error.
    let mut f = Fixture::new();
    f.tasks(json!([]));
    fs::remove_file(f.city.join("pack.toml")).unwrap();
    let output = check(&f);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn the_tasks_carry_the_titles_the_brief_gives() {
    // The titles are read by the Mayor and by later runs: the brief's text,
    // not the program's own builders, is what they are held to.
    let head = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(
        waiting_title(head),
        "weforge: the pin waits for weforge-method's programs at 0123456789ab"
    );
    assert_eq!(
        check_failed_title(head),
        "weforge: the pin's check failed at weforge-method 0123456789ab"
    );
    assert_eq!(
        route_audit_title(head),
        "weforge: route audit for the pin's move to weforge-method 0123456789ab"
    );
}

#[test]
fn the_check_names_an_override_written_with_a_dotted_key() {
    // Valid TOML that a line matcher misses: the program is the one reader.
    let mut f = Fixture::new();
    f.tasks(json!([]));
    let mut city_toml = fs::read_to_string(f.city.join("city.toml")).unwrap();
    city_toml.push_str(
        "\n[[orders.overrides]]\nname = 'dotted'\nenv.PATH = \"/fast/bin\"\n\n\
         [[orders.overrides]]\nname = \"inline\"\nenv = { \"PATH\" = \"/fast/bin\" }\n",
    );
    fs::write(f.city.join("city.toml"), city_toml).unwrap();

    // The program names them and leaves its status to the three commits.
    let output = f.run(&["--check"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("override: dotted sets PATH"), "{text}");
    assert!(text.contains("override: inline sets PATH"), "{text}");
}

#[test]
fn a_progress_record_the_program_cannot_read_is_refused_and_kept() {
    for (step, proposal) in [("", "p1"), ("from-a-later-version", "p1"), ("proposed", "")] {
        let mut f = Fixture::with(BASE, DOCS, DOCS);
        f.tasks(json!([]));
        let file = f.progress_file();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let record = json!({
            "head": f.head, "branch": "main", "city_commit": "", "proposal": proposal,
            "merged_commit": "", "step": step,
        })
        .to_string();
        fs::write(&file, &record).unwrap();

        let output = f.run(&[]);

        assert_eq!(
            output.status.code(),
            Some(2),
            "{step:?}: {}",
            stderr(&output)
        );
        assert_eq!(fs::read_to_string(&file).unwrap(), record, "{step:?}");
        assert!(f.names().is_empty(), "{step:?}: {:?}", f.names());
        assert!(stdout(&output).is_empty(), "{step:?}");
    }
}

#[test]
fn an_import_without_a_version_line_stops_the_move_before_the_checks() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.site();
    f.tasks(json!([]));
    git(
        &f.checkout,
        &["reset", "-q", "--hard", &f.commits[BASE].clone()],
    );
    // The city's own pack.toml loses a version line, on its default branch.
    let pack = fs::read_to_string(f.city.join("pack.toml")).unwrap();
    let broken: Vec<&str> = pack
        .lines()
        .filter(|line| !(line.starts_with("version") && line.contains(&f.pin)))
        .collect();
    assert_ne!(broken.len(), pack.lines().count());
    fs::write(f.city.join("pack.toml"), broken.join("\n") + "\n").unwrap();
    git(&f.city, &["commit", "-q", "-am", "Lose a version"]);
    f.city_head = git(&f.city, &["rev-parse", "HEAD"]);
    let (city, answer) = (
        f.city.clone(),
        json!({"branch": "main", "head": f.city_head}).to_string(),
    );
    f.forge_at(&city, &["default-branch"], &answer, 0);

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("has no version line to move"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        f.names(),
        [
            "forge checkout default-branch",
            "gc city bd list",
            "forge city default-branch",
        ]
    );
    assert!(!f.copy().exists());
    assert_eq!(f.worktrees(), 1);
}

/// The `merge` calls the run made of the forge program.
fn merges(f: &Fixture) -> Vec<Vec<String>> {
    f.h.calls()
        .iter()
        .filter(|call| call["tool"] == "weforge-forge")
        .map(|call| {
            call["argv"]
                .as_array()
                .unwrap()
                .iter()
                .map(|arg| arg.as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|args| args.iter().any(|arg| arg == "merge"))
        .collect()
}

fn names_the_city(f: &Fixture, merge: &[String]) {
    let city = f.city.display().to_string();
    assert!(
        merge
            .windows(2)
            .any(|pair| pair == ["--city", city.as_str()]),
        "{merge:?}"
    );
}

#[test]
fn a_move_names_its_city_to_the_merge() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.by_hand = true;
    f.site();
    f.tasks(json!([]));
    git(
        &f.checkout,
        &["reset", "-q", "--hard", &f.commits[BASE].clone()],
    );
    let commit = f.move_commit();
    f.move_calls(&commit, "p1");
    let output = f.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let merges = merges(&f);
    assert_eq!(merges.len(), 2, "{merges:?}");
    for merge in &merges {
        names_the_city(&f, merge);
    }
}

#[test]
fn a_resumed_move_names_its_city_to_the_merge() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.by_hand = true;
    let commit = merged_move(&f);
    write_progress(&f, "proposed", "", &commit);
    let city = f.city.clone();
    f.forge_merge(&city, "p1", &commit, &json!({"merged_commit": commit}), 0);
    city_default(&mut f, &commit);
    f.gc(&["import", "install"], "", 0);
    f.tasks(json!([]));
    let output = f.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let merges = merges(&f);
    assert_eq!(merges.len(), 2, "{merges:?}");
    for merge in &merges {
        names_the_city(&f, merge);
    }
}

#[test]
fn a_change_that_cannot_be_recorded_as_unread_is_not_merged() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    let commit = merged_move(&f);
    write_progress(&f, "proposed", "", &commit);
    let city = f.city.clone();
    let unreviewed = json!({"refused": "unreviewed"});
    f.forge_wait(&city, "p1", &commit, "none");
    f.merge_answers(&city, "p1", &commit, &unreviewed, 3);
    f.forge_unread(&city, "p1", &commit, r#"{"error": "no node"}"#, 1);
    proposal_state(&mut f, "open", &commit, None);
    let base = f.city_head.clone();
    city_default(&mut f, &base);

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(merges(&f).len(), 1);
    assert!(f.progress_file().exists());
}

// A proposal that cannot merge as it stands.

/// A commit on the city forge's default branch that the running checkout does
/// not hold, from a clone's side branch: `file` holding `text`.
fn main_moves(f: &mut Fixture, file: &str, text: &str) -> String {
    git(&f.city, &["checkout", "-q", "-b", "forge-main", "main"]);
    fs::write(f.city.join(file), text).unwrap();
    git(&f.city, &["add", file]);
    git(&f.city, &["commit", "-q", "-m", "Main moves"]);
    let commit = git(&f.city, &["rev-parse", "HEAD"]);
    git(&f.city, &["checkout", "-q", "main"]);
    commit
}

fn city_default(f: &mut Fixture, head: &str) {
    let city = f.city.clone();
    let answer = json!({"branch": "main", "head": head}).to_string();
    f.forge_at(&city, &["default-branch"], &answer, 0);
}

/// `merge p1` in the city, at the recorded commit, refused as `reason`.
fn refuses_merge(f: &mut Fixture, reason: &str) {
    let recorded = fs::read_to_string(f.progress_file()).unwrap();
    let recorded: Value = serde_json::from_str(&recorded).unwrap();
    let (city, head) = (f.city.clone(), recorded["city_commit"].as_str().unwrap());
    f.forge_merge(&city, "p1", head, &json!({"refused": reason}), 3);
}

fn proposal_state(f: &mut Fixture, status: &str, head: &str, merged: Option<&str>) {
    let city = f.city.clone();
    let mut state = json!({"status": status, "head": head});
    if let Some(merged) = merged {
        state["merged_commit"] = json!(merged);
    }
    f.forge_at(&city, &["state", "p1"], &state.to_string(), 0);
}

fn deletes(f: &mut Fixture, stdout: &str, code: i64) {
    let city = f.city.clone();
    f.forge_at(&city, &["delete", "p1"], stdout, code);
}

/// The move's commit on `base`, made as the copy makes it.
fn move_commit_on(f: &Fixture, base: &str) -> String {
    let clone = f.root.join("remade");
    git(
        &f.root,
        &["clone", "-q", f.city.to_str().unwrap(), "remade"],
    );
    git(&clone, &["checkout", "-q", "--detach", base]);
    fs::write(clone.join("pack.toml"), f.pack_toml(&f.head)).unwrap();
    fs::write(clone.join("city.toml"), f.city_toml(&f.head)).unwrap();
    git(&clone, &["add", "pack.toml", "city.toml"]);
    git(&clone, &["commit", "-q", "-m", &f.subject()]);
    git(&clone, &["rev-parse", "HEAD"])
}

/// A recorded proposal `p1` made on the city's head, and main moved since.
fn stale_proposal() -> (Fixture, String, String) {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.site();
    f.tasks(json!([]));
    let proposed = merged_move(&f);
    write_progress(&f, "proposed", "", &proposed);
    let moved = main_moves(&mut f, "other.txt", "another change");
    (f, proposed, moved)
}

/// The answers of a move made again on `base`, proposed as `p2`.
fn remakes(f: &mut Fixture, base: &str) -> String {
    let commit = move_commit_on(f, base);
    f.city_head = base.to_string();
    f.move_calls(&commit, "p2");
    commit
}

#[test]
fn a_proposal_whose_target_moved_is_made_again_on_the_new_target() {
    let (mut f, proposed, moved) = stale_proposal();
    refuses_merge(&mut f, "target-moved");
    proposal_state(&mut f, "open", &proposed, None);
    city_default(&mut f, &moved);
    deletes(&mut f, r#"{"announced": true}"#, 0);
    let commit = remakes(&mut f, &moved);

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("dropped: proposal p1, which the target moved past"),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("moved: pin"),
        "{}",
        stdout(&output)
    );
    assert!(f.names().contains(&"forge city delete".to_string()));
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), commit);
    assert_eq!(git(&f.city, &["rev-parse", "HEAD^"]), moved);
    assert!(!f.progress_file().exists());
}

#[test]
fn a_move_made_again_survives_a_proposal_that_cannot_be_deleted() {
    let (mut f, proposed, moved) = stale_proposal();
    refuses_merge(&mut f, "target-moved");
    proposal_state(&mut f, "open", &proposed, None);
    city_default(&mut f, &moved);
    deletes(&mut f, r#"{"error": "no"}"#, 1);
    let commit = remakes(&mut f, &moved);

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("left: proposal p1 stays open"),
        "{}",
        stdout(&output)
    );
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), commit);
}

/// The task and mail of a proposal the forge will not merge.
fn holds(f: &mut Fixture, why: &str) {
    let title = merge_refused_title(&f.head);
    let description = merge_refused_description("p1", &f.head, why);
    let metadata = json!({"weforge.pin.case": "merge-refused", "weforge.pin.head": f.head});
    f.mails("merge-refused", &title);
    f.gc(
        &[
            "bd",
            "create",
            "--title",
            &title,
            "--labels",
            "weforge-pin",
            "--description",
            &description,
            "--metadata",
            &metadata.to_string(),
            "--json",
        ],
        "{}",
        0,
    );
}

#[test]
fn a_refused_proposal_whose_target_reads_unmoved_fails_once() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    let proposed = merged_move(&f);
    write_progress(&f, "proposed", "", &proposed);
    refuses_merge(&mut f, "target-moved");
    proposal_state(&mut f, "open", &proposed, None);
    // The reading is stale: it still shows the proposal's own base.
    let base = f.city_head.clone();
    city_default(&mut f, &base);
    holds(&mut f, "target-moved");
    // The first run lists no task yet; after it, and at the second run, the
    // task is there.
    let task = f.task("t1", "merge-refused", &f.head.clone());
    f.tasks(json!([task]));

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let said = stdout(&output);
    assert!(
        said.contains(&format!("failed: merge of p1 at {}", short(&f.head))),
        "{said}"
    );
    assert!(
        said.contains(&format!(
            "held: the merge was refused at {}",
            short(&f.head)
        )),
        "{said}"
    );
    assert!(!f.progress_file().exists());
    assert_eq!(merges(&f).len(), 1);
    assert!(!f.names().contains(&"forge city delete".to_string()));

    let before = f.names().len();
    let output = f.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(f.names()[before..], READS, "nothing is retried");
}

#[test]
fn a_proposal_revised_by_another_is_left_as_it_is() {
    let (mut f, _, moved) = stale_proposal();
    let task = f.task("t1", "merge-refused", &f.head.clone());
    f.answers.clear();
    let head = f.head.clone();
    f.forge_head(&head);
    f.tasks(json!([task]));
    refuses_merge(&mut f, "target-moved");
    // The head is not the commit the factory made.
    let theirs = "a".repeat(40);
    proposal_state(&mut f, "open", &theirs, None);
    city_default(&mut f, &moved);
    holds(&mut f, "target-moved");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let names = f.names();
    assert!(
        !names.contains(&"forge city delete".to_string()),
        "{names:?}"
    );
    assert!(
        !names.contains(&"forge copy propose".to_string()),
        "{names:?}"
    );
    assert!(
        names.contains(&"gc city mail send".to_string()),
        "{names:?}"
    );
    assert!(!f.progress_file().exists());
}

#[test]
fn another_s_revision_is_neither_merged_nor_deleted() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    let proposed = merged_move(&f);
    write_progress(&f, "proposed", "", &proposed);
    let moved = main_moves(&mut f, "other.txt", "another change");
    refuses_merge(&mut f, "head-moved");
    proposal_state(&mut f, "open", &"a".repeat(40), None);
    city_default(&mut f, &moved);
    holds(&mut f, "head-moved");
    let task = f.task("t1", "merge-refused", &f.head.clone());
    f.tasks(json!([task]));

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!f.names().contains(&"forge city delete".to_string()));
    assert!(!f.progress_file().exists());
}

#[test]
fn a_proposal_closed_by_another_is_not_retried() {
    // Without the city's merge line the refusal says nothing of the status.
    for refusal in ["archived", "operator-merge"] {
        let mut f = Fixture::with(BASE, DOCS, DOCS);
        let proposed = merged_move(&f);
        write_progress(&f, "proposed", "", &proposed);
        refuses_merge(&mut f, refusal);
        proposal_state(&mut f, "archived", &proposed, None);
        let base = f.city_head.clone();
        city_default(&mut f, &base);
        holds(&mut f, "archived");
        let task = f.task("t1", "merge-refused", &f.head.clone());
        f.tasks(json!([task]));

        let output = f.run(&[]);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(!f.progress_file().exists(), "{refusal}");
    }
}

#[test]
fn a_default_branch_that_cannot_be_read_decides_nothing() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    let proposed = merged_move(&f);
    write_progress(&f, "proposed", "", &proposed);
    refuses_merge(&mut f, "target-moved");
    proposal_state(&mut f, "open", &proposed, None);
    let city = f.city.clone();
    f.forge_at(&city, &["default-branch"], r#"{"error": "no node"}"#, 1);

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(f.progress_file().exists());
    assert!(!f.names().contains(&"gc city mail send".to_string()));
}

#[test]
fn a_proposal_merged_by_the_operator_is_finished() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    let commit = merged_move(&f);
    write_progress(&f, "proposed", "", &commit);
    // Without the city's merge line the forge refuses whatever the status.
    refuses_merge(&mut f, "operator-merge");
    proposal_state(&mut f, "merged", &commit, Some(&commit));
    city_default(&mut f, &commit);
    f.gc(&["import", "install"], "", 0);
    f.tasks(json!([]));

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), commit);
    assert!(!f.progress_file().exists());
    // The operator's commit may be on the forge alone: the read fetches it
    // before the checkout is brought to it.
    assert_eq!(
        f.names()[..6],
        [
            "forge city state",
            "forge city merge",
            "forge city state",
            "forge city default-branch",
            "gc city import install",
            "gc city import prune",
        ]
    );
}

#[test]
fn a_running_checkout_pulled_past_the_merged_commit_finishes_the_move() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    let commit = merged_move(&f);
    write_progress(&f, "merged", &commit, &commit);
    // Main went on after the merge, and someone brought the checkout to it.
    git(&f.city, &["merge", "-q", "--ff-only", &commit]);
    fs::write(f.city.join("other.txt"), "later").unwrap();
    git(&f.city, &["add", "other.txt"]);
    git(&f.city, &["commit", "-q", "-m", "Main goes on"]);
    let ahead = git(&f.city, &["rev-parse", "HEAD"]);
    city_default(&mut f, &ahead);
    f.gc(&["import", "install"], "", 0);
    f.tasks(json!([]));

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), ahead);
    assert!(!f.progress_file().exists());
}

#[test]
fn a_proposal_that_waits_for_the_operator_or_failed_to_merge_is_kept() {
    for (reason, code, answer) in [
        ("operator-merge", 3, json!({"refused": "operator-merge"})),
        ("ci-pending", 3, json!({"refused": "ci-pending"})),
        ("ci-failed", 3, json!({"refused": "ci-failed"})),
        (
            "blocked",
            3,
            json!({"refused": "blocked", "message": "a rule"}),
        ),
        // The proposal still ends in the factory's commit.
        ("head-moved", 3, json!({"refused": "head-moved"})),
        ("an error", 1, json!({"error": "no network"})),
    ] {
        let mut f = Fixture::with(BASE, DOCS, DOCS);
        let proposed = merged_move(&f);
        write_progress(&f, "proposed", "", &proposed);
        let city = f.city.clone();
        f.forge_merge(&city, "p1", &proposed, &answer, code);
        proposal_state(&mut f, "open", &proposed, None);
        let base = f.city_head.clone();
        city_default(&mut f, &base);

        let output = f.run(&[]);

        assert_eq!(
            output.status.code(),
            Some(1),
            "{reason}: {}",
            stderr(&output)
        );
        assert!(f.progress_file().exists(), "{reason}");
        for call in ["forge city delete", "gc city mail send"] {
            assert!(!f.names().contains(&call.to_string()), "{reason}: {call}");
        }
    }
}

#[test]
fn an_install_that_fails_on_a_move_already_made_is_finished_later() {
    let (f, _) = moved_by_hand(1);

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        f.progress_file().exists(),
        "the install is still to be made"
    );
}

/// The city's `moved_by_hand` target holds the move already; `install` is how
/// the running city's install ends.
fn moved_by_hand(install: i64) -> (Fixture, String) {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.site();
    f.tasks(json!([]));
    let proposed = merged_move(&f);
    write_progress(&f, "proposed", "", &proposed);
    // Someone else moved the pin on main.
    git(&f.city, &["checkout", "-q", "-b", "forge-main", "main"]);
    f.write_city(&f.head);
    git(&f.city, &["add", "pack.toml", "city.toml", "packs.lock"]);
    git(&f.city, &["commit", "-q", "-m", "Move the pin by hand"]);
    let moved = git(&f.city, &["rev-parse", "HEAD"]);
    git(&f.city, &["checkout", "-q", "main"]);
    refuses_merge(&mut f, "target-moved");
    proposal_state(&mut f, "open", &proposed, None);
    city_default(&mut f, &moved);
    deletes(&mut f, r#"{"announced": true}"#, 0);
    city_default(&mut f, &moved);
    let copy = f.copy();
    f.checks(&copy, None);
    f.gc(&["import", "install"], "", install);
    (f, moved)
}

#[test]
fn a_new_target_that_already_holds_the_move_is_brought_in_unproposed() {
    let (f, moved) = moved_by_hand(0);

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!f.names().contains(&"forge copy propose".to_string()));
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), moved);
    assert!(!f.progress_file().exists());
}

// The route audit and the programs the route runs.

#[test]
fn a_move_that_changes_only_a_program_a_step_runs_opens_the_audit() {
    let mut f = Fixture::with(DOCS, DOCS, DOCS);
    fs::write(f.checkout.join("src/merged.rs"), "a gate's program").unwrap();
    git(&f.checkout, &["add", "src/merged.rs"]);
    git(
        &f.checkout,
        &["commit", "-q", "-m", "Change the gate's program"],
    );
    f.head = git(&f.checkout, &["rev-parse", "HEAD"]);
    let head = f.head.clone();
    f.answers.clear();
    f.forge_head(&head);
    f.installed_build(&head);
    f.site();
    f.tasks(json!([]));
    let commit = f.move_commit();
    f.move_calls(&commit, "p1");
    let title = route_audit_title(&f.head);
    let description =
        route_audit_description(&["src/merged.rs".to_string()], &f.pin, &f.head, GASCITY);
    f.creates(
        &title,
        &description,
        "route-audit",
        "weforge-pin,route-audit",
    );

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("opened: route-audit"),
        "{}",
        stdout(&output)
    );
}

// The pin of a city whose repository is on GitHub.

/// The arguments after `--repo <repo>` of each `verb` call of the forge program.
fn forge_calls(f: &Fixture, verb: &str) -> Vec<Vec<String>> {
    f.h.calls()
        .iter()
        .filter(|call| call["tool"] == "weforge-forge" && call["argv"][2] == verb)
        .map(|call| {
            call["argv"].as_array().unwrap()[2..]
                .iter()
                .map(|arg| arg.as_str().unwrap().to_string())
                .collect()
        })
        .collect()
}

#[test]
fn the_proposal_names_a_branch_and_the_merge_its_head() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    // The run's date is not the head's, which the commit takes for both its own.
    f.clock = "2027-01-02T03:04:05+0000";
    f.site();
    f.tasks(json!([]));
    let commit = f.move_commit();
    f.move_calls(&commit, "p1");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let branch = f.pin_branch();
    let proposed = &forge_calls(&f, "propose")[0];
    assert!(
        proposed
            .windows(2)
            .any(|pair| pair == ["--branch", &branch]),
        "{proposed:?}"
    );
    for merge in merges(&f) {
        assert!(
            merge.windows(2).any(|pair| pair == ["--head", &commit]),
            "{merge:?}"
        );
    }
    assert_eq!(forge_calls(&f, "state"), [["state", "p1", "--wait"]]);
    let names = f.names();
    let at = |name: &str| names.iter().position(|call| call == name).unwrap();
    assert!(at("forge copy state") < at("forge copy merge"), "{names:?}");
}

#[test]
fn a_pending_check_is_waited_for_and_then_resumed() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.site();
    f.tasks(json!([]));
    let commit = f.move_commit_with_lock();
    let (city, copy) = (f.city.clone(), f.copy());
    let base = f.city_head.clone();
    city_default(&mut f, &base);
    f.checks(&copy, None);
    f.copy_installs("2027-01-02T03:04:05Z");
    f.propose_answers(&commit, r#"{"id": "p1"}"#, 0);
    f.forge_wait(&copy, "p1", &commit, "pending");
    f.merge_answers(&copy, "p1", &commit, &json!({"refused": "ci-pending"}), 3);

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("ci-pending"),
        "{}",
        stderr(&output)
    );
    assert!(f.progress_file().exists());
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), base);

    let before = f.names().len();
    f.answers.clear();
    f.forge_wait(&city, "p1", &commit, "pass");
    let merged = json!({"merged_commit": commit});
    f.merge_answers(&city, "p1", &commit, &merged, 0);
    city_default(&mut f, &commit);
    f.gc(&["import", "install"], "", 0);
    let head = f.head.clone();
    f.forge_head(&head);
    f.tasks(json!([]));

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        f.names()[before..],
        [
            "forge city state",
            "forge city merge",
            "forge city default-branch",
            "gc city import install",
            "gc city import prune",
            "forge checkout default-branch",
            "gc city bd list",
        ]
    );
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), commit);
    assert!(!f.progress_file().exists());
}

#[test]
fn a_merge_that_wrote_another_commit_levels_the_checkout_to_it() {
    for step in ["proposed", "merged"] {
        let mut f = Fixture::with(BASE, DOCS, DOCS);
        let proposed = merged_move(&f);
        // A squash, written on the forge alone.
        let remote = f.root.join("forge");
        git(&f.root, &["clone", "-q", f.city.to_str().unwrap(), "forge"]);
        let tree = git(&remote, &["rev-parse", &format!("{proposed}^{{tree}}")]);
        let squash = git(
            &remote,
            &["commit-tree", &tree, "-p", &f.city_head, "-m", "Squash"],
        );
        git(&remote, &["branch", "squashed", &squash]);
        let merged = if step == "merged" { &squash } else { "" };
        write_progress(&f, step, merged, &proposed);
        let city = f.city.clone();
        if step == "proposed" {
            f.forge_wait(&city, "p1", &proposed, "pass");
            let answer = json!({"merged_commit": squash});
            f.merge_answers(&city, "p1", &proposed, &answer, 0);
        }
        city_default(&mut f, &squash);
        let args = ["--repo", city.to_str().unwrap(), "default-branch"].map(String::from);
        let fetches = json!([city, remote, "squashed"]);
        f.effect("weforge-forge", &args, "fetches", fetches);
        f.gc(&["import", "install"], "", 0);
        f.tasks(json!([]));

        let output = f.run(&[]);

        assert_eq!(output.status.code(), Some(0), "{step}: {}", stderr(&output));
        assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), squash, "{step}");
        assert!(!f.progress_file().exists(), "{step}");
    }
}

/// `packs.lock` as `gc import install` writes it for the head in a run at
/// `fetched`: the entries it moved carry that time, the other keeps its own.
fn lock_fetched(f: &Fixture, fetched: &str) -> String {
    let (source, head) = (f.source(), &f.head);
    let pack = |source: &str| {
        format!(
            "[packs.\"{source}\"]\nversion = \"sha:{head}\"\ncommit = \"{head}\"\n\
             fetched = \"{fetched}\"\n\n"
        )
    };
    format!(
        "schema = 1\n\n{}{}\
         [packs.\"https://github.com/gastownhall/gascity-packs/tree/main/gascity\"]\n\
         version = \"sha:{GASCITY}\"\ncommit = \"{GASCITY}\"\n\
         fetched = \"2026-11-02T21:30:35Z\"\n",
        pack(&source),
        pack(&format!("{source}//methodologies/superpowers"))
    )
}

#[test]
fn a_lost_answer_to_propose_finds_the_same_proposal() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.clock = "2027-01-02T03:04:05+0000";
    f.site();
    // The commit both runs make, though each installs at its own time.
    let commit = f.move_commit_with_lock();
    let (copy, base, head) = (f.copy(), f.city_head.clone(), f.head.clone());

    for (answer, code, ran) in [
        (r#"{"error": "no answer"}"#, 1, "2027-01-02T03:04:05Z"),
        (r#"{"id": "p1"}"#, 0, "2027-01-02T03:14:05Z"),
    ] {
        f.answers.clear();
        f.forge_head(&head);
        f.tasks(json!([]));
        city_default(&mut f, &base);
        f.checks(&copy, None);
        f.copy_installs(ran);
        f.propose_answers(&commit, answer, code);
        if code == 0 {
            let merged = json!({"merged_commit": commit});
            f.forge_merge(&copy, "p1", &commit, &merged, 0);
            f.gc(&["import", "install"], "", 0);
        }

        let output = f.run(&[]);

        assert_eq!(
            output.status.code(),
            Some(code as i32),
            "{}",
            stderr(&output)
        );
    }
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), commit);
    assert!(!f.progress_file().exists());
}

#[test]
fn a_proposal_from_an_older_city_head_is_withdrawn() {
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.site();
    f.tasks(json!([]));
    let commit = f.move_commit();
    let (copy, base) = (f.copy(), f.city_head.clone());
    city_default(&mut f, &base);
    f.checks(&copy, None);
    let exists = r#"{"refused": "proposal-exists", "id": "7"}"#;
    f.propose_answers(&commit, exists, 3);
    f.forge_at(&copy, &["delete", "7"], r#"{"announced": true}"#, 0);
    f.proposes(&commit, "p2");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let names = f.names();
    let from = names
        .iter()
        .position(|call| call == "forge copy propose")
        .unwrap();
    assert_eq!(
        names[from..from + 4],
        [
            "forge copy propose",
            "forge copy delete",
            "forge copy propose",
            "forge copy state",
        ]
    );
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), commit);
    assert!(!f.progress_file().exists());
}

#[test]
fn on_radicle_the_move_is_as_before() {
    // Radicle runs no check, so the wait answers at once, and its merge still
    // asks for the record that no session read the change.
    let mut f = Fixture::with(BASE, DOCS, DOCS);
    f.site();
    f.tasks(json!([]));
    let commit = f.move_commit();
    f.move_calls(&commit, "p1");

    let output = f.run(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim(),
        format!("moved: pin {}..{}", short(&f.commits[BASE]), short(&f.head))
    );
    assert_eq!(forge_calls(&f, "state").len(), 1);
    assert_eq!(forge_calls(&f, "unread").len(), 1);
    assert_eq!(merges(&f).len(), 2);
    assert!(forge_calls(&f, "delete").is_empty());
    assert_eq!(git(&f.city, &["rev-parse", "HEAD"]), commit);
}

/// Every file under `dir`, at any depth, as text.
fn texts(dir: &Path, found: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            texts(&path, found);
        } else {
            found.push(fs::read_to_string(path).unwrap());
        }
    }
}

/// The files of the crate's module `name`: its own, or, where it is a
/// directory, each file in it.
fn module_files(root: &Path, name: &str) -> Vec<String> {
    let file = format!("src/{name}.rs");
    if root.join(&file).is_file() {
        return vec![file];
    }
    fs::read_dir(root.join("src").join(name))
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap().file_name();
            format!("src/{name}/{}", entry.to_str().unwrap())
        })
        .collect()
}

/// The modules of the crate that `source` names, as `crate::x`,
/// `weforge_method::x` or in a braced list of either, outside its tests.
fn modules_named(source: &str) -> BTreeSet<String> {
    let code = source
        .split("#[cfg(test)]\nmod ")
        .next()
        .unwrap()
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let lib = include_str!("../src/lib.rs");
    let named = Regex::new(r"(?:crate|weforge_method)::(\{[^;]*\}|[a-z_]+)").unwrap();
    let word = Regex::new(r"[a-z_]+").unwrap();
    named
        .captures_iter(&code)
        .flat_map(|found| {
            word.find_iter(found.get(1).unwrap().as_str())
                .map(|word| word.as_str().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|name| lib.contains(&format!("pub mod {name};")))
        .collect()
}

/// The list the audit reads is kept true here: a step or gate that runs
/// another program, and a program that comes to use another module, fail this.
#[test]
fn the_route_programs_listed_are_those_the_steps_and_gates_run() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut steps = Vec::new();
    for dir in [
        "formulas",
        "assets",
        "methodologies/superpowers/formulas",
        "methodologies/superpowers/assets",
        "methodologies/superpowers/template-fragments",
    ] {
        texts(&root.join(dir), &mut steps);
    }
    let cargo: toml::Table = include_str!("../Cargo.toml").parse().unwrap();
    let programs: BTreeMap<&str, &str> = cargo["bin"]
        .as_array()
        .unwrap()
        .iter()
        .map(|bin| (bin["name"].as_str().unwrap(), bin["path"].as_str().unwrap()))
        .collect();
    let by_name = Regex::new(r"(gc weforge-method |\bweforge-)([a-z][a-z-]*)").unwrap();
    let launched = Regex::new(r"(?m)^exec (weforge-[a-z-]+)").unwrap();
    let mut expected: BTreeSet<String> = BTreeSet::new();
    for found in steps.iter().flat_map(|text| by_name.captures_iter(text)) {
        // A command need not be named for its program: its launcher says it.
        let launcher = format!("commands/{}/run.sh", &found[2]);
        let command = found[1].starts_with("gc ");
        let program = if command {
            let Ok(script) = fs::read_to_string(root.join(&launcher)) else {
                continue;
            };
            let Some(runs) = launched.captures(&script) else {
                continue;
            };
            runs[1].to_string()
        } else {
            format!("weforge-{}", &found[2])
        };
        // Named where a step reads what it wrote earlier; no step runs it.
        if program == "weforge-derive" {
            continue;
        }
        let Some(path) = programs.get(program.as_str()) else {
            continue;
        };
        expected.insert(path.to_string());
        if command {
            expected.insert(launcher);
        }
    }
    // What each program does, beside its binary: of `weforge-close`, the steps
    // run the build's close alone.
    let own = [
        "src/merged.rs",
        "src/stop.rs",
        "src/close.rs",
        "src/close/build.rs",
    ];
    expected.extend(own.map(String::from));
    expected.extend(module_files(root, "forge"));
    let used: Vec<String> = expected
        .iter()
        .filter(|path| path.ends_with(".rs"))
        .flat_map(|path| modules_named(&fs::read_to_string(root.join(path)).unwrap()))
        .flat_map(|module| module_files(root, &module))
        .collect();
    expected.extend(used);
    // `weforge-clear` is its module and the files that divide it, whose
    // names are no more followed than the module's own.
    for entry in fs::read_dir(root.join("src/clear")).unwrap() {
        let file = entry.unwrap().file_name();
        expected.insert(format!("src/clear/{}", file.to_str().unwrap()));
    }

    let listed: BTreeSet<String> = ROUTE_PROGRAM_PATHS.map(String::from).into();
    assert_eq!(listed, expected);
    for path in &listed {
        assert!(root.join(path).is_file(), "{path} is not a file");
        assert!(on_route(path), "{path} is the route");
    }
}

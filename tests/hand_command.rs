//! `gc weforge-method hand` makes a change's worktree and starts the hand
//! session in it. Each scenario runs through the launcher
//! `commands/hand/run.sh`, which finds the program by name, with the test
//! double standing in for `gc` and `weforge-forge` (answers mode) and real
//! `git` on a temporary repository.

mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

const SLUG: &str = "x";
const OUTER_TMUX: &str = "/tmp/tmux-1000/default,1234,0";

/// Real git in `dir`, with an identity so that commits work anywhere.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=Hand Test", "-c", "user.email=hand@test"])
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
    /// The rig's repository, one commit on `main`, `worktrees` a link.
    repo: PathBuf,
    /// The city, whose `.gc/worktrees` is a link.
    city: PathBuf,
    head: String,
    answers: Map<String, Value>,
    /// The `GC_ALIAS` of the session that runs the command, if it has one.
    caller: Option<&'static str>,
    /// Variables of the command's environment beyond the fixture's own.
    extra: Vec<(&'static str, String)>,
}

impl Fixture {
    fn new() -> Fixture {
        let h = Harness::new();
        h.link("gc");
        h.link("weforge-forge");
        let root = h.root.path().canonicalize().unwrap();
        let repo = root.join("repo");
        fs::create_dir(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        git(&repo, &["commit", "-q", "--allow-empty", "-m", "First"]);
        let head = git(&repo, &["rev-parse", "HEAD"]);
        let store = root.join("store");
        fs::create_dir_all(store.join("repo")).unwrap();
        fs::create_dir_all(store.join("city")).unwrap();
        symlink(store.join("repo"), repo.join("worktrees")).unwrap();
        let city = root.join("city");
        fs::create_dir_all(city.join(".gc")).unwrap();
        symlink(store.join("city"), city.join(".gc/worktrees")).unwrap();
        Fixture {
            h,
            repo,
            city,
            head,
            answers: Map::new(),
            caller: None,
            extra: Vec::new(),
        }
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

    fn rigs(&mut self) {
        let rigs = json!({"rigs": [
            {"name": "hq", "path": self.city.display().to_string(), "hq": true},
            {"name": "rig", "path": self.repo.display().to_string(), "hq": false},
        ]});
        self.gc(&["rig", "list", "--json"], &rigs.to_string(), 0);
    }

    fn sessions(&mut self, sessions: Value) {
        let listing = json!({
            "ok": true,
            "schema_version": "1",
            "sessions": sessions,
            "summary": {},
            "filters": {},
        });
        self.gc(
            &["session", "list", "--json", "--state", "all"],
            &listing.to_string(),
            0,
        );
    }

    fn session_new(&mut self, target: &str, no_attach: bool) {
        let mut args = vec!["session", "new", target, "--alias", SLUG, "--title", SLUG];
        if no_attach {
            args.push("--no-attach");
        }
        self.gc(&args, "", 0);
    }

    fn forge(&mut self, stdout: &str, code: i64) {
        let args = [
            "--repo".to_string(),
            self.repo.display().to_string(),
            "default-branch".to_string(),
        ];
        self.expect("weforge-forge", &args, stdout, code);
    }

    fn forge_head(&mut self) {
        let answer = json!({"branch": "main", "head": self.head}).to_string();
        self.forge(&answer, 0);
    }

    fn session(&self, alias: &str, id: &str, closed: bool) -> Value {
        json!({
            "id": id,
            "alias": alias,
            "template": "weforge-method.hand",
            "state": if closed { "closed" } else { "active" },
            "closed": closed,
            "work_dir": "/elsewhere",
            "title": SLUG,
            "session_name": "s-hand",
        })
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_in(self.h.root.path(), args)
    }

    fn run_in(&self, dir: &Path, args: &[&str]) -> Output {
        let fixture = self.h.root.path().join("fixture.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        let built = Path::new(env!("CARGO_BIN_EXE_weforge-hand"))
            .parent()
            .unwrap();
        // The double's links come first; the built directory holds the real
        // `weforge-forge` and must not shadow them.
        let bin = self.h.bin.display().to_string();
        let rest = std::env::var("PATH").unwrap_or_default();
        env.insert("PATH".into(), format!("{bin}:{}:{rest}", built.display()));
        env.insert("GC_CITY".into(), self.city.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        env.insert("TMUX".into(), OUTER_TMUX.into());
        if let Some(alias) = self.caller {
            env.insert("GC_ALIAS".into(), alias.into());
        }
        for (name, value) in &self.extra {
            env.insert(name.to_string(), value.clone());
        }
        Command::new("sh")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/hand/run.sh"))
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

    /// The change's worktree in `directory`, by the directory's real path,
    /// which is the path the command prints.
    fn worktree(&self, directory: &Path) -> PathBuf {
        fs::canonicalize(directory)
            .unwrap()
            .join(format!("weforge-method.{SLUG}"))
    }

    fn rig_worktree(&self) -> PathBuf {
        self.worktree(&self.repo.join("worktrees"))
    }

    fn worktrees(&self) -> usize {
        git(&self.repo, &["worktree", "list", "--porcelain"])
            .lines()
            .filter(|line| line.starts_with("worktree "))
            .count()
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

#[test]
fn a_rig_with_no_branch_and_no_session_gets_a_worktree_from_the_forges_head() {
    let mut f = Fixture::new();
    f.rigs();
    f.forge_head();
    f.sessions(json!([]));
    f.session_new("rig/weforge-method.hand", true);

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let worktree = f.rig_worktree();
    assert_eq!(
        stdout(&output),
        [
            format!("worktree: {} made", worktree.display()),
            format!("branch: {SLUG} made"),
            "session: rig/weforge-method.x started".to_string(),
            "mail: rig/weforge-method.x".to_string(),
        ]
    );
    assert_eq!(git(&worktree, &["rev-parse", "--abbrev-ref", "HEAD"]), SLUG);
    assert_eq!(git(&f.repo, &["rev-parse", "refs/heads/x"]), f.head);
    // Git's lock says whose the folder is, and a session's files are ignored.
    let listed = git(&f.repo, &["worktree", "list", "--porcelain"]);
    assert!(
        listed.contains("locked piece rig/weforge-method.x"),
        "{listed}"
    );
    let ignored = fs::read_to_string(f.repo.join(".git/info/exclude")).unwrap();
    assert!(ignored.contains("\n/.claude/\n"), "{ignored}");
    let city = f.city.display().to_string();
    let repo = f.repo.display().to_string();
    assert_eq!(
        f.calls(),
        [
            call("gc", &["--city", &city, "rig", "list", "--json"]),
            call("weforge-forge", &["--repo", &repo, "default-branch"]),
            call(
                "gc",
                &[
                    "--city", &city, "session", "list", "--json", "--state", "all"
                ]
            ),
            call(
                "gc",
                &[
                    "--city",
                    &city,
                    "session",
                    "new",
                    "rig/weforge-method.hand",
                    "--alias",
                    SLUG,
                    "--title",
                    SLUG,
                    "--no-attach"
                ]
            ),
        ]
    );
    // The launcher's environment held an outer TMUX; the child must not.
    let logged = f.h.calls();
    assert!(logged[3]["tmux"].is_null(), "{}", logged[3]);
}

#[test]
fn an_existing_branch_is_checked_out_and_the_forge_is_not_asked() {
    let mut f = Fixture::new();
    git(&f.repo, &["branch", SLUG]);
    f.rigs();
    f.sessions(json!([]));
    f.session_new("rig/weforge-method.hand", true);

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output)[..2],
        [
            format!("worktree: {} made", f.rig_worktree().display()),
            format!("branch: {SLUG} existing"),
        ]
    );
    assert_eq!(
        git(&f.rig_worktree(), &["rev-parse", "--abbrev-ref", "HEAD"]),
        SLUG
    );
    assert!(f.calls().iter().all(|(tool, _)| tool != "weforge-forge"));
}

#[test]
fn an_existing_worktree_is_reused() {
    let mut f = Fixture::new();
    let worktree = f.rig_worktree();
    git(
        &f.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            SLUG,
            &worktree.display().to_string(),
        ],
    );
    f.rigs();
    f.sessions(json!([]));
    f.session_new("rig/weforge-method.hand", true);
    let root = f.h.root.path().canonicalize().unwrap();
    let (scratch, settings) = (root.join("scratch"), root.join("workspace.toml"));
    let text = format!("format_version = 1\nscratch = {scratch:?}\n");
    fs::write(&settings, text).unwrap();
    f.extra
        .push(("WEFORGE_WORKSPACE_SETTINGS", settings.display().to_string()));

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let piece = scratch.join(SLUG);
    assert_eq!(
        stdout(&output)[..3],
        [
            format!("worktree: {} reused", worktree.display()),
            format!("branch: {SLUG} existing"),
            format!("scratch: {}", piece.display()),
        ]
    );
    assert!(piece.is_dir());
    assert_eq!(f.worktrees(), 2);
    let listed = git(&f.repo, &["worktree", "list", "--porcelain"]);
    assert!(
        listed.contains("locked piece rig/weforge-method.x"),
        "{listed}"
    );
    assert!(f.calls().iter().all(|(tool, _)| tool != "weforge-forge"));
}

#[test]
fn a_directory_at_the_path_that_is_not_a_worktree_is_refused() {
    let mut f = Fixture::new();
    fs::create_dir(f.rig_worktree()).unwrap();
    fs::write(f.rig_worktree().join("notes.md"), "x").unwrap();
    f.rigs();

    let output = f.run(&["rig", SLUG]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains(&f.rig_worktree().display().to_string()));
    // Only the rig's repository was looked up; no session was touched.
    assert_eq!(f.calls().len(), 1);
    assert_eq!(f.calls()[0].1[2..], ["rig", "list", "--json"]);
    assert_eq!(f.worktrees(), 1);

    // The city form needs no lookup at all.
    let f = Fixture::new();
    let path = f.worktree(&f.city.join(".gc/worktrees"));
    fs::create_dir(&path).unwrap();
    fs::write(path.join("notes.md"), "x").unwrap();
    let repo = f.repo.display().to_string();
    let output = f.run(&["city", SLUG, "--repo", &repo]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(f.calls().is_empty());
}

#[test]
fn a_directory_of_litter_is_taken_as_absent() {
    let mut f = Fixture::new();
    let path = f.rig_worktree();
    fs::create_dir_all(path.join(".gc/tmp")).unwrap();
    fs::write(path.join(".gc/tmp/skill-catalog-x.b64"), "x").unwrap();
    f.rigs();
    f.forge_head();
    f.sessions(json!([]));
    f.session_new("rig/weforge-method.hand", true);

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output)[..2],
        [
            format!("worktree: {} made", path.display()),
            format!("branch: {SLUG} made"),
        ]
    );
    // The litter is gone and the path is a worktree of the repository.
    assert!(!path.join(".gc").exists());
    assert_eq!(git(&path, &["rev-parse", "--abbrev-ref", "HEAD"]), SLUG);
    assert_eq!(f.worktrees(), 2);
}

#[test]
fn a_directory_with_other_files_is_still_refused() {
    let mut f = Fixture::new();
    let path = f.rig_worktree();
    fs::create_dir_all(path.join(".gc/tmp")).unwrap();
    fs::write(path.join(".gc/tmp/skill-catalog-x.b64"), "x").unwrap();
    fs::write(path.join("notes.md"), "x").unwrap();
    f.rigs();

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains(&path.display().to_string()));
    // Nothing was removed and nothing else was asked.
    assert!(path.join(".gc/tmp/skill-catalog-x.b64").is_file());
    assert!(path.join("notes.md").is_file());
    assert_eq!(f.calls().len(), 1);
    assert_eq!(f.worktrees(), 1);
}

#[test]
fn the_worktree_path_printed_is_the_real_one() {
    let mut f = Fixture::new();
    f.rigs();
    f.forge_head();
    f.sessions(json!([]));
    f.session_new("rig/weforge-method.hand", true);
    // The rig's `worktrees` is a link to another directory.
    let link = f.repo.join("worktrees");
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    let real = fs::canonicalize(&link)
        .unwrap()
        .join(format!("weforge-method.{SLUG}"));
    assert_ne!(real, link.join(format!("weforge-method.{SLUG}")));

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let line = stdout(&output).remove(0);
    let printed = PathBuf::from(
        line.strip_prefix("worktree: ")
            .unwrap()
            .strip_suffix(" made")
            .unwrap(),
    );
    assert_eq!(printed, real);
    // No component of it is a link: it is its own canonical path.
    assert_eq!(fs::canonicalize(&printed).unwrap(), printed);
    assert_eq!(git(&printed, &["rev-parse", "--abbrev-ref", "HEAD"]), SLUG);
}

#[test]
fn an_open_session_with_the_alias_is_attached_not_created() {
    let mut f = Fixture::new();
    f.rigs();
    f.forge_head();
    let sessions = json!([
        f.session("rig/weforge-method.y", "wf-wisp-other", false),
        f.session("rig/weforge-method.x", "wf-wisp-gone", true),
        f.session("rig/weforge-method.x", "wf-wisp-open", false),
    ]);
    f.sessions(sessions);
    f.gc(&["session", "attach", "rig/weforge-method.x"], "", 0);

    let output = f.run(&["rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output)[2..],
        [
            "session: rig/weforge-method.x attached".to_string(),
            "mail: rig/weforge-method.x".to_string(),
        ]
    );
    let calls = f.calls();
    let last = calls.last().unwrap();
    assert_eq!(last.1[2..], ["session", "attach", "rig/weforge-method.x"]);
    assert!(
        calls
            .iter()
            .all(|(_, args)| !args.contains(&"new".to_string()))
    );
    let logged = f.h.calls();
    assert!(logged.last().unwrap()["tmux"].is_null());
}

#[test]
fn an_open_session_with_no_attach_prints_its_id() {
    let mut f = Fixture::new();
    f.rigs();
    f.forge_head();
    let sessions = json!([f.session("rig/weforge-method.x", "wf-wisp-open", false)]);
    f.sessions(sessions);

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output)[2..],
        [
            "session: rig/weforge-method.x existing wf-wisp-open".to_string(),
            "mail: rig/weforge-method.x".to_string(),
        ]
    );
    assert!(
        f.calls()
            .iter()
            .all(|(_, args)| !args.contains(&"attach".to_string()))
    );
}

#[test]
fn what_the_command_cannot_start_from_is_refused_before_anything_is_made() {
    let repo = |f: &Fixture| f.repo.display().to_string();
    // Refusals decided from the arguments alone call nothing.
    for (case, args) in [
        ("city without --repo", vec!["city", SLUG]),
        ("a rig with --repo", vec!["rig", SLUG, "--repo", "REPO"]),
        ("a slug with a slash", vec!["rig", "a/b"]),
        ("a slug that is not a branch name", vec!["rig", "..x"]),
    ] {
        let mut f = Fixture::new();
        f.rigs();
        let repo = repo(&f);
        let args: Vec<&str> = args
            .iter()
            .map(|arg| if *arg == "REPO" { repo.as_str() } else { arg })
            .collect();
        let output = f.run(&args);
        assert_eq!(output.status.code(), Some(2), "{case}: {}", stderr(&output));
        assert!(f.calls().is_empty(), "{case}: {:?}", f.calls());
        assert_eq!((f.worktrees(), f.branches()), (1, vec!["main".to_string()]));
    }
    // `git check-ref-format --branch` expands `@{-1}` to the branch last checked
    // out, but only inside a repository that has one.
    let mut f = Fixture::new();
    f.rigs();
    git(&f.repo, &["checkout", "-q", "-b", "other"]);
    git(&f.repo, &["checkout", "-q", "main"]);
    let output = f.run_in(&f.repo, &["rig", "@{-1}"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(f.calls().is_empty(), "{:?}", f.calls());
    assert_eq!(
        (f.worktrees(), f.branches()),
        (1, vec!["main".to_string(), "other".to_string()])
    );
    // An unknown rig is known only from the city's list of rigs.
    let mut f = Fixture::new();
    f.rigs();
    let output = f.run(&["nowhere", SLUG]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("nowhere"));
    assert_eq!(f.calls().len(), 1);
    assert_eq!((f.worktrees(), f.branches()), (1, vec!["main".to_string()]));
    // The city's own entry is not a rig to start a hand in.
    let mut f = Fixture::new();
    f.rigs();
    let output = f.run(&["hq", SLUG]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(f.calls().len(), 1);
}

#[test]
fn a_city_without_a_name_is_refused() {
    let f = Fixture::new();
    let repo = f.repo.display().to_string();
    let output = Command::new("sh")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/hand/run.sh"))
        .args(["city", SLUG, "--repo", &repo])
        .current_dir(f.h.root.path())
        .env_clear()
        .envs(f.h.env())
        .env(
            "PATH",
            format!(
                "{}:{}",
                Path::new(env!("CARGO_BIN_EXE_weforge-hand"))
                    .parent()
                    .unwrap()
                    .display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(f.calls().is_empty());
}

#[test]
fn the_city_form_puts_the_worktree_under_the_citys_worktrees() {
    let mut f = Fixture::new();
    f.forge_head();
    f.sessions(json!([]));
    f.session_new("weforge-method.hand", true);
    let repo = f.repo.display().to_string();

    let output = f.run(&["city", SLUG, "--repo", &repo, "--no-attach"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let worktree = f.worktree(&f.city.join(".gc/worktrees"));
    assert_eq!(
        stdout(&output),
        [
            format!("worktree: {} made", worktree.display()),
            format!("branch: {SLUG} made"),
            "session: weforge-method.x started".to_string(),
            "mail: weforge-method.x".to_string(),
        ]
    );
    assert_eq!(git(&worktree, &["rev-parse", "--abbrev-ref", "HEAD"]), SLUG);
    let calls = f.calls();
    assert!(
        calls
            .iter()
            .all(|(_, args)| !args.contains(&"rig".to_string()))
    );
    assert_eq!(
        calls.last().unwrap().1[2..],
        [
            "session",
            "new",
            "weforge-method.hand",
            "--alias",
            SLUG,
            "--title",
            SLUG,
            "--no-attach"
        ]
    );
}

#[test]
fn a_forge_failure_exits_one_and_makes_no_worktree() {
    for (case, stdout_text, code) in [
        ("the forge fails", r#"{"error": "no rad"}"#, 1),
        (
            "the head is not a full sha",
            r#"{"branch": "main", "head": "abc123"}"#,
            0,
        ),
    ] {
        let mut f = Fixture::new();
        f.rigs();
        f.forge(stdout_text, code);

        let output = f.run(&["rig", SLUG, "--no-attach"]);

        assert_eq!(output.status.code(), Some(1), "{case}: {}", stderr(&output));
        assert!(!stderr(&output).is_empty(), "{case}");
        assert!(!f.rig_worktree().exists(), "{case}");
        assert_eq!((f.worktrees(), f.branches()), (1, vec!["main".to_string()]));
        assert!(
            f.calls()
                .iter()
                .all(|(_, args)| !args.contains(&"session".to_string()))
        );
    }
}

/// A city with a policy table. The same table as `tests/policy.rs`
/// holds, cut to what a hand reads: the four classes with their efforts, the
/// policy and the tiers the kinds take.
const POLICY_TABLE: &str = r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"

[classes.premium]
claude = { id = "claude-fable-5-2", name = "Fable", effort = "high" }
codex = { id = "gpt-6-astra", name = "Astra", effort = "high" }
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }
codex = { id = "gpt-6.1-sol", name = "Sol", effort = "high" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }
codex = { id = "gpt-6.1-terra", name = "Terra", effort = "high" }
[classes.lightweight]
claude = { id = "claude-haiku-5-5", name = "Haiku", effort = "high" }
codex = { id = "gpt-6-luna", name = "Luna", effort = "high" }

[policy]
speed = "standard"
second = "none"

[kinds.design]
tier = "premium"
provider = "claude"
why = "The premium model needs a strong reason, and design is it."

[kinds.implement]
tier = "middleweight"
why = "After a detailed plan, a middleweight model is plenty."
"#;

impl Fixture {
    /// Give the city its capacity table and default provider.
    fn policy_city(&self) {
        self.codex_allows(true);
        fs::write(self.city.join("capacity.toml"), POLICY_TABLE).unwrap();
        fs::write(
            self.city.join("city.toml"),
            "[workspace]\nname = \"test\"\nprovider = \"claude\"\n",
        )
        .unwrap();
    }

    /// Codex's own word on whether its account allows ordinary use. It stands
    /// in for the machine's `codex`, which no test may reach.
    fn codex_allows(&self, allowed: bool) {
        let answer = json!({"id": 2, "result": {
            "ordinaryUsageAllowed": allowed,
            "rateLimits": {"primary": {"usedPercent": 100, "resetsAt": 1_798_322_246}}
        }});
        support::stand_in(
            &self.h.bin.join("codex"),
            &format!(
                "while read -r line; do case \"$line\" in *rateLimits/read*) echo '{answer}' ;; esac; done\n"
            ),
        );
    }

    /// The stores' answer to the beads a rig hand's alias holds, open, in
    /// progress or blocked: these in the rig's, and none in the city's.
    fn beads(&mut self, beads: Value) {
        self.beads_in(true, beads);
        self.beads_in(false, json!([]));
    }

    /// The answer of the rig's store (`in_rig`) or of the city's alone.
    fn beads_in(&mut self, in_rig: bool, mut beads: Value) {
        for bead in beads.as_array_mut().unwrap() {
            if bead["comment_count"].is_null() {
                bead["comment_count"] = json!(0);
            }
        }
        let mut scope = vec!["bd"];
        if in_rig {
            scope.extend(["--rig", "rig"]);
        }
        scope.push("list");
        scope.extend([
            "--assignee",
            "rig/weforge-method.x",
            "--status",
            "open,in_progress,blocked",
            "--json",
            "-n",
            "0",
        ]);
        self.gc(&scope, &beads.to_string(), 0);
    }

    /// The record of the hands' kinds, in the table's directory.
    fn hands(&self) -> Value {
        let text = fs::read_to_string(self.city.join("state/hands.json"))
            .expect("the hand command writes state/hands.json");
        serde_json::from_str(&text).unwrap()
    }
}

#[test]
fn a_new_interactive_hand_attaches_after_the_reconciler_starts_it() {
    let mut f = Fixture::new();
    f.policy_city();
    f.rigs();
    f.sessions(json!([]));
    f.beads(json!([bead("wm-1", &["phase:build"])]));
    f.forge_head();
    let id = "wf-wisp-new";
    f.gc(
        &[
            "session",
            "new",
            "rig/weforge-method.hand",
            "--alias",
            SLUG,
            "--title",
            SLUG,
            "--no-attach",
            "--json",
        ],
        &json!({"session_id": id, "deferred_start": true}).to_string(),
        0,
    );
    let active = f.session("rig/weforge-method.x", id, false);
    let mut pending = active.clone();
    pending["state"] = json!("creating");
    f.sessions(json!([pending]));
    f.sessions(json!([active]));
    f.gc(&["session", "attach", id], "", 0);

    let output = f.run(&["rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let calls = f.calls();
    assert_eq!(calls.last().unwrap().1[2..], ["session", "attach", id]);
    assert_eq!(
        calls
            .iter()
            .filter(|(_, args)| args
                .get(2..4)
                .is_some_and(|tokens| tokens == ["session", "list"]))
            .count(),
        3
    );
}

#[test]
fn a_kind_is_read_from_the_phase_of_the_bead_and_recorded_before_the_session_starts() {
    let mut f = Fixture::new();
    f.policy_city();
    f.rigs();
    f.sessions(json!([]));
    f.beads(json!([{"id": "wm-1", "labels": ["phase:build"]}]));
    f.forge_head();
    f.session_new("rig/weforge-method.hand", true);

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let worktree = f.rig_worktree();
    assert_eq!(
        stdout(&output),
        [
            format!("worktree: {} made", worktree.display()),
            format!("branch: {SLUG} made"),
            "kind: implement middleweight claude-sonnet-5-5@high".to_string(),
            "session: rig/weforge-method.x started".to_string(),
            "mail: rig/weforge-method.x".to_string(),
        ]
    );
    let record = f.hands();
    let entry = &record["rig/weforge-method.x"];
    assert_eq!(entry["kind"], "implement", "{record}");
    assert_eq!(entry["provider"], "claude", "{record}");
    assert!(entry["move"].is_null(), "{record}");
    assert!(entry["at"].is_string(), "{record}");
    // The store is asked after the session list, and before anything is made.
    let tools: Vec<String> = f
        .calls()
        .iter()
        .map(|(_, args)| args[2..].join(" "))
        .collect();
    let position = |needle: &str| {
        tools
            .iter()
            .position(|call| call.starts_with(needle))
            .unwrap_or_else(|| panic!("no call {needle:?} in {tools:?}"))
    };
    assert!(position("session list") < position("bd --rig rig list"));
    assert!(position("bd --rig rig list") < position("session new"));
}

fn bead(id: &str, labels: &[&str]) -> Value {
    json!({"id": id, "labels": labels})
}

/// Whether any call the double logged has these arguments after `--city <city>`.
fn called(f: &Fixture, rest: &[&str]) -> bool {
    f.calls().iter().any(|(_, args)| args[2..] == *rest)
}

fn made_nothing(f: &Fixture) {
    assert!(!f.rig_worktree().exists());
    assert_eq!((f.worktrees(), f.branches()), (1, vec!["main".to_string()]));
    assert!(!called(f, &["session", "new"]));
    assert!(!f.city.join("state/hands.json").exists());
}

/// Run a new session for the bead's labels; the kind line it printed.
fn kind_line(labels: &[&str], extra: &[&str]) -> (Output, Fixture) {
    let mut f = Fixture::new();
    f.policy_city();
    f.rigs();
    f.sessions(json!([]));
    f.beads(json!([bead("wm-1", labels)]));
    f.forge_head();
    f.session_new("rig/weforge-method.hand", true);
    let mut args = vec!["rig", SLUG, "--no-attach"];
    args.extend(extra);
    let output = f.run(&args);
    (output, f)
}

#[test]
fn each_of_the_four_phases_gives_its_kind() {
    for (phase, line) in [
        ("brainstorm", "kind: design premium claude-fable-5-2@high"),
        ("plan", "kind: plan heavyweight claude-opus-5-5@high"),
        (
            "build",
            "kind: implement middleweight claude-sonnet-5-5@high",
        ),
        ("deploy", "kind: deploy middleweight claude-sonnet-5-5@high"),
    ] {
        let (output, f) = kind_line(&[&format!("phase:{phase}")], &[]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{phase}: {}",
            stderr(&output)
        );
        assert!(
            stdout(&output).contains(&line.to_string()),
            "{phase}: {:?}",
            stdout(&output)
        );
        let kind = line.split(' ').nth(1).unwrap();
        assert_eq!(f.hands()["rig/weforge-method.x"]["kind"], kind, "{phase}");
    }
}

#[test]
fn a_blocked_brainstorm_keeps_its_kind_and_its_charge_s_provider() {
    let mut f = Fixture::new();
    f.policy_city();
    let table = POLICY_TABLE.replace(
        "tier = \"premium\"\nprovider = \"claude\"",
        "tier = \"premium\"\nprovider = \"codex\"",
    );
    fs::write(f.city.join("capacity.toml"), table).unwrap();
    f.rigs();
    f.sessions(json!([]));
    f.beads(json!([{
        "id": "wm-1", "status": "blocked", "labels": ["phase:brainstorm"], "comment_count": 1
    }]));
    let comments = json!([{
        "created_at": "2026-11-20T00:00:00Z",
        "text": "Charge for rig/weforge-method.x\nWorks: alone\nCharge: below\nDesign it."
    }]);
    f.gc(
        &["bd", "--rig", "rig", "comments", "wm-1", "--json"],
        &comments.to_string(),
        0,
    );
    f.forge_head();
    f.session_new("rig/weforge-method.hand-codex", true);

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(&"kind: design premium gpt-6-astra@high".to_string()),
        "{:?}",
        stdout(&output)
    );
    let record = f.hands();
    let entry = &record["rig/weforge-method.x"];
    assert_eq!(entry["kind"], "design", "{record}");
    assert_eq!(entry["works"], "alone", "{record}");
}

#[test]
fn a_blocked_bead_and_another_are_two_charges_and_are_refused() {
    let mut f = Fixture::new();
    f.policy_city();
    f.rigs();
    f.sessions(json!([]));
    f.beads(json!([
        {"id": "wm-1", "status": "blocked", "labels": ["phase:brainstorm"]},
        bead("wm-2", &["phase:plan"])
    ]));

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("2 beads"), "{}", stderr(&output));
    made_nothing(&f);
}

#[test]
fn kind_names_the_work_where_the_bead_has_no_phase() {
    let (output, f) = kind_line(&["model-policy"], &["--kind", "review"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(&"kind: review middleweight claude-sonnet-5-5@high".to_string())
    );
    assert_eq!(f.hands()["rig/weforge-method.x"]["kind"], "review");
}

#[test]
fn kind_against_a_bead_with_a_phase_is_refused_and_nothing_is_made() {
    let (output, f) = kind_line(&["phase:build"], &["--kind", "review"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("phase"), "{}", stderr(&output));
    made_nothing(&f);
}

#[test]
fn where_neither_the_bead_nor_kind_tells_nothing_is_made() {
    for beads in [json!([]), json!([bead("wm-1", &["phase:review"])])] {
        let mut f = Fixture::new();
        f.policy_city();
        f.rigs();
        f.sessions(json!([]));
        f.beads(beads);

        let output = f.run(&["rig", SLUG, "--no-attach"]);

        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(stderr(&output).contains("--kind"), "{}", stderr(&output));
        made_nothing(&f);
    }
}

#[test]
fn two_beads_are_refused_naming_how_many() {
    let mut f = Fixture::new();
    f.policy_city();
    f.rigs();
    f.sessions(json!([]));
    f.beads(json!([
        bead("wm-1", &["phase:build"]),
        bead("wm-2", &["phase:plan"])
    ]));

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("2 beads"), "{}", stderr(&output));
    made_nothing(&f);
}

#[test]
fn a_standing_kind_and_an_unknown_kind_are_refused() {
    for kind in ["orchestrate", "upkeep", "nonsense"] {
        let mut f = Fixture::new();
        f.policy_city();
        f.rigs();
        f.sessions(json!([]));
        f.beads(json!([]));

        let output = f.run(&["rig", SLUG, "--no-attach", "--kind", kind]);

        assert_eq!(output.status.code(), Some(2), "{kind}: {}", stderr(&output));
        made_nothing(&f);
    }
}

#[test]
fn design_by_kind_is_taken_from_the_mayor_and_a_person_and_refused_from_another_session() {
    for (caller, code) in [
        (Some("mayor"), 0),
        (None, 0),
        (Some("rig/weforge-method.z"), 2),
    ] {
        let mut f = Fixture::new();
        f.caller = caller;
        f.policy_city();
        f.rigs();
        f.sessions(json!([]));
        f.beads(json!([bead("wm-1", &[])]));
        f.forge_head();
        f.session_new("rig/weforge-method.hand", true);

        let output = f.run(&["rig", SLUG, "--no-attach", "--kind", "design"]);

        assert_eq!(
            output.status.code(),
            Some(code),
            "{caller:?}: {}",
            stderr(&output)
        );
        if code == 2 {
            made_nothing(&f);
        } else {
            assert_eq!(f.hands()["rig/weforge-method.x"]["kind"], "design");
        }
    }
}

#[test]
fn the_mayors_move_is_commented_and_marked_before_the_session_starts() {
    let mut f = Fixture::new();
    f.caller = Some("mayor");
    f.policy_city();
    f.rigs();
    f.sessions(json!([]));
    f.beads(json!([bead("wm-1", &["phase:build"])]));
    f.forge_head();
    f.gc(
        &[
            "bd",
            "--rig",
            "rig",
            "comments",
            "add",
            "wm-1",
            "Policy move: implement one tier up: the plan is subtle",
        ],
        "",
        0,
    );
    f.gc(
        &[
            "bd",
            "--rig",
            "rig",
            "update",
            "wm-1",
            "--set-metadata",
            "weforge.policy.moved=implement:up",
        ],
        "",
        0,
    );
    f.session_new("rig/weforge-method.hand", true);

    let output = f.run(&[
        "rig",
        SLUG,
        "--no-attach",
        "--move",
        "up",
        "--reason",
        "the plan is subtle",
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output)
            .contains(&"kind: implement heavyweight claude-opus-5-5@high moved up".to_string()),
        "{:?}",
        stdout(&output)
    );
    assert_eq!(f.hands()["rig/weforge-method.x"]["move"], "up");
    let calls: Vec<String> = f
        .calls()
        .iter()
        .map(|(_, args)| args[2..].join(" "))
        .collect();
    let at = |needle: &str| {
        calls
            .iter()
            .position(|call| call.starts_with(needle))
            .unwrap()
    };
    assert!(at("bd --rig rig comments add") < at("session new"));
    assert!(at("bd --rig rig update") < at("session new"));
}

#[test]
fn a_move_is_refused_from_another_session_without_a_reason_or_without_a_bead() {
    for (caller, bead_labels, extra) in [
        (
            Some("rig/weforge-method.z"),
            Some("phase:build"),
            vec!["--move", "up", "--reason", "r"],
        ),
        (Some("mayor"), Some("phase:build"), vec!["--move", "up"]),
        (
            Some("mayor"),
            None,
            vec!["--move", "up", "--reason", "r", "--kind", "review"],
        ),
    ] {
        let mut f = Fixture::new();
        f.caller = caller;
        f.policy_city();
        f.rigs();
        f.sessions(json!([]));
        f.beads(match bead_labels {
            Some(label) => json!([bead("wm-1", &[label])]),
            None => json!([]),
        });
        let mut args = vec!["rig", SLUG, "--no-attach"];
        args.extend(&extra);

        let output = f.run(&args);

        assert_eq!(
            output.status.code(),
            Some(2),
            "{extra:?}: {}",
            stderr(&output)
        );
        made_nothing(&f);
        assert!(
            !f.calls()
                .iter()
                .any(|(_, args)| args.contains(&"comments".to_string())),
            "{extra:?}: a comment was written"
        );
    }
}

#[test]
fn a_move_with_no_class_beyond_the_tier_is_refused() {
    let mut f = Fixture::new();
    f.caller = Some("mayor");
    f.policy_city();
    f.rigs();
    f.sessions(json!([]));
    f.beads(json!([bead("wm-1", &["phase:brainstorm"])]));

    let output = f.run(&["rig", SLUG, "--no-attach", "--move", "up", "--reason", "r"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("cannot move up"),
        "{}",
        stderr(&output)
    );
    made_nothing(&f);
}

#[test]
fn an_open_session_refuses_kind_and_move_and_otherwise_attaches() {
    for extra in [
        vec!["--kind", "review"],
        vec!["--move", "up", "--reason", "r"],
    ] {
        let mut f = Fixture::new();
        f.policy_city();
        f.rigs();
        let open = f.session("rig/weforge-method.x", "wf-wisp-open", false);
        f.sessions(json!([open]));
        let mut args = vec!["rig", SLUG, "--no-attach"];
        args.extend(&extra);

        let output = f.run(&args);

        assert_eq!(
            output.status.code(),
            Some(2),
            "{extra:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("open session"),
            "{}",
            stderr(&output)
        );
        made_nothing(&f);
    }
}

#[test]
fn an_open_session_recorded_as_design_while_its_bead_is_at_plan_is_refused_naming_the_close() {
    let mut f = Fixture::new();
    f.policy_city();
    f.rigs();
    let open = f.session("rig/weforge-method.x", "wf-wisp-open", false);
    f.sessions(json!([open]));
    f.beads(json!([bead("wm-1", &["phase:plan"])]));
    fs::create_dir_all(f.city.join("state")).unwrap();
    fs::write(
        f.city.join("state/hands.json"),
        json!({"rig/weforge-method.x": {"kind": "design", "provider": "claude", "move": null, "at": "2026-11-20T00:00:00Z"}}).to_string(),
    )
    .unwrap();

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("gc session close rig/weforge-method.x"),
        "{}",
        stderr(&output)
    );
    assert!(!f.rig_worktree().exists());
}

#[test]
fn the_charge_and_policy_choose_the_provider_for_a_new_hand() {
    for (tie, workspace, works, provider, model) in [
        ("codex", "claude", Some("alone"), "codex", "gpt-6.1-terra"),
        ("", "codex", Some("alone"), "codex", "gpt-6.1-terra"),
        (
            "codex",
            "claude",
            Some("with a person"),
            "claude",
            "claude-sonnet-5-5",
        ),
        ("codex", "claude", None, "claude", "claude-sonnet-5-5"),
    ] {
        let mut f = Fixture::new();
        f.policy_city();
        if !tie.is_empty() {
            let table = POLICY_TABLE.replace(
                "[kinds.implement]\n",
                &format!("[kinds.implement]\nprovider = \"{tie}\"\n"),
            );
            fs::write(f.city.join("capacity.toml"), table).unwrap();
        }
        fs::write(
            f.city.join("city.toml"),
            format!("[workspace]\nname = \"test\"\nprovider = \"{workspace}\"\n"),
        )
        .unwrap();
        f.rigs();
        f.sessions(json!([]));
        f.beads(json!([{
            "id": "wm-1", "labels": ["phase:build"], "comment_count": usize::from(works.is_some())
        }]));
        if let Some(works) = works {
            let comments = json!([{
                "created_at": "2026-11-20T00:00:00Z",
                "text": format!("Charge for rig/weforge-method.x\nWorks: {works}\nCharge: below\nTry it.")
            }]);
            f.gc(
                &["bd", "--rig", "rig", "comments", "wm-1", "--json"],
                &comments.to_string(),
                0,
            );
        }
        f.forge_head();
        let template = if provider == "codex" {
            "rig/weforge-method.hand-codex"
        } else {
            "rig/weforge-method.hand"
        };
        f.session_new(template, true);

        let output = f.run(&["rig", SLUG, "--no-attach"]);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(stdout(&output).contains(&format!("kind: implement middleweight {model}@high")));
        let record = f.hands();
        let entry = &record["rig/weforge-method.x"];
        assert_eq!(entry["provider"], provider);
        assert_eq!(entry["works"], json!(works));
    }
}

#[test]
fn a_codex_hand_is_not_started_while_codex_is_used_up() {
    let mut f = Fixture::new();
    f.policy_city();
    f.codex_allows(false);
    fs::write(
        f.city.join("city.toml"),
        "[workspace]\nname = \"test\"\nprovider = \"codex\"\n",
    )
    .unwrap();
    f.rigs();
    f.sessions(json!([]));
    f.beads(json!([{"id": "wm-1", "labels": ["phase:build"], "comment_count": 1}]));
    let comments = json!([{
        "created_at": "2026-11-20T00:00:00Z",
        "text": "Charge for rig/weforge-method.x\nWorks: alone\nCharge: below\nTry it."
    }]);
    f.gc(
        &["bd", "--rig", "rig", "comments", "wm-1", "--json"],
        &comments.to_string(),
        0,
    );

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("codex is used up until Sat 21:57Z"),
        "{}",
        stderr(&output)
    );
    made_nothing(&f);
}

#[test]
fn a_rig_hand_s_kind_is_read_from_a_phased_bead_in_the_city_s_store() {
    let mut f = Fixture::new();
    f.caller = Some("mayor");
    f.policy_city();
    f.rigs();
    f.sessions(json!([]));
    f.beads_in(true, json!([]));
    f.beads_in(false, json!([bead("wm-1", &["phase:build"])]));
    f.forge_head();
    // The move is written where the bead is: the city's store, no `--rig`.
    f.gc(
        &[
            "bd",
            "comments",
            "add",
            "wm-1",
            "Policy move: implement one tier up: the plan is subtle",
        ],
        "",
        0,
    );
    f.gc(
        &[
            "bd",
            "update",
            "wm-1",
            "--set-metadata",
            "weforge.policy.moved=implement:up",
        ],
        "",
        0,
    );
    f.session_new("rig/weforge-method.hand", true);

    let output = f.run(&[
        "rig",
        SLUG,
        "--no-attach",
        "--move",
        "up",
        "--reason",
        "the plan is subtle",
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output)
            .contains(&"kind: implement heavyweight claude-opus-5-5@high moved up".to_string()),
        "{:?}",
        stdout(&output)
    );
    assert_eq!(f.hands()["rig/weforge-method.x"]["kind"], "implement");
    assert!(called(
        &f,
        &[
            "bd",
            "comments",
            "add",
            "wm-1",
            "Policy move: implement one tier up: the plan is subtle"
        ]
    ));
    assert!(!called(
        &f,
        &[
            "bd",
            "--rig",
            "rig",
            "comments",
            "add",
            "wm-1",
            "Policy move: implement one tier up: the plan is subtle"
        ]
    ));
}

#[test]
fn a_bead_in_each_store_is_two_charges_and_is_refused() {
    let mut f = Fixture::new();
    f.policy_city();
    f.rigs();
    f.sessions(json!([]));
    f.beads_in(true, json!([bead("wm-1", &["phase:build"])]));
    f.beads_in(false, json!([bead("wm-2", &["phase:build"])]));

    let output = f.run(&["rig", SLUG, "--no-attach"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("2 beads are assigned"),
        "{}",
        stderr(&output)
    );
    made_nothing(&f);
}

/// The fixture's repository as a project on `forge`, with the factory's
/// settings for GitHub in a file of the test's own.
fn project_on(f: &mut Fixture, forge: &str) {
    fs::create_dir(f.repo.join(".weforge")).unwrap();
    fs::write(
        f.repo.join(".weforge/config.toml"),
        format!("[forge]\nname = \"{forge}\"\n"),
    )
    .unwrap();
    let settings = f.h.root.path().join("github.toml");
    fs::write(
        &settings,
        "client_id = \"Iv23liSCRATCH\"\ninstallation_id = 880001\nslug = \"a-weforge\"\n\
         bot_login = \"a-weforge[bot]\"\nbot_id = 990001\nowner_id = 770001\n\
         owner_login = \"a\"\nkey_path = \"/k\"\ntoken_file = \"/t\"\n",
    )
    .unwrap();
    f.extra
        .push(("WEFORGE_GITHUB_SETTINGS", settings.display().to_string()));
}

#[test]
fn a_hand_of_a_project_on_github_starts_with_the_factory_s_identity() {
    for (forge, name) in [("github", "a-weforge[bot]"), ("radicle", "")] {
        let mut f = Fixture::new();
        project_on(&mut f, forge);
        f.rigs();
        f.forge_head();
        f.sessions(json!([]));
        f.session_new("rig/weforge-method.hand", true);
        let output = f.run(&["rig", SLUG, "--no-attach"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let configured = Command::new("git")
            .args(["config", "--local", "--get", "user.name"])
            .current_dir(f.rig_worktree())
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&configured.stdout).trim(), name);
    }
}

#[test]
fn a_hand_whose_identity_cannot_be_written_does_not_start() {
    let mut f = Fixture::new();
    project_on(&mut f, "github");
    fs::remove_file(f.h.root.path().join("github.toml")).unwrap();
    f.rigs();
    let output = f.run(&["rig", SLUG, "--no-attach"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stderr(&output).contains("docs/delivery.md"));
    assert_eq!(f.worktrees(), 1);
}

#[test]
fn the_new_hand_waits_for_the_session_after_the_api_accepts_the_request() {
    let mut f = Fixture::new();
    f.rigs();
    f.sessions(json!([]));
    f.beads(json!([]));
    f.forge_head();
    f.codex_allows(false);
    let home = f.h.root.path().join("home");
    fs::create_dir_all(home.join(".claude")).unwrap();
    fs::write(
        home.join(".claude/.credentials.json"),
        r#"{"claudeAiOauth":{"accessToken":"fake"}}"#,
    )
    .unwrap();
    f.extra.push(("HOME", home.display().to_string()));
    f.extra.push(("WEFORGE_NOW", "2026-12-29T20:00:00Z".into()));
    let file = f.city.join(".gc/weforge-models/in-force.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(
        &file,
        "# weforge-models refresh writes this file; city.toml includes it.\n",
    )
    .unwrap();
    fs::write(
        f.city.join("city.toml"),
        r#"include = [".gc/weforge-models/in-force.toml"]"#,
    )
    .unwrap();
    fs::write(
        f.city.join("models.toml"),
        r#"
effort = "high"
[start]
tier = "heavyweight"
on = "claude"
[models.claude]
heavyweight = "claude-opus-test"
[models.codex]
heavyweight = "gpt-test"
[kinds.implement]
tier = "heavyweight"
on = "codex"
why = "Build the approved design."
[kinds.review]
tier = "heavyweight"
on = "claude"
why = "Review as another maker."
"#,
    )
    .unwrap();
    f.h.link("curl");
    let usage = json!({"limits": [{
        "kind":"weekly_all", "group":"weekly", "percent":25, "resets_at":"2027-01-02T00:00:00+00:00"
    }]});
    f.expect(
        "curl",
        &[
            "--disable",
            "--silent",
            "--config",
            "-",
            "--header",
            "anthropic-beta: oauth-2025-04-20",
            "--header",
            "anthropic-version: 2023-06-01",
            "--write-out",
            "\\n%{http_code}",
            "https://api.anthropic.com/api/oauth/usage",
        ]
        .map(str::to_owned),
        &format!("{usage}\n200"),
        0,
    );
    let body = json!({
        "kind":"agent","name":"rig/weforge-method.hand-on-claude","alias":SLUG,"title":SLUG,
        "options":{"model":"claude-opus-test","effort":"high","name":"x · rig"}
    });
    f.expect(
        "curl",
        &[
            "--silent",
            "--show-error",
            "--max-time",
            "30",
            "--write-out",
            "\n%{http_code}",
            "--request",
            "POST",
            "--header",
            "X-GC-Request: true",
            "--header",
            "Content-Type: application/json",
            "--data-raw",
            &body.to_string(),
            "http://127.0.0.1:8372/v0/city/city/sessions",
        ]
        .map(str::to_owned),
        "{\"status\":\"accepted\",\"request_id\":\"req-test\",\"event_cursor\":\"42\"}\n202",
        0,
    );
    f.sessions(json!([]));
    let mut created = f.session("rig/weforge-method.x", "wf-wisp-new", false);
    created["template"] = "rig/weforge-method.hand-on-claude".into();
    created["state"] = "creating".into();
    created.as_object_mut().unwrap().remove("closed");
    f.sessions(json!([created]));

    let output = f.run(&["rig", SLUG, "--kind", "implement", "--no-attach"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output)
            .iter()
            .any(|line| line == "session: rig/weforge-method.x started")
    );
}

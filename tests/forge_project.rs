//! Which forge a project's own file names, exercised through the program with
//! strict rad/git subprocess fixtures.
mod support;

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use support::Harness;
use weforge_method::process::{Output, run};

const BASE: &str = "9cf9a7ebe2728cd36886d3735051ec63fb72330a";

macro_rules! v {
    ($($x:expr),* $(,)?) => { [$(($x).to_string()),*] };
}

struct Project {
    h: Harness,
    repo: PathBuf,
    fixtures: PathBuf,
    answers: BTreeMap<String, Vec<Value>>,
    env: HashMap<String, String>,
}

impl Project {
    fn new() -> Project {
        let h = Harness::new();
        let root = h.root.path().canonicalize().unwrap();
        let repo = root.join("repo");
        fs::create_dir_all(repo.join(".git")).unwrap();
        h.link("rad");
        h.link("git");
        let fixtures = root.join("fixtures.json");
        let mut env = h.env();
        env.insert("STUB_LOG".into(), h.log.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixtures.display().to_string());
        env.insert(
            "WEFORGE_RADICLE_SETTINGS".into(),
            root.join("radicle.toml").display().to_string(),
        );
        Project {
            h,
            repo,
            fixtures,
            answers: BTreeMap::new(),
            env,
        }
    }

    fn file(&self, text: &str) {
        fs::create_dir_all(self.repo.join(".weforge")).unwrap();
        fs::write(self.repo.join(".weforge/config.toml"), text).unwrap();
    }

    fn answer(&mut self, tool: &str, args: &[String], stdout: &str) {
        self.answers
            .entry(serde_json::to_string(&(tool, args)).unwrap())
            .or_default()
            .push(json!({"stdout": stdout}));
    }

    /// The Radicle answers of one `default-branch`.
    fn radicle_answers(&mut self) {
        let identity = json!({
            "payload": {"xyz.radicle.project": {"defaultBranch": "main"}},
            "delegates": [], "threshold": 1,
        });
        self.answer("rad", &v!["inspect", "--identity"], &identity.to_string());
        self.answer(
            "git",
            &v![
                "fetch",
                "--no-tags",
                "rad",
                "refs/heads/main:refs/weforge/default-branch/main"
            ],
            "",
        );
        self.answer(
            "git",
            &v![
                "rev-parse",
                "--verify",
                "refs/weforge/default-branch/main^{commit}"
            ],
            &format!("{BASE}\n"),
        );
    }

    /// Run `default-branch` of `repo` with `args` before the verb.
    fn run_at(&mut self, repo: &Path, args: &[&str]) -> (Output, Value) {
        fs::write(
            &self.fixtures,
            serde_json::to_string(&self.answers).unwrap(),
        )
        .unwrap();
        let mut argv: Vec<OsString> = vec!["--repo".into(), repo.into()];
        argv.extend(args.iter().map(OsString::from));
        argv.push("default-branch".into());
        let env: HashMap<OsString, OsString> =
            self.env.iter().map(|(k, v)| (k.into(), v.into())).collect();
        let all: Vec<i32> = (1..=255).collect();
        let result = run(
            env!("CARGO_BIN_EXE_weforge-forge").as_ref(),
            &argv,
            &self.repo,
            &env,
            &all,
        )
        .expect("the forge ran");
        let payload = serde_json::from_str(&result.stdout)
            .unwrap_or_else(|_| panic!("{:?} {:?}", result.stdout, result.stderr));
        (result, payload)
    }

    fn run(&mut self) -> (Output, Value) {
        let repo = self.repo.clone();
        self.run_at(&repo, &[])
    }

    fn reads_radicle(&mut self) {
        self.radicle_answers();
        let (result, payload) = self.run();
        assert_eq!(result.status, 0, "{}", result.stdout);
        assert_eq!(payload, json!({"branch": "main", "head": BASE}));
    }

    /// The error of a run that calls no program.
    fn error(&mut self) -> String {
        let (result, payload) = self.run();
        assert_eq!(result.status, 1, "{}", result.stdout);
        assert_eq!(self.h.calls(), Vec::<Value>::new());
        payload["error"].as_str().expect("an error").to_string()
    }

    fn config(&self) -> String {
        self.repo.join(".weforge/config.toml").display().to_string()
    }
}

#[test]
fn a_project_without_the_file_is_radicle() {
    Project::new().reads_radicle();
}

#[test]
fn a_file_without_a_forge_name_is_radicle() {
    for text in [
        "[forge]\nseed = \"seed.weforge.build\"\n",
        "[hub]\nseed = \"seed.weforge.build\"\n",
        "",
    ] {
        let mut p = Project::new();
        p.file(text);
        p.reads_radicle();
    }
}

#[test]
fn the_file_naming_radicle_is_radicle() {
    let mut p = Project::new();
    p.file("[forge]\nname = \"radicle\"\n");
    p.reads_radicle();
}

#[test]
fn the_file_naming_github_reaches_the_github_adapter() {
    let mut p = Project::new();
    p.file("[forge]\nname = \"github\"\n");
    p.h.link("gh");
    let root = p.h.root.path().canonicalize().unwrap();
    fs::write(
        root.join("token"),
        "ghs_not-a-real-token\n2026-11-12T01:00:00Z\n",
    )
    .unwrap();
    fs::write(
        root.join("github.toml"),
        format!(
            "client_id = \"Iv23liSCRATCH\"\ninstallation_id = 880001\nslug = \"a-weforge\"\n\
             bot_login = \"a-weforge[bot]\"\nbot_id = 990001\nowner_id = 770001\n\
             owner_login = \"a\"\nkey_path = \"/k\"\ntoken_file = \"{}\"\n",
            root.join("token").display()
        ),
    )
    .unwrap();
    p.env.insert(
        "WEFORGE_GITHUB_SETTINGS".into(),
        root.join("github.toml").display().to_string(),
    );
    p.env
        .insert("WEFORGE_NOW".into(), "2026-11-12T00:00:00Z".into());
    p.answer(
        "git",
        &v!["config", "--get", "remote.origin.url"],
        "git@github.com:a/b.git\n",
    );
    p.answer(
        "gh",
        &v!["api", "-X", "GET", "repos/a/b"],
        "{\"default_branch\": \"main\"}",
    );
    // The fetch's own call is answered by no fixture, which is enough to show
    // that the GitHub adapter was reached.
    let (result, payload) = p.run();
    assert_eq!(result.status, 1, "{}", result.stdout);
    assert!(payload["error"].is_string());
    let calls = p.h.calls();
    assert_eq!(calls[1]["tool"], "gh");
    assert!(calls.iter().all(|call| call["tool"] != "rad"));
}

#[test]
fn a_name_neither_github_nor_radicle_is_an_error() {
    let mut p = Project::new();
    p.file("[forge]\nname = \"gitlab\"\n");
    let error = p.error();
    assert_eq!(
        error,
        format!("{}: the forge is github or radicle, not gitlab", p.config())
    );
}

#[test]
fn a_name_that_is_not_a_string_is_an_error() {
    let mut p = Project::new();
    p.file("[forge]\nname = 3\n");
    let error = p.error();
    assert_eq!(
        error,
        format!("{}: the forge is github or radicle, not 3", p.config())
    );
}

/// `forge = "github"` for `[forge]` must not read as a project that names none.
#[test]
fn a_forge_that_is_not_a_table_is_an_error() {
    for (text, value) in [
        ("forge = \"github\"\n", "\"github\""),
        ("[[forge]]\nname = \"github\"\n", "[{ name = \"github\" }]"),
    ] {
        let mut p = Project::new();
        p.file(text);
        assert_eq!(
            p.error(),
            format!("{}: forge is a table, [forge], not {value}", p.config())
        );
    }
}

#[test]
fn invalid_toml_is_an_error_never_a_default() {
    let mut p = Project::new();
    p.file("[forge\nname = \"radicle\"\n");
    p.radicle_answers();
    let error = p.error();
    assert!(error.starts_with(&format!("{}: ", p.config())), "{error}");
}

#[test]
fn the_file_is_read_at_the_top_of_the_working_tree() {
    let mut p = Project::new();
    p.file("[forge]\nname = \"gitlab\"\n");
    let below = p.repo.join("src/deep");
    fs::create_dir_all(&below).unwrap();
    let (result, payload) = p.run_at(&below, &[]);
    assert_eq!(result.status, 1);
    assert!(payload["error"].as_str().unwrap().ends_with("not gitlab"));

    // A worktree has a `.git` file, and its own `.weforge` file.
    let tree = p.repo.join("tree");
    fs::create_dir_all(tree.join(".weforge")).unwrap();
    fs::create_dir_all(tree.join("src")).unwrap();
    fs::write(tree.join(".git"), "gitdir: /elsewhere\n").unwrap();
    fs::write(
        tree.join(".weforge/config.toml"),
        "[forge]\nname = \"gitea\"\n",
    )
    .unwrap();
    let (result, payload) = p.run_at(&tree.join("src"), &[]);
    assert_eq!(result.status, 1);
    assert!(payload["error"].as_str().unwrap().ends_with("not gitea"));
}

#[test]
fn the_argument_overrides_the_file() {
    for text in ["[forge]\nname = \"github\"\n", "[forge\n"] {
        let mut p = Project::new();
        p.file(text);
        p.radicle_answers();
        let repo = p.repo.clone();
        let (result, payload) = p.run_at(&repo, &["--forge", "radicle"]);
        assert_eq!(result.status, 0, "{}", result.stdout);
        assert_eq!(payload, json!({"branch": "main", "head": BASE}));
    }
}

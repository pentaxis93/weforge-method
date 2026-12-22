//! The forge contract, exercised through strict rad/git subprocess fixtures.
mod support;

use std::collections::{BTreeMap, HashMap};
use std::ffi::{CStr, OsString};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use support::Harness;
use weforge_method::process::{Output, run};

const PATCH: &str = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0";
const HEAD: &str = "a4c3816ef06bb1aa03250bb7a97b8634a417b2de";
const OLD: &str = "815eb8f4e8c099c7568aed070c71a6f234b85e78";
const BASE: &str = "9cf9a7ebe2728cd36886d3735051ec63fb72330a";
const REVISION: &str = "0d3904ce81d970a12daecca702b9eeca6de02a93";
const RID: &str = "rad:z2LuffJQq988nTwt4xePkdaD8kpYE";
const AUTHOR: &str = "did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD";
/// An owner's device, and a node that is neither the factory's nor the owner's.
const OWNER: &str = "did:key:z6MkebQLW31btoWvg9YJgwy1NX5Xj1QkuxaH6skgy1s5tG3r";
const STRANGER: &str = "did:key:z6MksfaLQV6dhoqjBfc5Ug3XDHu3LwB2EkvmRvw2XQW6zRgk";

macro_rules! vv {
    ($($x:expr),* $(,)?) => { vec![$(($x).to_string()),*] };
}

macro_rules! v {
    ($($x:expr),* $(,)?) => { [$(($x).to_string()),*] };
}

/// Shapes captured with rad 1.10.3: inspect --identity and cob show on patch 33dc1b7.
fn identity() -> Value {
    json!({
        "payload": {"xyz.radicle.project": {"defaultBranch": "main",
            "description": "Methodology adapters for agent harnesses", "name": "weforge-method"}},
        "delegates": [AUTHOR], "threshold": 1, "visibility": {"type": "private"},
    })
}

fn revision(revision_id: &str, oid: &str, timestamp: u64) -> Value {
    json!({"id": revision_id, "author": {"id": AUTHOR}, "description": [],
        "base": BASE, "oid": oid, "discussion": {"comments": {}, "timeline": []},
        "reviews": {}, "timestamp": timestamp, "resolves": [], "reactions": []})
}

fn patch_object() -> Value {
    json!({
        "title": "Read the service enabled switch in method.toml", "author": {"id": AUTHOR},
        "state": {"status": "open", "conflicts": []}, "target": "delegates", "labels": [],
        "merges": {}, "revisions": {REVISION: revision(REVISION, HEAD, 1793511322000_u64),
                                    PATCH: revision(PATCH, OLD, 1793510782000_u64)},
        "assignees": [], "timeline": [PATCH, REVISION, "0fea3671b2f4503a8e6786f7364fe8c4aac43cf8"],
        "reviews": {},
    })
}

fn merged_object() -> Value {
    let mut obj = patch_object();
    obj["state"] = json!({"status": "merged", "revision": REVISION, "commit": HEAD});
    obj["merges"] = json!({AUTHOR.strip_prefix("did:key:").unwrap(): {
        "revision": REVISION, "commit": HEAD, "timestamp": 1793511334000_u64}});
    obj
}

fn passwd_home() -> String {
    let mut buffer = vec![0 as libc::c_char; 16384];
    let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
    let mut found: *mut libc::passwd = std::ptr::null_mut();
    let status = unsafe {
        libc::getpwuid_r(
            libc::getuid(),
            &mut entry,
            buffer.as_mut_ptr(),
            buffer.len(),
            &mut found,
        )
    };
    assert!(status == 0 && !found.is_null(), "no passwd entry");
    unsafe { CStr::from_ptr(entry.pw_dir) }
        .to_string_lossy()
        .into_owned()
}

fn key(tool: &str, args: &[String]) -> String {
    serde_json::to_string(&(tool, args)).unwrap()
}

/// Where `--repo` points.
enum Repo {
    Default,
    Omitted,
    At(PathBuf),
}

struct Forge {
    h: Harness,
    repo: PathBuf,
    fixtures: PathBuf,
    answers: BTreeMap<String, Vec<Value>>,
    env: HashMap<String, String>,
    body: PathBuf,
}

impl Forge {
    fn new() -> Forge {
        let h = Harness::new();
        let root = h.root.path().canonicalize().unwrap();
        let repo = root.join("repo with spaces");
        fs::create_dir(&repo).unwrap();
        h.link("rad");
        h.link("git");
        let fixtures = root.join("fixtures.json");
        let mut env = h.env();
        env.insert("STUB_LOG".into(), h.log.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixtures.display().to_string());
        // The owner's settings are a file of the test's own, absent until a test
        // writes it, so that no test reads the account's `radicle.toml`.
        env.insert(
            "WEFORGE_RADICLE_SETTINGS".into(),
            root.join("radicle.toml").display().to_string(),
        );
        let body = root.join("body.txt");
        fs::write(
            &body,
            "First paragraph with\na wrapped line.\n\nSecond $(literal) `paragraph`.\n",
        )
        .unwrap();
        // A city whose owner set the merge line.
        let city = root.join("settings-city");
        fs::create_dir(&city).unwrap();
        fs::write(city.join("weforge.toml"), MERGE_LINE).unwrap();
        env.insert("GC_CITY".into(), city.display().to_string());
        Forge {
            h,
            repo,
            fixtures,
            answers: BTreeMap::new(),
            env,
            body,
        }
    }

    fn root(&self) -> PathBuf {
        self.h.root.path().canonicalize().unwrap()
    }

    fn answer_full(&mut self, tool: &str, args: &[String], stdout: &str, stderr: &str, code: i64) {
        self.answers
            .entry(key(tool, args))
            .or_default()
            .push(json!({"stdout": stdout, "stderr": stderr, "code": code}));
    }

    fn answer(&mut self, tool: &str, args: &[String], stdout: &str) {
        self.answer_full(tool, args, stdout, "", 0);
    }

    /// The owner's settings, as `radicle.toml` holds them.
    fn owners(&self, dids: &[&str]) {
        let list: Vec<String> = dids.iter().map(|did| format!("{did:?}")).collect();
        fs::write(
            self.root().join("radicle.toml"),
            format!("owner_dids = [{}]\n", list.join(", ")),
        )
        .unwrap();
    }

    fn object_answer(&mut self, obj: Option<Value>) {
        self.object_answer_as(obj, AUTHOR);
    }

    /// The patch's object, read by a node whose identity is `factory`.
    fn object_answer_as(&mut self, obj: Option<Value>, factory: &str) {
        self.answer("rad", &v!["self", "--did"], &format!("{factory}\n"));
        self.answer("rad", &v!["inspect", "--rid"], &format!("{RID}\n"));
        self.answer(
            "rad",
            &v![
                "cob",
                "show",
                "--repo",
                RID,
                "--type",
                "xyz.radicle.patch",
                "--object",
                PATCH
            ],
            &obj.unwrap_or_else(patch_object).to_string(),
        );
    }

    fn announce_answer(&mut self, code: i64) {
        self.answer_full(
            "rad",
            &v!["sync", "--announce", "--replicas", "1"],
            "",
            "",
            code,
        );
    }

    fn identity_answer(&mut self) {
        self.answer("rad", &v!["inspect", "--identity"], &identity().to_string());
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

    /// Run the forge; returns the process output and its one JSON line.
    fn run_forge(&mut self, args: &[&str], env: &[(&str, &str)], repo: Repo) -> (Output, Value) {
        fs::write(
            &self.fixtures,
            serde_json::to_string(&self.answers).unwrap(),
        )
        .unwrap();
        let mut argv: Vec<OsString> = Vec::new();
        match &repo {
            Repo::Default => {
                argv.push("--repo".into());
                argv.push(self.repo.clone().into());
            }
            Repo::At(path) => {
                argv.push("--repo".into());
                argv.push(path.clone().into());
            }
            Repo::Omitted => {}
        }
        argv.extend(args.iter().map(OsString::from));
        let mut full: HashMap<OsString, OsString> =
            self.env.iter().map(|(k, v)| (k.into(), v.into())).collect();
        for (k, v) in env {
            full.insert((*k).into(), (*v).into());
        }
        let all: Vec<i32> = (1..=255).collect();
        let result = run(
            env!("CARGO_BIN_EXE_weforge-forge").as_ref(),
            &argv,
            &self.repo,
            &full,
            &all,
        )
        .expect("the forge ran");
        assert_eq!(
            result.stdout.lines().count(),
            1,
            "stdout {:?} stderr {:?}",
            result.stdout,
            result.stderr
        );
        let payload: Value = serde_json::from_str(&result.stdout).expect("a JSON line");
        for call in self.calls() {
            assert_eq!(call["cwd"], self.repo.display().to_string());
        }
        (result, payload)
    }

    fn calls(&self) -> Vec<Value> {
        self.h.calls()
    }

    fn git_calls(&self) -> Vec<Value> {
        self.calls()
            .iter()
            .filter(|c| c["tool"] == "git")
            .map(|c| c["argv"].clone())
            .collect()
    }

    fn pushes(&self) -> Vec<Value> {
        self.git_calls()
            .into_iter()
            .filter(|c| c[0] == "push")
            .collect()
    }

    fn propose_args(&self, extra: &[&str]) -> Vec<String> {
        let mut args = vv![
            "propose",
            "--head",
            HEAD,
            "--base",
            BASE,
            "--title",
            "gascity-pilot: Forge",
            "--body-file",
            self.body.display()
        ];
        args.extend(extra.iter().map(|s| s.to_string()));
        args
    }

    fn whitelist_environment(&mut self, home: Option<&Path>) -> Vec<(String, String)> {
        // A fake Nix profile is the only place either tool can be found.
        let root = self.root();
        let runtime = root.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        self.env.remove("RAD_HOME");
        self.env.remove("HOME");
        let profile = root.join("fake-nix-profile/bin");
        fs::create_dir_all(&profile).unwrap();
        for tool in ["rad", "git"] {
            symlink(self.h.bin.join(tool), profile.join(tool)).unwrap();
        }
        let mut env = vec![
            ("PATH".to_string(), runtime.display().to_string()),
            (
                "WEFORGE_NIX_PROFILE_BINS".to_string(),
                profile.display().to_string(),
            ),
        ];
        if let Some(home) = home {
            env.push(("HOME".to_string(), home.display().to_string()));
        }
        env
    }
}

fn message_options() -> Vec<String> {
    vv![
        "-o",
        "patch.message=gascity-pilot: Forge",
        "-o",
        "patch.message=First paragraph with a wrapped line.",
        "-o",
        "patch.message=Second $(literal) `paragraph`."
    ]
}

/// Run with a list of owned arguments and environment pairs.
fn go(f: &mut Forge, args: &[String], env: &[(String, String)], repo: Repo) -> (Output, Value) {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    f.run_forge(&args, &env, repo)
}

/// The fields `state` answered before `base`, `title` and `description` were
/// added to it.
fn today(payload: &Value) -> Value {
    let mut today = payload.clone();
    let fields = today.as_object_mut().expect("an answer");
    for added in ["base", "title", "description"] {
        assert!(fields.remove(added).is_some(), "no {added}: {payload}");
    }
    today
}

fn run_args(f: &mut Forge, args: &[&str]) -> (Output, Value) {
    f.run_forge(args, &[], Repo::Default)
}

#[test]
fn default_branch_reads_the_repository_identity() {
    let mut f = Forge::new();
    f.identity_answer();
    let (result, payload) = run_args(&mut f, &["default-branch"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"branch": "main", "head": BASE}));
    assert_eq!(
        f.git_calls(),
        vec![
            json!([
                "fetch",
                "--no-tags",
                "rad",
                "refs/heads/main:refs/weforge/default-branch/main"
            ]),
            json!([
                "rev-parse",
                "--verify",
                "refs/weforge/default-branch/main^{commit}"
            ]),
        ]
    );
}

#[test]
fn output_is_one_line_of_spaced_ascii_json() {
    let mut f = Forge::new();
    f.identity_answer();
    let (result, _) = run_args(&mut f, &["default-branch"]);
    assert_eq!(
        result.stdout,
        format!("{{\"branch\": \"main\", \"head\": \"{BASE}\"}}\n")
    );
    let (result, _) = run_args(&mut f, &["--forge", "gîthub", "default-branch"]);
    assert_eq!(
        result.stdout,
        "{\"error\": \"no adapter for forge g\\u00eethub\"}\n"
    );
}

#[test]
fn default_branch_fails_closed_when_canonical_fetch_fails() {
    let mut f = Forge::new();
    f.answer("rad", &v!["inspect", "--identity"], &identity().to_string());
    f.answer_full(
        "git",
        &v![
            "fetch",
            "--no-tags",
            "rad",
            "refs/heads/main:refs/weforge/default-branch/main"
        ],
        "",
        "canonical fetch failed",
        1,
    );
    let (result, payload) = run_args(&mut f, &["default-branch"]);
    assert_eq!(result.status, 1);
    assert!(
        payload["error"]
            .as_str()
            .unwrap()
            .contains("canonical fetch failed")
    );
    assert!(payload.get("head").is_none());
}

#[test]
fn default_branch_fetches_the_commit_without_moving_the_callers_branch() {
    // Real local Git repositories prove the fetch preserves a stale main.
    let mut f = Forge::new();
    let root = f.root();
    let upstream = root.join("upstream");
    fs::create_dir(&upstream).unwrap();
    let local_git = |repo: &Path, args: &[&str]| -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(args)
            .env("HOME", &root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    for (repo, message) in [(&upstream, "canonical"), (&f.repo, "stale local")] {
        local_git(repo, &["init", "-b", "main"]);
        local_git(
            repo,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.com",
                "commit",
                "--allow-empty",
                "-m",
                message,
            ],
        );
    }
    let canonical = local_git(&upstream, &["rev-parse", "HEAD"]);
    let stale = local_git(&f.repo, &["rev-parse", "HEAD"]);
    assert_ne!(stale, canonical);
    local_git(
        &f.repo,
        &["remote", "add", "rad", upstream.to_str().unwrap()],
    );
    let rad_bin = root.join("only-rad");
    fs::create_dir(&rad_bin).unwrap();
    symlink(f.h.bin.join("rad"), rad_bin.join("rad")).unwrap();
    f.answer("rad", &v!["inspect", "--identity"], &identity().to_string());
    let path = format!("{}:{}", rad_bin.display(), std::env::var("PATH").unwrap());
    let home = root.display().to_string();
    let (result, payload) = f.run_forge(
        &["default-branch"],
        &[("HOME", &home), ("PATH", &path)],
        Repo::Default,
    );
    assert_eq!(result.status, 0, "{}", result.stdout);
    assert_eq!(payload, json!({"branch": "main", "head": canonical}));
    assert_eq!(local_git(&f.repo, &["rev-parse", "main"]), stale);
    assert_eq!(
        local_git(&f.repo, &["cat-file", "-t", &canonical]),
        "commit"
    );
}

#[test]
fn default_branch_rejects_a_malformed_canonical_head() {
    let mut f = Forge::new();
    f.answer("rad", &v!["inspect", "--identity"], &identity().to_string());
    f.answer(
        "git",
        &v![
            "fetch",
            "--no-tags",
            "rad",
            "refs/heads/main:refs/weforge/default-branch/main"
        ],
        "",
    );
    f.answer(
        "git",
        &v![
            "rev-parse",
            "--verify",
            "refs/weforge/default-branch/main^{commit}"
        ],
        "not-a-commit\n",
    );
    let (result, payload) = run_args(&mut f, &["default-branch"]);
    assert_eq!(result.status, 1);
    assert!(payload.get("error").is_some());
}

#[test]
fn the_factory_profile_is_searched_first() {
    let mut f = Forge::new();
    f.identity_answer();
    let home = f.root().join("factory home");
    let factory = home.join(".local/state/nix/profiles/weforge-factory/bin");
    fs::create_dir_all(&factory).unwrap();
    for tool in ["rad", "git"] {
        symlink(f.h.bin.join(tool), factory.join(tool)).unwrap();
    }
    // Earlier fallback tools would fail instead of returning the fixture's identity.
    for directory in [".radicle/bin", ".local/bin"] {
        let competing = home.join(directory);
        fs::create_dir_all(&competing).unwrap();
        support::stand_in(&competing.join("rad"), "#!/bin/sh\nexit 73\n");
    }
    let no_tools = f.root().join("no-tools");
    fs::create_dir(&no_tools).unwrap();
    let (home, path) = (home.display().to_string(), no_tools.display().to_string());
    let (result, payload) = f.run_forge(
        &["default-branch"],
        &[("HOME", &home), ("PATH", &path)],
        Repo::Default,
    );
    assert_eq!(
        result.status, 0,
        "the factory profile must precede other fallback directories: {}",
        result.stdout
    );
    assert_eq!(payload, json!({"branch": "main", "head": BASE}));
}

#[test]
fn adapter_finds_tools_in_radicle_and_local_bin() {
    for directory in [".radicle/bin", ".local/bin"] {
        let mut f = Forge::new();
        f.identity_answer();
        let home = f.root().join(directory.replace('/', "-"));
        let fallback = home.join(directory);
        fs::create_dir_all(&fallback).unwrap();
        for tool in ["rad", "git"] {
            symlink(f.h.bin.join(tool), fallback.join(tool)).unwrap();
        }
        f.env.remove("RAD_HOME");
        let no_tools = f.root().join("no-tools");
        fs::create_dir(&no_tools).unwrap();
        let (home, path) = (home.display().to_string(), no_tools.display().to_string());
        let (result, payload) = f.run_forge(
            &["default-branch"],
            &[("HOME", &home), ("PATH", &path)],
            Repo::Default,
        );
        assert_eq!(
            result.status, 0,
            "installed tools were not found in {directory}: {}",
            result.stdout
        );
        assert_eq!(payload, json!({"branch": "main", "head": BASE}));
    }
}

#[test]
fn propose_rejects_a_local_branch_as_its_base() {
    let mut f = Forge::new();
    let mut args = f.propose_args(&[]);
    let at = args.iter().position(|a| a == "--base").unwrap();
    args[at + 1] = "main".into();
    let (result, _) = go(&mut f, &args, &[], Repo::Default);
    assert_eq!(result.status, 1);
    assert_eq!(
        f.calls(),
        Vec::<Value>::new(),
        "a branch must not be resolved from the local checkout"
    );
}

#[test]
fn adapter_restores_passwd_home_and_nix_tools_under_check_whitelist() {
    let mut f = Forge::new();
    f.object_answer(None);
    f.identity_answer();
    f.answer(
        "git",
        &v![
            "push",
            "-o",
            "no-sync",
            "rad",
            format!("{HEAD}:refs/heads/main")
        ],
        "",
    );
    f.object_answer(Some(merged_object()));
    f.announce_answer(0);
    let city = f.root().join("city");
    fs::create_dir(&city).unwrap();
    let mut env = f.whitelist_environment(Some(&city));
    env.push(("GC_CITY_PATH".into(), city.display().to_string()));
    let (result, payload) = go(&mut f, &v!["merge", PATCH], &env, Repo::Default);
    assert_eq!(result.status, 0, "{}", result.stdout);
    let home = passwd_home();
    assert_eq!(payload, json!({"merged_commit": HEAD, "announced": true}));
    let tools: std::collections::BTreeSet<String> = f
        .calls()
        .iter()
        .map(|c| c["tool"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        tools,
        ["git", "rad"].iter().map(|s| s.to_string()).collect()
    );
    assert!(f.calls().iter().all(|c| c["home"] == home.as_str()));
    assert!(
        f.calls()
            .iter()
            .all(|c| c["rad_home"] == format!("{home}/.radicle").as_str())
    );
}

#[test]
fn adapter_restores_home_when_it_is_unset() {
    let mut f = Forge::new();
    f.identity_answer();
    let env = f.whitelist_environment(None);
    let (result, _) = go(&mut f, &v!["default-branch"], &env, Repo::Default);
    assert_eq!(result.status, 0, "{}", result.stdout);
    assert_eq!(f.calls()[0]["home"], passwd_home().as_str());
}

#[test]
fn adapter_preserves_non_city_home() {
    // Replacing an explicit non-city HOME would select the wrong Git config.
    let mut f = Forge::new();
    f.identity_answer();
    let home = f.root().join("explicit home");
    let mut env = f.whitelist_environment(Some(&home));
    env.push((
        "GC_CITY_PATH".into(),
        f.root().join("city").display().to_string(),
    ));
    let (result, _) = go(&mut f, &v!["default-branch"], &env, Repo::Default);
    assert_eq!(result.status, 0, "{}", result.stdout);
    assert_eq!(f.calls()[0]["home"], home.display().to_string());
}

#[test]
fn adapter_defaults_rad_home_to_preserved_home() {
    // Identity lookup must follow the retained HOME, rather than passwd HOME.
    let mut f = Forge::new();
    f.identity_answer();
    let home = f.root().join("explicit home");
    let env = f.whitelist_environment(Some(&home));
    let (result, _) = go(&mut f, &v!["default-branch"], &env, Repo::Default);
    assert_eq!(result.status, 0, "{}", result.stdout);
    assert_eq!(
        f.calls()[0]["rad_home"],
        home.join(".radicle").display().to_string()
    );
}

#[test]
fn adapter_preserves_explicit_rad_home() {
    let mut f = Forge::new();
    f.identity_answer();
    let root = f.root();
    let mut env = f.whitelist_environment(Some(&root));
    let rad_home = root.join("explicit identity").display().to_string();
    env.push(("RAD_HOME".into(), rad_home.clone()));
    let (result, _) = go(&mut f, &v!["default-branch"], &env, Repo::Default);
    assert_eq!(result.status, 0, "{}", result.stdout);
    assert_eq!(f.calls()[0]["rad_home"], rad_home.as_str());
}

#[test]
fn adapter_prefers_tools_already_on_path() {
    let mut f = Forge::new();
    f.identity_answer();
    let missing = f.root().join("nonexistent-profile").display().to_string();
    let (result, payload) = f.run_forge(
        &["default-branch"],
        &[("WEFORGE_NIX_PROFILE_BINS", &missing)],
        Repo::Default,
    );
    assert_eq!(result.status, 0, "{}", result.stdout);
    assert_eq!(payload, json!({"branch": "main", "head": BASE}));
}

#[test]
fn propose_opens_a_patch_and_returns_its_id() {
    let mut f = Forge::new();
    f.answer(
        "git",
        &v!["rev-parse", "--verify", format!("{BASE}^{{commit}}")],
        &format!("{BASE}\n"),
    );
    let push = [
        vv!["push", "-o", "no-sync", "-o", format!("patch.base={BASE}")],
        message_options(),
        vv!["rad", format!("{HEAD}:refs/patches")],
    ]
    .concat();
    f.answer_full(
        "git",
        &push,
        "",
        &format!("\x1b[32m✓\x1b[0m Patch {PATCH} opened\n"),
        0,
    );
    f.answer("rad", &v!["patch", "set", PATCH], "");
    f.announce_answer(0);
    let args = f.propose_args(&[]);
    let (result, payload) = go(&mut f, &args, &[], Repo::Default);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        payload,
        json!({"id": PATCH, "revision": HEAD, "announced": true})
    );
    assert_eq!(f.git_calls().last().unwrap(), &json!(push));
    let calls = f.calls();
    let tail: Vec<&Value> = calls[calls.len() - 2..]
        .iter()
        .map(|c| &c["argv"])
        .collect();
    assert_eq!(
        tail,
        vec![
            &json!(["patch", "set", PATCH]),
            &json!(["sync", "--announce", "--replicas", "1"])
        ]
    );
}

#[test]
fn propose_folds_a_message_to_ascii_before_the_push() {
    // git C-quotes a push option holding a byte above ASCII, and
    // git-remote-rad then reads the option's name as unknown.
    let mut f = Forge::new();
    fs::write(
        &f.body,
        "It\u{2019}s \u{201c}quoted\u{201d}\u{2026} \u{2013} 2 \u{2265} 1\n\nUnknown \u{e9}\u{a0}here.\n",
    )
    .unwrap();
    f.answer(
        "git",
        &v!["rev-parse", "--verify", format!("{BASE}^{{commit}}")],
        &format!("{BASE}\n"),
    );
    let push = [
        vv!["push", "-o", "no-sync", "-o", format!("patch.base={BASE}")],
        vv![
            "-o",
            "patch.message=loop-in-city: the city's record -- done",
            "-o",
            "patch.message=It's 'quoted'... - 2 >= 1",
            "-o",
            "patch.message=Unknown ? here."
        ],
        vv!["rad", format!("{HEAD}:refs/patches")],
    ]
    .concat();
    f.answer_full("git", &push, "", &format!("Patch {PATCH} opened\n"), 0);
    f.answer("rad", &v!["patch", "set", PATCH], "");
    f.announce_answer(0);
    let mut args = f.propose_args(&[]);
    args[6] = "loop-in-city: the city\u{2019}s record \u{2014} done".into();
    let (result, _) = go(&mut f, &args, &[], Repo::Default);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(f.git_calls().last().unwrap(), &json!(push));
}

#[test]
fn propose_folds_every_character_git_would_quote_in_a_push_option() {
    // Besides a byte above ASCII, git C-quotes a push option holding a double
    // quote, a backslash, a control character (tab included) or DEL. A body's
    // line separators are already spaces, so the title carries the rest.
    let mut f = Forge::new();
    fs::write(
        &f.body,
        "A \"section\" at C:\\path\\to\tthere.\n\nBell\u{7} escape\u{1b} delete\u{7f} unit\u{1f} \u{201c}curly\u{201d}.\n",
    )
    .unwrap();
    f.answer(
        "git",
        &v!["rev-parse", "--verify", format!("{BASE}^{{commit}}")],
        &format!("{BASE}\n"),
    );
    let messages = [
        "patch.message=slug: the 'title' / done ? end",
        "patch.message=A 'section' at C:/path/to there.",
        "patch.message=Bell? escape? delete? unit? 'curly'.",
    ];
    let push = [
        vv!["push", "-o", "no-sync", "-o", format!("patch.base={BASE}")],
        messages.iter().flat_map(|m| vv!["-o", m]).collect(),
        vv!["rad", format!("{HEAD}:refs/patches")],
    ]
    .concat();
    f.answer_full("git", &push, "", &format!("Patch {PATCH} opened\n"), 0);
    f.answer("rad", &v!["patch", "set", PATCH], "");
    f.announce_answer(0);
    let mut args = f.propose_args(&[]);
    args[6] = "slug: the \"title\"\t\\ done\u{b}\u{1c}\u{a0}end".into();
    let (result, _) = go(&mut f, &args, &[], Repo::Default);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(f.git_calls().last().unwrap(), &json!(push));

    // Real git hands each option to a remote helper; none arrives quoted,
    // while a raw double quote, last, does.
    let root = f.root();
    let probe = root.join("probe");
    fs::create_dir(&probe).unwrap();
    let helper = probe.join("git-remote-probe");
    support::stand_in(
        &helper,
        "#!/bin/sh\nwhile IFS= read -r line; do\n  case \"$line\" in\n    capabilities) printf 'option\\npush\\n\\n' ;;\n    'option push-option '*) printf '%s\\n' \"$line\" >> \"$PROBE_LOG\"; echo ok ;;\n    option*) echo unsupported ;;\n    list*) echo ;;\n    *) exit 0 ;;\n  esac\ndone\n",
    );
    let log = root.join("probe.log");
    let path = format!("{}:{}", probe.display(), std::env::var("PATH").unwrap());
    let git = |args: &[&str]| {
        Command::new("git")
            .current_dir(&f.repo)
            .args(args)
            .env("HOME", &root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("XDG_CONFIG_HOME", &root)
            .env("PATH", &path)
            .env("PROBE_LOG", &log)
            .output()
            .expect("git runs")
    };
    assert!(git(&["init", "-q"]).status.success());
    let commit = git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.com",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "probe",
    ]);
    assert!(commit.status.success(), "{commit:?}");
    let mut replay: Vec<&str> = vec!["push"];
    for m in &messages {
        replay.extend(["-o", m]);
    }
    replay.extend(["-o", "patch.message=a\"b", "probe::x", "HEAD:refs/heads/x"]);
    let pushed = git(&replay);
    let received: Vec<String> = fs::read_to_string(&log)
        .unwrap_or_else(|error| panic!("the helper logged no option ({error}): {pushed:?}"))
        .lines()
        .map(String::from)
        .collect();
    let mut expected: Vec<String> = messages
        .iter()
        .map(|m| format!("option push-option {m}"))
        .collect();
    expected.push("option push-option \"patch.message=a\\\"b\"".into());
    assert_eq!(received, expected);
}

/// The owner's newer revision on the patch, over the factory's own at `OLD`.
const OWNERS_REVISION: &str = "b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0";

/// The reads an update makes of the factory's own ref: the push namespace, and
/// what the storage holds there for the patch.
fn own_answer(f: &mut Forge, own: Option<&str>) {
    f.env.insert("RAD_HOME".into(), "/rad-home".into());
    f.answer(
        "git",
        &v!["config", "--get", "remote.rad.pushurl"],
        &format!("rad://z2LuffJQq988nTwt4xePkdaD8kpYE/{NID}\n"),
    );
    let args = vv![
        "--git-dir",
        STORAGE,
        "rev-parse",
        "--verify",
        "--quiet",
        format!("refs/namespaces/{NID}/refs/heads/patches/{PATCH}")
    ];
    match own {
        Some(commit) => f.answer("git", &args, &format!("{commit}\n")),
        None => f.answer_full("git", &args, "", "", 1),
    }
}

/// What an update reads and writes. The factory's own revision is at `OLD`,
/// and the storage holds `OLD` on its own ref; where `owner_head` is given the
/// owner's newer revision is the patch's head. `descends` is the answer of
/// `git merge-base --is-ancestor <the patch's head> <HEAD>`, and `git_lease`
/// the lease the push is to carry, if any. Returns the push.
fn update_answers(
    f: &mut Forge,
    owner_head: Option<&str>,
    descends: bool,
    git_lease: Option<&str>,
) -> Vec<String> {
    let mut obj = patch_object();
    obj["revisions"] = json!({PATCH: revision_by(PATCH, AUTHOR, OLD)});
    obj["timeline"] = json!([PATCH]);
    let mut present = OLD;
    if let Some(owner_head) = owner_head {
        f.owners(&[OWNER]);
        obj["revisions"][OWNERS_REVISION] = revision_by(OWNERS_REVISION, OWNER, owner_head);
        obj["timeline"] = json!([PATCH, OWNERS_REVISION]);
        present = owner_head;
    }
    f.object_answer(Some(obj));
    own_answer(f, Some(OLD));
    f.answer_full(
        "git",
        &v!["merge-base", "--is-ancestor", present, HEAD],
        "",
        "",
        if descends { 0 } else { 1 },
    );
    let mut push = vv!["push", "-o", "no-sync"];
    if let Some(lease) = git_lease {
        push.push(format!(
            "--force-with-lease=refs/heads/patches/{PATCH}:{lease}"
        ));
    }
    push.extend(message_options());
    push.extend(v!["rad", format!("{HEAD}:refs/heads/patches/{PATCH}")]);
    f.answer("git", &push, "");
    f.answer(
        "rad",
        &v![
            "patch",
            "edit",
            PATCH,
            "-m",
            "gascity-pilot: Forge",
            "-m",
            "First paragraph with a wrapped line.",
            "-m",
            "Second $(literal) `paragraph`."
        ],
        "",
    );
    f.announce_answer(0);
    push
}

/// The update's one `rad patch edit`, then nothing but the announcement.
fn assert_updated(f: &Forge, result: &Output, payload: &Value, push: &[String]) {
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        payload,
        &json!({"id": PATCH, "revision": HEAD, "announced": true})
    );
    assert_eq!(f.pushes(), vec![json!(push)]);
    let calls = f.calls();
    assert_eq!(
        calls[calls.len() - 2]["argv"],
        json!([
            "patch",
            "edit",
            PATCH,
            "-m",
            "gascity-pilot: Forge",
            "-m",
            "First paragraph with a wrapped line.",
            "-m",
            "Second $(literal) `paragraph`."
        ])
    );
}

/// A refusal `proposal-moved` names the head the patch has, and writes nothing.
fn assert_proposal_moved(f: &Forge, result: &Output, payload: &Value, head: &str) {
    assert_eq!(result.status, 3, "{}", result.stdout);
    assert_eq!(payload, &json!({"refused": "proposal-moved", "head": head}));
    assert_eq!(f.pushes(), Vec::<Value>::new(), "no push was made");
    assert!(
        f.calls()
            .iter()
            .all(|c| c["argv"][0] != "patch" || c["argv"][1] != "edit"),
        "the patch's title and description were not edited"
    );
}

#[test]
fn a_head_that_descends_is_pushed_with_no_lease() {
    let mut f = Forge::new();
    let push = update_answers(&mut f, None, true, None);
    let args = f.propose_args(&["--id", PATCH]);
    let (result, payload) = go(&mut f, &args, &[], Repo::Default);
    assert_updated(&f, &result, &payload, &push);
}

#[test]
fn a_round_on_an_owner_s_revision_is_pushed_under_the_factory_s_own_lease() {
    // The owner rewrote the patch, and the round's head is on top of the
    // owner's revision. No caller's lease is passed: the push replaces the
    // factory's own ref, leased on the commit the storage holds there.
    let mut f = Forge::new();
    let push = update_answers(&mut f, Some(OWNERS_REVISION), true, Some(OLD));
    let args = f.propose_args(&["--id", PATCH]);
    let (result, payload) = go(&mut f, &args, &[], Repo::Default);
    assert_updated(&f, &result, &payload, &push);
}

#[test]
fn a_rewrite_is_pushed_under_the_lease_it_names() {
    let mut f = Forge::new();
    let push = update_answers(&mut f, None, false, Some(OLD));
    let args = f.propose_args(&["--id", PATCH, "--lease", OLD]);
    let (result, payload) = go(&mut f, &args, &[], Repo::Default);
    assert_updated(&f, &result, &payload, &push);
}

#[test]
fn a_rewrite_over_an_owner_s_revision_is_leased_on_the_factory_s_own_ref() {
    // The patch's head is the owner's revision, the factory's own ref still
    // holds `OLD`, and the caller names the present head. The caller's check
    // passes, and the push is leased on the factory's own ref, never on the
    // owner's commit.
    let mut f = Forge::new();
    let push = update_answers(&mut f, Some(OWNERS_REVISION), false, Some(OLD));
    let args = f.propose_args(&["--id", PATCH, "--lease", OWNERS_REVISION]);
    let (result, payload) = go(&mut f, &args, &[], Repo::Default);
    assert_updated(&f, &result, &payload, &push);
}

#[test]
fn a_rewrite_without_a_lease_is_refused_proposal_moved() {
    // The history was rewritten and the caller named no head it last proposed.
    let mut f = Forge::new();
    update_answers(&mut f, None, false, Some(OLD));
    let args = f.propose_args(&["--id", PATCH]);
    let (result, payload) = go(&mut f, &args, &[], Repo::Default);
    assert_proposal_moved(&f, &result, &payload, OLD);
}

#[test]
fn a_lease_on_another_commit_is_refused_before_any_push() {
    // The owner's newer revision is on the patch: the head the factory last
    // proposed is no longer its head, and the owner's revision stays.
    let mut f = Forge::new();
    update_answers(&mut f, Some(OWNERS_REVISION), false, Some(OLD));
    let args = f.propose_args(&["--id", PATCH, "--lease", OLD]);
    let (result, payload) = go(&mut f, &args, &[], Repo::Default);
    assert_proposal_moved(&f, &result, &payload, OWNERS_REVISION);
}

#[test]
fn state_reports_merged_with_the_merged_commit() {
    let mut f = Forge::new();
    let mut obj = merged_object();
    // The head of a merged patch is the commit its merge recorded.
    obj["state"]["commit"] = json!(BASE);
    f.object_answer(Some(obj));
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        today(&payload),
        json!({"status": "merged", "head": BASE, "merged_commit": BASE, "ci": "none"})
    );
}

#[test]
fn state_uses_author_timeline_not_map_order_or_timestamps() {
    let mut f = Forge::new();
    let mut obj = patch_object();
    obj["revisions"][PATCH]["timestamp"] = json!(1999999999999_u64);
    let mut outsider = revision(&"b".repeat(40), BASE, 1999999999999);
    outsider["author"] = json!({"id": "did:key:other"});
    obj["revisions"][&"b".repeat(40)] = outsider;
    obj["revisions"][&"c".repeat(40)] = Value::Null; // Redacted revision.
    let timeline = obj["timeline"].as_array_mut().unwrap();
    timeline.push(json!("b".repeat(40)));
    timeline.push(json!("c".repeat(40)));
    f.object_answer(Some(obj));
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["head"], HEAD);
    assert!(payload["merged_commit"].is_null());
}

#[test]
fn state_rejects_non_string_timeline_entries_at_their_original_positions() {
    for entry in [json!(3), json!({"revision": REVISION})] {
        for position in [0, 1, 3] {
            let mut f = Forge::new();
            let mut obj = patch_object();
            obj["timeline"]
                .as_array_mut()
                .unwrap()
                .insert(position, entry.clone());
            f.object_answer(Some(obj));
            let (result, payload) = run_args(&mut f, &["state", PATCH]);
            assert_eq!(result.status, 1, "entry {entry} at {position}: {payload}");
            assert_eq!(
                payload["error"],
                format!("'timeline' entry {position} is not a string")
            );
        }
    }
}

#[test]
fn state_reports_no_author_revision_for_unknown_timeline_strings() {
    let mut f = Forge::new();
    let mut obj = patch_object();
    obj["timeline"] = json!(["a".repeat(40), "b".repeat(40)]);
    f.object_answer(Some(obj));
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 1);
    assert_eq!(payload["error"], "patch has no revision by its author");
}

#[test]
fn json_output_escapes_del() {
    let mut f = Forge::new();
    let mut obj = patch_object();
    obj["state"]["status"] = json!("bad\u{7f}status");
    f.object_answer(Some(obj));
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 1);
    assert_eq!(payload["error"], "unknown patch status: bad\u{7f}status");
    assert_eq!(
        result.stdout,
        "{\"error\": \"unknown patch status: bad\\u007fstatus\"}\n"
    );
}

#[test]
fn json_output_preserves_other_ascii() {
    let mut f = Forge::new();
    let mut obj = patch_object();
    let status: String = (0..127).map(char::from).collect();
    let error = format!("unknown patch status: {status}");
    obj["state"]["status"] = json!(status);
    f.object_answer(Some(obj));
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 1);
    assert_eq!(payload["error"], error);
    assert_eq!(
        result.stdout,
        format!(
            "{{\"error\": {}}}\n",
            serde_json::to_string(&error).unwrap()
        )
    );
}

#[test]
fn a_missing_repository_is_an_error_not_a_state() {
    // Publish removes its delivery worktree after a confirmed merge, which
    // is why its merge step reads the forge from the rig's repository.
    let mut f = Forge::new();
    let gone = f.root().join("removed-worktree");
    let (result, payload) = f.run_forge(&["state", PATCH], &[], Repo::At(gone));
    assert_eq!(result.status, 1);
    assert!(payload.get("error").is_some());
    assert_eq!(f.calls(), Vec::<Value>::new());
}

#[test]
fn state_reports_archived() {
    let mut f = Forge::new();
    let mut obj = patch_object();
    obj["state"] = json!({"status": "archived"});
    f.object_answer(Some(obj));
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        today(&payload),
        json!({"status": "archived", "head": HEAD, "merged_commit": null, "ci": "none"})
    );
}

/// A patch object captured from a Radicle 1.10.3 trial, in `tests/fixtures/radicle/`.
fn captured(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/radicle")
        .join(name);
    serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap()
}

/// The did:key: value of the factory's node that made the captured patches.
const TRIAL_FACTORY: &str = "did:key:z6Mkh9B3DML7Kc592RkXg1ZhWftXVbvKMkZZL7Jo1JiLvVUV";

/// A revision written by `author`, its commit `oid`.
fn revision_by(id: &str, author: &str, oid: &str) -> Value {
    let mut r = revision(id, oid, 1793511322000);
    r["author"] = json!({"id": author});
    r
}

/// An open patch the factory opened (its first revision), then revised by the
/// owner and by a stranger, in that timeline order.
fn touched_object() -> Value {
    let (first, owners, stranger) = ("a".repeat(40), "b".repeat(40), "c".repeat(40));
    let mut obj = patch_object();
    obj["revisions"] = json!({
        PATCH: revision_by(PATCH, AUTHOR, OLD),
        first.as_str(): revision_by(&first, AUTHOR, BASE),
        owners.as_str(): revision_by(&owners, OWNER, HEAD),
        stranger.as_str(): revision_by(&stranger, STRANGER, REVISION),
    });
    obj["timeline"] = json!([PATCH, first, owners, stranger]);
    obj
}

#[test]
fn a_merged_patch_s_head_is_the_merged_revision_s() {
    // Fact 13: the owner's revision merged, the factory's the patch's own.
    let mut f = Forge::new();
    f.object_answer_as(
        Some(captured("patch-merged-at-an-owner-revision.json")),
        TRIAL_FACTORY,
    );
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    let merged = "f924f2bdc6788ded412fb9e440097f5ae92d2ac6";
    assert_eq!(
        today(&payload),
        json!({"status": "merged", "head": merged, "merged_commit": merged, "ci": "none"})
    );
}

#[test]
fn an_open_patch_s_head_is_the_newest_revision_of_the_factory_or_its_owner() {
    // The owner's revision is newer than the factory's and older than a
    // stranger's: it is the head when the owner is listed, and the factory's
    // newest is where nobody is.
    for (listed, head) in [(vec![OWNER], HEAD), (vec![], BASE)] {
        let mut f = Forge::new();
        f.owners(&listed);
        f.object_answer(Some(touched_object()));
        let (result, payload) = run_args(&mut f, &["state", PATCH]);
        assert_eq!(result.status, 0, "{}", result.stderr);
        assert_eq!(payload["status"], "open");
        assert_eq!(payload["head"], head, "owners {listed:?}");
        assert!(payload["merged_commit"].is_null());
    }
}

#[test]
fn a_stranger_s_revision_is_not_the_head() {
    // The stranger's revision is the newest of the patch and is never the head
    // of one the factory or the owner wrote to.
    let mut f = Forge::new();
    f.owners(&[OWNER]);
    f.object_answer(Some(touched_object()));
    let (_, payload) = run_args(&mut f, &["state", PATCH]);
    assert_ne!(payload["head"], REVISION);
    // Where neither wrote a revision, as on a patch another node opened, the
    // head is the patch author's newest, as it was.
    let mut f = Forge::new();
    f.owners(&[OWNER]);
    let mut obj = touched_object();
    obj["author"] = json!({"id": STRANGER});
    for revision in obj["revisions"].as_object_mut().unwrap().values_mut() {
        revision["author"] = json!({"id": STRANGER});
    }
    f.object_answer(Some(obj));
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["head"], REVISION);
}

#[test]
fn an_unreadable_identity_is_an_error_not_an_unreadable_radicle_toml() {
    // The owner's list is read and the owner's revision is newer than the
    // author's: a node identity that cannot be read must not fall back to the
    // author's older revision, nor say the settings could not be read.
    for identity in ["", "invalid-did"] {
        let mut f = Forge::new();
        f.owners(&[OWNER]);
        f.object_answer_as(Some(touched_object()), identity);
        let (result, payload) = run_args(&mut f, &["state", PATCH]);
        assert_ne!(result.status, 0, "identity {identity:?}: {}", result.stderr);
        assert!(payload.get("head").is_none(), "{payload}");
        assert!(payload.get("error").is_some(), "{payload}");
        assert!(
            !result.stderr.contains("settings could not be read"),
            "{}",
            result.stderr
        );
    }
}

/// The branch of an owner's revision in the storage, and where `--fetch` puts it.
fn fetch_args(author_nid: &str) -> Vec<String> {
    vv![
        "fetch",
        "--no-tags",
        STORAGE,
        format!(
            "+refs/namespaces/{author_nid}/refs/heads/patches/{PATCH}:refs/weforge/proposals/{PATCH}/head"
        )
    ]
}

fn fetch_answers(f: &mut Forge, fetched: Option<&str>, code: i64) {
    f.env.insert("RAD_HOME".into(), "/rad-home".into());
    f.answer(
        "git",
        &v!["config", "--get", "remote.rad.pushurl"],
        &format!("rad://z2LuffJQq988nTwt4xePkdaD8kpYE/{NID}\n"),
    );
    let owner_nid = OWNER.strip_prefix("did:key:").unwrap();
    f.answer_full(
        "git",
        &fetch_args(owner_nid),
        "",
        "fatal: no such ref\n",
        code,
    );
    if let Some(commit) = fetched {
        f.answer(
            "git",
            &v![
                "rev-parse",
                "--verify",
                "--quiet",
                format!("refs/weforge/proposals/{PATCH}/head^{{commit}}")
            ],
            &format!("{commit}\n"),
        );
    }
}

#[test]
fn fetch_brings_the_head_into_the_repository() {
    // The head is the owner's revision, so it is fetched from the owner's
    // namespace of the node's storage, not the node's own.
    let mut f = Forge::new();
    f.owners(&[OWNER]);
    f.object_answer(Some(touched_object()));
    fetch_answers(&mut f, Some(HEAD), 0);
    let (result, payload) = run_args(&mut f, &["state", PATCH, "--fetch"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["head"], HEAD);
    assert_eq!(
        payload["fetched"],
        format!("refs/weforge/proposals/{PATCH}/head")
    );
    let owner_nid = OWNER.strip_prefix("did:key:").unwrap();
    assert!(f.git_calls().contains(&json!(fetch_args(owner_nid))));
    // Without the flag nothing is fetched and the answer has no `fetched`.
    let mut f = Forge::new();
    f.owners(&[OWNER]);
    f.object_answer(Some(touched_object()));
    let (_, payload) = run_args(&mut f, &["state", PATCH]);
    assert!(payload.get("fetched").is_none());
    assert!(f.git_calls().iter().all(|call| call[0] != "fetch"));
}

#[test]
fn a_fetch_that_fails_is_an_error() {
    let mut f = Forge::new();
    f.owners(&[OWNER]);
    f.object_answer(Some(touched_object()));
    fetch_answers(&mut f, None, 128);
    let (result, payload) = run_args(&mut f, &["state", PATCH, "--fetch"]);
    assert_eq!(result.status, 1);
    assert!(payload.get("error").is_some(), "{payload}");
    assert!(payload.get("fetched").is_none());
    let owner_nid = OWNER.strip_prefix("did:key:").unwrap();
    assert!(f.git_calls().contains(&json!(fetch_args(owner_nid))));
}

#[test]
fn a_head_that_the_branch_does_not_hold_and_the_storage_cannot_give_is_an_error() {
    // The branch holds another commit than the head, the repository has no
    // object of the head and the storage cannot give it.
    let mut f = Forge::new();
    f.owners(&[OWNER]);
    f.object_answer(Some(touched_object()));
    fetch_answers(&mut f, Some(OLD), 0);
    f.answer_full(
        "git",
        &v![
            "rev-parse",
            "--verify",
            "--quiet",
            format!("{HEAD}^{{commit}}")
        ],
        "",
        "",
        1,
    );
    f.answer_full(
        "git",
        &v!["fetch", "--no-tags", STORAGE, HEAD],
        "",
        "fatal: not our ref\n",
        128,
    );
    let (result, payload) = run_args(&mut f, &["state", PATCH, "--fetch"]);
    assert_eq!(result.status, 1);
    assert!(payload.get("error").is_some(), "{payload}");
    assert!(payload.get("fetched").is_none());
    assert!(
        f.git_calls().iter().all(|call| call[0] != "update-ref"),
        "no ref is set to a head that was not obtained"
    );
    let owner_nid = OWNER.strip_prefix("did:key:").unwrap();
    assert!(f.git_calls().contains(&json!(fetch_args(owner_nid))));
}

/// A merged patch whose merge recorded the owner's revision at `merged`, the
/// owner's author branch holding another, run against real Git: the storage is
/// a bare repository the test builds. `build` makes the history in a working
/// repository, pushes the branch with the second function (given `"force"` it
/// replaces the branch), and returns the commit the merge recorded and the
/// commit the proof tests.
fn real_merged_fetch(
    build: impl Fn(&dyn Fn(&[&str]) -> String, &dyn Fn(&str)) -> (String, String),
) -> (Forge, Output, Value, String, String) {
    let mut f = Forge::new();
    let root = f.root();
    let git_in = |dir: &Path, args: &[&str]| -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(args)
            .env("HOME", &root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    let owner_nid = OWNER.strip_prefix("did:key:").unwrap();
    let rid = RID.strip_prefix("rad:").unwrap();
    let rad_home = root.join("rad-home");
    let storage = rad_home.join("storage").join(rid);
    fs::create_dir_all(&storage).unwrap();
    git_in(&storage, &["init", "--bare", "-b", "main"]);
    let work = root.join("work");
    fs::create_dir(&work).unwrap();
    git_in(&work, &["init", "-b", "main"]);
    let branch = format!("refs/namespaces/{owner_nid}/refs/heads/patches/{PATCH}");
    let work_git = |args: &[&str]| git_in(&work, args);
    let push = |force: &str| {
        let mut args = vec!["push"];
        if force == "force" {
            args.push("--force");
        }
        let spec = format!("HEAD:{branch}");
        args.push(storage.to_str().unwrap());
        args.push(&spec);
        git_in(&work, &args);
    };
    let (merged, tested) = build(&work_git, &push);
    // The proposal's repository: empty, with the rad remote's push namespace.
    git_in(&f.repo, &["init", "-b", "main"]);
    git_in(
        &f.repo,
        &[
            "config",
            "remote.rad.pushurl",
            &format!("rad://{rid}/{NID}"),
        ],
    );
    let (first, second) = ("a".repeat(40), "b".repeat(40));
    let mut obj = patch_object();
    obj["revisions"] = json!({
        first.as_str(): revision_by(&first, OWNER, &merged),
        second.as_str(): revision_by(&second, OWNER, &"c".repeat(40)),
    });
    obj["timeline"] = json!([first, second]);
    obj["state"] = json!({"status": "merged", "revision": first, "commit": merged});
    f.object_answer_as(Some(obj), TRIAL_FACTORY);
    let rad_bin = root.join("only-rad");
    fs::create_dir(&rad_bin).unwrap();
    symlink(f.h.bin.join("rad"), rad_bin.join("rad")).unwrap();
    let path = format!("{}:{}", rad_bin.display(), std::env::var("PATH").unwrap());
    let (result, payload) = f.run_forge(
        &["state", PATCH, "--fetch"],
        &[
            ("HOME", &root.display().to_string()),
            ("PATH", &path),
            ("RAD_HOME", &rad_home.display().to_string()),
        ],
        Repo::Default,
    );
    (f, result, payload, merged, tested)
}

fn proposal_head_ref() -> String {
    format!("refs/weforge/proposals/{PATCH}/head")
}

fn repo_git(f: &Forge, args: &[&str]) -> std::process::Output {
    Command::new("git")
        .arg("-C")
        .arg(&f.repo)
        .args(args)
        .env("HOME", f.root())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git runs")
}

#[test]
fn a_merged_revision_older_than_the_branch_tip_is_fetched() {
    // A merged at revision A, the owner's branch since advanced to B, which
    // descends from A: the fetch names A, and the proof's tested commit, in
    // A's history, is held by it.
    let (f, result, payload, merged, tested) = real_merged_fetch(|git, push| {
        git(&["commit", "--allow-empty", "-m", "tested"]);
        let tested = git(&["rev-parse", "HEAD"]);
        git(&["commit", "--allow-empty", "-m", "A"]);
        let merged = git(&["rev-parse", "HEAD"]);
        git(&["commit", "--allow-empty", "-m", "B"]);
        push("");
        (merged, tested)
    });
    assert_eq!(result.status, 0, "{}", payload);
    assert_eq!(payload["head"], merged);
    assert_eq!(payload["fetched"], proposal_head_ref());
    let named = repo_git(&f, &["rev-parse", &proposal_head_ref()]);
    assert_eq!(String::from_utf8_lossy(&named.stdout).trim(), merged);
    let holds = repo_git(
        &f,
        &["merge-base", "--is-ancestor", &tested, &proposal_head_ref()],
    );
    assert!(
        holds.status.success(),
        "the merged head holds the tested commit"
    );
}

#[test]
fn a_merged_revision_the_branch_has_rewritten_away_is_fetched_from_the_storage() {
    // A merged at revision A, then the owner's branch replaced A with B, which
    // does not hold it: A is no longer reachable from the branch, and is
    // fetched from the storage by its ID.
    let (f, result, payload, merged, tested) = real_merged_fetch(|git, push| {
        git(&["commit", "--allow-empty", "-m", "tested"]);
        let tested = git(&["rev-parse", "HEAD"]);
        git(&["commit", "--allow-empty", "-m", "A"]);
        let merged = git(&["rev-parse", "HEAD"]);
        push("");
        git(&["reset", "--hard", &tested]);
        git(&["commit", "--allow-empty", "-m", "B"]);
        push("force");
        (merged, tested)
    });
    assert_eq!(result.status, 0, "{}", payload);
    assert_eq!(payload["head"], merged);
    assert_eq!(payload["fetched"], proposal_head_ref());
    let named = repo_git(&f, &["rev-parse", &proposal_head_ref()]);
    assert_eq!(String::from_utf8_lossy(&named.stdout).trim(), merged);
    let holds = repo_git(
        &f,
        &["merge-base", "--is-ancestor", &tested, &proposal_head_ref()],
    );
    assert!(
        holds.status.success(),
        "the merged head holds the tested commit"
    );
}

#[test]
fn a_merged_revision_the_storage_does_not_hold_is_an_error() {
    // The merge recorded a commit the storage never had: the branch's tip is
    // no fetch of it, and no ref names it.
    let (f, result, payload, merged, _) = real_merged_fetch(|git, push| {
        git(&["commit", "--allow-empty", "-m", "B"]);
        push("");
        ("d".repeat(40), git(&["rev-parse", "HEAD"]))
    });
    assert_eq!(result.status, 1, "{}", payload);
    assert!(payload.get("error").is_some(), "{payload}");
    assert!(payload.get("fetched").is_none());
    let named = repo_git(&f, &["rev-parse", &proposal_head_ref()]);
    assert_ne!(String::from_utf8_lossy(&named.stdout).trim(), merged);
}

#[test]
fn a_squash_or_rebase_recorded_by_a_revision_reads_merged_at_it() {
    // Fact 14: a squash pushed to the default branch as a revision, before or
    // after the push to the default branch, reads merged at that revision.
    for (name, commit) in [
        (
            "patch-squash-revision-pushed-after-main.json",
            "b02642a4926d24f01676cb9cf912a3fc5a4ec530",
        ),
        (
            "patch-squash-revision-pushed-before-main.json",
            "bba41afa7e29c77cf9a831761d2aa1f4bbbed8c4",
        ),
    ] {
        let mut f = Forge::new();
        f.object_answer_as(Some(captured(name)), TRIAL_FACTORY);
        let (result, payload) = run_args(&mut f, &["state", PATCH]);
        assert_eq!(result.status, 0, "{name}: {}", result.stderr);
        assert_eq!(
            today(&payload),
            json!({"status": "merged", "head": commit, "merged_commit": commit, "ci": "none"}),
            "{name}"
        );
    }
}

#[test]
fn an_unreadable_radicle_toml_takes_today_s_rule() {
    // The owner's revision is the head when the list is read; where the file is
    // not a settings file, `state` gives the author's newest, says why once on
    // standard error, and does not fail.
    let mut f = Forge::new();
    fs::write(f.root().join("radicle.toml"), "owner_dids = [\n").unwrap();
    f.object_answer(Some(touched_object()));
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["head"], BASE);
    assert_eq!(
        result.stderr.matches("radicle.toml").count(),
        1,
        "{}",
        result.stderr
    );
    assert_eq!(result.stderr.lines().count(), 1, "{}", result.stderr);
    // A merged patch's head needs no list.
    let mut f = Forge::new();
    fs::write(f.root().join("radicle.toml"), "owner_dids = [\n").unwrap();
    f.object_answer_as(
        Some(captured("patch-merged-at-an-owner-revision.json")),
        TRIAL_FACTORY,
    );
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["head"], "f924f2bdc6788ded412fb9e440097f5ae92d2ac6");
}

fn main_push() -> Vec<String> {
    vv![
        "push",
        "-o",
        "no-sync",
        "rad",
        format!("{HEAD}:refs/heads/main")
    ]
}

#[test]
fn merge_fast_forwards_the_base_without_force() {
    let mut f = Forge::new();
    f.object_answer(None);
    f.identity_answer();
    let push = main_push();
    f.answer("git", &push, "");
    f.object_answer(Some(merged_object()));
    f.announce_answer(0);
    let (result, payload) = run_args(&mut f, &["merge", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"merged_commit": HEAD, "announced": true}));
    assert_eq!(
        f.calls().last().unwrap()["argv"],
        json!(["sync", "--announce", "--replicas", "1"])
    );
    assert_eq!(f.git_calls().last().unwrap(), &json!(push));
    assert_eq!(f.pushes().len(), 1);
    assert!(
        !push
            .iter()
            .any(|arg| arg.starts_with('+') || arg.starts_with("--force"))
    );
}

#[test]
fn merge_refuses_when_the_target_moved() {
    let mut f = Forge::new();
    f.object_answer(None);
    f.identity_answer();
    f.answer_full(
        "git",
        &main_push(),
        "",
        " ! [rejected] head -> main (non-fast-forward)\n",
        1,
    );
    let (result, payload) = run_args(&mut f, &["merge", PATCH]);
    assert_eq!(result.status, 3, "{}", result.stderr);
    assert_eq!(payload, json!({"refused": "target-moved"}));
    assert_eq!(
        f.pushes().len(),
        1,
        "a refusal must never trigger another push"
    );
}

#[test]
fn merge_fetch_first_refusal_does_not_retry() {
    let mut f = Forge::new();
    f.object_answer(None);
    f.identity_answer();
    f.answer_full(
        "git",
        &main_push(),
        "",
        " ! [rejected] head -> main (fetch first)\n",
        1,
    );
    let (result, payload) = run_args(&mut f, &["merge", PATCH]);
    assert_eq!(result.status, 3, "{}", result.stderr);
    assert_eq!(payload, json!({"refused": "target-moved"}));
    assert_eq!(f.pushes().len(), 1);
}

#[test]
fn merge_authentication_error_is_not_target_moved() {
    let mut f = Forge::new();
    f.object_answer(None);
    f.identity_answer();
    f.answer_full("git", &main_push(), "", "fatal: authentication failed\n", 1);
    let (result, payload) = run_args(&mut f, &["merge", PATCH]);
    assert_eq!(result.status, 1);
    assert!(
        payload["error"]
            .as_str()
            .unwrap()
            .contains("authentication failed")
    );
    assert_eq!(f.pushes().len(), 1);
}

/// Each operation reaches one push through its normal prerequisites.
fn push_case(f: &mut Forge, operation: &str) -> (Vec<String>, Vec<String>) {
    f.answers = BTreeMap::new();
    let _ = fs::remove_file(&f.h.log);
    match operation {
        "merge" => {
            f.object_answer(None);
            f.identity_answer();
            (vv!["merge", PATCH], main_push())
        }
        "open" => {
            f.answer(
                "git",
                &v!["rev-parse", "--verify", format!("{BASE}^{{commit}}")],
                &format!("{BASE}\n"),
            );
            let push = [
                vv!["push", "-o", "no-sync", "-o", format!("patch.base={BASE}")],
                message_options(),
                vv!["rad", format!("{HEAD}:refs/patches")],
            ]
            .concat();
            (f.propose_args(&[]), push)
        }
        "update" => {
            f.object_answer(None);
            own_answer(f, Some(HEAD));
            f.answer("git", &v!["merge-base", "--is-ancestor", HEAD, HEAD], "");
            let push = [
                vv!["push", "-o", "no-sync"],
                message_options(),
                vv!["rad", format!("{HEAD}:refs/heads/patches/{PATCH}")],
            ]
            .concat();
            (f.propose_args(&["--id", PATCH]), push)
        }
        "delete" => {
            f.answer("rad", &v!["patch", "delete", PATCH], "");
            (
                vv!["delete", PATCH],
                vv![
                    "push",
                    "-o",
                    "no-sync",
                    "rad",
                    format!(":refs/heads/patches/{PATCH}")
                ],
            )
        }
        "replace" => {
            lease_answers(f, Some(OLD));
            (
                vv!["push-ref", "refs/dolt/data", "--lease", OLD],
                replace_push(),
            )
        }
        _ => (
            vv!["push-ref", "refs/dolt/data"],
            vv![
                "push",
                "-o",
                "no-sync",
                "rad",
                "refs/dolt/data:refs/dolt/data"
            ],
        ),
    }
}

const OPERATIONS: [&str; 6] = ["merge", "open", "update", "delete", "push-ref", "replace"];

/// The node the `rad` remote pushes as, and its storage under `RAD_HOME`.
const NID: &str = "z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD";
const STORAGE: &str = "/rad-home/storage/z2LuffJQq988nTwt4xePkdaD8kpYE";

fn stored_args() -> Vec<String> {
    vv![
        "--git-dir",
        STORAGE,
        "rev-parse",
        "--verify",
        "--quiet",
        format!("refs/namespaces/{NID}/refs/dolt/data")
    ]
}

fn replace_push() -> Vec<String> {
    vv![
        "push",
        "-o",
        "no-sync",
        "rad",
        "+refs/dolt/data:refs/dolt/data"
    ]
}

/// Answer one read of the ref Radicle's storage holds; `None` is an absent ref.
fn stored_answer(f: &mut Forge, commit: Option<&str>) {
    match commit {
        Some(commit) => f.answer("git", &stored_args(), &format!("{commit}\n")),
        None => f.answer_full("git", &stored_args(), "", "", 1),
    }
}

/// The reads a lease makes before its push: the push namespace, what the
/// storage holds, and the local commit to push.
fn lease_answers(f: &mut Forge, stored: Option<&str>) {
    f.env.insert("RAD_HOME".into(), "/rad-home".into());
    f.answer(
        "git",
        &v!["config", "--get", "remote.rad.pushurl"],
        &format!("rad://z2LuffJQq988nTwt4xePkdaD8kpYE/{NID}\n"),
    );
    stored_answer(f, stored);
    f.answer(
        "git",
        &v!["rev-parse", "--verify", "refs/dolt/data^{commit}"],
        &format!("{HEAD}\n"),
    );
}

#[test]
fn explicit_push_rejections_are_refusals_without_retry() {
    // Losing the shared classification must fail for every writing verb.
    for operation in OPERATIONS {
        for (status, detail) in [
            ("remote rejected", "pre-receive hook declined"),
            ("rejected", "stale info"),
        ] {
            let mut f = Forge::new();
            let (args, push) = push_case(&mut f, operation);
            f.answer_full(
                "git",
                &push,
                "",
                &format!(" ! [{status}] head -> main ({detail})\n"),
                1,
            );
            let (result, payload) = go(&mut f, &args, &[], Repo::Default);
            assert_eq!(f.pushes(), vec![json!(push)], "{operation} {status}");
            assert_eq!(
                f.calls().last().unwrap()["argv"],
                json!(push),
                "a refusal must stop before later writes or readback"
            );
            assert_eq!(result.status, 3, "{}", result.stdout);
            assert_eq!(payload, json!({"refused": "rejected"}));
        }
    }
}

#[test]
fn moved_ref_rejections_are_refusals_for_all_push_verbs() {
    for operation in OPERATIONS {
        let mut f = Forge::new();
        let (args, push) = push_case(&mut f, operation);
        f.answer_full(
            "git",
            &push,
            " ! [rejected] head -> main (non-fast-forward)\n",
            "",
            1,
        );
        let (result, payload) = go(&mut f, &args, &[], Repo::Default);
        assert_eq!(f.pushes(), vec![json!(push)], "{operation}");
        assert_eq!(result.status, 3, "{}", result.stdout);
        assert_eq!(payload, json!({"refused": "target-moved"}));
    }
}

#[test]
fn push_execution_failures_remain_errors_without_retry() {
    for operation in OPERATIONS {
        for message in [
            "fatal: authentication failed",
            "fatal: unable to access remote: connection refused",
        ] {
            let mut f = Forge::new();
            let (args, push) = push_case(&mut f, operation);
            f.answer_full("git", &push, "", &format!("{message}\n"), 1);
            let (result, payload) = go(&mut f, &args, &[], Repo::Default);
            assert_eq!(f.pushes(), vec![json!(push)], "{operation} {message}");
            assert_eq!(result.status, 1, "{}", result.stdout);
            assert!(payload["error"].as_str().unwrap().contains(message));
            assert!(payload.get("refused").is_none());
        }
    }
}

#[test]
fn merge_reads_back_before_reporting_success() {
    let mut f = Forge::new();
    f.object_answer(None);
    f.identity_answer();
    f.answer("git", &main_push(), "");
    f.object_answer(None);
    let (result, payload) = run_args(&mut f, &["merge", PATCH]);
    assert_eq!(result.status, 1);
    assert!(payload["error"].as_str().unwrap().contains("merge"));
    assert_eq!(f.pushes().len(), 1);
}

#[test]
fn already_merged_patch_returns_record_without_pushing() {
    let mut f = Forge::new();
    f.object_answer(Some(merged_object()));
    let (result, payload) = run_args(&mut f, &["merge", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"merged_commit": HEAD}));
    assert_eq!(f.git_calls(), Vec::<Value>::new());
}

#[test]
fn delete_removes_patch_and_its_head_ref() {
    let mut f = Forge::new();
    f.answer("rad", &v!["patch", "delete", PATCH], "");
    f.answer(
        "git",
        &v![
            "push",
            "-o",
            "no-sync",
            "rad",
            format!(":refs/heads/patches/{PATCH}")
        ],
        "",
    );
    f.announce_answer(0);
    let (result, payload) = run_args(&mut f, &["delete", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"announced": true}));
    let tools: Vec<Value> = f.calls().iter().map(|c| c["tool"].clone()).collect();
    assert_eq!(tools, vec![json!("rad"), json!("git"), json!("rad")]);
}

#[test]
fn push_ref_pushes_exactly_that_ref() {
    let mut f = Forge::new();
    let push = v![
        "push",
        "-o",
        "no-sync",
        "rad",
        "refs/dolt/data:refs/dolt/data"
    ];
    f.answer("git", &push, "");
    f.announce_answer(0);
    let (result, payload) = run_args(&mut f, &["push-ref", "refs/dolt/data"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"announced": true}));
    assert_eq!(f.git_calls(), vec![json!(push)]);
}

#[test]
fn a_failed_announcement_leaves_the_write_standing() {
    // The seeds may be unreachable; the push already happened and stands.
    let mut f = Forge::new();
    f.answer(
        "git",
        &v![
            "push",
            "-o",
            "no-sync",
            "rad",
            "refs/dolt/data:refs/dolt/data"
        ],
        "",
    );
    f.announce_answer(1);
    let (result, payload) = run_args(&mut f, &["push-ref", "refs/dolt/data"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"announced": false}));
    f.object_answer(None);
    f.identity_answer();
    f.answer("git", &main_push(), "");
    f.object_answer(Some(merged_object()));
    let (result, payload) = run_args(&mut f, &["merge", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"merged_commit": HEAD, "announced": false}));
    assert_eq!(f.pushes().len(), 2);
}

#[test]
fn push_ref_rejects_refspecs_and_options() {
    for r in [
        "+refs/heads/main",
        "refs/a:refs/b",
        "--all",
        "refs/heads/a..b",
    ] {
        let mut f = Forge::new();
        let (result, _) = run_args(&mut f, &["push-ref", "--", r]);
        assert_eq!(result.status, 1, "{r}");
        assert_eq!(f.calls(), Vec::<Value>::new(), "{r}");
    }
}

#[test]
fn push_ref_with_a_lease_replaces_what_the_storage_still_holds() {
    let mut f = Forge::new();
    lease_answers(&mut f, Some(OLD));
    f.answer("git", &replace_push(), "");
    stored_answer(&mut f, Some(HEAD));
    f.announce_answer(0);
    let (result, payload) = run_args(&mut f, &["push-ref", "refs/dolt/data", "--lease", OLD]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"announced": true, "replaced": OLD}));
    assert_eq!(f.pushes(), vec![json!(replace_push())]);
}

#[test]
fn a_stale_lease_is_refused_without_a_push() {
    // Someone else wrote the ref: the bridge must not overwrite it.
    let mut f = Forge::new();
    lease_answers(&mut f, Some(BASE));
    let (result, payload) = run_args(&mut f, &["push-ref", "refs/dolt/data", "--lease", OLD]);
    assert_eq!(result.status, 3, "{}", result.stdout);
    assert_eq!(payload, json!({"refused": "stale-lease", "held": BASE}));
    assert_eq!(f.pushes(), Vec::<Value>::new());
}

#[test]
fn a_lease_on_an_absent_ref_is_stale() {
    let mut f = Forge::new();
    lease_answers(&mut f, None);
    let (result, payload) = run_args(&mut f, &["push-ref", "refs/dolt/data", "--lease", OLD]);
    assert_eq!(result.status, 3, "{}", result.stdout);
    assert_eq!(payload, json!({"refused": "stale-lease", "held": null}));
    assert_eq!(f.pushes(), Vec::<Value>::new());
}

#[test]
fn an_unconfirmed_replace_is_an_error() {
    let mut f = Forge::new();
    lease_answers(&mut f, Some(OLD));
    f.answer("git", &replace_push(), "");
    stored_answer(&mut f, Some(OLD));
    let (result, payload) = run_args(&mut f, &["push-ref", "refs/dolt/data", "--lease", OLD]);
    assert_eq!(result.status, 1, "{}", result.stdout);
    assert!(payload["error"].as_str().unwrap().contains("confirm"));
    assert_eq!(f.pushes().len(), 1);
}

#[test]
fn a_lease_must_be_a_full_commit_off_the_branches() {
    // A branch moves only by merge, and an abbreviated lease could match the wrong commit.
    for (args, reason) in [
        (["push-ref", "refs/heads/main", "--lease", OLD], "branch"),
        (
            ["push-ref", "refs/dolt/data", "--lease", "abc123"],
            "full commit",
        ),
    ] {
        let mut f = Forge::new();
        let (result, payload) = run_args(&mut f, &args);
        assert_eq!(result.status, 1, "{args:?}");
        let error = payload["error"].as_str().unwrap();
        assert!(error.contains(reason), "{args:?}: {error}");
        assert_eq!(f.calls(), Vec::<Value>::new(), "{args:?}");
    }
}

/// The read `delete-ref` makes of a ref in the forge's storage.
fn stored_args_of(r: &str) -> Vec<String> {
    vv![
        "--git-dir",
        STORAGE,
        "rev-parse",
        "--verify",
        "--quiet",
        format!("refs/namespaces/{NID}/{r}")
    ]
}

fn stored_answer_of(f: &mut Forge, r: &str, commit: Option<&str>) {
    match commit {
        Some(commit) => f.answer("git", &stored_args_of(r), &format!("{commit}\n")),
        None => f.answer_full("git", &stored_args_of(r), "", "", 1),
    }
}

/// The push namespace the storage reads need, and the identity that names the
/// default branch.
fn namespace_answers(f: &mut Forge) {
    f.env.insert("RAD_HOME".into(), "/rad-home".into());
    f.answer(
        "git",
        &v!["config", "--get", "remote.rad.pushurl"],
        &format!("rad://z2LuffJQq988nTwt4xePkdaD8kpYE/{NID}\n"),
    );
    f.answer("rad", &v!["inspect", "--identity"], &identity().to_string());
}

fn delete_push(r: &str, lease: &str) -> Vec<String> {
    vv![
        "push",
        "-o",
        "no-sync",
        format!("--force-with-lease={r}:{lease}"),
        "rad",
        format!(":{r}")
    ]
}

#[test]
fn delete_ref_deletes_under_the_lease_and_reads_the_absence_back() {
    let mut f = Forge::new();
    namespace_answers(&mut f);
    stored_answer_of(&mut f, "refs/heads/x", Some(OLD));
    f.answer("git", &delete_push("refs/heads/x", OLD), "");
    stored_answer_of(&mut f, "refs/heads/x", None);
    f.announce_answer(0);
    let (result, payload) = run_args(&mut f, &["delete-ref", "refs/heads/x", "--lease", OLD]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"deleted": true, "announced": true}));
    assert_eq!(f.pushes(), vec![json!(delete_push("refs/heads/x", OLD))]);
}

#[test]
fn delete_ref_of_an_absent_ref_pushes_nothing() {
    let mut f = Forge::new();
    namespace_answers(&mut f);
    stored_answer_of(&mut f, "refs/heads/x", None);
    let (result, payload) = run_args(&mut f, &["delete-ref", "refs/heads/x", "--lease", OLD]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"deleted": false}));
    assert_eq!(f.pushes(), Vec::<Value>::new());
}

#[test]
fn delete_ref_refuses_a_stale_lease_with_what_the_forge_holds() {
    let mut f = Forge::new();
    namespace_answers(&mut f);
    stored_answer_of(&mut f, "refs/heads/x", Some(BASE));
    let (result, payload) = run_args(&mut f, &["delete-ref", "refs/heads/x", "--lease", OLD]);
    assert_eq!(result.status, 3, "{}", result.stdout);
    assert_eq!(payload, json!({"refused": "stale-lease", "held": BASE}));
    assert_eq!(f.pushes(), Vec::<Value>::new());
}

#[test]
fn delete_ref_refuses_the_default_branch_and_a_patch_head() {
    for (r, error) in [
        ("refs/heads/main", "the default branch is not deleted"),
        (
            &format!("refs/heads/patches/{PATCH}") as &str,
            "a patch's head is delete's",
        ),
    ] {
        let mut f = Forge::new();
        namespace_answers(&mut f);
        stored_answer_of(&mut f, r, Some(OLD));
        let (result, payload) = run_args(&mut f, &["delete-ref", r, "--lease", OLD]);
        assert_eq!(result.status, 1, "{r}: {}", result.stdout);
        assert_eq!(payload, json!({"error": error}), "{r}");
        assert_eq!(f.pushes(), Vec::<Value>::new(), "{r}");
        // The refusal comes before any read of the forge's storage.
        assert!(
            !f.git_calls()
                .iter()
                .any(|c| c.to_string().contains("rev-parse")),
            "{r}: {:?}",
            f.git_calls()
        );
        // A patch's head is refused before the identity is read too.
        if r.starts_with("refs/heads/patches/") {
            assert!(
                !f.calls().iter().any(|c| c["tool"] == "rad"),
                "{r}: {:?}",
                f.calls()
            );
        }
    }
}

#[test]
fn delete_ref_requires_a_lease() {
    let mut f = Forge::new();
    let (result, payload) = run_args(&mut f, &["delete-ref", "refs/heads/x"]);
    assert_eq!(result.status, 1, "{}", result.stdout);
    assert!(payload["error"].as_str().unwrap().contains("lease"));
    assert_eq!(f.calls(), Vec::<Value>::new());

    let mut f = Forge::new();
    let (result, payload) = run_args(&mut f, &["delete-ref", "refs/heads/x", "--lease", "abc123"]);
    assert_eq!(result.status, 1, "{}", result.stdout);
    assert!(payload["error"].as_str().unwrap().contains("full commit"));
    assert_eq!(f.calls(), Vec::<Value>::new());
}

#[test]
fn delete_ref_fails_when_the_forge_still_holds_the_ref() {
    let mut f = Forge::new();
    namespace_answers(&mut f);
    stored_answer_of(&mut f, "refs/heads/x", Some(OLD));
    f.answer("git", &delete_push("refs/heads/x", OLD), "");
    stored_answer_of(&mut f, "refs/heads/x", Some(OLD));
    let (result, payload) = run_args(&mut f, &["delete-ref", "refs/heads/x", "--lease", OLD]);
    assert_eq!(result.status, 1, "{}", result.stdout);
    assert_eq!(
        payload,
        json!({"error": "push succeeded but the forge still holds refs/heads/x"})
    );
    assert_eq!(f.pushes().len(), 1);
}

#[test]
fn delete_ref_reads_a_lease_lost_during_the_push_as_stale() {
    // The ref moved between the read and the push, so git rejects the lease.
    let mut f = Forge::new();
    namespace_answers(&mut f);
    stored_answer_of(&mut f, "refs/heads/x", Some(OLD));
    f.answer_full(
        "git",
        &delete_push("refs/heads/x", OLD),
        "",
        "To rad://z2LuffJQq988nTwt4xePkdaD8kpYE\n ! [rejected]        refs/heads/x (stale info)\nerror: failed to push some refs\n",
        1,
    );
    stored_answer_of(&mut f, "refs/heads/x", Some(BASE));
    let (result, payload) = run_args(&mut f, &["delete-ref", "refs/heads/x", "--lease", OLD]);
    assert_eq!(result.status, 3, "{}", result.stdout);
    assert_eq!(payload, json!({"refused": "stale-lease", "held": BASE}));
    assert_eq!(f.pushes().len(), 1);
}

/// A push git rejects as stale, whatever the forge holds afterward.
fn rejected_delete_push(f: &mut Forge) {
    f.answer_full(
        "git",
        &delete_push("refs/heads/x", OLD),
        "",
        "To rad://z2LuffJQq988nTwt4xePkdaD8kpYE\n ! [rejected]        refs/heads/x (stale info)\nerror: failed to push some refs\n",
        1,
    );
}

#[test]
fn delete_ref_reads_a_ref_gone_during_the_push_as_not_deleted() {
    let mut f = Forge::new();
    namespace_answers(&mut f);
    stored_answer_of(&mut f, "refs/heads/x", Some(OLD));
    rejected_delete_push(&mut f);
    stored_answer_of(&mut f, "refs/heads/x", None);
    let (result, payload) = run_args(&mut f, &["delete-ref", "refs/heads/x", "--lease", OLD]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"deleted": false}));
    assert_eq!(f.pushes().len(), 1);
}

#[test]
fn delete_ref_reports_the_push_when_the_lease_is_still_held() {
    let mut f = Forge::new();
    namespace_answers(&mut f);
    stored_answer_of(&mut f, "refs/heads/x", Some(OLD));
    rejected_delete_push(&mut f);
    stored_answer_of(&mut f, "refs/heads/x", Some(OLD));
    let (result, payload) = run_args(&mut f, &["delete-ref", "refs/heads/x", "--lease", OLD]);
    assert_eq!(result.status, 3, "{}", result.stdout);
    assert_eq!(payload, json!({"refused": "rejected"}));
    assert_eq!(f.pushes().len(), 1);
}

#[test]
fn branches_lists_the_namespace_without_the_default_or_patches() {
    let mut f = Forge::new();
    namespace_answers(&mut f);
    let listing = format!(
        "refs/namespaces/{NID}/refs/heads/feature/a {OLD}\n\
         refs/namespaces/{NID}/refs/heads/main {BASE}\n\
         refs/namespaces/{NID}/refs/heads/patches/{PATCH} {HEAD}\n\
         refs/namespaces/{NID}/refs/heads/zeta {HEAD}\n"
    );
    f.answer(
        "git",
        &v![
            "--git-dir",
            STORAGE,
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            format!("refs/namespaces/{NID}/refs/heads/")
        ],
        &listing,
    );
    let (result, payload) = run_args(&mut f, &["branches"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        payload,
        json!({"branches": [
            {"name": "feature/a", "head": OLD},
            {"name": "zeta", "head": HEAD},
        ]})
    );
    assert_eq!(f.pushes(), Vec::<Value>::new());
}

#[test]
fn the_help_names_no_pilot() {
    let f = Forge::new();
    let all: Vec<i32> = (1..=255).collect();
    let env: HashMap<OsString, OsString> =
        f.env.iter().map(|(k, v)| (k.into(), v.into())).collect();
    let result = run(
        env!("CARGO_BIN_EXE_weforge-forge").as_ref(),
        &[OsString::from("--help")],
        &f.repo,
        &env,
        &all,
    )
    .expect("the forge ran");
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert!(result.stdout.contains("delete-ref"), "{}", result.stdout);
    assert!(result.stdout.contains("branches"), "{}", result.stdout);
    assert!(!result.stdout.contains("pilot"), "{}", result.stdout);
}

#[test]
fn an_unknown_forge_is_an_error() {
    let mut f = Forge::new();
    let (result, payload) = run_args(&mut f, &["--forge", "gitlab", "default-branch"]);
    assert_eq!(result.status, 1);
    assert!(
        payload["error"]
            .as_str()
            .unwrap()
            .contains("no adapter for forge gitlab")
    );
    assert_eq!(f.calls(), Vec::<Value>::new());
}

#[test]
fn the_environment_names_no_forge() {
    let mut f = Forge::new();
    f.identity_answer();
    let (result, payload) = f.run_forge(
        &["default-branch"],
        &[("WEFORGE_FORGE", "github")],
        Repo::Default,
    );
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"branch": "main", "head": BASE}));
}

#[test]
fn ci_is_none_until_the_forge_reports_it() {
    let mut f = Forge::new();
    f.object_answer(None);
    let (result, payload) = run_args(&mut f, &["state", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["ci"], "none");
}

#[test]
fn invalid_json_is_a_json_error() {
    let mut f = Forge::new();
    f.answer("rad", &v!["inspect", "--identity"], "not json");
    let (result, payload) = run_args(&mut f, &["default-branch"]);
    assert_eq!(result.status, 1);
    assert!(payload.get("error").is_some());
}

#[test]
fn missing_arguments_are_a_json_error() {
    let mut f = Forge::new();
    let (result, payload) = run_args(&mut f, &["propose"]);
    assert_eq!(result.status, 1);
    assert!(payload.get("error").is_some());
}

#[test]
fn repository_defaults_to_current_directory() {
    let mut f = Forge::new();
    f.identity_answer();
    let (result, payload) = f.run_forge(&["default-branch"], &[], Repo::Omitted);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"branch": "main", "head": BASE}));
}

// What is written on a patch, and the factory's answer there (the owner's word).

/// The node of the isolated Radicle home that made `patch-code-comments.json`:
/// it wrote every entry of that capture, and is the running node of the tests
/// that read it.
const PROBE: &str = "did:key:z6MkfsAdGEJtTNMsQuNPA21qovAgF2hUq1VNhsqSeq4xs67N";
/// The trial's factory node, the owner's first device (a delegate) and the
/// owner's second device (no delegate), as `patch-comments-reviews-edits.json`
/// names them.
const TRIAL_OWNER_FIRST: &str = "did:key:z6MkebQLW31btoWvg9YJgwy1NX5Xj1QkuxaH6skgy1s5tG3r";
const TRIAL_OWNER_SECOND: &str = "did:key:z6MksfaLQV6dhoqjBfc5Ug3XDHu3LwB2EkvmRvw2XQW6zRgk";
/// A node that is neither the factory's, the owner's, nor a delegate.
const NOBODY: &str = "did:key:z6MkjEYKfazzCwDLsYZ3S4Qmz2AA1hF5wP4U6KQynMBtxPRU";
/// The comment of `patch-comments-reviews-edits.json` that its owner edited,
/// and the one written from the owner's second device.
const EDITED_COMMENT: &str = "991a1afe4843a45b06875a6f123dc435c06ab320";
const SECOND_DEVICE_COMMENT: &str = "9ab1a5245d5318b5863a050c2f24b51475de96f7";

impl Forge {
    /// `rad inspect --delegates`, as the node prints it.
    fn delegates_answer(&mut self, lines: &[String]) {
        self.answer(
            "rad",
            &v!["inspect", "--delegates"],
            &format!("{}\n", lines.join("\n")),
        );
    }

    /// The patch as the running node `factory` reads it, with the delegates
    /// it lists.
    fn comments_answers(&mut self, obj: Value, factory: &str, delegates: &[&str]) {
        self.object_answer_as(Some(obj), factory);
        let lines: Vec<String> = delegates.iter().map(|d| format!("{d} (alias)")).collect();
        self.delegates_answer(&lines);
    }
}

fn entries_of(payload: &Value) -> Vec<Value> {
    payload["entries"].as_array().expect("entries").clone()
}

fn entry<'a>(entries: &'a [Value], id: &str) -> &'a Value {
    entries
        .iter()
        .find(|entry| entry["id"] == id)
        .unwrap_or_else(|| panic!("no entry {id} in {entries:?}"))
}

#[test]
fn radicle_comments_reads_revisions_reviews_and_code() {
    // Captured with rad 1.10.3: a revision's comments (one of several
    // paragraphs, one that begins with a dash), a review, a comment on code
    // made on the review and one made on the revision.
    let mut f = Forge::new();
    f.comments_answers(captured("patch-code-comments.json"), PROBE, &[PROBE]);
    let (result, payload) = run_args(&mut f, &["comments", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    let one =
        |kind: &str, id: &str, at: &str, text: &str, verdict: Value, path: Value, line: Value| {
            json!({"kind": kind, "id": id, "author": PROBE, "at": at, "version": at, "text": text,
            "verdict": verdict, "path": path, "line": line,
            "factory": true, "counts": true, "owner": false})
        };
    let (n, nv) = (Value::Null, Value::Null);
    assert_eq!(
        payload,
        json!({"entries": [
            one("comment", "69262de2e8c1fbbcbc80fd03478b8fca5722992c",
                "2026-11-24T20:59:44.000Z", "one\n\ntwo", nv.clone(), n.clone(), n.clone()),
            one("comment", "351d79ed0c5b0c5c43630be261d37eaed4a4ad98",
                "2026-11-24T21:00:39.000Z", "- item\n\n--flag two", nv.clone(), n.clone(), n.clone()),
            one("comment", "b6c62140d1769c0a8fecafe78708aba8007706c6",
                "2026-11-24T21:00:39.000Z", "indented\nline two", nv.clone(), n.clone(), n.clone()),
            one("review", "f8f5f4a59e2f2b75b2cf877b4f6d427bb02ffbe1",
                "2026-11-24T21:00:57.000Z", "fine", json!("accept"), n.clone(), n.clone()),
            one("code", "485a4db78eb538f30754be89194e0b512dbd5354",
                "2026-11-24T21:01:03.000Z", "a code remark", nv.clone(), json!("src/a.rs"), json!(3)),
            one("code", "33658dac80ca0bca24e6199ff8966e3052538f6a",
                "2026-11-24T21:01:03.000Z", "a revision code remark", nv, json!("src/b.rs"), json!(7)),
        ]})
    );
    // Reads only: the patch, the node's identity and the delegates.
    assert!(f.calls().iter().all(|c| c["tool"] == "rad"));
    assert!(
        f.calls()
            .iter()
            .all(|c| c["argv"][0] != "patch" && c["argv"][0] != "sync")
    );
}

#[test]
fn a_radicle_edit_changes_the_version() {
    // Fact 10: an edit adds an entry with a new timestamp, and the text and the
    // version are the last edit's. The same comment before its second edit has
    // the first one's.
    let after = captured("patch-comments-reviews-edits.json");
    let mut before = after.clone();
    let revision = after["timeline"][0].as_str().unwrap().to_string();
    before["revisions"][&revision]["discussion"]["comments"][EDITED_COMMENT]["edits"]
        .as_array_mut()
        .unwrap()
        .pop();
    let mut seen = Vec::new();
    for obj in [before, after] {
        let mut f = Forge::new();
        f.comments_answers(obj, TRIAL_FACTORY, &[TRIAL_FACTORY, TRIAL_OWNER_FIRST]);
        let (result, payload) = run_args(&mut f, &["comments", PATCH]);
        assert_eq!(result.status, 0, "{}", result.stderr);
        let entries = entries_of(&payload);
        let edited = entry(&entries, EDITED_COMMENT);
        seen.push((
            edited["version"].clone(),
            edited["text"].clone(),
            edited["at"].clone(),
        ));
    }
    assert_eq!(
        seen,
        vec![
            (
                json!("2026-11-20T00:53:05.000Z"),
                json!("own1: a plain comment asking for a change"),
                json!("2026-11-20T00:53:05.000Z")
            ),
            (
                json!("2026-11-20T00:53:24.000Z"),
                json!("own1: a plain comment asking for a change, edited"),
                json!("2026-11-20T00:53:05.000Z")
            ),
        ]
    );
}

#[test]
fn the_running_node_s_entries_are_the_factory_s() {
    // The factory's review and its comments are `factory` and count; the
    // owner's, a delegate, count and are not `factory`. Nothing in a text
    // decides it, only the author.
    let mut f = Forge::new();
    let self_did = "did:key:z6MkjEYKfazzCwDLsYZ3S4Qmz2AA1hF5wP4U6KQynMBtxPRU";
    let owner = "did:key:z6MkiQn6kcdN7LnppZxMMVrgpAKmVBc8WD8dqqrbu4B2yEXN";
    f.owners(&[owner]);
    let mut obj = captured("patch-review-record-and-comments.json");
    // The owner answers on the revision.
    let revision = obj["timeline"][0].as_str().unwrap().to_string();
    let answer = "e".repeat(40);
    obj["revisions"][&revision]["discussion"]["comments"][&answer] = json!({
        "author": owner.strip_prefix("did:key:").unwrap(), "reactions": [], "resolved": false,
        "body": "an owner's answer",
        "edits": [{"author": owner.strip_prefix("did:key:").unwrap(),
                   "timestamp": 1795152400000_u64, "body": "an owner's answer", "embeds": []}]});
    obj["revisions"][&revision]["discussion"]["timeline"]
        .as_array_mut()
        .unwrap()
        .push(json!(answer));
    f.object_answer_as(Some(obj), self_did);
    // `rad inspect --delegates` as captured, aliases and all.
    let listed = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/radicle/inspect-delegates.txt"),
    )
    .unwrap();
    f.answer("rad", &v!["inspect", "--delegates"], &listed);
    let (result, payload) = run_args(&mut f, &["comments", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    let entries = entries_of(&payload);
    let flags = |id: &str| {
        let e = entry(&entries, id);
        (
            e["factory"].clone(),
            e["counts"].clone(),
            e["owner"].clone(),
        )
    };
    // The review, by the factory's node, is a review and the factory's.
    let review = entry(&entries, "315d3ead77b4237b47e9364b19216f8786ba3a14");
    assert_eq!(review["kind"], "review");
    assert_eq!(review["verdict"], "accept");
    assert!(review["text"].as_str().unwrap().starts_with(
        "Review: accept, at 2ae389e3811eedf256bca64ee05e0a1265088fb5, fingerprint sha256:"
    ));
    assert_eq!(
        flags("315d3ead77b4237b47e9364b19216f8786ba3a14"),
        (json!(true), json!(true), json!(false))
    );
    assert_eq!(
        flags("8a04fe04316199569b8bc1ae9a046c027601f02f"),
        (json!(true), json!(true), json!(false))
    );
    assert_eq!(
        flags(&answer),
        (json!(false), json!(true), json!(true)),
        "the owner is a delegate here, and no mark of the factory's"
    );
}

#[test]
fn both_owner_devices_are_marked_owner_and_only_the_delegate_counts() {
    // The owner's first device is a delegate; the second is listed as theirs
    // and is not one (fact 11): `owner` for both, `counts` for the first alone.
    let mut f = Forge::new();
    f.owners(&[TRIAL_OWNER_FIRST, TRIAL_OWNER_SECOND]);
    f.comments_answers(
        captured("patch-comments-reviews-edits.json"),
        TRIAL_FACTORY,
        &[TRIAL_FACTORY, TRIAL_OWNER_FIRST],
    );
    let (result, payload) = run_args(&mut f, &["comments", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    let entries = entries_of(&payload);
    assert_eq!(entries.len(), 3);
    let flags = |id: &str| {
        let e = entry(&entries, id);
        (
            e["factory"].clone(),
            e["counts"].clone(),
            e["owner"].clone(),
        )
    };
    assert_eq!(
        flags(EDITED_COMMENT),
        (json!(false), json!(true), json!(true))
    );
    assert_eq!(
        flags(SECOND_DEVICE_COMMENT),
        (json!(false), json!(false), json!(true))
    );
    let rejecting = entries.iter().find(|e| e["kind"] == "review").unwrap();
    assert_eq!(rejecting["verdict"], "reject");
    assert_eq!(rejecting["author"], TRIAL_OWNER_FIRST);
    assert_eq!(rejecting["text"], "own1: a rejecting review");
    assert_eq!(rejecting["owner"], true);
    // Oldest first.
    let ats: Vec<&str> = entries.iter().map(|e| e["at"].as_str().unwrap()).collect();
    let mut sorted = ats.clone();
    sorted.sort();
    assert_eq!(ats, sorted);
}

#[test]
fn a_stranger_s_comment_neither_counts_nor_is_the_owner_s() {
    // No delegate and no listed device: the entry is returned, with every flag
    // false, so the patrol does not wake the Mayor for it and no round starts.
    let mut f = Forge::new();
    f.owners(&[TRIAL_OWNER_FIRST]);
    let mut obj = captured("patch-comments-reviews-edits.json");
    let revision = obj["timeline"][0].as_str().unwrap().to_string();
    let nobody = NOBODY.strip_prefix("did:key:").unwrap();
    let comment = &mut obj["revisions"][&revision]["discussion"]["comments"][SECOND_DEVICE_COMMENT];
    comment["author"] = json!(nobody);
    comment["edits"][0]["author"] = json!(nobody);
    f.comments_answers(obj, TRIAL_FACTORY, &[TRIAL_FACTORY, TRIAL_OWNER_FIRST]);
    let (result, payload) = run_args(&mut f, &["comments", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    let entries = entries_of(&payload);
    let stranger = entry(&entries, SECOND_DEVICE_COMMENT);
    assert_eq!(stranger["author"], NOBODY);
    assert_eq!(
        (
            &stranger["factory"],
            &stranger["counts"],
            &stranger["owner"]
        ),
        (&json!(false), &json!(false), &json!(false))
    );
}

#[test]
fn a_comment_that_quotes_a_review_record_is_not_the_factory_s() {
    // A reply that quotes the review's record is a comment by its own author:
    // the record's fixed part marks a review, and no text marks the factory.
    let mut f = Forge::new();
    let factory = "did:key:z6MkjEYKfazzCwDLsYZ3S4Qmz2AA1hF5wP4U6KQynMBtxPRU";
    let owner = "did:key:z6MkiQn6kcdN7LnppZxMMVrgpAKmVBc8WD8dqqrbu4B2yEXN";
    f.owners(&[owner]);
    let mut obj = captured("patch-review-record-and-comments.json");
    let revision = obj["timeline"][0].as_str().unwrap().to_string();
    let record = obj["revisions"][&revision]["reviews"][factory.strip_prefix("did:key:").unwrap()]
        ["summary"][0]["body"]
        .as_str()
        .unwrap()
        .to_string();
    let quoted = "f".repeat(40);
    let who = owner.strip_prefix("did:key:").unwrap();
    obj["revisions"][&revision]["discussion"]["comments"][&quoted] = json!({
        "author": who, "reactions": [], "resolved": false, "body": record,
        "edits": [{"author": who, "timestamp": 1795152500000_u64, "body": record, "embeds": []}]});
    obj["revisions"][&revision]["discussion"]["timeline"]
        .as_array_mut()
        .unwrap()
        .push(json!(quoted));
    f.object_answer_as(Some(obj), factory);
    f.delegates_answer(&[format!("{factory} (factory)")]);
    let (result, payload) = run_args(&mut f, &["comments", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    let entries = entries_of(&payload);
    let reply = entry(&entries, &quoted);
    assert_eq!(reply["kind"], "comment");
    assert_eq!(reply["text"], record.as_str());
    assert_eq!(reply["verdict"], Value::Null);
    assert_eq!(
        (&reply["factory"], &reply["counts"], &reply["owner"]),
        (&json!(false), &json!(false), &json!(true))
    );
    let own = entry(&entries, "315d3ead77b4237b47e9364b19216f8786ba3a14");
    assert_eq!(
        (&own["kind"], &own["factory"]),
        (&json!("review"), &json!(true))
    );
}

#[test]
fn comments_reads_an_archived_patch() {
    let mut obj = captured("patch-comments-reviews-edits.json");
    obj["state"] = json!({"status": "archived"});
    let mut f = Forge::new();
    f.comments_answers(obj, TRIAL_FACTORY, &[TRIAL_FACTORY, TRIAL_OWNER_FIRST]);
    let (result, payload) = run_args(&mut f, &["comments", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(entries_of(&payload).len(), 3);
}

#[test]
fn comments_with_unreadable_settings_marks_no_owner_and_says_so_once() {
    // A settings file that cannot be read is no failure: nobody is the owner.
    let mut f = Forge::new();
    fs::write(f.root().join("radicle.toml"), "owner_dids = 3\n").unwrap();
    f.comments_answers(
        captured("patch-comments-reviews-edits.json"),
        TRIAL_FACTORY,
        &[TRIAL_FACTORY, TRIAL_OWNER_FIRST],
    );
    let (result, payload) = run_args(&mut f, &["comments", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert!(entries_of(&payload).iter().all(|e| e["owner"] == false));
    assert_eq!(result.stderr.matches("could not be read").count(), 1);
}

#[test]
fn radicle_comment_writes_on_the_newest_revision_and_answers_its_id() {
    // Fact 21: the quiet output's first line is the comment's identifier; each
    // paragraph is one message, so that one that begins with a dash is a value.
    let mut f = Forge::new();
    let mut obj = captured("patch-comments-reviews-edits.json");
    // A newer revision, by the owner, then a timeline entry that is no revision.
    let newest = "d".repeat(40);
    let oldest = obj["timeline"][0].as_str().unwrap().to_string();
    obj["revisions"][&newest] = obj["revisions"][&oldest].clone();
    obj["revisions"][&newest]["id"] = json!(newest);
    obj["timeline"].as_array_mut().unwrap().push(json!(newest));
    obj["timeline"]
        .as_array_mut()
        .unwrap()
        .push(json!("0".repeat(40)));
    f.object_answer_as(Some(obj), TRIAL_FACTORY);
    let quiet = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/radicle/patch-comment-quiet.txt"),
    )
    .unwrap();
    let paragraphs = [
        "- First, with a dash",
        "Second\nwrapped paragraph.",
        "--Third.",
    ];
    let mut write = vv!["patch", "comment", newest, "-q"];
    write.extend(paragraphs.iter().map(|p| format!("--message={p}")));
    f.answer("rad", &write, &quiet);
    f.announce_answer(0);
    fs::write(
        &f.body,
        "- First, with a dash\n\nSecond\nwrapped paragraph.\n\n\n--Third.\n",
    )
    .unwrap();
    let body = f.body.display().to_string();
    let (result, payload) = run_args(&mut f, &["comment", PATCH, "--body-file", &body]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        payload,
        json!({"id": "a3b519b25f28417d9f76fa6b199d52102850a588", "announced": true})
    );
    let calls = f.calls();
    let last = calls.last().unwrap();
    assert_eq!(
        last["argv"],
        json!(["sync", "--announce", "--replicas", "1"])
    );
}

#[test]
fn comment_on_a_patch_the_node_no_longer_holds_is_refused_gone() {
    let mut f = Forge::new();
    f.answer("rad", &v!["inspect", "--rid"], &format!("{RID}\n"));
    f.answer_full(
        "rad",
        &v![
            "cob",
            "show",
            "--repo",
            RID,
            "--type",
            "xyz.radicle.patch",
            "--object",
            PATCH
        ],
        "",
        "✗ Error: revspec '33dc1b7f45f58baa0f809156acb2c6cf745c73d0' not found; class=Reference (4); code=NotFound (-3)\n",
        1,
    );
    let body = f.body.display().to_string();
    let (result, payload) = run_args(&mut f, &["comment", PATCH, "--body-file", &body]);
    assert_eq!(result.status, 3, "{}", result.stderr);
    assert_eq!(payload, json!({"refused": "gone"}));
    assert!(
        f.calls()
            .iter()
            .all(|c| c["argv"][0] != "patch" && c["argv"][0] != "sync"),
        "nothing was written or announced"
    );
}

#[test]
fn comment_that_fails_for_another_reason_is_an_error_not_gone() {
    let mut f = Forge::new();
    f.answer("rad", &v!["inspect", "--rid"], &format!("{RID}\n"));
    f.answer_full(
        "rad",
        &v![
            "cob",
            "show",
            "--repo",
            RID,
            "--type",
            "xyz.radicle.patch",
            "--object",
            PATCH
        ],
        "",
        "✗ Error: the object database is locked\n",
        1,
    );
    let body = f.body.display().to_string();
    let (result, payload) = run_args(&mut f, &["comment", PATCH, "--body-file", &body]);
    assert_eq!(result.status, 1);
    assert!(payload["error"].as_str().unwrap().contains("locked"));
}

#[test]
fn comment_refuses_an_empty_body_before_reading_the_forge() {
    let mut f = Forge::new();
    fs::write(&f.body, "  \n\n").unwrap();
    let body = f.body.display().to_string();
    let (result, payload) = run_args(&mut f, &["comment", PATCH, "--body-file", &body]);
    assert_eq!(result.status, 1);
    assert!(payload["error"].as_str().unwrap().contains("empty"));
    assert_eq!(f.calls(), Vec::<Value>::new());
}

// `default-branch --owner`: whether the owner can merge and whether their word
// is read (Decision 14, its Radicle half). Each test queues every read the
// reading may make, once each, so that a read the reading does not make costs
// nothing; the verb must make no read that is not queued, and must not read
// anything of the owner without `--owner`.

/// A second device of the owner's: not a delegate.
const DEVICE: &str = "did:key:z6MkpTHR8VNsBxYAAWHut2Geadd9jSwuBV8xRoAnwWsdvktH";
/// Copies of the default branch in the storage: the factory's and the owner's
/// each one commit past `BASE`, so that neither holds the other; and a commit
/// past both of those that the owner's copy can be at.
const FACTORY_SIDE: &str = "c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0c0";
const OWNER_SIDE: &str = "d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0";
const OWNER_AHEAD: &str = "e0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e0e0";

/// The identity captured with the factory's node and an owner device as its
/// delegates, with the given delegates and threshold.
fn identity_of(delegates: &[&str], threshold: u64) -> Value {
    let mut identity = captured("inspect-identity-owner-delegate.json");
    identity["delegates"] = json!(delegates);
    identity["threshold"] = json!(threshold);
    identity
}

/// A capture of a read that prints text, in `tests/fixtures/radicle/`.
fn printed(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/radicle")
            .join(name),
    )
    .unwrap()
}

/// The read of a delegate's copy of the default branch in the storage.
fn copy_args(did: &str) -> Vec<String> {
    vv![
        "--git-dir",
        STORAGE,
        "rev-parse",
        "--verify",
        "--quiet",
        format!(
            "refs/namespaces/{}/refs/heads/main",
            did.strip_prefix("did:key:").unwrap()
        )
    ]
}

/// The read of whether `a` lies on `b`'s history, in the storage.
fn ancestor_args(a: &str, b: &str) -> Vec<String> {
    vv!["--git-dir", STORAGE, "merge-base", "--is-ancestor", a, b]
}

impl Forge {
    /// The reads of `default-branch --owner` on a repository whose identity is
    /// `identity`, whose owner lists `listed`, whose default branch's canonical
    /// head is `head`, and where the node follows what `follow` captures and
    /// seeds as `policy` captures. The identity is queued for both its reads.
    fn owner_reading(
        &mut self,
        identity: &Value,
        listed: &[&str],
        head: &str,
        follow: &str,
        policy: &str,
    ) {
        self.env.insert("RAD_HOME".into(), "/rad-home".into());
        self.owners(listed);
        for _ in 0..2 {
            self.answer("rad", &v!["inspect", "--identity"], &identity.to_string());
        }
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
            &format!("{head}\n"),
        );
        self.answer("rad", &v!["self", "--did"], &format!("{AUTHOR}\n"));
        self.answer(
            "git",
            &v!["config", "--get", "remote.rad.pushurl"],
            &format!("rad://z2LuffJQq988nTwt4xePkdaD8kpYE/{NID}\n"),
        );
        self.answer("rad", &v!["follow"], &printed(follow));
        self.answer("rad", &v!["inspect", "--policy"], &printed(policy));
    }

    /// A delegate's copy of the default branch, as the storage holds it.
    fn copy_answer(&mut self, did: &str, commit: &str) {
        self.answer("git", &copy_args(did), &format!("{commit}\n"));
    }

    /// Whether `a` lies on `b`'s history, which `git merge-base --is-ancestor`
    /// answers by its status.
    fn ancestry_answer(&mut self, a: &str, b: &str, holds: bool) {
        self.answer_full(
            "git",
            &ancestor_args(a, b),
            "",
            "",
            if holds { 0 } else { 1 },
        );
    }

    /// The factory's copy and the owner's, and how they stand to each other.
    fn copies_answers(&mut self, factory: &str, owner: &str) {
        self.copy_answer(AUTHOR, factory);
        self.copy_answer(OWNER, owner);
        let behind = factory == owner || owner == OWNER_AHEAD;
        self.ancestry_answer(factory, owner, behind);
        self.ancestry_answer(owner, factory, factory == owner);
    }

    fn storage_calls(&self) -> Vec<Value> {
        self.git_calls()
            .into_iter()
            .filter(|c| c[0] == "--git-dir")
            .collect()
    }
}

fn owner_of(payload: &Value) -> (String, String) {
    let owner = &payload["owner"];
    (
        owner["merge"].as_str().unwrap_or("absent").to_string(),
        owner["word"].as_str().unwrap_or("absent").to_string(),
    )
}

#[test]
fn without_owner_the_answer_is_today_s() {
    let mut f = Forge::new();
    f.identity_answer();
    let (result, payload) = run_args(&mut f, &["default-branch"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"branch": "main", "head": BASE}));
    let tools: Vec<(String, Value)> = f
        .calls()
        .iter()
        .map(|c| {
            (
                c["tool"].as_str().unwrap().to_string(),
                c["argv"][0].clone(),
            )
        })
        .collect();
    assert_eq!(
        tools,
        vec![
            ("rad".to_string(), json!("inspect")),
            ("git".to_string(), json!("fetch")),
            ("git".to_string(), json!("rev-parse")),
        ],
        "no read of the owner"
    );
}

#[test]
fn an_owner_delegate_meeting_the_threshold_can_merge() {
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, OWNER], 1);
    f.owner_reading(
        &identity,
        &[OWNER],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    f.copies_answers(BASE, BASE);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        payload,
        json!({"branch": "main", "head": BASE, "owner": {"merge": "ok", "word": "ok"}})
    );
}

#[test]
fn no_owner_among_the_delegates_cannot_merge() {
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, STRANGER], 1);
    f.owner_reading(
        &identity,
        &[OWNER],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(owner_of(&payload).0, "owner-not-delegate");
}

#[test]
fn a_threshold_the_owners_cannot_meet_cannot_merge() {
    let mut f = Forge::new();
    // The factory's node is a delegate too, but the owner's DIDs alone must
    // meet the threshold.
    let identity = identity_of(&[AUTHOR, OWNER], 2);
    f.owner_reading(
        &identity,
        &[OWNER],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    f.copies_answers(BASE, BASE);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(owner_of(&payload).0, "threshold");
}

#[test]
fn a_repeated_owner_did_counts_once_toward_the_threshold() {
    let mut f = Forge::new();
    // Repeating a DID in the settings list adds no delegate signature: the
    // owner has one distinct delegate key, short of the threshold of two.
    let identity = identity_of(&[AUTHOR, OWNER], 2);
    f.owner_reading(
        &identity,
        &[OWNER, OWNER],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    // Enough copy answers that a count of the repeats would reach `ok`.
    f.copies_answers(BASE, BASE);
    f.copy_answer(OWNER, BASE);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(owner_of(&payload).0, "threshold");
}

#[test]
fn a_factory_node_no_longer_a_delegate_is_named() {
    let mut f = Forge::new();
    let identity = identity_of(&[OWNER], 1);
    f.owner_reading(
        &identity,
        &[OWNER],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    // The owner can still merge, and the word is the case that names the
    // factory: the network may not carry what it writes.
    assert_eq!(
        owner_of(&payload),
        ("ok".to_string(), "factory-not-delegate".to_string())
    );
    // A node that is no delegate has no copy that counts, so none is read.
    assert_eq!(f.storage_calls(), Vec::<Value>::new());
}

#[test]
fn a_diverged_factory_copy_behind_canonical_cannot_merge() {
    // Fact 15's first run: the copies diverged and the canonical branch stayed
    // at the commit both agreed on.
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, OWNER], 1);
    f.owner_reading(
        &identity,
        &[OWNER],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    f.copy_answer(AUTHOR, FACTORY_SIDE);
    f.copy_answer(OWNER, OWNER_SIDE);
    f.ancestry_answer(FACTORY_SIDE, OWNER_SIDE, false);
    f.ancestry_answer(OWNER_SIDE, FACTORY_SIDE, false);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["head"], BASE);
    assert_eq!(owner_of(&payload).0, "diverged");
}

#[test]
fn a_diverged_factory_copy_that_is_canonical_cannot_merge() {
    // Fact 15's second run: the factory's copy moved the canonical branch
    // first, so the canonical branch is the factory's own copy.
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, OWNER], 1);
    f.owner_reading(
        &identity,
        &[OWNER],
        FACTORY_SIDE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    f.copy_answer(AUTHOR, FACTORY_SIDE);
    f.copy_answer(OWNER, OWNER_SIDE);
    f.ancestry_answer(FACTORY_SIDE, OWNER_SIDE, false);
    f.ancestry_answer(OWNER_SIDE, FACTORY_SIDE, false);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["head"], FACTORY_SIDE);
    assert_eq!(owner_of(&payload).0, "diverged");
}

#[test]
fn a_factory_copy_behind_the_owner_s_can_merge() {
    // The case the design keeps: the owner's merges move the canonical branch
    // and the factory's copy stays behind it.
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, OWNER], 1);
    f.owner_reading(
        &identity,
        &[OWNER],
        OWNER_AHEAD,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    f.copy_answer(AUTHOR, BASE);
    f.copy_answer(OWNER, OWNER_AHEAD);
    f.ancestry_answer(BASE, OWNER_AHEAD, true);
    f.ancestry_answer(OWNER_AHEAD, BASE, false);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["head"], OWNER_AHEAD);
    assert_eq!(owner_of(&payload), ("ok".to_string(), "ok".to_string()));
}

#[test]
fn an_empty_list_is_owner_unnamed() {
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, OWNER], 1);
    f.owner_reading(
        &identity,
        &[],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        owner_of(&payload),
        (
            "owner-not-delegate".to_string(),
            "owner-unnamed".to_string()
        )
    );
}

#[test]
fn a_list_with_the_factory_is_owner_is_factory() {
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, OWNER], 1);
    f.owner_reading(
        &identity,
        &[OWNER, AUTHOR],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    // The factory's copy is read once as its own and once as a listed one.
    f.copy_answer(AUTHOR, BASE);
    f.copy_answer(AUTHOR, BASE);
    f.copy_answer(OWNER, BASE);
    f.ancestry_answer(BASE, BASE, true);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(owner_of(&payload).1, "owner-is-factory");
}

#[test]
fn a_non_delegate_device_under_followed_scope_is_not_held() {
    // Fact 11: a device that is no delegate reached a seed with the scope
    // `all` and not one with `followed`, unless the node follows it.
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, OWNER], 1);
    f.owner_reading(
        &identity,
        &[OWNER, DEVICE],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    f.copies_answers(BASE, BASE);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        owner_of(&payload),
        ("ok".to_string(), "device-not-held".to_string())
    );
}

#[test]
fn a_followed_non_delegate_device_is_held() {
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, OWNER], 1);
    f.owner_reading(
        &identity,
        &[OWNER, DEVICE],
        BASE,
        "follow-owner-device.txt",
        "inspect-policy-followed.txt",
    );
    f.copies_answers(BASE, BASE);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(owner_of(&payload), ("ok".to_string(), "ok".to_string()));
}

#[test]
fn a_non_delegate_device_under_scope_all_is_held() {
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, OWNER], 1);
    f.owner_reading(
        &identity,
        &[OWNER, DEVICE],
        BASE,
        "follow-empty.txt",
        "inspect-policy-all.txt",
    );
    f.copies_answers(BASE, BASE);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(owner_of(&payload), ("ok".to_string(), "ok".to_string()));
}

#[test]
fn a_failed_reading_is_unread_and_the_verb_succeeds() {
    // The follows cannot be read: the word is `unread`, the merge is read.
    let mut f = Forge::new();
    let identity = identity_of(&[AUTHOR, OWNER], 1);
    f.owner_reading(
        &identity,
        &[OWNER, DEVICE],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    f.answers.remove(&key("rad", &v!["follow"]));
    f.answer_full(
        "rad",
        &v!["follow"],
        "",
        "✗ Error: the node is not running\n",
        1,
    );
    f.copies_answers(BASE, BASE);
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["branch"], "main");
    assert_eq!(payload["head"], BASE);
    assert_eq!(owner_of(&payload), ("ok".to_string(), "unread".to_string()));

    // A copy that the storage cannot be asked for: the merge is `unread`, and
    // the default branch is still answered.
    let mut f = Forge::new();
    f.owner_reading(
        &identity,
        &[OWNER],
        BASE,
        "follow-empty.txt",
        "inspect-policy-followed.txt",
    );
    f.answer_full(
        "git",
        &copy_args(AUTHOR),
        "",
        "fatal: not a git repository\n",
        128,
    );
    let (result, payload) = run_args(&mut f, &["default-branch", "--owner"]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["head"], BASE);
    assert_eq!(owner_of(&payload).0, "unread");
}

// `review` and `reviews` on Radicle (Decision 26, weforge-commons' ADR 0023).
// Each test queues the reads the verb may make once each, as the tests above
// do: `review` reads the patch once (the node's identity, the repository's
// identifier, the patch) and writes once; `reviews` adds the delegates.

/// The review's record, as the contract writes it, for a head, a fingerprint
/// and a body.
fn record_of(verdict: &str, head: &str, fingerprint: &str, body: &str) -> String {
    format!(
        "Review: {verdict}, at {head}, fingerprint sha256:{fingerprint}.\n\n\
         This is the factory's own review, made by a separate session of the \
         factory, and not a second person's approval.\n\n{body}"
    )
}

/// A fingerprint: 64 hex digits.
const PRINT: &str = "8f36c9ebacffcc249fe6b063db97afa8b17afab3229289810b9388663db4c4d0";

/// `review <PATCH> --head <head> --verdict <verdict> --fingerprint <PRINT>
/// --body-file <the test's body>`.
fn review_args(f: &Forge, head: &str, verdict: &str) -> Vec<String> {
    vv![
        "review",
        PATCH,
        "--head",
        head,
        "--verdict",
        verdict,
        "--fingerprint",
        PRINT,
        "--body-file",
        f.body.display()
    ]
}

fn run_owned(f: &mut Forge, args: Vec<String>) -> (Output, Value) {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    run_args(f, &args)
}

/// The calls that wrote to the forge: a patch's review, or an announcement.
fn writes(f: &Forge) -> Vec<Value> {
    f.calls()
        .iter()
        .map(|c| c["argv"].clone())
        .filter(|argv| argv[0] == "patch" || argv[0] == "sync")
        .collect()
}

#[test]
fn radicle_review_records_on_the_revision_at_the_head() {
    // The head is the second revision of the patch, which the timeline lists
    // after the first. The review is made on that revision, as one message
    // that holds the record and the body as written, then announced.
    for (verdict, flag) in [("accept", "--accept"), ("reject", "--reject")] {
        let mut f = Forge::new();
        f.object_answer(None);
        let body = "The review's first paragraph.\n\n- A second, with a dash.";
        fs::write(&f.body, body).unwrap();
        let record = record_of(verdict, HEAD, PRINT, body);
        f.answer(
            "rad",
            &v![
                "patch",
                "review",
                PATCH,
                "--revision",
                REVISION,
                flag,
                "-m",
                record
            ],
            "",
        );
        f.announce_answer(0);
        let args = review_args(&f, HEAD, verdict);
        let (result, payload) = run_owned(&mut f, args);
        assert_eq!(result.status, 0, "{verdict}: {}", result.stderr);
        assert_eq!(payload, json!({"announced": true}), "{verdict}");
        // The three reads, the review and the announcement, and nothing else.
        let calls = f.calls();
        assert_eq!(calls.len(), 5, "{verdict}: {calls:?}");
        assert_eq!(calls[3]["argv"][0], "patch");
        assert_eq!(calls[3]["argv"][1], "review");
        assert_eq!(
            calls[4]["argv"],
            json!(["sync", "--announce", "--replicas", "1"])
        );
        assert!(f.git_calls().is_empty(), "{verdict}");
    }
}

#[test]
fn a_review_whose_announcement_fails_still_stands() {
    let mut f = Forge::new();
    f.object_answer(None);
    let body = "A body.";
    fs::write(&f.body, body).unwrap();
    f.answer(
        "rad",
        &v![
            "patch",
            "review",
            PATCH,
            "--revision",
            REVISION,
            "--accept",
            "-m",
            record_of("accept", HEAD, PRINT, body)
        ],
        "",
    );
    f.announce_answer(1);
    let args = review_args(&f, HEAD, "accept");
    let (result, payload) = run_owned(&mut f, args);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload, json!({"announced": false}));
}

#[test]
fn radicle_review_refuses_a_moved_head() {
    // The owner, whom the settings list, revised the patch after the factory's
    // last revision: the head is the owner's, and a review of the factory's is
    // never written on it, nor on the owner's revision under the factory's name.
    let mut f = Forge::new();
    f.owners(&[OWNER]);
    f.object_answer(Some(touched_object()));
    let args = review_args(&f, BASE, "accept");
    let (result, payload) = run_owned(&mut f, args);
    assert_eq!(result.status, 3, "{}", result.stderr);
    assert_eq!(payload, json!({"refused": "head-moved"}));
    assert_eq!(writes(&f), Vec::<Value>::new());
}

#[test]
fn a_review_of_a_patch_not_open_is_refused_with_its_status() {
    let mut archived = patch_object();
    archived["state"] = json!({"status": "archived"});
    for (status, obj) in [("merged", merged_object()), ("archived", archived)] {
        let mut f = Forge::new();
        f.object_answer(Some(obj));
        let args = review_args(&f, HEAD, "accept");
        let (result, payload) = run_owned(&mut f, args);
        assert_eq!(result.status, 3, "{status}: {}", result.stderr);
        assert_eq!(payload, json!({"refused": status}));
        assert_eq!(writes(&f), Vec::<Value>::new(), "{status}");
    }
}

#[test]
fn a_review_with_a_malformed_argument_reads_nothing() {
    // Each is a failure of the verb's own, before any read of the forge.
    let mut bad: Vec<(&str, Vec<String>)> = Vec::new();
    let f = Forge::new();
    let mut args = review_args(&f, "abc", "accept");
    bad.push(("a short head", args.clone()));
    args = review_args(&f, HEAD, "approve");
    bad.push(("an unknown verdict", args.clone()));
    args = review_args(&f, HEAD, "accept");
    let at = args.iter().position(|a| a == PRINT).unwrap();
    args[at] = format!("sha256:{PRINT}");
    bad.push(("a prefixed fingerprint", args.clone()));
    args[at] = PRINT[..63].to_string();
    bad.push(("a short fingerprint", args.clone()));
    args[at] = PRINT.to_uppercase();
    bad.push(("an upper-case fingerprint", args.clone()));
    for (what, args) in bad {
        let mut f = Forge::new();
        let (result, payload) = run_owned(&mut f, args);
        assert_eq!(result.status, 1, "{what}: {}", result.stderr);
        let error = payload["error"].as_str().expect("an error");
        assert!(!error.contains("unrecognized"), "{what}: {error}");
        assert_eq!(f.calls(), Vec::<Value>::new(), "{what}");
    }
    // A body file that cannot be read.
    let mut f = Forge::new();
    let mut args = review_args(&f, HEAD, "accept");
    let last = args.len() - 1;
    args[last] = f.root().join("absent.txt").display().to_string();
    let (result, payload) = run_owned(&mut f, args);
    assert_eq!(result.status, 1, "{}", result.stderr);
    let error = payload["error"].as_str().expect("an error");
    assert!(error.contains("absent.txt"), "{error}");
    assert_eq!(f.calls(), Vec::<Value>::new());
}

#[test]
fn radicle_reviews_report_verdict_head_fingerprint_and_author() {
    // Fact 20, captured with rad 1.10.3: a review whose message is the record
    // and a body. The running node is not a delegate, and its review counts.
    let mut f = Forge::new();
    f.comments_answers(
        captured("patch-review-record-and-comments.json"),
        NOBODY,
        &[],
    );
    let (result, payload) = run_args(&mut f, &["reviews", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        payload,
        json!({"reviews": [{
            "verdict": "accept",
            "head": "2ae389e3811eedf256bca64ee05e0a1265088fb5",
            "fingerprint": PRINT,
            "author": NOBODY,
            "counts": true,
        }]})
    );
    // Reads only.
    assert!(f.calls().iter().all(|c| c["tool"] == "rad"));
    assert_eq!(writes(&f), Vec::<Value>::new());
}

#[test]
fn a_radicle_review_before_the_record_has_no_fingerprint() {
    // Fact 10: a review of the trial's, made without the record. It is reported
    // with Radicle's verdict and the head of its revision, and no fingerprint.
    let mut f = Forge::new();
    f.comments_answers(
        captured("patch-comments-reviews-edits.json"),
        TRIAL_FACTORY,
        &[TRIAL_FACTORY, TRIAL_OWNER_FIRST],
    );
    let (result, payload) = run_args(&mut f, &["reviews", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(
        payload,
        json!({"reviews": [{
            "verdict": "reject",
            "head": "60da4128ac6063b890d1ed04053f04cffc38eeb6",
            "fingerprint": Value::Null,
            "author": TRIAL_OWNER_FIRST,
            "counts": true,
        }]})
    );
}

#[test]
fn a_delegate_s_review_counts_and_another_s_does_not() {
    // On one revision: the delegate's capture, and a review by the second
    // device of the owner, which is no delegate and writes the record. Where
    // the author is neither the running node nor a delegate the review does
    // not count, whatever it says.
    let mut obj = captured("patch-comments-reviews-edits.json");
    let revision = obj["timeline"][0].as_str().unwrap().to_string();
    let delegate_review = obj["revisions"][&revision]["reviews"]
        [TRIAL_OWNER_FIRST.strip_prefix("did:key:").unwrap()]
    .clone();
    let mut second = delegate_review.clone();
    second["id"] = json!("e".repeat(40));
    second["author"] = json!({"id": TRIAL_OWNER_SECOND});
    second["verdict"] = json!("accept");
    second["summary"][0]["body"] = json!(record_of(
        "accept",
        "60da4128ac6063b890d1ed04053f04cffc38eeb6",
        PRINT,
        "Not a delegate."
    ));
    obj["revisions"][&revision]["reviews"][TRIAL_OWNER_SECOND.strip_prefix("did:key:").unwrap()] =
        second;
    let mut f = Forge::new();
    f.comments_answers(obj, TRIAL_FACTORY, &[TRIAL_FACTORY, TRIAL_OWNER_FIRST]);
    let (result, payload) = run_args(&mut f, &["reviews", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    let reviews = payload["reviews"].as_array().expect("reviews").clone();
    assert_eq!(reviews.len(), 2, "{payload}");
    let by = |author: &str| {
        reviews
            .iter()
            .find(|r| r["author"] == author)
            .unwrap_or_else(|| panic!("no review by {author}: {payload}"))
            .clone()
    };
    assert_eq!(by(TRIAL_OWNER_FIRST)["counts"], true);
    assert_eq!(by(TRIAL_OWNER_FIRST)["fingerprint"], Value::Null);
    // Its record is read as a record, and does not count.
    let other = by(TRIAL_OWNER_SECOND);
    assert_eq!(other["counts"], false);
    assert_eq!(other["verdict"], "accept");
    assert_eq!(other["fingerprint"], PRINT);
    assert_eq!(other["head"], "60da4128ac6063b890d1ed04053f04cffc38eeb6");
}

#[test]
fn a_summary_that_only_resembles_the_record_has_no_fingerprint() {
    // The record is the review's first line and its fixed paragraph: a body
    // that begins with a review line, written without the record, is no record.
    let mut obj = captured("patch-review-record-and-comments.json");
    let revision = obj["timeline"][0].as_str().unwrap().to_string();
    let node = NOBODY.strip_prefix("did:key:").unwrap();
    obj["revisions"][&revision]["reviews"][node]["summary"][0]["body"] = json!(format!(
        "Review: accept, at {HEAD}, fingerprint sha256:{PRINT}.\n\nNot the fixed paragraph."
    ));
    let mut f = Forge::new();
    f.comments_answers(obj, NOBODY, &[]);
    let (result, payload) = run_args(&mut f, &["reviews", PATCH]);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert_eq!(payload["reviews"][0]["fingerprint"], Value::Null);
    assert_eq!(
        payload["reviews"][0]["head"],
        "2ae389e3811eedf256bca64ee05e0a1265088fb5"
    );
}

const MERGE_LINE: &str = "[autonomy]\nmerge = \"factory\"\n";

/// The merge's prerequisites, so that only the city's line can stop it.
fn mergeable(f: &mut Forge) {
    f.object_answer(None);
    f.identity_answer();
    f.answer("git", &main_push(), "");
    f.object_answer(Some(merged_object()));
    f.announce_answer(0);
}

fn assert_refused(result: &Output, payload: &Value, why: &str) {
    assert_eq!(result.status, 3, "{payload}");
    assert_eq!(payload["refused"], "operator-merge", "{payload}");
    let detail = payload["detail"].as_str().unwrap();
    assert!(
        detail.contains("waits to be merged by the operator"),
        "{detail}"
    );
    assert!(detail.contains(why), "{detail}");
}

#[test]
fn merge_is_refused_without_the_line() {
    for (text, why) in [
        (None, "sets no merge"),
        (
            Some("[channel]\nescalation_ping = \"/p\"\n"),
            "sets no merge",
        ),
        (
            Some("[autonomy]\nmerge = \"factory\"\nmrege = 1\n"),
            "mrege",
        ),
    ] {
        let mut f = Forge::new();
        mergeable(&mut f);
        let file = f.root().join("settings-city/weforge.toml");
        match text {
            Some(text) => fs::write(&file, text).unwrap(),
            None => fs::remove_file(&file).unwrap(),
        }
        let (result, payload) = run_args(&mut f, &["merge", PATCH]);
        assert_refused(&result, &payload, why);
        assert!(f.pushes().is_empty());
    }
    let mut f = Forge::new();
    mergeable(&mut f);
    f.env.remove("GC_CITY");
    let (result, payload) = run_args(&mut f, &["merge", PATCH]);
    assert_refused(&result, &payload, "no city");
    assert!(f.pushes().is_empty());
}

#[test]
fn merge_runs_with_the_line() {
    // The city from `GC_CITY`, and the same city named by `--city`.
    let mut f = Forge::new();
    mergeable(&mut f);
    let city = f.env.remove("GC_CITY").unwrap();
    let (result, payload) = run_args(&mut f, &["merge", PATCH, "--city", &city]);
    assert_eq!(result.status, 0, "{payload}");
    assert_eq!(payload["merged_commit"], HEAD);
}

#[test]
fn a_variable_or_argument_naming_the_merge_changes_nothing() {
    let mut f = Forge::new();
    mergeable(&mut f);
    fs::remove_file(f.root().join("settings-city/weforge.toml")).unwrap();
    for name in [
        "WEFORGE_AUTONOMY_MERGE",
        "WEFORGE_FORGE_MERGE",
        "WEFORGE_MERGE",
    ] {
        f.env.insert(name.into(), "factory".into());
    }
    let (result, payload) = run_args(&mut f, &["merge", PATCH]);
    assert_refused(&result, &payload, "sets no merge");
    let (result, payload) = run_args(&mut f, &["merge", PATCH, "--merge", "factory"]);
    assert_eq!(result.status, 1, "{payload}");
    assert!(f.pushes().is_empty());
}

#[test]
fn the_refusal_comes_before_any_forge_call() {
    let mut f = Forge::new();
    mergeable(&mut f);
    fs::remove_file(f.root().join("settings-city/weforge.toml")).unwrap();
    let (result, _) = run_args(&mut f, &["merge", PATCH]);
    assert_eq!(result.status, 3);
    assert!(f.calls().is_empty(), "{:?}", f.calls());
}

#[test]
fn push_ref_refuses_the_default_branch_and_names_merge() {
    let mut f = Forge::new();
    f.identity_answer();
    let (result, payload) = run_args(&mut f, &["push-ref", "refs/heads/main"]);
    assert_eq!(result.status, 3, "{payload}");
    let refused = payload["refused"].as_str().unwrap();
    assert!(refused.contains("default-branch"), "{payload}");
    assert!(refused.contains("`merge`"), "{payload}");
    assert!(f.pushes().is_empty(), "{:?}", f.pushes());
}

#[test]
fn push_ref_still_pushes_another_branch() {
    let mut f = Forge::new();
    f.identity_answer();
    let push = vv![
        "push",
        "-o",
        "no-sync",
        "rad",
        "refs/heads/side:refs/heads/side"
    ];
    f.answer("git", &push, "");
    f.announce_answer(0);
    let (result, payload) = run_args(&mut f, &["push-ref", "refs/heads/side"]);
    assert_eq!(result.status, 0, "{payload}");
    assert_eq!(f.pushes().len(), 1);
}

fn described(revision: &mut Value, texts: &[&str]) {
    revision["description"] = texts
        .iter()
        .enumerate()
        .map(|(at, text)| json!({"author": AUTHOR, "timestamp": at, "body": text}))
        .collect();
}

#[test]
fn state_reports_the_revision_s_base_the_title_and_the_description() {
    let later = "b".repeat(40);
    for merged in [false, true] {
        let mut obj = if merged {
            merged_object()
        } else {
            patch_object()
        };
        // The description is the first revision's as last edited; the base is
        // the head revision's.
        described(&mut obj["revisions"][PATCH], &["As opened", "As edited"]);
        described(&mut obj["revisions"][REVISION], &["Round two"]);
        obj["revisions"][REVISION]["base"] = json!(later);
        let mut f = Forge::new();
        f.object_answer(Some(obj));
        let (result, payload) = run_args(&mut f, &["state", PATCH]);
        assert_eq!(result.status, 0, "{payload}");
        assert_eq!(payload["base"], later);
        assert_eq!(
            payload["title"],
            "Read the service enabled switch in method.toml"
        );
        assert_eq!(payload["description"], "As edited");
    }
}

#[test]
fn wait_on_radicle_returns_at_once() {
    let mut f = Forge::new();
    // One reading is answered; a second would be an unexpected command.
    f.object_answer(None);
    let (result, payload) = run_args(&mut f, &["state", PATCH, "--wait=30s"]);
    assert_eq!(result.status, 0, "{payload}");
    assert_eq!(payload["ci"], "none");
}

#[test]
fn todays_callers_are_served_unchanged() {
    let answers = |f: &mut Forge, args: &[&str], expected: Value| {
        let (result, payload) = run_args(f, args);
        assert_eq!(result.status, 0, "{args:?}: {payload}");
        for (field, value) in expected.as_object().unwrap() {
            assert_eq!(&payload[field], value, "{args:?}: {field}");
        }
    };
    let mut f = Forge::new();
    f.identity_answer();
    answers(
        &mut f,
        &["default-branch"],
        json!({"branch": "main", "head": BASE}),
    );

    let mut f = Forge::new();
    f.object_answer(None);
    answers(
        &mut f,
        &["state", PATCH],
        json!({"status": "open", "head": HEAD, "merged_commit": null, "ci": "none"}),
    );

    let merged = json!({"status": "merged", "head": HEAD, "merged_commit": HEAD, "ci": "none"});
    let mut f = Forge::new();
    f.object_answer(Some(merged_object()));
    answers(&mut f, &["state", PATCH], merged);

    let mut f = Forge::new();
    f.object_answer(Some(merged_object()));
    answers(&mut f, &["merge", PATCH], json!({"merged_commit": HEAD}));
}

#[test]
fn propose_ignores_a_branch_on_radicle() {
    let calls = |extra: &[&str]| {
        let mut f = Forge::new();
        f.answer(
            "git",
            &v!["rev-parse", "--verify", format!("{BASE}^{{commit}}")],
            &format!("{BASE}\n"),
        );
        let push = [
            vv!["push", "-o", "no-sync", "-o", format!("patch.base={BASE}")],
            message_options(),
            vv!["rad", format!("{HEAD}:refs/patches")],
        ]
        .concat();
        f.answer_full("git", &push, "", &format!("Patch {PATCH} opened\n"), 0);
        f.answer("rad", &v!["patch", "set", PATCH], "");
        f.announce_answer(0);
        let args = f.propose_args(extra);
        let (result, payload) = go(&mut f, &args, &[], Repo::Default);
        assert_eq!(result.status, 0, "{payload} {}", result.stderr);
        let calls: Vec<(Value, Value)> = f
            .calls()
            .iter()
            .map(|call| (call["tool"].clone(), call["argv"].clone()))
            .collect();
        (payload, calls)
    };
    let without = calls(&[]);
    assert!(without.1.iter().any(|(_, argv)| argv[0] == "push"));
    assert_eq!(calls(&["--branch", "topic"]), without);
}

#[test]
fn merge_of_another_head_is_refused_on_radicle() {
    let mut f = Forge::new();
    f.object_answer(None);
    let (result, payload) = run_args(&mut f, &["merge", PATCH, "--head", OLD]);
    assert_eq!(result.status, 3, "{payload}");
    assert_eq!(payload, json!({"refused": "head-moved"}));
    assert!(f.pushes().is_empty());
}

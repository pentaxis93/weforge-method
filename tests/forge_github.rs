//! The GitHub adapter, exercised through the program with strict gh/git
//! subprocess fixtures. No test reaches GitHub.
// The calls a test expects are written as lists, borrowed where one is asked for.
#![allow(clippy::useless_vec)]
mod support;

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::fd::OwnedFd;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use support::{Harness, SenderPlace, at_remote};
use weforge_method::process::{Output, run};

/// A stand-in for the App's token: it authenticates nowhere.
const TOKEN: &str = "ghs_not-a-real-token";
const NOW: &str = "2026-11-12T00:00:00Z";
const EXPIRY: &str = "2026-11-12T01:00:00Z";

const HEAD: &str = "ba7adc9dad92e2bbcd3363d50afffc0aaff7ea9a";
const OTHER: &str = "8234d18005df5e96cc52971d8c2ba1f8eb593589";
const BASE: &str = "35663d80278cd2963e4e067ccd05ee909e5ccbc2";

const ADDRESS: &str = "https://github.com/octo-owner/scratch.git";
const REPO: &str = "repos/octo-owner/scratch";
const BOT_ID: u64 = 990_001;

macro_rules! v {
    ($($x:expr),* $(,)?) => { vec![$(($x).to_string()),*] };
}

fn fixture(name: &str) -> String {
    fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/github")
            .join(name),
    )
    .unwrap_or_else(|error| panic!("{name}: {error}"))
}

/// A git call that reaches GitHub, as every one of them begins.
fn remote(rest: &[&str]) -> Vec<String> {
    let mut args = v![
        "-c",
        "credential.helper=",
        "-c",
        "credential.helper=!gh auth git-credential",
        "-c",
        "core.askPass=",
        "-c",
        "protocol.allow=never",
        "-c",
        "protocol.https.allow=always",
        "-c",
        "http.extraHeader=",
        "-c",
        "core.hooksPath=/dev/null"
    ];
    args.extend(rest.iter().map(|arg| arg.to_string()));
    args
}

fn origin_args() -> Vec<String> {
    v!["config", "--get", "remote.origin.url"]
}

fn guard_args() -> Vec<String> {
    v![
        "config",
        "--show-scope",
        "--name-only",
        "--get-regexp",
        r"^(url|http|credential)\.|^core\.askpass$"
    ]
}

struct Forge {
    h: Harness,
    repo: PathBuf,
    fixtures: PathBuf,
    answers: BTreeMap<String, Vec<Value>>,
    env: HashMap<String, String>,
    token_file: PathBuf,
}

impl Forge {
    /// A checkout of a project on GitHub, with settings and a current token,
    /// whose `origin` is not yet answered.
    fn bare() -> Forge {
        let h = Harness::new();
        let root = h.root.path().canonicalize().unwrap();
        let repo = root.join("repo");
        fs::create_dir_all(repo.join(".git")).unwrap();
        fs::create_dir_all(repo.join(".weforge")).unwrap();
        fs::write(
            repo.join(".weforge/config.toml"),
            "[forge]\nname = \"github\"\n",
        )
        .unwrap();
        h.link("gh");
        h.link("git");
        let fixtures = root.join("fixtures.json");
        let token_file = root.join("token");
        let settings = root.join("github.toml");
        fs::write(
            &settings,
            format!(
                "client_id = \"Iv23liSCRATCH\"\ninstallation_id = 880001\nslug = \"octo-owner-weforge\"\n\
                 bot_login = \"octo-owner-weforge[bot]\"\nbot_id = {BOT_ID}\nowner_id = 770001\n\
                 owner_login = \"octo-owner\"\nkey_path = \"/nonexistent/app-key.pem\"\n\
                 token_file = {:?}\n",
                token_file.display().to_string()
            ),
        )
        .unwrap();
        fs::write(&token_file, format!("{TOKEN}\n{EXPIRY}\n")).unwrap();
        let mut env = h.env();
        env.insert("STUB_LOG".into(), h.log.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixtures.display().to_string());
        env.insert("STUB_TOKEN".into(), TOKEN.into());
        // A city whose owner set the merge line.
        let city = root.join("settings-city");
        fs::create_dir(&city).unwrap();
        fs::write(
            city.join("weforge.toml"),
            "[autonomy]\nmerge = \"factory\"\n",
        )
        .unwrap();
        support::scopes(&city);
        env.insert("GC_CITY".into(), city.display().to_string());
        env.insert(
            "WEFORGE_GITHUB_SETTINGS".into(),
            settings.display().to_string(),
        );
        env.insert("WEFORGE_NOW".into(), NOW.into());
        Forge {
            h,
            repo,
            fixtures,
            answers: BTreeMap::new(),
            env,
            token_file,
        }
    }

    /// [`Forge::bare`] with `origin` naming the scratch repository.
    fn new() -> Forge {
        let mut f = Forge::bare();
        f.origin(ADDRESS);
        f
    }

    fn root(&self) -> PathBuf {
        self.h.root.path().canonicalize().unwrap()
    }

    fn origin(&mut self, url: &str) {
        self.answer("git", &origin_args(), &format!("{url}\n"));
    }

    fn reply(&mut self, tool: &str, args: &[String], stdout: &str, stderr: &str, code: i64) {
        self.answers
            .entry(serde_json::to_string(&(tool, args)).unwrap())
            .or_default()
            .push(json!({"stdout": stdout, "stderr": stderr, "code": code}));
    }

    fn answer(&mut self, tool: &str, args: &[String], stdout: &str) {
        self.reply(tool, args, stdout, "", 0);
    }

    /// The check of the checkout's own configuration, which finds nothing.
    fn guard(&mut self) {
        self.reply("git", &guard_args(), "", "", 1);
    }

    fn api(&mut self, path: &str, body: &str) {
        self.answer("gh", &v!["api", "-X", "GET", path], body);
    }

    /// An HTTP refusal as `gh api` gives it.
    fn api_refuses(&mut self, args: &[String], code: u16, message: &str) {
        let body = json!({"message": message, "status": code.to_string()}).to_string();
        self.reply(
            "gh",
            args,
            &body,
            &format!("gh: {message} (HTTP {code})\n"),
            1,
        );
    }

    fn installation(&mut self, repositories: &[&str]) {
        let repositories: Vec<Value> = repositories
            .iter()
            .map(|name| json!({"full_name": name}))
            .collect();
        self.answer(
            "gh",
            &v![
                "api",
                "-X",
                "GET",
                "installation/repositories",
                "--paginate",
                "--slurp"
            ],
            &json!([{"total_count": repositories.len(), "repositories": repositories}]).to_string(),
        );
    }

    /// The answers of one `default-branch` after `origin`.
    fn default_branch(&mut self) {
        self.api(REPO, &fixture("repo.json"));
        self.guard();
        self.answer(
            "git",
            &remote(&[
                "fetch",
                "--no-tags",
                ADDRESS,
                "refs/heads/main:refs/weforge/default-branch/main",
            ]),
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

    fn run_env(&mut self, args: &[&str], extra: &[(&str, &str)]) -> (Output, Value) {
        let repo = self.repo.clone();
        let mut argv: Vec<OsString> = vec!["--repo".into(), repo.clone().into()];
        argv.extend(args.iter().map(OsString::from));
        self.run_in(&repo, argv, extra)
    }

    /// Run the program in `dir` with `argv` as it is.
    fn run_in(
        &mut self,
        dir: &Path,
        argv: Vec<OsString>,
        extra: &[(&str, &str)],
    ) -> (Output, Value) {
        fs::write(
            &self.fixtures,
            serde_json::to_string(&self.answers).unwrap(),
        )
        .unwrap();
        let mut env: HashMap<OsString, OsString> =
            self.env.iter().map(|(k, v)| (k.into(), v.into())).collect();
        for (k, v) in extra {
            env.insert((*k).into(), (*v).into());
        }
        let all: Vec<i32> = (1..=255).collect();
        let result = run(
            env!("CARGO_BIN_EXE_weforge-forge").as_ref(),
            &argv,
            dir,
            &env,
            &all,
        )
        .expect("the forge ran");
        let payload = serde_json::from_str(&result.stdout)
            .unwrap_or_else(|_| panic!("{:?} {:?}", result.stdout, result.stderr));
        // The answers the run took are gone from the file.
        self.answers = serde_json::from_str(&fs::read_to_string(&self.fixtures).unwrap()).unwrap();
        invariants(&self.h.calls());
        (result, payload)
    }

    fn run(&mut self, args: &[&str]) -> (Output, Value) {
        self.run_env(args, &[])
    }

    /// A run that succeeds.
    fn ok(&mut self, args: &[&str]) -> Value {
        let (result, payload) = self.run(args);
        assert_eq!(result.status, 0, "{payload} {}", result.stderr);
        payload
    }

    /// A run that fails with an error.
    fn error(&mut self, args: &[&str]) -> String {
        let (result, payload) = self.run(args);
        assert_eq!(result.status, 1, "{payload} {}", result.stderr);
        payload["error"].as_str().expect("an error").to_string()
    }

    /// A run that is refused.
    fn refused(&mut self, args: &[&str]) -> Value {
        let (result, payload) = self.run(args);
        assert_eq!(result.status, 3, "{payload} {}", result.stderr);
        payload
    }

    fn calls(&self) -> Vec<Value> {
        self.h.calls()
    }

    fn argv(&self, tool: &str) -> Vec<Vec<String>> {
        self.calls()
            .iter()
            .filter(|call| call["tool"] == tool)
            .map(|call| serde_json::from_value(call["argv"].clone()).unwrap())
            .collect()
    }

    /// The git calls that reach GitHub, without their common options.
    fn remote_calls(&self) -> Vec<Vec<String>> {
        let prefix = remote(&[]);
        self.argv("git")
            .into_iter()
            .filter(|argv| argv.starts_with(&prefix))
            .map(|argv| argv[prefix.len()..].to_vec())
            .collect()
    }
}

/// What holds of every run's calls: a call that reaches GitHub uses gh's
/// helper alone and names the HTTPS address, and no argument carries a token.
fn invariants(calls: &[Value]) {
    let prefix = remote(&[]);
    for call in calls {
        let argv: Vec<String> = serde_json::from_value(call["argv"].clone()).unwrap();
        for arg in &argv {
            for secret in ["ghs_", "github_pat_", "GH_TOKEN", "oauth"] {
                assert!(!arg.contains(secret), "an argument holds a token: {argv:?}");
            }
        }
        if call["tool"] == "git"
            && argv
                .iter()
                .any(|a| ["push", "fetch", "ls-remote"].contains(&a.as_str()))
        {
            assert!(argv.starts_with(&prefix), "{argv:?}");
            assert!(argv.iter().any(|a| a == ADDRESS), "{argv:?}");
            assert!(!argv.iter().any(|a| a == "origin"), "{argv:?}");
        }
    }
}

#[test]
fn the_remote_names_the_repository_in_each_form() {
    for url in [
        ADDRESS,
        "https://github.com/octo-owner/scratch",
        "https://github.com/octo-owner/scratch/",
        "git@github.com:octo-owner/scratch.git",
        "git@github.com:octo-owner/scratch",
        "ssh://git@github.com/octo-owner/scratch.git",
    ] {
        let mut f = Forge::bare();
        f.origin(url);
        f.default_branch();
        assert_eq!(
            f.ok(&["default-branch"]),
            json!({"branch": "main", "head": BASE}),
            "{url}"
        );
        assert_eq!(f.argv("gh"), vec![v!["api", "-X", "GET", REPO]]);
        assert_eq!(f.remote_calls()[0][2], ADDRESS);
    }
}

#[test]
fn a_remote_off_github_is_an_error() {
    for url in [
        "https://gitlab.com/octo-owner/scratch.git",
        "git@gitlab.com:octo-owner/scratch.git",
        "rad://z2LuffJQq988nTwt4xePkdaD8kpYE",
        "https://github.com/octo-owner",
        "https://github.com/octo-owner/scratch/tree/main",
    ] {
        let mut f = Forge::bare();
        f.origin(url);
        assert_eq!(
            f.error(&["default-branch"]),
            format!("the origin remote does not point at github.com: {url}")
        );
        assert!(f.argv("gh").is_empty());
    }
}

#[test]
fn a_checkout_without_origin_is_an_error() {
    let mut f = Forge::bare();
    f.reply("git", &origin_args(), "", "", 1);
    assert_eq!(
        f.error(&["default-branch"]),
        "the checkout has no origin remote"
    );
}

#[test]
fn a_remote_with_credentials_is_refused_without_being_printed() {
    for url in [
        "https://someone:hunter2@github.com/octo-owner/scratch.git",
        "https://hunter2@github.com/octo-owner/scratch.git",
        "ssh://git:hunter2@github.com/octo-owner/scratch.git",
        "someone@github.com:octo-owner/scratch.git",
    ] {
        let mut f = Forge::bare();
        f.origin(url);
        assert_eq!(
            f.error(&["default-branch"]),
            "the origin remote carries credentials"
        );
    }
}

#[test]
fn every_git_call_that_reaches_github_uses_ghs_helper_alone() {
    // `invariants` holds of every run; this one makes each kind of call.
    let mut f = Forge::new();
    f.guard();
    f.answer(
        "git",
        &remote(&["ls-remote", ADDRESS, "refs/dolt/data"]),
        &format!("{BASE}\trefs/dolt/data\n"),
    );
    f.answer(
        "git",
        &v!["rev-parse", "--verify", "refs/dolt/data^{commit}"],
        &format!("{HEAD}\n"),
    );
    f.answer(
        "git",
        &remote(&[
            "push",
            &format!("--force-with-lease=refs/dolt/data:{BASE}"),
            ADDRESS,
            "refs/dolt/data:refs/dolt/data",
        ]),
        "",
    );
    f.answer(
        "git",
        &remote(&["ls-remote", ADDRESS, "refs/dolt/data"]),
        &format!("{HEAD}\trefs/dolt/data\n"),
    );
    f.ok(&["push-ref", "refs/dolt/data", "--lease", BASE]);
    assert_eq!(f.remote_calls().len(), 3);
    // The checkout's configuration is checked once, before the first of them.
    let git = f.argv("git");
    assert_eq!(git.iter().filter(|a| **a == guard_args()).count(), 1);
    let guard = git.iter().position(|a| *a == guard_args()).unwrap();
    let first = git
        .iter()
        .position(|a| a.starts_with(&remote(&[])))
        .unwrap();
    assert!(guard < first);
}

#[test]
fn no_call_carries_a_token() {
    let mut f = Forge::new();
    f.default_branch();
    f.ok(&["default-branch"]);
    assert_eq!(f.calls().len(), 5);
    // `invariants` has read every argument.
}

#[test]
fn the_token_reaches_gh_by_the_environment_alone() {
    let mut f = Forge::new();
    f.default_branch();
    let (result, _) = f.run_env(
        &["default-branch"],
        &[
            ("GITHUB_TOKEN", "a person's"),
            ("GH_ENTERPRISE_TOKEN", "a person's"),
            ("GH_TOKEN", "a person's"),
            ("GIT_DIR", "/elsewhere"),
            ("GH_DEBUG", "api"),
            ("GIT_TRACE", "1"),
            ("GIT_ASKPASS", "/bin/askpass"),
            ("SSH_ASKPASS", "/bin/askpass"),
            ("GIT_CONFIG_COUNT", "1"),
            ("GIT_CONFIG_PARAMETERS", "'a=b'"),
            ("GH_CONFIG_DIR", "/a/person"),
            ("GH_HOST", "example.com"),
        ],
    );
    assert_eq!(result.status, 0, "{}", result.stdout);
    let calls = f.calls();
    assert_eq!(calls.len(), 5);
    for call in calls {
        let auth = &call["auth"];
        assert_eq!(auth["token_matches"], true, "{call}");
        assert_eq!(auth["others"], json!([]), "{call}");
        assert_eq!(auth["gh_host"], "github.com");
        assert_eq!(auth["git_config_global"], "/dev/null");
        assert_eq!(auth["git_config_nosystem"], "1");
        assert!(
            auth["gh_config_dir"]
                .as_str()
                .unwrap()
                .ends_with("/.local/state/weforge/gh"),
            "{auth}"
        );
    }
}

#[test]
fn a_token_in_a_child_s_error_is_not_printed() {
    let mut f = Forge::new();
    f.reply(
        "gh",
        &v!["api", "-X", "GET", REPO],
        "",
        &format!("cannot send {TOKEN} there\n"),
        4,
    );
    let error = f.error(&["default-branch"]);
    assert_eq!(error, "cannot send <token> there");

    let mut f = Forge::new();
    f.guard();
    f.reply(
        "git",
        &remote(&["push", ADDRESS, "refs/dolt/data:refs/dolt/data"]),
        "",
        &format!("fatal: unable to use {TOKEN}\n"),
        128,
    );
    let (result, payload) = f.run(&["push-ref", "refs/dolt/data"]);
    assert_eq!(result.status, 1);
    let error = payload["error"].as_str().unwrap();
    assert!(error.contains("unable to use <token>"), "{error}");
    assert!(!result.stdout.contains(TOKEN) && !result.stderr.contains(TOKEN));
}

#[test]
fn a_token_in_its_last_minute_is_expired() {
    for (expiry, expired) in [
        ("2026-11-12T00:00:59Z", true),
        ("2026-11-12T00:01:00Z", true),
        ("2026-11-12T00:01:01Z", false),
    ] {
        let mut f = Forge::new();
        fs::write(&f.token_file, format!("{TOKEN}\n{expiry}\n")).unwrap();
        if expired {
            let error = f.error(&["default-branch"]);
            assert!(error.contains("expired"), "{error}");
            assert!(error.contains("weforge-github-token"), "{error}");
        } else {
            f.default_branch();
            f.ok(&["default-branch"]);
        }
    }
}

#[test]
fn a_missing_unreadable_or_expired_token_is_an_error_naming_the_minter() {
    let check = |f: &mut Forge| {
        let error = f.error(&["default-branch"]);
        assert!(error.contains("weforge-github-token"), "{error}");
        assert!(
            error.contains(&f.token_file.display().to_string()),
            "{error}"
        );
        assert!(!error.contains(TOKEN), "{error}");
        assert!(f.argv("gh").is_empty());
    };
    let mut f = Forge::new();
    fs::remove_file(&f.token_file).unwrap();
    check(&mut f);
    for text in [
        String::new(),
        format!("{TOKEN}\n"),
        format!("{TOKEN}\nsoon\n"),
        format!("\n{EXPIRY}\n"),
        format!("{TOKEN}\n2026-11-11T23:00:00Z\n"),
    ] {
        let mut f = Forge::new();
        fs::write(&f.token_file, text).unwrap();
        check(&mut f);
    }
    let mut f = Forge::new();
    fs::set_permissions(&f.token_file, fs::Permissions::from_mode(0o000)).unwrap();
    // The superuser reads a file of any mode.
    if fs::read(&f.token_file).is_err() {
        check(&mut f);
    }
}

#[test]
fn the_owners_stored_login_is_never_read() {
    let mut f = Forge::new();
    let home = f.root().join("home");
    fs::create_dir_all(home.join(".config/gh")).unwrap();
    fs::write(
        home.join(".config/gh/hosts.yml"),
        "github.com:\n    user: the-owner\n",
    )
    .unwrap();
    f.default_branch();
    let (result, _) = f.run_env(&["default-branch"], &[("HOME", home.to_str().unwrap())]);
    assert_eq!(result.status, 0, "{}", result.stdout);
    for call in f.calls() {
        assert_eq!(call["auth"]["token_matches"], true);
        let dir = call["auth"]["gh_config_dir"].as_str().unwrap();
        assert!(!dir.starts_with(home.to_str().unwrap()), "{dir}");
        assert!(dir.ends_with("/.local/state/weforge/gh"), "{dir}");
    }
}

#[test]
fn a_repository_outside_the_installation_is_not_installed() {
    let mut f = Forge::new();
    f.api_refuses(&v!["api", "-X", "GET", REPO], 404, "Not Found");
    f.installation(&["octo-owner/another"]);
    assert_eq!(
        f.refused(&["default-branch"]),
        json!({"refused": "not-installed", "message":
            "octo-owner/scratch is not in the App's installation; add it in the App's settings"})
    );

    // A repository the installation holds keeps GitHub's own answer.
    let mut f = Forge::new();
    f.api_refuses(&v!["api", "-X", "GET", REPO], 404, "Not Found");
    f.installation(&["Octo-Owner/Scratch"]);
    assert!(
        f.error(&["default-branch"])
            .contains("Not Found (HTTP 404)")
    );

    // A git call refused as not found is checked the same way.
    let mut f = Forge::new();
    f.guard();
    f.reply(
        "git",
        &remote(&["push", ADDRESS, "refs/dolt/data:refs/dolt/data"]),
        "",
        "remote: Repository not found.\nfatal: repository not found\n",
        128,
    );
    f.installation(&[]);
    assert_eq!(
        f.refused(&["push-ref", "refs/dolt/data"])["refused"],
        "not-installed"
    );
}

#[test]
fn no_person_s_git_configuration_reaches_a_remote_call() {
    let mut f = Forge::new();
    let global = f.root().join("gitconfig");
    fs::write(
        &global,
        "[url \"git@github.com:\"]\n\tinsteadOf = https://github.com/\n\
         [http]\n\textraHeader = Authorization: basic nothing\n",
    )
    .unwrap();
    f.default_branch();
    let (result, _) = f.run_env(
        &["default-branch"],
        &[
            ("GIT_CONFIG_GLOBAL", global.to_str().unwrap()),
            ("GIT_ASKPASS", "/bin/askpass"),
        ],
    );
    assert_eq!(result.status, 0, "{}", result.stdout);
    assert!(!f.remote_calls().is_empty());
    for call in f.calls() {
        assert_eq!(call["auth"]["git_config_global"], "/dev/null");
        assert_eq!(call["auth"]["git_config_nosystem"], "1");
        assert_eq!(call["auth"]["others"], json!([]));
    }
}

#[test]
fn a_checkout_that_sets_an_insteadof_a_header_a_helper_or_an_askpass_is_an_error_naming_it() {
    for (scope, key) in [
        ("local", "url.git@github.com:.insteadof"),
        ("local", "http.https://github.com/.extraheader"),
        ("worktree", "credential.helper"),
        ("local", "core.askpass"),
    ] {
        let mut f = Forge::new();
        f.api(REPO, &fixture("repo.json"));
        f.answer("git", &guard_args(), &format!("{scope}\t{key}\n"));
        assert_eq!(
            f.error(&["default-branch"]),
            format!(
                "the checkout's own git configuration sets {key}, which changes how git reaches GitHub"
            )
        );
        assert!(f.remote_calls().is_empty());
    }
    // A setting of another scope is not the checkout's.
    let mut f = Forge::new();
    f.api(REPO, &fixture("repo.json"));
    f.answer("git", &guard_args(), "command\tcredential.helper\n");
    f.answer(
        "git",
        &remote(&[
            "fetch",
            "--no-tags",
            ADDRESS,
            "refs/heads/main:refs/weforge/default-branch/main",
        ]),
        "",
    );
    f.answer(
        "git",
        &v![
            "rev-parse",
            "--verify",
            "refs/weforge/default-branch/main^{commit}"
        ],
        &format!("{BASE}\n"),
    );
    f.ok(&["default-branch"]);
}

#[test]
fn the_adapter_restores_home_and_path_for_gh() {
    let mut f = Forge::new();
    let root = f.root();
    let runtime = root.join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    let profile = root.join("fake-nix-profile/bin");
    fs::create_dir_all(&profile).unwrap();
    for tool in ["gh", "git"] {
        symlink(f.h.bin.join(tool), profile.join(tool)).unwrap();
    }
    f.env.remove("HOME");
    f.env.insert("PATH".into(), runtime.display().to_string());
    f.env.insert(
        "WEFORGE_NIX_PROFILE_BINS".into(),
        profile.display().to_string(),
    );
    f.default_branch();
    f.ok(&["default-branch"]);
    for call in f.calls() {
        assert!(call["home"].as_str().is_some_and(|home| !home.is_empty()));
    }
}

#[test]
fn default_branch_asks_github_and_fetches_the_branch() {
    let mut f = Forge::new();
    f.default_branch();
    assert_eq!(
        f.ok(&["default-branch"]),
        json!({"branch": "main", "head": BASE})
    );
    assert_eq!(f.argv("gh"), vec![v!["api", "-X", "GET", REPO]]);
    assert_eq!(
        f.remote_calls(),
        vec![v![
            "fetch",
            "--no-tags",
            ADDRESS,
            "refs/heads/main:refs/weforge/default-branch/main"
        ]]
    );
}

#[test]
fn push_ref_pushes_exactly_that_ref() {
    let mut f = Forge::new();
    f.guard();
    f.reply(
        "git",
        &remote(&["push", ADDRESS, "refs/dolt/data:refs/dolt/data"]),
        "",
        &fixture("push-new.err"),
        0,
    );
    assert_eq!(
        f.ok(&["push-ref", "refs/dolt/data"]),
        json!({"announced": true})
    );
    assert_eq!(
        f.remote_calls(),
        vec![v!["push", ADDRESS, "refs/dolt/data:refs/dolt/data"]]
    );
    assert!(f.argv("gh").is_empty());
}

#[test]
fn a_push_to_the_default_branch_is_refused() {
    let mut f = Forge::new();
    f.api(REPO, &fixture("repo.json"));
    assert_eq!(
        f.refused(&["push-ref", "refs/heads/main"]),
        json!({"refused": "default-branch: only `merge` moves it"})
    );
    assert!(f.remote_calls().is_empty());

    // Another branch is pushed.
    let mut f = Forge::new();
    f.api(REPO, &fixture("repo.json"));
    f.guard();
    f.answer(
        "git",
        &remote(&["push", ADDRESS, "refs/heads/topic:refs/heads/topic"]),
        "",
    );
    f.ok(&["push-ref", "refs/heads/topic"]);
}

#[test]
fn a_plain_push_that_is_not_a_fast_forward_is_target_moved() {
    let mut f = Forge::new();
    f.guard();
    f.reply(
        "git",
        &remote(&["push", ADDRESS, "refs/dolt/data:refs/dolt/data"]),
        "",
        &fixture("push-non-fast-forward.err"),
        1,
    );
    assert_eq!(
        f.refused(&["push-ref", "refs/dolt/data"]),
        json!({"refused": "target-moved"})
    );
}

/// `ls-remote` of `refs/dolt/data` answering `held`, or nothing.
fn holds(f: &mut Forge, held: Option<&str>) {
    f.answer(
        "git",
        &remote(&["ls-remote", ADDRESS, "refs/dolt/data"]),
        &held
            .map(|sha| format!("{sha}\trefs/dolt/data\n"))
            .unwrap_or_default(),
    );
}

fn leased_push(f: &mut Forge, lease: &str, stderr: &str, code: i64) {
    f.answer(
        "git",
        &v!["rev-parse", "--verify", "refs/dolt/data^{commit}"],
        &format!("{HEAD}\n"),
    );
    f.reply(
        "git",
        &remote(&[
            "push",
            &format!("--force-with-lease=refs/dolt/data:{lease}"),
            ADDRESS,
            "refs/dolt/data:refs/dolt/data",
        ]),
        "",
        stderr,
        code,
    );
}

/// The commit `ls-remote.txt` captured at `refs/dolt/data`.
fn captured_hold() -> String {
    fixture("ls-remote.txt")
        .split_whitespace()
        .next()
        .unwrap()
        .to_string()
}

#[test]
fn a_lease_replaces_what_github_holds_and_reads_it_back() {
    let held = captured_hold();
    let mut f = Forge::new();
    f.guard();
    f.answer(
        "git",
        &remote(&["ls-remote", ADDRESS, "refs/dolt/data"]),
        &fixture("ls-remote.txt"),
    );
    leased_push(&mut f, &held, &fixture("push-lease.err"), 0);
    holds(&mut f, Some(HEAD));
    assert_eq!(
        f.ok(&["push-ref", "refs/dolt/data", "--lease", &held]),
        json!({"announced": true, "replaced": held})
    );

    // A push that the ref does not show is not reported as done.
    let mut f = Forge::new();
    f.guard();
    holds(&mut f, Some(&held));
    leased_push(&mut f, &held, "", 0);
    holds(&mut f, Some(&held));
    assert_eq!(
        f.error(&["push-ref", "refs/dolt/data", "--lease", &held]),
        "push succeeded but the forge did not confirm the replaced ref"
    );
}

#[test]
fn a_stale_lease_is_refused_with_what_github_holds() {
    let mut f = Forge::new();
    f.guard();
    holds(&mut f, Some(OTHER));
    assert_eq!(
        f.refused(&["push-ref", "refs/dolt/data", "--lease", BASE]),
        json!({"refused": "stale-lease", "held": OTHER})
    );
    assert_eq!(f.remote_calls().len(), 1);
}

#[test]
fn a_lease_on_an_absent_ref_is_stale_with_none() {
    let mut f = Forge::new();
    f.guard();
    holds(&mut f, None);
    assert_eq!(
        f.refused(&["push-ref", "refs/dolt/data", "--lease", BASE]),
        json!({"refused": "stale-lease", "held": null})
    );
}

#[test]
fn a_ref_moved_between_reading_and_pushing_is_a_stale_lease() {
    let mut f = Forge::new();
    f.guard();
    holds(&mut f, Some(BASE));
    leased_push(&mut f, BASE, &fixture("push-stale-lease.err"), 1);
    holds(&mut f, Some(OTHER));
    assert_eq!(
        f.refused(&["push-ref", "refs/dolt/data", "--lease", BASE]),
        json!({"refused": "stale-lease", "held": OTHER})
    );
}

#[test]
fn a_lease_on_a_branch_is_refused() {
    let mut f = Forge::new();
    assert_eq!(
        f.error(&["push-ref", "refs/heads/topic", "--lease", BASE]),
        "a lease is refused for a branch, which only a merge moves"
    );
    assert!(f.remote_calls().is_empty());
    let mut f = Forge::new();
    assert_eq!(
        f.error(&["push-ref", "refs/dolt/data", "--lease", "abc"]),
        "a lease must be a full commit SHA"
    );
    let mut f = Forge::new();
    assert_eq!(f.error(&["push-ref", "main"]), "invalid ref: main");
}

// `state`, against a real repository standing in for GitHub: every call that
// reaches GitHub is made on it, and `gh`'s answers are the captures.

const PULL: &str = "repos/octo-owner/scratch/pulls/5";
const UPDATED: &str = "2026-11-12T00:34:19Z";
/// Long after [`UPDATED`].
const LATER: &str = "Thu, 12 Nov 2026 00:52:41 GMT";

fn real_git() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("git"))
        .find(|git| git.is_file())
        .expect("git on PATH")
}

struct Real {
    f: Forge,
    remote: PathBuf,
    work: PathBuf,
    /// The calls that reached GitHub.
    reached: PathBuf,
}

impl Real {
    /// `main` on GitHub holds one commit, which the checkout has nothing of
    /// yet, and the work tree that makes the history has it checked out.
    fn new() -> Real {
        let mut f = Forge::bare();
        let root = f.root();
        let remote = root.join("remote.git");
        let work = root.join("work");
        let reached = root.join("reached");
        fs::remove_file(f.h.bin.join("git")).unwrap();
        support::stand_in(
            &f.h.bin.join("git"),
            &format!(
                r#"if [ "$1" = -c ] && [ "$2" = "credential.helper=" ]; then
  shift {options}
  echo "$*" >> '{reached}'
  case "$1" in
    fetch)
      # A merge's commit lands once the merge was asked for.
      if [ -e '{land}' ] && grep -qs '"PUT"' '{calls}' '{handed}'; then
        rm '{land}'
        '{git}' -C '{remote}' update-ref refs/heads/main refs/heads/landed
      fi ;;
    ls-remote) [ -e '{hide}' ] && exit 0 ;;
    push)
      grep -c '"PATCH"' '{calls}' > '{patched}'
      if [ -e '{mv}' ]; then
        read -r ref commit < '{mv}'
        rm '{mv}'
        '{git}' -C '{remote}' update-ref "$ref" "$commit"
      fi ;;
  esac
  n=$#; i=0
  while [ $i -lt $n ]; do
    a=$1; shift
    [ "$a" = '{ADDRESS}' ] && a='{remote}'
    set -- "$@" "$a"; i=$((i+1))
  done
fi
exec '{git}' "$@"
"#,
                options = remote_options(),
                reached = reached.display(),
                hide = root.join("hide").display(),
                calls = f.h.log.display(),
                handed = root.join("handed.jsonl").display(),
                patched = root.join("patched").display(),
                mv = root.join("move").display(),
                land = root.join("land").display(),
                remote = remote.display(),
                git = real_git().display(),
            ),
        );
        f.env.insert("HOME".into(), root.display().to_string());
        fs::remove_dir(f.repo.join(".git")).unwrap();
        fs::create_dir(&remote).unwrap();
        fs::create_dir(&work).unwrap();
        let world = Real {
            f,
            remote,
            work,
            reached,
        };
        world.git(&world.remote, &["init", "-q", "--bare", "-b", "main"]);
        world.git(&world.work, &["init", "-q", "-b", "main"]);
        world.git(&world.f.repo, &["init", "-q", "-b", "main"]);
        world.git(&world.f.repo, &["config", "remote.origin.url", ADDRESS]);
        world.commit("base");
        world.publish("refs/heads/main");
        world
    }

    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let out = Command::new(real_git())
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(args)
            .env("HOME", self.f.root())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A commit in the work tree that adds the file `name`.
    fn commit(&self, name: &str) -> String {
        fs::write(self.work.join(name), name).unwrap();
        self.git(&self.work, &["add", name]);
        self.git(&self.work, &["commit", "-q", "-m", name]);
        self.head()
    }

    fn head(&self) -> String {
        self.git(&self.work, &["rev-parse", "HEAD"])
    }

    fn publish(&self, r: &str) {
        let spec = format!("+HEAD:{r}");
        self.git(
            &self.work,
            &["push", "-q", self.remote.to_str().unwrap(), &spec],
        );
    }

    /// A branch of one commit, proposed as pull request 5; `main` is checked
    /// out again. Returns the base and the head.
    fn proposed(&self) -> (String, String) {
        let base = self.head();
        self.git(&self.work, &["checkout", "-q", "-b", "trial-one"]);
        let head = self.commit("change");
        self.publish("refs/heads/trial-one");
        self.publish("refs/pull/5/head");
        self.git(&self.work, &["checkout", "-q", "main"]);
        (base, head)
    }

    /// The answers of one reading of pull request 5.
    fn reading(&mut self, reading: &Reading) {
        let head = reading.pull["head"]["sha"].as_str().unwrap().to_string();
        self.f.api(REPO, &fixture("repo.json"));
        self.f.answer(
            "gh",
            &v!["api", "-X", "GET", PULL, "--include"],
            &format!(
                "HTTP/2.0 200 OK\r\nContent-Type: application/json\r\nDate: {}\r\n\r\n{}",
                reading.date, reading.pull
            ),
        );
        for (path, pages) in [
            (
                format!("{REPO}/actions/runs?head_sha={head}&per_page=100"),
                &reading.runs,
            ),
            (
                format!("{REPO}/commits/{head}/statuses?per_page=100"),
                &reading.statuses,
            ),
        ] {
            self.f.answer(
                "gh",
                &v!["api", "-X", "GET", path, "--paginate", "--slurp"],
                &pages.to_string(),
            );
        }
        self.f.api(
            &format!("{REPO}/actions/workflows?per_page=1"),
            &reading.workflows,
        );
    }

    /// `state 5` of one reading.
    fn state(&mut self, reading: &Reading) -> Value {
        self.reading(reading);
        self.f.ok(&["state", "5"])
    }

    fn reached(&self) -> Vec<String> {
        fs::read_to_string(&self.reached)
            .unwrap_or_default()
            .lines()
            .map(String::from)
            .collect()
    }
}

/// The number of words before the verb of a call that reaches GitHub.
fn remote_options() -> usize {
    remote(&[]).len()
}

/// What GitHub answers one reading of a pull request.
struct Reading {
    pull: Value,
    date: String,
    runs: Value,
    statuses: Value,
    workflows: String,
}

fn json_fixture(name: &str) -> Value {
    serde_json::from_str(&fixture(name)).unwrap()
}

/// The pull request of the capture `name`, at `head`. Some captures
/// keep fewer fields, which are filled in.
fn pull_of(name: &str, head: &str) -> Value {
    let mut pull = json_fixture(name);
    for (field, value) in [
        ("title", json!("trial: the first change")),
        ("body", json!("A first pull request.")),
        ("updated_at", json!(UPDATED)),
        ("user", json!({"login": "pentaxis93", "id": 13393192})),
    ] {
        if pull.get(field).is_none() {
            pull[field] = value;
        }
    }
    pull["number"] = json!(5);
    pull["head"]["sha"] = json!(head);
    pull
}

fn reading(pull: Value) -> Reading {
    Reading {
        pull,
        date: LATER.into(),
        runs: json!([json_fixture("runs-success.json")]),
        statuses: json!([json_fixture("statuses-empty.json")]),
        workflows: fixture("workflows.json"),
    }
}

fn run_of(workflow: u64, status: &str, conclusion: Option<&str>, created: &str) -> Value {
    json!({"id": workflow * 10, "workflow_id": workflow, "event": "pull_request",
        "status": status, "conclusion": conclusion, "created_at": created})
}

fn runs(runs: &[Value]) -> Value {
    json!([{"total_count": runs.len(), "workflow_runs": runs}])
}

fn status_of(context: &str, state: &str, created: &str) -> Value {
    json!({"context": context, "state": state, "created_at": created})
}

/// The `ci` of an open pull request whose runs and statuses these are.
fn ci_of(change: impl FnOnce(&mut Reading)) -> String {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    let mut reading = reading(pull_of("pull-open.json", &head));
    change(&mut reading);
    world.state(&reading)["ci"].as_str().unwrap().to_string()
}

#[test]
fn state_maps_open_draft_merged_and_closed() {
    for (name, status) in [
        ("pull-open.json", "open"),
        ("pull-draft.json", "open"),
        ("pull-closed.json", "archived"),
    ] {
        let mut world = Real::new();
        let (base, head) = world.proposed();
        let state = world.state(&reading(pull_of(name, &head)));
        assert_eq!(state["status"], status, "{name}");
        assert_eq!(state["head"], head);
        assert_eq!(state["base"], base);
        assert_eq!(state["merged_commit"], Value::Null);
        assert!(state.get("fetched").is_none());
    }
    let mut world = Real::new();
    let (_, head) = world.proposed();
    world.git(
        &world.work,
        &["merge", "-q", "--no-ff", "-m", "merge", &head],
    );
    world.publish("refs/heads/main");
    let merged = world.head();
    let mut pull = pull_of("pull-merged.json", &head);
    pull["merge_commit_sha"] = json!(merged);
    let state = world.state(&reading(pull));
    assert_eq!(state["status"], "merged");
    assert_eq!(state["merged_commit"], merged);
}

#[test]
fn an_open_pull_requests_test_merge_is_never_reported() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    let pull = pull_of("pull-open.json", &head);
    assert!(pull["merge_commit_sha"].is_string());
    assert_eq!(world.state(&reading(pull))["merged_commit"], Value::Null);
}

#[test]
fn state_reports_the_merge_base_as_base() {
    let mut world = Real::new();
    let (base, head) = world.proposed();
    world.commit("later");
    world.publish("refs/heads/main");
    let state = world.state(&reading(pull_of("pull-open.json", &head)));
    assert_eq!(state["base"], base);
}

#[test]
fn base_is_the_same_before_and_after_each_kind_of_merge() {
    for (kind, name) in [
        (
            "rebase",
            "pull-rebase-after-an-owner-commit-and-a-moved-target.json",
        ),
        ("merge", "pull-merge-commit-after-a-moved-target.json"),
        ("squash", "pull-squash-of-the-factory-s-head.json"),
    ] {
        let mut world = Real::new();
        let base = world.head();
        world.git(&world.work, &["checkout", "-q", "-b", "trial-one"]);
        let first = world.commit("first");
        let head = world.commit("second");
        world.publish("refs/pull/5/head");
        world.git(&world.work, &["checkout", "-q", "main"]);
        // The default branch moved before the merge.
        world.commit("moved");
        world.publish("refs/heads/main");
        let open = world.state(&reading(pull_of("pull-open.json", &head)));
        assert_eq!(open["base"], base, "{kind}");

        match kind {
            "rebase" => {
                world.git(&world.work, &["cherry-pick", &first, &head]);
            }
            "merge" => {
                world.git(
                    &world.work,
                    &["merge", "-q", "--no-ff", "-m", "merge", &head],
                );
            }
            _ => {
                world.git(&world.work, &["merge", "-q", "--squash", &head]);
                world.git(&world.work, &["commit", "-q", "-m", "squash"]);
            }
        }
        world.publish("refs/heads/main");
        let mut pull = pull_of(name, &head);
        pull["merge_commit_sha"] = json!(world.head());
        let merged = world.state(&reading(pull));
        assert_eq!(merged["status"], "merged", "{kind}");
        assert_eq!(merged["base"], base, "{kind}");
    }
}

#[test]
fn state_reports_the_title_the_description_and_the_branch() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    let pull = pull_of("pull-open.json", &head);
    let state = world.state(&reading(pull.clone()));
    assert_eq!(state["title"], "trial: the first change");
    assert_eq!(
        state["description"],
        "A first pull request of the trial.\n\nIt has two paragraphs, in **Markdown**."
    );
    assert_eq!(state["branch"], "trial-one");
    let mut empty = pull;
    empty["body"] = Value::Null;
    assert_eq!(world.state(&reading(empty))["description"], "");
}

#[test]
fn fetch_brings_the_head_from_the_pull_request_s_ref() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    for _ in 0..2 {
        world.reading(&reading(pull_of("pull-open.json", &head)));
        let state = world.f.ok(&["state", "5", "--fetch"]);
        assert_eq!(state["fetched"], "refs/weforge/proposals/5/head");
        assert_eq!(
            world.git(
                &world.f.repo,
                &["rev-parse", "refs/weforge/proposals/5/head"]
            ),
            head
        );
    }
    // Asked for, the head is fetched although the checkout holds it.
    let fetched = world
        .reached()
        .iter()
        .filter(|call| call.contains("refs/pull/5/head"))
        .count();
    assert_eq!(fetched, 2);
}

#[test]
fn a_checkout_that_lacks_the_head_gets_it_without_fetch() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    let state = world.state(&reading(pull_of("pull-open.json", &head)));
    assert!(state.get("fetched").is_none());
    world.git(&world.f.repo, &["cat-file", "-e", &head]);
    // Held now, it is not fetched again.
    world.state(&reading(pull_of("pull-open.json", &head)));
    let fetched = world
        .reached()
        .iter()
        .filter(|call| call.contains("refs/pull/5/head"))
        .count();
    assert_eq!(fetched, 1);

    // After the merge, with the branch gone.
    let mut world = Real::new();
    let (_, head) = world.proposed();
    world.git(&world.work, &["merge", "-q", "--squash", &head]);
    world.git(&world.work, &["commit", "-q", "-m", "squash"]);
    world.publish("refs/heads/main");
    world.git(&world.remote, &["update-ref", "-d", "refs/heads/trial-one"]);
    let mut pull = pull_of("pull-merged.json", &head);
    pull["merge_commit_sha"] = json!(world.head());
    assert_eq!(world.state(&reading(pull))["head"], head);
}

#[test]
fn a_head_that_moved_under_the_reading_is_an_error() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    world.git(&world.work, &["checkout", "-q", "trial-one"]);
    world.commit("another");
    world.publish("refs/pull/5/head");
    world.reading(&reading(pull_of("pull-open.json", &head)));
    assert_eq!(
        world.f.error(&["state", "5"]),
        "the head of pull request 5 moved while it was read; read it again"
    );
}

#[test]
fn ci_is_pending_while_a_run_is_queued_or_running() {
    for line in fixture("runs-stages.txt").lines().take(2) {
        let stage: Value = serde_json::from_str(line).unwrap();
        let status = stage[0]["status"].as_str().unwrap().to_string();
        let ci = ci_of(|r| {
            r.runs = runs(&[
                run_of(1, "completed", Some("success"), UPDATED),
                run_of(2, &status, None, UPDATED),
            ]);
        });
        assert_eq!(ci, "pending", "{status}");
    }
    let pending = ci_of(|r| r.statuses = json!([[status_of("deploy", "pending", UPDATED)]]));
    assert_eq!(pending, "pending");
}

#[test]
fn ci_fails_on_a_failed_timed_out_or_cancelled_run_or_a_failed_status() {
    assert_eq!(
        ci_of(|r| r.runs = json!([json_fixture("runs-failure.json")])),
        "fail"
    );
    for conclusion in [
        "failure",
        "timed_out",
        "cancelled",
        "startup_failure",
        "action_required",
        "stale",
    ] {
        let ci = ci_of(|r| {
            r.runs = runs(&[
                run_of(1, "completed", Some(conclusion), UPDATED),
                run_of(2, "queued", None, UPDATED),
            ]);
        });
        assert_eq!(ci, "fail", "{conclusion}");
    }
    for state in ["failure", "error"] {
        let ci = ci_of(|r| r.statuses = json!([[status_of("deploy", state, UPDATED)]]));
        assert_eq!(ci, "fail", "{state}");
    }
}

#[test]
fn ci_passes_on_a_success() {
    assert_eq!(ci_of(|_| {}), "pass");
    let ci = ci_of(|r| {
        r.runs = json!([json_fixture("runs-none.json")]);
        r.statuses = json!([[status_of("deploy", "success", UPDATED)]]);
    });
    assert_eq!(ci, "pass");
}

#[test]
fn skipped_runs_alone_are_none() {
    let ci = ci_of(|r| {
        r.runs = runs(&[
            run_of(1, "completed", Some("skipped"), UPDATED),
            run_of(2, "completed", Some("neutral"), UPDATED),
        ]);
    });
    assert_eq!(ci, "none");
}

#[test]
fn ci_is_none_with_no_workflow() {
    let ci = ci_of(|r| {
        r.runs = json!([json_fixture("runs-none.json")]);
        r.workflows = fixture("workflows-none.json");
        // No workflow, so there is nothing to wait for.
        r.date = "Thu, 12 Nov 2026 00:34:20 GMT".into();
    });
    assert_eq!(ci, "none");
}

#[test]
fn ci_is_neither_pass_nor_none_within_the_settling_time() {
    // 119 and 121 seconds after UPDATED.
    let within = "Thu, 12 Nov 2026 00:36:18 GMT";
    let after = "Thu, 12 Nov 2026 00:36:20 GMT";
    for (date, succeeded, nothing) in [(within, "pending", "pending"), (after, "pass", "none")] {
        assert_eq!(ci_of(|r| r.date = date.into()), succeeded);
        let ci = ci_of(|r| {
            r.date = date.into();
            r.runs = json!([json_fixture("runs-none.json")]);
        });
        assert_eq!(ci, nothing);
    }
}

#[test]
fn a_failure_is_read_within_the_settling_time() {
    let ci = ci_of(|r| {
        r.date = "Thu, 12 Nov 2026 00:34:20 GMT".into();
        r.runs = json!([json_fixture("runs-failure.json")]);
    });
    assert_eq!(ci, "fail");
}

#[test]
fn a_superseded_run_or_status_is_not_read() {
    let ci = ci_of(|r| {
        r.runs = runs(&[
            run_of(1, "completed", Some("failure"), "2026-11-12T00:34:00Z"),
            run_of(1, "completed", Some("success"), "2026-11-12T00:35:00Z"),
        ]);
        r.statuses = json!([[
            status_of("deploy", "success", "2026-11-12T00:35:00Z"),
            status_of("deploy", "failure", "2026-11-12T00:34:00Z"),
        ]]);
    });
    assert_eq!(ci, "pass");
}

#[test]
fn the_combined_status_is_never_read() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    world.state(&reading(pull_of("pull-open.json", &head)));
    for argv in world.f.argv("gh") {
        let path = argv[3].split('?').next().unwrap();
        assert!(!path.ends_with("/status"), "{path}");
    }
}

#[test]
fn a_failure_on_a_later_page_fails_ci() {
    let ok = run_of(1, "completed", Some("success"), UPDATED);
    for (second, expected) in [
        (run_of(2, "completed", Some("failure"), UPDATED), "fail"),
        (run_of(2, "in_progress", None, UPDATED), "pending"),
    ] {
        let ci = ci_of(|r| {
            r.runs = json!([
                {"total_count": 2, "workflow_runs": [ok]},
                {"total_count": 2, "workflow_runs": [second]},
            ]);
        });
        assert_eq!(ci, expected);
    }
    for (state, expected) in [("failure", "fail"), ("pending", "pending")] {
        let ci = ci_of(|r| {
            r.statuses = json!([
                [status_of("one", "success", UPDATED)],
                [status_of("two", state, UPDATED)],
            ]);
        });
        assert_eq!(ci, expected);
    }
}

/// An open pull request's reading with one run, pending or passed.
fn waiting(head: &str, pending: bool) -> Reading {
    let mut reading = reading(pull_of("pull-open.json", head));
    if pending {
        reading.runs = runs(&[run_of(1, "in_progress", None, UPDATED)]);
    }
    reading
}

fn readings(world: &Real) -> usize {
    world
        .f
        .argv("gh")
        .iter()
        .filter(|argv| argv[3] == PULL)
        .count()
}

#[test]
fn wait_returns_when_ci_settles() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    world.reading(&waiting(&head, true));
    world.reading(&waiting(&head, false));
    assert_eq!(world.f.ok(&["state", "5", "--wait=30s"])["ci"], "pass");
    assert_eq!(readings(&world), 2);
}

#[test]
fn wait_reports_pending_when_the_duration_passes() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    for _ in 0..3 {
        world.reading(&waiting(&head, true));
    }
    assert_eq!(world.f.ok(&["state", "5", "--wait=3s"])["ci"], "pending");
    assert_eq!(readings(&world), 2);
}

#[test]
fn wait_does_not_wait_on_a_merged_or_closed_pull_request() {
    for name in ["pull-merged.json", "pull-closed.json"] {
        let mut world = Real::new();
        let (_, head) = world.proposed();
        let mut pull = pull_of(name, &head);
        if name == "pull-merged.json" {
            world.git(&world.work, &["merge", "-q", "--squash", &head]);
            world.git(&world.work, &["commit", "-q", "-m", "squash"]);
            world.publish("refs/heads/main");
            pull["merge_commit_sha"] = json!(world.head());
        }
        let mut running = reading(pull.clone());
        running.runs = runs(&[run_of(1, "in_progress", None, UPDATED)]);
        world.reading(&running);
        // What a second reading would find, were one made.
        world.reading(&reading(pull));
        assert_eq!(world.f.ok(&["state", "5", "--wait=30s"])["ci"], "pending");
        assert_eq!(readings(&world), 1, "{name}");
    }
}

#[test]
fn a_bare_wait_is_not_read_as_a_duration() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    world.reading(&waiting(&head, false));
    assert_eq!(world.f.ok(&["state", "5", "--wait"])["ci"], "pass");
}

#[test]
fn an_invalid_duration_is_an_error() {
    for text in ["", "soon", "1h", "-1", "1.5s", "s"] {
        let mut f = Forge::bare();
        assert_eq!(
            f.error(&["state", "5", &format!("--wait={text}")]),
            format!("invalid duration: {text}")
        );
        assert!(f.calls().is_empty());
    }
}

#[test]
fn a_pull_request_id_must_be_a_number() {
    for id in [
        "abc",
        "0",
        "+5",
        "5/merge",
        "33dc1b7f45f58baa0f809156acb2c6cf745c73d0",
    ] {
        let mut f = Forge::new();
        assert_eq!(f.error(&["state", id]), "a pull request number is required");
        assert!(f.argv("gh").is_empty());
    }
}

#[test]
fn radicle_s_own_acts_are_refused_before_github_is_asked() {
    for (args, act) in [
        (&["state", "5", "--newest"][..], "state --newest"),
        (
            &["state", "5", "--newest", "--fetch", "--wait"],
            "state --newest",
        ),
        (&["announce"], "announce"),
        (&["push-home"], "push-home"),
        (&["push-home", "--replace"], "push-home"),
    ] {
        let mut f = Forge::new();
        assert_eq!(f.error(args), format!("{act} is Radicle's"));
        assert!(f.argv("gh").is_empty(), "{args:?}");
        assert!(f.remote_calls().is_empty(), "{args:?}");
    }
}

// `propose`, against the same stand-in repository.

const PULLS: &str = "repos/octo-owner/scratch/pulls";
const BODY: &str =
    "A first pull request.\n\nIt has `two` paragraphs, in **Markdown**, \"quoted\".\n";
const BOT_EMAIL: &str = "990001+octo-owner-weforge[bot]@users.noreply.github.com";

impl Real {
    /// The change on the checkout's own branch: its base and its head, the
    /// head committed by `email`.
    fn change(&self, email: &str) -> (String, String) {
        let base = self.head();
        let remote = self.remote.to_str().unwrap().to_string();
        self.git(&self.f.repo, &["fetch", "-q", &remote, "main"]);
        self.git(&self.f.repo, &["checkout", "-q", "-B", "topic", &base]);
        let head = self.committed("change", email);
        (base, head)
    }

    /// A commit in the checkout that adds `name`, committed by `email`.
    fn committed(&self, name: &str, email: &str) -> String {
        fs::write(self.f.repo.join(name), name).unwrap();
        self.git(&self.f.repo, &["add", name]);
        let email = format!("user.email={email}");
        self.git(&self.f.repo, &["-c", &email, "commit", "-q", "-m", name]);
        self.git(&self.f.repo, &["rev-parse", "HEAD"])
    }

    /// Put the checkout's `commit` on GitHub's branch `topic`.
    fn on_github(&self, commit: &str) {
        let spec = format!("+{commit}:refs/heads/topic");
        let remote = self.remote.to_str().unwrap();
        self.git(&self.f.repo, &["push", "-q", remote, &spec]);
    }

    fn branch(&self, name: &str) -> String {
        self.git(
            &self.remote,
            &["for-each-ref", "--format=%(objectname)", name],
        )
    }

    fn body(&self) -> String {
        let file = self.f.root().join("body.md");
        fs::write(&file, BODY).unwrap();
        file.display().to_string()
    }

    fn repository(&mut self) {
        self.f.api(REPO, &fixture("repo.json"));
    }

    fn open_pulls(&mut self, pulls: &str) {
        self.f
            .api(&format!("{PULLS}?head=octo-owner:topic&state=open"), pulls);
    }

    /// GitHub's activity: `topic` last created by `actor`.
    fn activity(&mut self, actor: u64) {
        let pages = json!([[
            {"id": 2, "ref": "refs/heads/topic", "timestamp": "2026-11-12T00:00:00Z",
             "activity_type": "branch_creation", "actor": {"login": "a", "id": actor}},
            {"id": 1, "ref": "refs/heads/topic", "timestamp": "2026-11-11T00:00:00Z",
             "activity_type": "branch_creation",
             "actor": {"login": "bot", "id": BOT_ID}},
        ]]);
        self.f.answer(
            "gh",
            &v![
                "api",
                "-X",
                "GET",
                format!("{REPO}/activity?activity_type=branch_creation&per_page=100"),
                "--paginate",
                "--slurp"
            ],
            &pages.to_string(),
        );
    }

    fn opens(&mut self, title: &str) -> Vec<String> {
        let args = v![
            "api",
            "-X",
            "POST",
            PULLS,
            "-f",
            format!("title={title}"),
            "-f",
            "head=topic",
            "-f",
            "base=main",
            "-f",
            format!("body={BODY}")
        ];
        self.f.answer("gh", &args, &fixture("pull-opened.json"));
        args
    }

    fn patches(&mut self) -> Vec<String> {
        let args = v![
            "api",
            "-X",
            "PATCH",
            format!("{PULLS}/1"),
            "-f",
            "title=Change",
            "-f",
            format!("body={BODY}")
        ];
        self.f.answer("gh", &args, &fixture("pull-opened.json"));
        args
    }

    /// The reading of pull request 1 at `head`.
    fn pull_at(&mut self, head: &str, name: &str) {
        self.pull_from(head, name, json!({"full_name": "octo-owner/scratch"}));
    }

    /// The reading of pull request 1 at `head`, whose branch is in `repository`.
    fn pull_from(&mut self, head: &str, name: &str, repository: Value) {
        let mut pull = pull_of(name, head);
        pull["head"]["repo"] = repository;
        pull["number"] = json!(1);
        pull["head"]["ref"] = json!("topic");
        self.f.answer(
            "gh",
            &v!["api", "-X", "GET", format!("{PULLS}/1"), "--include"],
            &format!("HTTP/2.0 200 OK\r\nDate: {LATER}\r\n\r\n{pull}"),
        );
    }

    fn propose(&mut self, base: &str, head: &str, extra: &[&str]) -> (Output, Value) {
        let body = self.body();
        let mut args = vec![
            "propose",
            "--head",
            head,
            "--base",
            base,
            "--title",
            "Change",
            "--body-file",
            &body,
        ];
        args.extend_from_slice(extra);
        self.f.run(&args)
    }

    fn pushes(&self) -> Vec<String> {
        self.reached()
            .into_iter()
            .filter(|call| call.starts_with("push"))
            .collect()
    }

    /// The `gh` calls that write.
    fn writes(&self) -> Vec<Vec<String>> {
        self.f
            .argv("gh")
            .into_iter()
            .filter(|argv| argv[2] != "GET")
            .collect()
    }
}

/// A new proposal's world: the change, no open pull request.
fn new_proposal(email: &str) -> (Real, String, String) {
    let mut world = Real::new();
    let (base, head) = world.change(email);
    world.repository();
    world.open_pulls("[]");
    (world, base, head)
}

fn assert_submitted(result: (Output, Value), id: &str, head: &str) {
    assert_eq!(result.0.status, 0, "{}", result.1);
    assert_eq!(
        result.1,
        json!({"id": id, "revision": head, "announced": true})
    );
}

fn assert_taken(world: &Real, result: (Output, Value)) {
    assert_eq!(result.0.status, 3, "{}", result.1);
    assert_eq!(result.1, json!({"refused": "branch-taken"}));
    assert!(world.writes().is_empty());
}

#[test]
fn propose_pushes_the_branch_and_opens_a_pull_request() {
    let (mut world, base, head) = new_proposal(BOT_EMAIL);
    let opened = world.opens("Change");
    assert_submitted(
        world.propose(&base, &head, &["--branch", "topic"]),
        "1",
        &head,
    );
    assert_eq!(world.branch("refs/heads/topic"), head);
    assert_eq!(world.writes(), vec![opened]);
    // The branch was created under a lease on its absence.
    assert_eq!(
        world.pushes(),
        vec![format!(
            "push --force-with-lease=refs/heads/topic: {ADDRESS} {head}:refs/heads/topic"
        )]
    );
}

#[test]
fn propose_keeps_the_description_as_written() {
    let (mut world, base, head) = new_proposal(BOT_EMAIL);
    world.opens("Change");
    world.propose(&base, &head, &["--branch", "topic"]);
    let post = &world.writes()[0];
    assert_eq!(post.last().unwrap(), &format!("body={BODY}"));
}

#[test]
fn propose_on_github_needs_a_branch() {
    let mut world = Real::new();
    let (base, head) = world.change(BOT_EMAIL);
    let (result, payload) = world.propose(&base, &head, &[]);
    assert_eq!(result.status, 1);
    assert_eq!(payload["error"], "propose on GitHub needs --branch");
    assert!(world.f.argv("gh").is_empty());
}

#[test]
fn a_base_off_the_default_branch_is_an_error() {
    let mut world = Real::new();
    let (_, head) = world.change(BOT_EMAIL);
    world.repository();
    let (result, payload) = world.propose(&head, &head, &["--branch", "topic"]);
    assert_eq!(result.status, 1);
    assert_eq!(payload["error"], "the base is not on the default branch");
    assert!(world.pushes().is_empty());
}

#[test]
fn an_own_earlier_push_is_replaced_under_a_lease() {
    let (mut world, base, head) = new_proposal(BOT_EMAIL);
    world.git(&world.f.repo, &["checkout", "-q", "-B", "other", &base]);
    let earlier = world.committed("earlier", BOT_EMAIL);
    world.on_github(&earlier);
    world.activity(BOT_ID);
    world.opens("Change");
    assert_submitted(
        world.propose(&base, &head, &["--branch", "topic"]),
        "1",
        &head,
    );
    assert_eq!(world.branch("refs/heads/topic"), head);
    assert!(world.pushes()[0].contains(&format!("--force-with-lease=refs/heads/topic:{earlier}")));
}

#[test]
fn a_tip_someone_else_committed_is_branch_taken() {
    // Held locally, and not.
    for held in [true, false] {
        let (mut world, base, head) = new_proposal(BOT_EMAIL);
        let theirs = if held {
            world.git(&world.f.repo, &["checkout", "-q", "-B", "other", &base]);
            let theirs = world.committed("theirs", "someone@example.com");
            world.on_github(&theirs);
            theirs
        } else {
            let theirs = world.commit("theirs");
            world.publish("refs/heads/topic");
            theirs
        };
        world.activity(BOT_ID);
        let result = world.propose(&base, &head, &["--branch", "topic"]);
        assert_taken(&world, result);
        assert_eq!(world.branch("refs/heads/topic"), theirs);
    }
}

#[test]
fn a_branch_the_owner_made_again_at_the_same_commit_is_branch_taken() {
    let (mut world, base, head) = new_proposal(BOT_EMAIL);
    world.on_github(&head);
    world.activity(13393192);
    let result = world.propose(&base, &head, &["--branch", "topic"]);
    assert_taken(&world, result);
}

/// Nothing is pushed where the branch is at the proposed head already, so no
/// commit is replaced, whoever committed it: a hand's own `push-ref`, or a
/// run that stopped before its pull request was opened.
#[test]
fn a_branch_at_the_proposed_head_is_proposed_whoever_committed_it() {
    let (mut world, base, head) = new_proposal("someone@example.com");
    world.on_github(&head);
    world.activity(BOT_ID);
    world.opens("Change");
    assert_submitted(
        world.propose(&base, &head, &["--branch", "topic"]),
        "1",
        &head,
    );
    assert!(world.pushes().is_empty());
}

/// The stand-in's `ls-remote` answered empty although the branch is there, as
/// for one that appeared after the reading.
#[test]
fn a_branch_that_appeared_meanwhile_is_not_pushed_over() {
    let (mut world, base, head) = new_proposal(BOT_EMAIL);
    let theirs = world.commit("theirs");
    world.publish("refs/heads/topic");
    world.hide_from_reading();
    let result = world.propose(&base, &head, &["--branch", "topic"]);
    assert_taken(&world, result);
    assert_eq!(world.branch("refs/heads/topic"), theirs);
}

#[test]
fn a_stale_lease_on_the_branch_is_branch_taken() {
    let (mut world, base, head) = new_proposal(BOT_EMAIL);
    world.git(&world.f.repo, &["checkout", "-q", "-B", "other", &base]);
    let earlier = world.committed("earlier", BOT_EMAIL);
    world.on_github(&earlier);
    world.activity(BOT_ID);
    // Moved between the reading and the push.
    let later = world.commit("later");
    world.move_before_push("refs/heads/topic", &later);
    let result = world.propose(&base, &head, &["--branch", "topic"]);
    assert_taken(&world, result);
    assert_eq!(world.branch("refs/heads/topic"), later);
}

#[test]
fn an_open_pull_request_at_the_same_head_is_returned() {
    let mut world = Real::new();
    let (base, head) = world.change(BOT_EMAIL);
    world.repository();
    let mut open = json_fixture("pull-opened.json");
    open["head"]["sha"] = json!(head);
    world.open_pulls(&json!([open]).to_string());
    assert_submitted(
        world.propose(&base, &head, &["--branch", "topic"]),
        "1",
        &head,
    );
    assert!(world.pushes().is_empty() && world.writes().is_empty());
}

#[test]
fn an_open_pull_request_at_another_head_is_proposal_exists() {
    let mut world = Real::new();
    let (base, head) = world.change(BOT_EMAIL);
    world.repository();
    world.open_pulls(&json!([json_fixture("pull-opened.json")]).to_string());
    let (result, payload) = world.propose(&base, &head, &["--branch", "topic"]);
    assert_eq!(result.status, 3);
    assert_eq!(payload, json!({"refused": "proposal-exists", "id": "1"}));
    assert!(world.pushes().is_empty() && world.writes().is_empty());
}

/// A branch's name is data in the query that looks for its pull request.
#[test]
fn a_branch_name_is_encoded_in_the_query_for_its_pull_request() {
    let mut world = Real::new();
    let (base, head) = world.change(BOT_EMAIL);
    world.repository();
    let mut open = json_fixture("pull-opened.json");
    open["head"]["sha"] = json!(head);
    let query = "head=octo-owner:fix%2312%26state%3Dclosed%2Bx%25y&state=open";
    world
        .f
        .api(&format!("{PULLS}?{query}"), &json!([open]).to_string());
    assert_submitted(
        world.propose(&base, &head, &["--branch", "fix#12&state=closed+x%y"]),
        "1",
        &head,
    );
}

/// An open pull request at the checkout's `topic`, which GitHub holds too.
fn proposed_world() -> (Real, String, String) {
    let mut world = Real::new();
    let (base, present) = world.change(BOT_EMAIL);
    world.on_github(&present);
    world.repository();
    world.pull_at(&present, "pull-open.json");
    (world, base, present)
}

#[test]
fn an_update_writes_the_description_before_the_head() {
    let (mut world, base, _) = proposed_world();
    let head = world.committed("round", BOT_EMAIL);
    world.patches();
    assert_submitted(world.propose(&base, &head, &["--id", "1"]), "1", &head);
    assert_eq!(world.branch("refs/heads/topic"), head);
    assert_eq!(world.writes().len(), 1);
    // The description was written before the push was made.
    let patched = fs::read_to_string(world.f.root().join("patched")).unwrap();
    assert_eq!(patched.trim(), "1");

    // A description whose write fails pushes nothing.
    let (mut world, base, present) = proposed_world();
    let head = world.committed("round", BOT_EMAIL);
    let args = world.patches();
    world
        .f
        .answers
        .remove(&serde_json::to_string(&("gh", &args)).unwrap());
    world.f.api_refuses(&args, 422, "Validation Failed");
    let (result, payload) = world.propose(&base, &head, &["--id", "1"]);
    assert_eq!(result.status, 1, "{payload}");
    assert!(world.pushes().is_empty());
    assert_eq!(world.branch("refs/heads/topic"), present);
}

#[test]
fn a_head_that_descends_is_pushed_with_no_lease() {
    let (mut world, base, _) = proposed_world();
    let head = world.committed("round", BOT_EMAIL);
    world.patches();
    assert_submitted(
        world.propose(&base, &head, &["--id", "1", "--branch", "topic"]),
        "1",
        &head,
    );
    assert_eq!(
        world.pushes(),
        vec![format!("push {ADDRESS} {head}:refs/heads/topic")]
    );
}

/// A round that rewrites the head `present`.
fn rewritten(world: &Real, base: &str) -> String {
    world.git(&world.f.repo, &["checkout", "-q", "-B", "topic", base]);
    world.committed("rewritten", BOT_EMAIL)
}

#[test]
fn a_rewrite_is_pushed_under_the_lease_it_names() {
    let (mut world, base, present) = proposed_world();
    let head = rewritten(&world, &base);
    world.patches();
    assert_submitted(
        world.propose(&base, &head, &["--id", "1", "--lease", &present]),
        "1",
        &head,
    );
    assert_eq!(world.branch("refs/heads/topic"), head);
    assert!(world.pushes()[0].contains(&format!("--force-with-lease=refs/heads/topic:{present}")));
}

fn assert_moved(world: &Real, result: (Output, Value), present: &str) {
    assert_eq!(result.0.status, 3, "{}", result.1);
    assert_eq!(
        result.1,
        json!({"refused": "proposal-moved", "head": present})
    );
    assert!(world.pushes().is_empty() && world.writes().is_empty());
}

#[test]
fn a_rewrite_without_a_lease_is_refused_proposal_moved() {
    let (mut world, base, present) = proposed_world();
    let head = rewritten(&world, &base);
    let result = world.propose(&base, &head, &["--id", "1"]);
    assert_moved(&world, result, &present);
}

#[test]
fn a_lease_on_another_commit_is_refused_before_any_write() {
    let (mut world, base, present) = proposed_world();
    let head = rewritten(&world, &base);
    let result = world.propose(&base, &head, &["--id", "1", "--lease", &base]);
    assert_moved(&world, result, &present);
}

#[test]
fn an_update_of_a_pull_request_from_another_repository_is_refused_before_any_push() {
    for (repository, named) in [
        (json!({"full_name": "someone/scratch"}), "someone/scratch"),
        // A fork that is gone.
        (Value::Null, "a repository GitHub does not name"),
    ] {
        let mut world = Real::new();
        let (base, present) = world.change(BOT_EMAIL);
        world.on_github(&present);
        world.repository();
        world.pull_from(&present, "pull-open.json", repository);
        let head = world.committed("round", BOT_EMAIL);
        world.patches();
        let (result, payload) = world.propose(&base, &head, &["--id", "1"]);
        assert_eq!(result.status, 1, "{payload}");
        assert_eq!(
            payload["error"],
            format!("pull request 1 comes from {named}, not octo-owner/scratch")
        );
        assert!(world.pushes().is_empty() && world.writes().is_empty());
        assert_eq!(world.branch("refs/heads/topic"), present);
    }
}

#[test]
fn an_update_of_a_closed_pull_request_is_refused() {
    for (name, status) in [
        ("pull-closed.json", "archived"),
        ("pull-merged.json", "merged"),
    ] {
        let mut world = Real::new();
        let (base, head) = world.change(BOT_EMAIL);
        world.repository();
        world.pull_at(&head, name);
        let (result, payload) = world.propose(&base, &head, &["--id", "1"]);
        assert_eq!(result.status, 3, "{payload}");
        assert_eq!(payload, json!({"refused": status}));
        assert!(world.pushes().is_empty() && world.writes().is_empty());
    }
}

impl Real {
    /// From now on `ls-remote` lists nothing.
    fn hide_from_reading(&self) {
        fs::write(self.f.root().join("hide"), "").unwrap();
    }

    /// Before the next push, GitHub's `r` moves to `commit`, made in the work
    /// tree.
    fn move_before_push(&self, r: &str, commit: &str) {
        self.publish("refs/heads/kept");
        fs::write(self.f.root().join("move"), format!("{r} {commit}\n")).unwrap();
    }
}

// `merge` and `delete`.

/// An open pull request 1 from `topic`, opened by the App, its checks passed.
/// The commit GitHub will answer the merge with is on the stand-in already,
/// under a ref of its own, until the merge is made.
struct Merging {
    world: Real,
    base: String,
    head: String,
}

impl Merging {
    fn new() -> Merging {
        let world = Real::new();
        let (base, head) = world.change(BOT_EMAIL);
        world.on_github(&head);
        world.git(&world.remote, &["update-ref", "refs/pull/1/head", &head]);
        Merging { world, base, head }
    }

    fn pull(&mut self, name: &str, author: u64) {
        let head = self.head.clone();
        let mut pull = pull_of(name, &head);
        pull["number"] = json!(1);
        pull["head"]["ref"] = json!("topic");
        pull["user"]["id"] = json!(author);
        self.world.f.answer(
            "gh",
            &v!["api", "-X", "GET", format!("{PULLS}/1"), "--include"],
            &format!("HTTP/2.0 200 OK\r\nDate: {LATER}\r\n\r\n{pull}"),
        );
    }

    /// The answers of the reading of an open pull request by the App, with
    /// these runs.
    fn read(&mut self, runs: Value) {
        self.read_as(runs, BOT_ID);
    }

    fn read_as(&mut self, runs: Value, author: u64) {
        // The snapshot's default branch, and the merge's.
        for _ in 0..3 {
            self.world.f.api(REPO, &fixture("repo.json"));
        }
        self.methods(&fixture("merge-methods.json"));
        self.pull("pull-open.json", author);
        let head = &self.head;
        for (path, pages) in [
            (
                format!("{REPO}/actions/runs?head_sha={head}&per_page=100"),
                runs,
            ),
            (
                format!("{REPO}/commits/{head}/statuses?per_page=100"),
                json!([[]]),
            ),
        ] {
            self.world.f.answer(
                "gh",
                &v!["api", "-X", "GET", path, "--paginate", "--slurp"],
                &pages.to_string(),
            );
        }
        self.world.f.api(
            &format!("{REPO}/actions/workflows?per_page=1"),
            &fixture("workflows.json"),
        );
    }

    fn passed(&mut self) {
        self.read(json!([json_fixture("runs-success.json")]));
    }

    /// GitHub's answer to the question which merge methods it allows.
    fn methods(&mut self, answer: &str) {
        self.world.f.answer("gh", &methods_args(), answer);
    }

    fn merge_args(&self, method: &str) -> Vec<String> {
        v![
            "api",
            "-X",
            "PUT",
            format!("{PULLS}/1/merge"),
            "-f",
            format!("merge_method={method}"),
            "-f",
            format!("sha={}", self.head)
        ]
    }

    /// The commit GitHub's merge writes: the head's tree on the base, on the
    /// default branch once the merge is asked for.
    fn merged_commit(&mut self) -> String {
        let tree = format!("{}^{{tree}}", self.head);
        let commit = self.world.git(
            &self.world.f.repo,
            &["commit-tree", &tree, "-p", &self.base, "-m", "merged"],
        );
        self.lands(&commit);
        commit
    }

    /// GitHub's default branch holds `commit` once the merge is asked for.
    fn lands(&mut self, commit: &str) {
        let spec = format!("+{commit}:refs/heads/landed");
        let remote = self.world.remote.to_str().unwrap().to_string();
        self.world
            .git(&self.world.f.repo, &["push", "-q", &remote, &spec]);
        self.world.land_after_put();
    }

    fn accepts(&mut self, method: &str) -> String {
        let commit = self.merged_commit();
        let mut answer = json_fixture("merge-rebase.json");
        answer["sha"] = json!(commit);
        let args = self.merge_args(method);
        self.world.f.answer("gh", &args, &answer.to_string());
        commit
    }

    fn refuses(&mut self, code: u16, message: &str) {
        let args = self.merge_args("rebase");
        self.world.f.api_refuses(&args, code, message);
    }

    fn merge(&mut self) -> (Output, Value) {
        self.world.f.run(&["merge", "1"])
    }

    fn puts(&self) -> Vec<Vec<String>> {
        self.world
            .writes()
            .into_iter()
            .filter(|argv| argv[2] == "PUT")
            .collect()
    }
}

fn assert_merged(result: (Output, Value), commit: &str, deleted: bool) {
    assert_eq!(result.0.status, 0, "{}", result.1);
    assert_eq!(
        result.1,
        json!({"merged_commit": commit, "announced": true, "branch_deleted": deleted})
    );
}

fn assert_refused_without_asking(world: &Merging, result: (Output, Value), reason: &str) {
    assert_eq!(result.0.status, 3, "{}", result.1);
    assert_eq!(result.1, json!({"refused": reason}));
    assert!(world.puts().is_empty());
}

/// The question which merge methods the repository allows, which only reads.
fn methods_args() -> Vec<String> {
    v![
        "api",
        "-X",
        "POST",
        "graphql",
        "-f",
        "query=query($owner:String!,$name:String!){repository(owner:$owner,name:$name){rebaseMergeAllowed mergeCommitAllowed squashMergeAllowed}}",
        "-f",
        "owner=octo-owner",
        "-f",
        "name=scratch"
    ]
}

/// merge-methods.json with `value` for each of these methods.
fn methods_with(methods: &[&str], value: Value) -> String {
    let mut answer = json_fixture("merge-methods.json");
    for method in methods {
        answer["data"]["repository"][*method] = value.clone();
    }
    answer.to_string()
}

fn merges_by(disallowed: &[&str], method: &str) {
    let mut m = Merging::new();
    m.methods(&methods_with(disallowed, json!(false)));
    m.passed();
    let commit = m.accepts(method);
    m.world.activity(BOT_ID);
    assert_merged(m.merge(), &commit, true);
    assert_eq!(m.puts(), vec![m.merge_args(method)]);
}

#[test]
fn merge_rebases_where_the_repository_allows_it() {
    merges_by(&[], "rebase");
}

#[test]
fn merge_uses_a_merge_commit_when_rebase_is_not_allowed() {
    merges_by(&["rebaseMergeAllowed"], "merge");
}

#[test]
fn merge_squashes_only_when_nothing_else_is_allowed() {
    merges_by(&["rebaseMergeAllowed", "mergeCommitAllowed"], "squash");
}

#[test]
fn a_repository_that_allows_no_method_and_one_that_names_none_are_told_apart() {
    let unsaid = "GitHub does not say which merge methods the repository allows";
    let all = [
        "rebaseMergeAllowed",
        "mergeCommitAllowed",
        "squashMergeAllowed",
    ];
    for (methods, value, error) in [
        (
            &all[..],
            json!(false),
            "the repository allows no merge method",
        ),
        (&all[..], Value::Null, unsaid),
        // The others are allowed: what is unsaid is not passed over.
        (&all[..1], Value::Null, unsaid),
    ] {
        let mut m = Merging::new();
        m.methods(&methods_with(methods, value));
        m.passed();
        let (output, answer) = m.merge();
        assert_eq!(output.status, 1);
        assert_eq!(answer, json!({"error": error}));
        assert!(m.puts().is_empty());
    }
}

#[test]
fn merge_of_another_head_than_the_tested_is_refused_before_asking() {
    let mut m = Merging::new();
    m.passed();
    let other = m.base.clone();
    let result = m.world.f.run(&["merge", "1", "--head", &other]);
    assert_refused_without_asking(&m, result, "head-moved");

    let mut f = Forge::bare();
    assert_eq!(
        f.error(&["merge", "1", "--head", "abc"]),
        "a full head commit SHA is required"
    );
}

#[test]
fn merge_refuses_pending_ci_without_asking_github() {
    let mut m = Merging::new();
    m.read(runs(&[run_of(1, "queued", None, UPDATED)]));
    let result = m.merge();
    assert_refused_without_asking(&m, result, "ci-pending");
}

#[test]
fn merge_refuses_failed_ci_without_asking_github() {
    let mut m = Merging::new();
    m.read(json!([json_fixture("runs-failure.json")]));
    let result = m.merge();
    assert_refused_without_asking(&m, result, "ci-failed");
}

#[test]
fn merge_refuses_target_moved_before_asking() {
    let mut m = Merging::new();
    m.world.commit("moved");
    m.world.publish("refs/heads/main");
    m.passed();
    let result = m.merge();
    assert_refused_without_asking(&m, result, "target-moved");
}

#[test]
fn a_default_branch_at_a_commit_the_proposal_holds_is_not_moved() {
    let mut m = Merging::new();
    // The default branch advanced to the change's first commit, which the head
    // holds.
    let first = m.head.clone();
    m.head = m.world.committed("second", BOT_EMAIL);
    let head = m.head.clone();
    m.world.on_github(&head);
    m.world
        .git(&m.world.remote, &["update-ref", "refs/pull/1/head", &head]);
    m.world
        .git(&m.world.remote, &["update-ref", "refs/heads/main", &first]);
    m.base = first;
    m.passed();
    let commit = m.accepts("rebase");
    m.world.activity(BOT_ID);
    assert_merged(m.merge(), &commit, true);
}

#[test]
fn a_moved_head_is_head_moved() {
    let mut m = Merging::new();
    m.passed();
    let args = m.merge_args("rebase");
    m.world.f.reply(
        "gh",
        &args,
        &fixture("merge-head-modified.json"),
        &fixture("merge-head-modified.err"),
        1,
    );
    let (result, payload) = m.merge();
    assert_eq!(
        (result.status, payload),
        (3, json!({"refused": "head-moved"}))
    );
}

#[test]
fn conflicts_are_target_moved() {
    let mut m = Merging::new();
    m.passed();
    let args = m.merge_args("rebase");
    m.world.f.reply(
        "gh",
        &args,
        &fixture("merge-conflict.json"),
        &fixture("merge-conflict.err"),
        1,
    );
    let (result, payload) = m.merge();
    assert_eq!(
        (result.status, payload),
        (3, json!({"refused": "target-moved"}))
    );
}

#[test]
fn a_draft_or_a_rule_is_blocked_with_githubs_message() {
    let mut m = Merging::new();
    m.passed();
    let args = m.merge_args("rebase");
    m.world.f.reply(
        "gh",
        &args,
        &fixture("merge-draft.json"),
        &fixture("merge-draft.err"),
        1,
    );
    let (result, payload) = m.merge();
    assert_eq!(result.status, 3);
    assert_eq!(
        payload,
        json!({"refused": "blocked", "message": "Pull Request is still a draft"})
    );

    let mut m = Merging::new();
    m.passed();
    m.refuses(403, "Repository rule violations found");
    // The repository is in the installation, so the refusal is the rule's.
    m.world.f.installation(&["octo-owner/scratch"]);
    let (result, payload) = m.merge();
    assert_eq!(result.status, 3);
    assert_eq!(
        payload,
        json!({"refused": "blocked", "message": "Repository rule violations found"})
    );
}

#[test]
fn a_rule_that_answers_unprocessable_is_blocked() {
    let mut m = Merging::new();
    m.passed();
    m.refuses(422, "Required status check is expected.");
    let (result, payload) = m.merge();
    assert_eq!(result.status, 3, "{payload}");
    assert_eq!(
        payload,
        json!({"refused": "blocked", "message": "Required status check is expected."})
    );
}

/// An outage, a rejected token, a missing pull request and a rate limit say
/// nothing of the repository's rules.
#[test]
fn an_answer_that_is_no_refusal_of_the_merge_is_an_error() {
    for (code, message) in [
        (500, "Server Error"),
        (502, "Server Error"),
        (401, "Bad credentials"),
        (404, "Not Found"),
        (429, "Too Many Requests"),
        (403, "API rate limit exceeded for installation ID 880001."),
        (403, "You have exceeded a secondary rate limit."),
    ] {
        let mut m = Merging::new();
        m.passed();
        m.refuses(code, message);
        m.world.f.installation(&["octo-owner/scratch"]);
        let (result, payload) = m.merge();
        assert_eq!(result.status, 1, "{code} {payload}");
        assert_eq!(
            payload,
            json!({"error": format!("GitHub refused the call: {message} (HTTP {code})")})
        );
    }
}

#[test]
fn the_tree_is_compared_with_the_returned_commit_not_the_tip() {
    let mut m = Merging::new();
    m.passed();
    let commit = m.merged_commit();
    // A later commit lands on the branch after the merge's.
    let later = m.world.git(
        &m.world.f.repo,
        &[
            "commit-tree",
            &format!("{}^{{tree}}", m.base),
            "-p",
            &commit,
            "-m",
            "later",
        ],
    );
    m.lands(&later);
    let mut answer = json_fixture("merge-commit.json");
    answer["sha"] = json!(commit);
    let args = m.merge_args("rebase");
    m.world.f.answer("gh", &args, &answer.to_string());
    m.world.activity(BOT_ID);
    assert_merged(m.merge(), &commit, true);
}

#[test]
fn a_tree_that_differs_is_an_error_that_says_the_merge_stands() {
    let mut m = Merging::new();
    m.passed();
    let commit = m.world.git(
        &m.world.f.repo,
        &[
            "commit-tree",
            &format!("{}^{{tree}}", m.base),
            "-p",
            &m.base,
            "-m",
            "another tree",
        ],
    );
    m.lands(&commit);
    let mut answer = json_fixture("merge-rebase.json");
    answer["sha"] = json!(commit);
    let args = m.merge_args("rebase");
    m.world.f.answer("gh", &args, &answer.to_string());
    let (result, payload) = m.merge();
    assert_eq!(result.status, 1);
    assert_eq!(
        payload["error"],
        format!(
            "GitHub merged 1 as {commit} onto a default branch that moved: its tree differs from the tested tree; the merge stands"
        )
    );
    assert_eq!(m.world.branch("refs/heads/topic"), m.head);
}

#[test]
fn an_already_merged_pull_request_is_reported_without_a_call() {
    let mut m = Merging::new();
    let commit = m.merged_commit();
    m.world
        .git(&m.world.remote, &["update-ref", "refs/heads/main", &commit]);
    m.world.repository();
    let head = m.head.clone();
    let mut pull = pull_of("pull-merged.json", &head);
    pull["merge_commit_sha"] = json!(commit);
    m.world.f.answer(
        "gh",
        &v!["api", "-X", "GET", format!("{PULLS}/1"), "--include"],
        &format!("HTTP/2.0 200 OK\r\nDate: {LATER}\r\n\r\n{pull}"),
    );
    for path in [
        format!("{REPO}/actions/runs?head_sha={head}&per_page=100"),
        format!("{REPO}/commits/{head}/statuses?per_page=100"),
    ] {
        m.world.f.answer(
            "gh",
            &v!["api", "-X", "GET", path, "--paginate", "--slurp"],
            "[]",
        );
    }
    m.world.f.api(
        &format!("{REPO}/actions/workflows?per_page=1"),
        &fixture("workflows.json"),
    );
    // Merged is reported before any refusal, a stale `--head` among them.
    let other = m.base.clone();
    let (result, payload) = m.world.f.run(&["merge", "1", "--head", &other]);
    assert_eq!(result.status, 0, "{payload}");
    assert_eq!(payload, json!({"merged_commit": commit}));
    assert!(m.puts().is_empty());
}

#[test]
fn the_branch_is_deleted_under_a_lease_on_the_merged_head() {
    let mut m = Merging::new();
    m.passed();
    let commit = m.accepts("rebase");
    m.world.activity(BOT_ID);
    assert_merged(m.merge(), &commit, true);
    assert_eq!(m.world.branch("refs/heads/topic"), "");
    assert_eq!(
        m.world.pushes(),
        vec![format!(
            "push --force-with-lease=refs/heads/topic:{} {ADDRESS} :refs/heads/topic",
            m.head
        )]
    );
}

#[test]
fn a_branch_that_moved_or_cannot_be_deleted_is_reported_not_failed() {
    let mut m = Merging::new();
    m.passed();
    let commit = m.accepts("rebase");
    m.world.activity(BOT_ID);
    let later = m.world.commit("later");
    m.world.move_before_push("refs/heads/topic", &later);
    assert_merged(m.merge(), &commit, false);
    assert_eq!(m.world.branch("refs/heads/topic"), later);

    // The activity that says whose the branch is cannot be read.
    let mut m = Merging::new();
    m.passed();
    let commit = m.accepts("rebase");
    assert_merged(m.merge(), &commit, false);
    assert_eq!(m.world.branch("refs/heads/topic"), m.head);
}

#[test]
fn the_branch_of_someone_else_s_pull_request_is_left() {
    let mut m = Merging::new();
    m.read_as(json!([json_fixture("runs-success.json")]), 13393192);
    let commit = m.accepts("rebase");
    assert_merged(m.merge(), &commit, false);
    assert!(m.world.pushes().is_empty());
}

#[test]
fn a_branch_the_owner_made_again_at_the_merged_head_is_left() {
    let mut m = Merging::new();
    m.passed();
    let commit = m.accepts("rebase");
    m.world.activity(13393192);
    assert_merged(m.merge(), &commit, false);
    assert_eq!(m.world.branch("refs/heads/topic"), m.head);
}

#[test]
fn the_merge_asks_for_the_head_whose_checks_it_read() {
    let mut m = Merging::new();
    m.passed();
    let commit = m.accepts("rebase");
    m.world.activity(BOT_ID);
    let head = m.head.clone();
    let result = m.world.f.run(&["merge", "1", "--head", &head]);
    assert_merged(result, &commit, true);
    assert_eq!(m.puts()[0].last().unwrap(), &format!("sha={head}"));
    let readings = m
        .world
        .f
        .argv("gh")
        .iter()
        .filter(|argv| argv[3] == format!("{PULLS}/1") && argv[2] == "GET")
        .count();
    assert_eq!(readings, 1);
}

fn closes(m: &mut Merging) -> Vec<String> {
    let args = v![
        "api",
        "-X",
        "PATCH",
        format!("{PULLS}/1"),
        "-f",
        "state=closed"
    ];
    m.world.f.answer("gh", &args, &fixture("pull-closed.json"));
    args
}

#[test]
fn delete_closes_and_removes_the_branch() {
    let mut m = Merging::new();
    m.passed();
    let close = closes(&mut m);
    m.world.activity(BOT_ID);
    assert_eq!(m.world.f.ok(&["delete", "1"]), json!({"announced": true}));
    assert_eq!(m.world.writes(), vec![close]);
    assert_eq!(m.world.branch("refs/heads/topic"), "");
}

#[test]
fn delete_of_an_absent_branch_is_no_failure() {
    let mut m = Merging::new();
    m.passed();
    closes(&mut m);
    m.world.activity(BOT_ID);
    m.world
        .git(&m.world.remote, &["update-ref", "-d", "refs/heads/topic"]);
    assert_eq!(m.world.f.ok(&["delete", "1"]), json!({"announced": true}));
}

impl Real {
    /// The default branch moves to `landed` at the first fetch after a merge
    /// is asked for.
    fn land_after_put(&self) {
        fs::write(self.f.root().join("land"), "").unwrap();
    }
}

// `branches` and `delete-ref`.

const FIRST: &str = "0907914a527439327cf47e1d30228c448af83ebb";
const SECOND: &str = "574244008d2879520983e3b31ed74f08069c0c47";

/// One page of branches, as GitHub lists them.
fn branch_page(branches: &[(&str, &str)]) -> Value {
    branches
        .iter()
        .map(|(name, head)| json!({"name": name, "commit": {"sha": head}}))
        .collect()
}

/// One entry of the activity of branch creations.
fn creation(id: u64, name: &str, actor: u64) -> Value {
    json!({"id": id, "ref": format!("refs/heads/{name}"),
        "timestamp": format!("2026-11-12T00:00:{:02}Z", id), "activity_type": "branch_creation",
        "actor": {"login": "someone", "id": actor}})
}

impl Forge {
    fn lists(&mut self, pages: &[Value]) {
        self.answer(
            "gh",
            &v![
                "api",
                "-X",
                "GET",
                format!("{REPO}/branches?per_page=100"),
                "--paginate",
                "--slurp"
            ],
            &json!(pages).to_string(),
        );
    }

    fn creations(&mut self, pages: &[Value]) {
        self.answer(
            "gh",
            &v![
                "api",
                "-X",
                "GET",
                format!("{REPO}/activity?activity_type=branch_creation&per_page=100"),
                "--paginate",
                "--slurp"
            ],
            &json!(pages).to_string(),
        );
    }
}

fn listed(pages: &[Value], creations: &[Value]) -> Value {
    let mut f = Forge::new();
    f.api(REPO, &fixture("repo.json"));
    f.lists(pages);
    f.creations(creations);
    f.ok(&["branches"])
}

#[test]
fn branches_lists_only_what_the_app_created() {
    let branches = listed(
        &[branch_page(&[
            ("main", BASE),
            ("ours", FIRST),
            ("theirs", SECOND),
        ])],
        &[json!([
            creation(3, "theirs", 13393192),
            creation(2, "ours", BOT_ID),
            // The default branch is not listed, whoever made it.
            creation(1, "main", BOT_ID),
        ])],
    );
    assert_eq!(
        branches,
        json!({"branches": [{"name": "ours", "head": FIRST}]})
    );
}

#[test]
fn a_name_the_owner_made_again_is_not_listed() {
    let branches = listed(
        &[branch_page(&[("ours", FIRST)])],
        &[json!([
            creation(2, "ours", 13393192),
            creation(1, "ours", BOT_ID)
        ])],
    );
    assert_eq!(branches, json!({"branches": []}));
}

/// GitHub names no actor for an account that is gone.
#[test]
fn a_name_made_again_by_an_account_github_does_not_name_is_not_listed() {
    let mut unnamed = creation(2, "ours", BOT_ID);
    unnamed["actor"] = Value::Null;
    let branches = listed(
        &[branch_page(&[("ours", FIRST)])],
        &[json!([unnamed, creation(1, "ours", BOT_ID)])],
    );
    assert_eq!(branches, json!({"branches": []}));
}

#[test]
fn a_branch_whose_creation_is_not_recorded_is_not_listed() {
    let branches = listed(&[branch_page(&[("old", FIRST)])], &[json!([])]);
    assert_eq!(branches, json!({"branches": []}));
}

#[test]
fn branches_reads_every_page() {
    let branches = listed(
        &[
            branch_page(&[("one", FIRST)]),
            branch_page(&[("two", SECOND)]),
        ],
        &[
            json!([creation(2, "one", BOT_ID)]),
            json!([creation(1, "two", BOT_ID)]),
        ],
    );
    assert_eq!(
        branches,
        json!({"branches": [{"name": "one", "head": FIRST}, {"name": "two", "head": SECOND}]})
    );
}

fn delete_push(f: &mut Forge, r: &str, lease: &str, stderr: &str, code: i64) {
    f.reply(
        "git",
        &remote(&[
            "push",
            &format!("--force-with-lease={r}:{lease}"),
            ADDRESS,
            &format!(":{r}"),
        ]),
        "",
        stderr,
        code,
    );
}

fn owned(f: &mut Forge) {
    f.api(REPO, &fixture("repo.json"));
    f.creations(&[json!([creation(1, "topic", BOT_ID)])]);
}

fn reads(f: &mut Forge, r: &str, held: Option<&str>) {
    f.answer(
        "git",
        &remote(&["ls-remote", ADDRESS, r]),
        &held.map(|sha| format!("{sha}\t{r}\n")).unwrap_or_default(),
    );
}

#[test]
fn delete_ref_deletes_under_its_lease() {
    let r = "refs/heads/topic";
    let mut f = Forge::new();
    owned(&mut f);
    f.guard();
    delete_push(&mut f, r, FIRST, "", 0);
    assert_eq!(
        f.ok(&["delete-ref", r, "--lease", FIRST]),
        json!({"deleted": true, "announced": true})
    );

    // Already absent.
    let mut f = Forge::new();
    owned(&mut f);
    f.guard();
    delete_push(&mut f, r, FIRST, &fixture("push-branch-stale-lease.err"), 1);
    reads(&mut f, r, None);
    assert_eq!(
        f.ok(&["delete-ref", r, "--lease", FIRST]),
        json!({"deleted": false, "announced": true})
    );

    // A ref outside the branches is deleted the same way, with no ownership
    // to ask about.
    let mut f = Forge::new();
    f.guard();
    delete_push(&mut f, "refs/dolt/data", FIRST, "", 0);
    f.ok(&["delete-ref", "refs/dolt/data", "--lease", FIRST]);
    assert!(f.argv("gh").is_empty());
}

#[test]
fn a_stale_lease_is_refused_with_what_it_holds() {
    let r = "refs/heads/topic";
    let mut f = Forge::new();
    owned(&mut f);
    f.guard();
    delete_push(&mut f, r, FIRST, &fixture("push-branch-stale-lease.err"), 1);
    reads(&mut f, r, Some(SECOND));
    assert_eq!(
        f.refused(&["delete-ref", r, "--lease", FIRST]),
        json!({"refused": "stale-lease", "held": SECOND})
    );
}

#[test]
fn a_branch_the_factory_did_not_make_is_not_deleted() {
    let r = "refs/heads/theirs";
    let mut f = Forge::new();
    f.api(REPO, &fixture("repo.json"));
    f.creations(&[json!([creation(1, "theirs", 13393192)])]);
    f.guard();
    reads(&mut f, r, Some(FIRST));
    assert_eq!(
        f.error(&["delete-ref", r, "--lease", FIRST]),
        "refs/heads/theirs is not a branch the factory made"
    );
    assert!(f.remote_calls().iter().all(|call| call[0] != "push"));
}

#[test]
fn the_default_branch_is_not_deleted() {
    let mut f = Forge::new();
    f.api(REPO, &fixture("repo.json"));
    assert_eq!(
        f.error(&["delete-ref", "refs/heads/main", "--lease", FIRST]),
        "the default branch is not deleted"
    );
    assert!(f.remote_calls().is_empty());
}

// The writes through the sender: a listener on its socket runs the real
// `weforge-github-send` for each connection, its check a script, its `gh` the
// double and its git real against the bare repository that stands for GitHub.

/// The token that writes, which the sender alone holds.
const SENDERS: &str = "ghs_the-sender-s-not-a-real-token";
/// The number GitHub gives the repository.
const NUMBER: u64 = 4242;

struct Sending {
    /// The sender's own programs: its `gh` and its git, in a place of their
    /// own.
    _programs: Harness,
    home: PathBuf,
    dir: PathBuf,
    fixtures: PathBuf,
    answers: BTreeMap<String, Vec<Value>>,
    env: HashMap<String, String>,
    /// The calls of its `gh`, what its check was asked and its journal.
    log: PathBuf,
    asked: PathBuf,
    journal: PathBuf,
}

impl Sending {
    /// A sender for `world`'s repository on this machine, with a check that
    /// passes everything, and no listener yet.
    fn set_up(world: &mut Real) -> Sending {
        let h = Harness::new();
        h.link("gh");
        let root = world.f.root();
        let SenderPlace {
            home,
            dir,
            fixtures,
            mut env,
        } = SenderPlace::new(&h, &root, SENDERS);
        let log = root.join("handed.jsonl");
        let asked = root.join("asked");
        let journal = root.join("journal");
        env.insert("STUB_LOG".into(), log.display().to_string());
        env.insert("HOME".into(), home.display().to_string());
        world.f.env.insert(
            "WEFORGE_GITHUB_SEND".into(),
            env["WEFORGE_GITHUB_SEND"].clone(),
        );
        // The adapter's options, and that no redirect is followed.
        let shim = at_remote(remote_options() + 2, ADDRESS, &world.remote, &h.bin);
        support::stand_in(
            &h.bin.join("git"),
            &format!("{shim}exec '{}' \"$@\"\n", real_git().display()),
        );
        let mut sending = Sending {
            _programs: h,
            home,
            dir,
            fixtures,
            answers: BTreeMap::new(),
            env,
            log,
            asked,
            journal,
        };
        sending.check("exit 0");
        for _ in 0..40 {
            sending.number(NUMBER);
        }
        sending
    }

    /// [`Sending::set_up`] with its socket listening.
    fn new(world: &mut Real) -> Sending {
        let sending = Sending::set_up(world);
        sending.listen();
        sending
    }

    fn socket(&self) -> PathBuf {
        self.dir.join("socket")
    }

    /// Run the sender once for each connection, as its socket unit does.
    fn listen(&self) {
        let listener = UnixListener::bind(self.socket()).unwrap();
        let env = self.env.clone();
        let journal = self.journal.clone();
        std::thread::spawn(move || {
            for connection in listener.incoming() {
                let input = OwnedFd::from(connection.unwrap());
                let output = input.try_clone().unwrap();
                let journal = fs::File::options()
                    .create(true)
                    .append(true)
                    .open(&journal)
                    .unwrap();
                Command::new(env!("CARGO_BIN_EXE_weforge-github-send"))
                    .env_clear()
                    .envs(&env)
                    .stdin(Stdio::from(input))
                    .stdout(Stdio::from(output))
                    .stderr(journal)
                    .status()
                    .expect("the sender ran");
            }
        });
    }

    /// The repository's check, which writes down how it was asked and then
    /// does `then`.
    fn check(&mut self, then: &str) {
        let file = self.home.join(format!("checks/{NUMBER}/check"));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        support::stand_in(
            &file,
            &format!(
                "echo \"$*\" >> '{}'\ncat > /dev/null\n{then}\n",
                self.asked.display()
            ),
        );
    }

    fn answer(&mut self, args: &[String], stdout: &str, stderr: &str, code: i64) {
        self.answers
            .entry(serde_json::to_string(&("gh", args)).unwrap())
            .or_default()
            .push(json!({"stdout": stdout, "stderr": stderr, "code": code}));
    }

    fn number(&mut self, id: u64) {
        let body = json!({"id": id}).to_string();
        self.answer(&v!["api", "-X", "GET", REPO], &body, "", 0);
    }

    /// Run `verb` with the sender's answers in place.
    fn run<T>(&mut self, verb: impl FnOnce() -> T) -> T {
        fs::write(
            &self.fixtures,
            serde_json::to_string(&self.answers).unwrap(),
        )
        .unwrap();
        let ran = verb();
        self.answers = serde_json::from_str(&fs::read_to_string(&self.fixtures).unwrap()).unwrap();
        ran
    }

    /// The calls of its `gh` that write.
    fn writes(&self) -> Vec<Vec<String>> {
        fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .map(|call| serde_json::from_value::<Vec<String>>(call["argv"].clone()).unwrap())
            .filter(|argv| argv[2] != "GET")
            .collect()
    }

    fn asked(&self) -> Vec<String> {
        fs::read_to_string(&self.asked)
            .unwrap_or_default()
            .lines()
            .map(String::from)
            .collect()
    }

    /// Move a call the world's `gh` would have answered to the sender's.
    fn takes(&mut self, world: &mut Real, args: &[String]) {
        let key = serde_json::to_string(&("gh", args)).unwrap();
        let answers = world.f.answers.remove(&key).expect("an answer to move");
        self.answers.entry(key).or_default().extend(answers);
    }
}

/// That the adapter itself pushed nothing and made no call that writes: all but
/// the `GET`s is the question which merge methods GitHub allows.
fn sent_nothing_itself(world: &Real) {
    assert!(world.pushes().is_empty(), "{:?}", world.pushes());
    let mut writes = world.writes();
    writes.retain(|argv| *argv != methods_args());
    assert!(writes.is_empty(), "{writes:?}");
}

fn refused_by_the_check(result: &(Output, Value), part: &str) {
    assert_eq!(result.0.status, 3, "{}", result.1);
    assert_eq!(
        result.1,
        json!({"refused": "outbound-check",
            "message": format!("the project's check refused {part}")})
    );
}

/// A new proposal through the sender, its `POST` answered there.
fn handed_proposal() -> (Real, Sending, String, String, Vec<String>) {
    let (mut world, base, head) = new_proposal(BOT_EMAIL);
    let mut sending = Sending::new(&mut world);
    let opened = world.opens("Change");
    sending.takes(&mut world, &opened);
    (world, sending, base, head, opened)
}

#[test]
fn each_verb_answers_through_the_sender_as_it_answers_without() {
    // `propose`, new and then updating. The adapter pushes nothing and makes no
    // call that writes, then or below.
    let (mut world, mut sending, base, head, opened) = handed_proposal();
    let result = sending.run(|| world.propose(&base, &head, &["--branch", "topic"]));
    assert_submitted(result, "1", &head);
    assert_eq!(world.branch("refs/heads/topic"), head);
    assert_eq!(sending.writes(), vec![opened]);
    assert_eq!(
        sending.asked(),
        ["push", "text title", "text head", "text base", "text body"]
    );
    let next = world.committed("next", BOT_EMAIL);
    world.repository();
    world.pull_at(&head, "pull-open.json");
    let patched = world.patches();
    sending.takes(&mut world, &patched);
    let result = sending.run(|| world.propose(&base, &next, &["--id", "1"]));
    assert_submitted(result, "1", &next);
    assert_eq!(world.branch("refs/heads/topic"), next);
    sent_nothing_itself(&world);

    // `merge`, which deletes the branch.
    let mut m = Merging::new();
    let mut sending = Sending::new(&mut m.world);
    m.passed();
    let commit = m.accepts("rebase");
    let merge = m.merge_args("rebase");
    sending.takes(&mut m.world, &merge);
    m.world.activity(BOT_ID);
    let result = sending.run(|| m.merge());
    assert_merged(result, &commit, true);
    assert_eq!(m.world.branch("refs/heads/topic"), "");
    assert_eq!(sending.writes(), vec![merge]);
    sent_nothing_itself(&m.world);

    // `delete`.
    let mut m = Merging::new();
    let mut sending = Sending::new(&mut m.world);
    m.passed();
    let close = closes(&mut m);
    sending.takes(&mut m.world, &close);
    m.world.activity(BOT_ID);
    let payload = sending.run(|| m.world.f.ok(&["delete", "1"]));
    assert_eq!(payload, json!({"announced": true}));
    assert_eq!(m.world.branch("refs/heads/topic"), "");
    assert_eq!(sending.writes(), vec![close]);
    sent_nothing_itself(&m.world);

    // `push-ref`, plain and leased, and `delete-ref`.
    let mut world = Real::new();
    let mut sending = Sending::new(&mut world);
    let (_, head) = world.change(BOT_EMAIL);
    world.git(&world.f.repo, &["update-ref", "refs/dolt/data", &head]);
    let payload = sending.run(|| world.f.ok(&["push-ref", "refs/dolt/data"]));
    assert_eq!(payload, json!({"announced": true}));
    assert_eq!(world.branch("refs/dolt/data"), head);
    world.git(&world.f.repo, &["checkout", "-q", "--orphan", "other"]);
    let other = world.committed("other", BOT_EMAIL);
    world.git(&world.f.repo, &["update-ref", "refs/dolt/data", &other]);
    let payload = sending.run(|| {
        world
            .f
            .ok(&["push-ref", "refs/dolt/data", "--lease", &head])
    });
    assert_eq!(payload, json!({"announced": true, "replaced": head}));
    assert_eq!(world.branch("refs/dolt/data"), other);
    let payload = sending.run(|| {
        world
            .f
            .ok(&["delete-ref", "refs/dolt/data", "--lease", &other])
    });
    assert_eq!(payload, json!({"deleted": true, "announced": true}));
    assert_eq!(world.branch("refs/dolt/data"), "");
    sent_nothing_itself(&world);
}

#[test]
fn a_refused_push_is_refused_outbound_check_and_opens_nothing() {
    let (mut world, mut sending, base, head, _) = handed_proposal();
    sending.check("[ \"$1\" = push ] && exit 1\nexit 0");
    let result = sending.run(|| world.propose(&base, &head, &["--branch", "topic"]));
    refused_by_the_check(&result, "the push");
    assert_eq!(world.branch("refs/heads/topic"), "");
    assert!(sending.writes().is_empty());
    sent_nothing_itself(&world);
}

#[test]
fn a_refused_title_opens_no_pull_request() {
    let (mut world, mut sending, base, head, _) = handed_proposal();
    sending.check("[ \"$*\" = 'text title' ] && exit 1\nexit 0");
    let result = sending.run(|| world.propose(&base, &head, &["--branch", "topic"]));
    refused_by_the_check(&result, "title");
    assert!(sending.writes().is_empty());
    sent_nothing_itself(&world);
}

#[test]
fn a_stale_lease_through_the_sender_is_a_stale_lease() {
    let mut world = Real::new();
    let mut sending = Sending::new(&mut world);
    let (_, head) = world.change(BOT_EMAIL);
    world.git(&world.f.repo, &["update-ref", "refs/dolt/data", &head]);
    sending.run(|| world.f.ok(&["push-ref", "refs/dolt/data"]));
    let other = world.committed("other", BOT_EMAIL);
    let next = world.committed("next", BOT_EMAIL);
    world.on_github(&next);
    // The ref moves while the check reads, after the adapter last saw it.
    sending.check(&format!(
        "env -u GIT_DIR -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES \
         '{}' -C '{}' update-ref refs/dolt/data {next}",
        real_git().display(),
        world.remote.display()
    ));
    world.git(&world.f.repo, &["update-ref", "refs/dolt/data", &other]);
    let (result, payload) = sending.run(|| {
        world
            .f
            .run(&["push-ref", "refs/dolt/data", "--lease", &head])
    });
    assert_eq!(result.status, 3, "{payload}");
    assert_eq!(payload, json!({"refused": "stale-lease", "held": next}));
    assert_eq!(world.branch("refs/dolt/data"), next);
    // And without a lease, a target that moved.
    let on = world.git(&world.f.repo, &["rev-parse", &next]);
    world.git(&world.f.repo, &["checkout", "-q", "--detach", &on]);
    let ours = world.committed("ours", BOT_EMAIL);
    world.git(&world.f.repo, &["update-ref", "refs/dolt/data", &ours]);
    sending.check(&format!(
        "env -u GIT_DIR -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES \
         '{}' -C '{}' update-ref refs/dolt/data {head}",
        real_git().display(),
        world.remote.display()
    ));
    let (_, payload) = sending.run(|| world.f.run(&["push-ref", "refs/dolt/data"]));
    assert_eq!(payload, json!({"refused": "target-moved"}));
    assert_eq!(world.branch("refs/dolt/data"), head);
    sent_nothing_itself(&world);
}

/// Its owner is told what to mend, which a refusal would not say; what GitHub
/// itself refuses is refused as without a sender.
#[test]
fn a_push_the_sender_could_not_check_is_an_error_and_one_github_refuses_a_refusal() {
    let mut world = Real::new();
    let mut sending = Sending::new(&mut world);
    world.change(BOT_EMAIL);
    world.git(&world.f.repo, &["update-ref", "refs/dolt/data", "HEAD"]);
    sending.check("exit 2");
    world.f.installation(&["octo-owner/scratch"]);
    let error = sending.run(|| world.f.error(&["push-ref", "refs/dolt/data"]));
    assert!(error.starts_with("the sender at "), "{error}");
    assert!(error.contains("check failed on the push"), "{error}");
    sending.check("exit 0");
    let hook = world.remote.join("hooks/pre-receive");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    support::stand_in(&hook, "exit 1\n");
    let (_, payload) = sending.run(|| world.f.run(&["push-ref", "refs/dolt/data"]));
    assert_eq!(payload, json!({"refused": "rejected"}));
    // No check in place: the sender answers before git has said anything.
    fs::remove_dir_all(sending.home.join("checks")).unwrap();
    world.f.installation(&["octo-owner/scratch"]);
    let error = sending.run(|| world.f.error(&["push-ref", "refs/dolt/data"]));
    assert!(error.contains("no check"), "{error}");
    assert_eq!(world.branch("refs/dolt/data"), "");
    sent_nothing_itself(&world);
}

#[test]
fn a_repository_outside_the_installation_is_not_installed_through_the_sender_too() {
    let mut world = Real::new();
    let mut sending = Sending::new(&mut world);
    world.change(BOT_EMAIL);
    world.git(&world.f.repo, &["update-ref", "refs/dolt/data", "HEAD"]);
    sending.answers.clear();
    let body = json!({"message": "Not Found"}).to_string();
    sending.answer(
        &v!["api", "-X", "GET", REPO],
        &body,
        "gh: Not Found (HTTP 404)\n",
        1,
    );
    world.f.installation(&["octo-owner/another"]);
    let (result, payload) = sending.run(|| world.f.run(&["push-ref", "refs/dolt/data"]));
    assert_eq!(result.status, 3, "{payload}");
    assert_eq!(payload["refused"], "not-installed");
    sent_nothing_itself(&world);
}

#[test]
fn a_sender_that_is_absent_down_or_cut_off_or_answers_no_json_is_an_error_and_nothing_is_sent_directly()
 {
    type Listener = fn(&Sending);
    let cases: [(&str, Listener); 4] = [
        ("absent", |_| {}),
        ("down", |s| drop(UnixListener::bind(s.socket()).unwrap())),
        ("cut off", |s| {
            let listener = UnixListener::bind(s.socket()).unwrap();
            std::thread::spawn(move || {
                for connection in listener.incoming() {
                    let mut line = String::new();
                    let _ = BufReader::new(connection.unwrap()).read_line(&mut line);
                }
            });
        }),
        ("no JSON", |s| {
            let listener = UnixListener::bind(s.socket()).unwrap();
            std::thread::spawn(move || {
                for connection in listener.incoming() {
                    let mut connection = connection.unwrap();
                    let _ = connection.write_all(b"made-up words\n");
                    let _ = io::copy(&mut connection, &mut io::sink());
                }
            });
        }),
    ];
    for (name, listen) in cases {
        let mut world = Real::new();
        let sending = Sending::set_up(&mut world);
        listen(&sending);
        world.change(BOT_EMAIL);
        world.git(&world.f.repo, &["update-ref", "refs/dolt/data", "HEAD"]);
        // A push and a call that writes.
        let error = world.f.error(&["push-ref", "refs/dolt/data"]);
        assert!(error.contains("sender"), "{name}: {error}");
        assert!(!error.contains("made-up"), "{name}: {error}");
        assert_eq!(world.branch("refs/dolt/data"), "", "{name}");
        sent_nothing_itself(&world);

        let mut m = Merging::new();
        let sending = Sending::set_up(&mut m.world);
        listen(&sending);
        m.passed();
        let error = m.world.f.error(&["delete", "1"]);
        assert!(error.contains("sender"), "{name}: {error}");
        sent_nothing_itself(&m.world);
    }
}

#[test]
fn review_writes_the_fixed_part_and_the_body() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    world.reading(&reading(pull_of("pull-open.json", &head)));
    let body = "A careful review.\n\nIts second paragraph.\n";
    let body_file = world.f.root().join("review-body");
    fs::write(&body_file, body).unwrap();
    let fingerprint = "8f36c9ebacffcc249fe6b063db97afa8b17afab3229289810b9388663db4c4d0";
    let record = format!(
        "Review: accept, at {head}, fingerprint sha256:{fingerprint}.\n\nThis is the factory's own review, made by a separate session of the factory, and not a second person's approval.\n\n{body}"
    );
    let post = v![
        "api",
        "-X",
        "POST",
        format!("{REPO}/issues/5/comments"),
        "-f",
        format!("body={record}")
    ];
    world.f.answer("gh", &post, &fixture("comment.json"));
    let body_path = body_file.to_str().unwrap();
    let result = world.f.ok(&[
        "review",
        "5",
        "--head",
        &head,
        "--verdict",
        "accept",
        "--fingerprint",
        fingerprint,
        "--body-file",
        body_path,
    ]);
    assert_eq!(result, json!({"announced": true}));
    assert!(world.f.argv("gh").contains(&post));
}

#[test]
fn a_public_text_naming_a_store_id_never_reaches_github() {
    let mut f = Forge::new();
    let body = f.root().join("body");
    fs::write(&body, "Built under ab-x9.").unwrap();
    let body = body.to_str().unwrap();
    for args in [
        vec![
            "propose",
            "--head",
            HEAD,
            "--base",
            BASE,
            "--title",
            "slug",
            "--body-file",
            body,
            "--branch",
            "slug",
        ],
        vec![
            "review",
            "5",
            "--head",
            HEAD,
            "--verdict",
            "accept",
            "--fingerprint",
            "8f36c9ebacffcc249fe6b063db97afa8b17afab3229289810b9388663db4c4d0",
            "--body-file",
            body,
        ],
    ] {
        let (result, payload) = f.run(&args);
        assert_eq!(result.status, 3, "{payload}");
        assert_eq!(payload["refused"], "store-id", "{payload}");
        assert!(f.h.calls().is_empty(), "{:?}", f.h.calls());
    }
}

fn review_comment(login: &str, id: u64, kind: &str, body: &str, association: &str) -> Value {
    json!({"user": {"login": login, "id": id, "type": kind}, "author_association": association, "body": body})
}

fn review_body() -> String {
    format!(
        "Review: accept, at {HEAD}, fingerprint sha256:8f36c9ebacffcc249fe6b063db97afa8b17afab3229289810b9388663db4c4d0.\n\nThis is the factory's own review, made by a separate session of the factory, and not a second person's approval.\n\nBody."
    )
}

fn read_review_pages(pages: Value) -> (Value, Vec<Vec<String>>) {
    let mut f = Forge::new();
    let path = format!("{REPO}/issues/5/comments?per_page=100");
    f.answer(
        "gh",
        &v!["api", "-X", "GET", path, "--paginate", "--slurp"],
        &pages.to_string(),
    );
    f.api(
        &format!("{REPO}/collaborators/owner/permission"),
        &fixture("permission-admin.json"),
    );
    f.api(
        &format!("{REPO}/collaborators/stranger/permission"),
        &fixture("permission-none.json"),
    );
    f.api(
        &format!("{REPO}/collaborators/writer/permission"),
        &json!({"permission": "write"}).to_string(),
    );
    let answer = f.ok(&["reviews", "5"]);
    (answer, f.argv("gh"))
}

#[test]
fn reviews_reads_only_comments_that_carry_the_record() {
    let (answer, _) = read_review_pages(json!([[
        review_comment("owner", 42, "User", &review_body(), "OWNER"),
        json_fixture("comments.json")[0].clone()
    ]]));
    assert_eq!(answer["reviews"].as_array().unwrap().len(), 1);
    assert_eq!(
        answer["reviews"][0],
        json!({"verdict":"accept", "head":HEAD, "fingerprint":"8f36c9ebacffcc249fe6b063db97afa8b17afab3229289810b9388663db4c4d0", "author":"owner", "counts":true})
    );
}

#[test]
fn a_review_by_the_factorys_app_counts() {
    let mut app = json_fixture("app-pull-comments.json")[1].clone();
    app["user"]["id"] = json!(BOT_ID);
    app["body"] = json!(review_body());
    let (answer, calls) = read_review_pages(json!([[app]]));
    assert_eq!(answer["reviews"][0]["author"], "pentaxis93-weforge[bot]");
    assert_eq!(answer["reviews"][0]["counts"], true);
    assert!(!calls.iter().any(|a| {
        a.iter()
            .any(|arg| arg == "user" || arg.contains("/permission"))
    }));
}

#[test]
fn a_review_by_an_account_with_write_access_counts() {
    let (answer, calls) = read_review_pages(json!([[
        review_comment("owner", 42, "User", &review_body(), "NONE"),
        review_comment("owner", 42, "User", &review_body(), "NONE"),
        review_comment("writer", 46, "User", &review_body(), "NONE")
    ]]));
    assert_eq!(
        answer["reviews"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["counts"].as_bool().unwrap())
            .collect::<Vec<_>>(),
        vec![true, true, true]
    );
    assert_eq!(
        calls
            .iter()
            .filter(|a| a
                .iter()
                .any(|arg| arg.ends_with("/collaborators/owner/permission")))
            .count(),
        1
    );
}

#[test]
fn a_review_by_an_account_without_it_or_by_another_bot_does_not() {
    let (answer, calls) = read_review_pages(json!([[
        review_comment("stranger", 44, "User", &review_body(), "OWNER"),
        review_comment("other[bot]", 45, "Bot", &review_body(), "OWNER")
    ]]));
    assert_eq!(
        answer["reviews"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["counts"].as_bool().unwrap())
            .collect::<Vec<_>>(),
        vec![false, false]
    );
    assert!(
        !calls
            .iter()
            .any(|a| a.iter().any(|arg| arg.contains("other[bot]/permission")))
    );
}

#[test]
fn the_comments_association_is_not_read() {
    let (answer, _) = read_review_pages(json!([[
        review_comment("owner", 42, "User", &review_body(), "NONE"),
        review_comment("stranger", 44, "User", &review_body(), "OWNER")
    ]]));
    assert_eq!(answer["reviews"][0]["counts"], true);
    assert_eq!(answer["reviews"][1]["counts"], false);
}

#[test]
fn reviews_reads_every_page() {
    let (answer, calls) = read_review_pages(json!([
        [review_comment("owner", 42, "User", &review_body(), "OWNER")],
        [review_comment("writer", 46, "User", &review_body(), "NONE")]
    ]));
    assert_eq!(answer["reviews"].as_array().unwrap().len(), 2);
    assert_eq!(answer["reviews"][0]["author"], "owner");
    assert_eq!(answer["reviews"][1]["author"], "writer");
    assert!(
        calls
            .iter()
            .any(|a| a.contains(&"--paginate".to_string()) && a.contains(&"--slurp".to_string()))
    );
}

#[test]
fn review_refuses_a_closed_or_merged_proposal() {
    for (name, status) in [
        ("pull-closed.json", "archived"),
        ("pull-merged.json", "merged"),
    ] {
        let mut world = Real::new();
        let (_, head) = world.proposed();
        let mut pull = pull_of(name, &head);
        if status == "merged" {
            world.git(
                &world.work,
                &["merge", "-q", "--no-ff", "-m", "merge", &head],
            );
            world.publish("refs/heads/main");
            pull["merge_commit_sha"] = json!(world.head());
        }
        world.reading(&reading(pull));
        let body_file = world.f.root().join("review-body");
        fs::write(&body_file, "Review.").unwrap();
        let result = world.f.refused(&[
            "review",
            "5",
            "--head",
            &head,
            "--verdict",
            "accept",
            "--fingerprint",
            "8f36c9ebacffcc249fe6b063db97afa8b17afab3229289810b9388663db4c4d0",
            "--body-file",
            body_file.to_str().unwrap(),
        ]);
        assert_eq!(result, json!({"refused": status}));
        assert!(
            !world
                .f
                .argv("gh")
                .iter()
                .any(|args| args.iter().any(|arg| arg == "POST"))
        );
    }
}

#[test]
fn review_refuses_a_moved_head() {
    let mut world = Real::new();
    let (_, head) = world.proposed();
    world.reading(&reading(pull_of("pull-open.json", &head)));
    let body_file = world.f.root().join("review-body");
    fs::write(&body_file, "Review.").unwrap();
    let result = world.f.refused(&[
        "review",
        "5",
        "--head",
        OTHER,
        "--verdict",
        "accept",
        "--fingerprint",
        "8f36c9ebacffcc249fe6b063db97afa8b17afab3229289810b9388663db4c4d0",
        "--body-file",
        body_file.to_str().unwrap(),
    ]);
    assert_eq!(result["refused"], "head-moved");
    assert!(
        !world
            .f
            .argv("gh")
            .iter()
            .any(|args| args.iter().any(|arg| arg == "POST"))
    );
}

#[test]
fn proposal_resolves_are_sent_once_to_github() {
    let (mut world, base, head) = new_proposal(BOT_EMAIL);
    let args = v![
        "api",
        "-X",
        "POST",
        PULLS,
        "-f",
        "title=Change",
        "-f",
        "head=topic",
        "-f",
        "base=main",
        "-f",
        format!("body={}\n\nResolves #2. Resolves #3.", BODY.trim_end())
    ];
    world.f.answer("gh", &args, &fixture("pull-opened.json"));
    assert_submitted(
        world.propose(
            &base,
            &head,
            &[
                "--branch",
                "topic",
                "--resolves",
                "2",
                "--resolves",
                "3",
                "--resolves",
                "2",
            ],
        ),
        "1",
        &head,
    );
    assert_eq!(world.writes(), vec![args]);
}

#[test]
fn proposal_update_preserves_github_resolution_sentences() {
    let mut world = Real::new();
    let (base, present) = world.change(BOT_EMAIL);
    world.on_github(&present);
    world.repository();
    let mut pull = pull_of("pull-open.json", &present);
    pull["head"]["repo"] = json!({"full_name":"octo-owner/scratch"});
    pull["number"] = json!(1);
    pull["head"]["ref"] = json!("topic");
    pull["body"] = json!("Old description. Resolves #7.");
    world.f.answer(
        "gh",
        &v!["api", "-X", "GET", format!("{PULLS}/1"), "--include"],
        &format!("HTTP/2.0 200 OK\r\nDate: {LATER}\r\n\r\n{pull}"),
    );
    let head = world.committed("round", BOT_EMAIL);
    let args = v![
        "api",
        "-X",
        "PATCH",
        format!("{PULLS}/1"),
        "-f",
        "title=Change",
        "-f",
        format!("body={}\n\nResolves #7. Resolves #8.", BODY.trim_end())
    ];
    world.f.answer("gh", &args, &fixture("pull-opened.json"));
    assert_submitted(
        world.propose(&base, &head, &["--id", "1", "--resolves", "8"]),
        "1",
        &head,
    );
    assert_eq!(world.writes(), vec![args]);
}

#[test]
fn github_state_reports_resolution_sentences() {
    let mut world = Real::new();
    let (_base, head) = world.change(BOT_EMAIL);
    let mut pull = pull_of("pull-open.json", &head);
    pull["body"] = json!("A change. Resolves #2. Resolves #3.");
    let answer = world.state(&reading(pull));
    assert_eq!(answer["resolves"], json!(["2", "3"]));
}

#[test]
fn github_rejects_wrong_resolution_id() {
    let (mut world, base, head) = new_proposal(BOT_EMAIL);
    let (result, answer) = world.propose(
        &base,
        &head,
        &["--branch", "topic", "--resolves", "not-a-number"],
    );
    assert_eq!(result.status, 1, "{answer}");
    assert!(answer["error"].as_str().unwrap().contains("issue number"));
}

/// What a new repository is asked for with.
const NEW: &str = "weforge-adapter-trial";

/// `create-repository` of [`NEW`], which names its forge since it has no
/// checkout to read one from.
fn create<'a>(rest: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["--forge", "github", "create-repository", NEW];
    args.extend_from_slice(rest);
    args
}

/// The call that creates [`NEW`].
fn new_repository_call(private: bool) -> Vec<String> {
    v![
        "api",
        "-X",
        "POST",
        "user/repos",
        "-f",
        format!("name={NEW}"),
        "-F",
        format!("private={private}"),
    ]
}

/// What `create-repository` answers of the captured repository.
fn new_repository_answer() -> Value {
    json!({
        "repository": "pentaxis93/weforge-adapter-trial",
        "url": "https://github.com/pentaxis93/weforge-adapter-trial.git",
    })
}

#[test]
fn create_repository_makes_a_private_repository_in_the_owners_account() {
    let mut f = Forge::bare();
    let description = f.root().join("description");
    fs::write(&description, "A new project.\n").unwrap();
    let mut call = new_repository_call(true);
    call.extend(v!["-f", "description=A new project."]);
    f.answer("gh", &call, &fixture("repository-created.json"));
    let answer = f.ok(&create(&[
        "--private",
        "--description-file",
        description.to_str().unwrap(),
    ]));
    assert_eq!(answer, new_repository_answer());
    assert_eq!(f.argv("gh"), vec![call]);
}

#[test]
fn create_repository_makes_a_public_one_without_a_description() {
    let mut f = Forge::bare();
    f.answer(
        "gh",
        &new_repository_call(false),
        &fixture("repository-created.json"),
    );
    assert_eq!(f.ok(&create(&["--public"])), new_repository_answer());
    assert_eq!(f.argv("gh"), vec![new_repository_call(false)]);
}

#[test]
fn create_repository_needs_a_visibility() {
    let mut f = Forge::bare();
    for visibility in [&[][..], &["--private", "--public"]] {
        let error = f.error(&create(visibility));
        assert!(
            error.contains("--private") && error.contains("--public"),
            "{error}"
        );
    }
    assert_eq!(f.calls(), Vec::<Value>::new());
}

#[test]
fn create_repository_refuses_a_name_github_would_not_hold() {
    let mut f = Forge::bare();
    for name in ["", ".", "..", "owner/name", "a name"] {
        let error = f.error(&["--forge", "github", "create-repository", name, "--private"]);
        assert!(error.contains("repository name"), "{name:?}: {error}");
    }
    assert_eq!(f.calls(), Vec::<Value>::new());
}

#[test]
fn a_name_that_exists_is_refused_exists() {
    let mut f = Forge::bare();
    f.reply(
        "gh",
        &new_repository_call(true),
        &fixture("repository-exists.json"),
        &fixture("repository-exists.err"),
        1,
    );
    assert_eq!(
        f.refused(&create(&["--private"])),
        json!({"refused": "exists", "id": format!("octo-owner/{NEW}")})
    );
    // Any other 422 says nothing of the name, and is an error.
    f.api_refuses(
        &new_repository_call(true),
        422,
        "Repository creation failed.",
    );
    let error = f.error(&create(&["--private"]));
    assert!(error.contains("HTTP 422"), "{error}");
}

#[test]
fn create_repository_needs_no_checkout() {
    let mut f = Forge::bare();
    let nowhere = f.root().join("nowhere");
    fs::create_dir(&nowhere).unwrap();
    f.answer(
        "gh",
        &new_repository_call(true),
        &fixture("repository-created.json"),
    );
    let argv = create(&["--private"]).into_iter().map(OsString::from);
    let (result, answer) = f.run_in(&nowhere, argv.collect(), &[]);
    assert_eq!(result.status, 0, "{answer} {}", result.stderr);
    assert_eq!(answer, new_repository_answer());
    assert_eq!(f.argv("git"), Vec::<Vec<String>>::new());
}

#[test]
fn create_repository_is_not_built_behind_a_sender() {
    let mut f = Forge::bare();
    let declared = f.root().join("github-send");
    fs::write(&declared, format!("{}\n", f.root().join("send").display())).unwrap();
    let (result, answer) = f.run_env(
        &create(&["--private"]),
        &[("WEFORGE_GITHUB_SEND", declared.to_str().unwrap())],
    );
    assert_eq!(result.status, 1, "{answer}");
    assert_eq!(
        answer,
        json!({"error": "create-repository is not built for a machine with an outbound check"})
    );
    assert_eq!(f.calls(), Vec::<Value>::new());
}

//! The GitHub adapter, exercised through the program with strict gh/git
//! subprocess fixtures. No test reaches GitHub.
// The calls a test expects are written as lists, borrowed where one is asked for.
#![allow(clippy::useless_vec)]
mod support;

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;

use serde_json::{Value, json};
use support::Harness;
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
        fs::write(
            &self.fixtures,
            serde_json::to_string(&self.answers).unwrap(),
        )
        .unwrap();
        let mut argv: Vec<OsString> = vec!["--repo".into(), self.repo.clone().into()];
        argv.extend(args.iter().map(OsString::from));
        let mut env: HashMap<OsString, OsString> =
            self.env.iter().map(|(k, v)| (k.into(), v.into())).collect();
        for (k, v) in extra {
            env.insert((*k).into(), (*v).into());
        }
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

#[test]
fn an_unbuilt_verb_says_so() {
    for (args, verb) in [
        (vec!["comments", "5"], "comments"),
        (
            vec!["comment", "5", "--body-file", "/nonexistent"],
            "comment",
        ),
        (vec!["default-branch", "--owner"], "default-branch --owner"),
    ] {
        let mut f = Forge::new();
        assert_eq!(
            f.error(&args),
            format!("{verb} is not built yet for GitHub")
        );
        assert!(f.argv("gh").is_empty());
    }
}

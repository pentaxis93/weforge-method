//! The GitHub adapter of the forge contract.
//!
//! It reaches GitHub two ways only: `gh api` for GitHub's REST calls and one
//! GraphQL query, and git over HTTPS with `gh` as the one credential helper. It acts as the App of the
//! running account's settings, with the token the minter leaves, and by no
//! other credential: its children start from a list of what they get, so no
//! token, askpass or git setting of a session's reaches one.

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    Adapter, ForgeError, NewRepository, Owner, Proposal, Result, Review, check_ref, checked_review,
    children_env, classify_push, failed, field, is_full_sha, may_merge, passwd, read_review_record,
    review_record,
};
use crate::clock::Utc;
use crate::github_settings::{self, Settings};
use crate::github_token::send_dir;
use crate::process::{self, CommandError, Output};

/// The program that renews the token, which each error of the token file's names.
const MINTER: &str = "weforge-github-token";

/// A token that expires within this many seconds counts as expired.
const LAST_MINUTE: i64 = 60;

/// The variables of the caller's environment a child gets, where it has them.
const PASSED: [&str; 8] = [
    "HOME",
    "PATH",
    "LANG",
    "LC_ALL",
    "TMPDIR",
    "SSL_CERT_FILE",
    "NIX_SSL_CERT_FILE",
    "GIT_SSL_CAINFO",
];

/// The variables every child is given, whatever the caller has.
const GIVEN: [(&str, &str); 8] = [
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GCM_INTERACTIVE", "never"),
    ("GH_HOST", "github.com"),
    ("GH_PROMPT_DISABLED", "1"),
    ("GH_NO_UPDATE_NOTIFIER", "1"),
    ("GH_NO_EXTENSION_UPDATE_NOTIFIER", "1"),
];

/// What precedes the verb of every git command that reaches GitHub.
pub(crate) const REMOTE_OPTIONS: [&str; 14] = [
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
    "core.hooksPath=/dev/null",
];

/// One ref's change at GitHub.
pub(crate) struct Update<'a> {
    /// The ref's full name.
    pub r: &'a str,
    /// What it becomes; `None` deletes it.
    pub new: Option<&'a str>,
    /// The lease: none, on the ref's absence (`Some(None)`) or on the commit
    /// it holds.
    pub lease: Option<Option<&'a str>>,
}

/// What the sender is asked, one line of JSON: the adapter writes it and the
/// sender reads it. After a push's line comes git's own protocol, the sender
/// being the receiving end.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum SenderRequest {
    Push {
        repository: String,
    },
    Call {
        repository: String,
        method: String,
        path: String,
        fields: Vec<(String, String)>,
    },
}

/// What begins the sender's word on a push, among what git prints of the far
/// end: the project's check refused it, or the sender failed.
pub(crate) const REFUSED: &str = "outbound-check: ";
pub(crate) const FAILED: &str = "weforge-github-send: ";

/// One field of a REST call: a string, or a boolean or number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Field {
    Str(String, String),
    Raw(String, String),
}

/// One REST call.
#[derive(Debug, Clone)]
pub(crate) struct Request<'a> {
    pub method: &'a str,
    pub path: String,
    pub fields: Vec<Field>,
    /// Keep the answer's headers.
    pub include: bool,
    /// Read every page of a list; the body is then the array of pages.
    pub paginate: bool,
}

impl<'a> Request<'a> {
    pub fn new(method: &'a str, path: impl Into<String>) -> Request<'a> {
        Request {
            method,
            path: path.into(),
            fields: Vec::new(),
            include: false,
            paginate: false,
        }
    }

    pub(crate) fn args(&self) -> Vec<String> {
        let mut args: Vec<String> = ["api", "-X", self.method, &self.path]
            .map(String::from)
            .to_vec();
        for field in &self.fields {
            let (flag, name, value) = match field {
                Field::Str(name, value) => ("-f", name, value),
                Field::Raw(name, value) => ("-F", name, value),
            };
            args.push(flag.into());
            args.push(format!("{name}={value}"));
        }
        if self.include {
            args.push("--include".into());
        }
        if self.paginate {
            args.extend(["--paginate".into(), "--slurp".into()]);
        }
        args
    }
}

/// What GitHub answered a call.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Answer {
    Ok {
        body: Value,
        headers: Vec<(String, String)>,
    },
    Http {
        code: u16,
        message: String,
        body: Value,
    },
}

/// The question which merge methods a repository allows.
const MERGE_METHODS: &str = "query($owner:String!,$name:String!){repository(owner:$owner,name:$name){rebaseMergeAllowed mergeCommitAllowed squashMergeAllowed}}";

/// A check still to report this long after the pull request's last update may
/// not have started: until then `ci` is neither `pass` nor `none`.
const SETTLING: i64 = 120;

/// One reading of a pull request.
#[derive(Debug, Clone)]
// A reading keeps what GitHub says of the request, read or not.
#[allow(dead_code)]
pub(crate) struct Pull {
    pub number: u64,
    pub state: String,
    pub merged: bool,
    pub title: String,
    pub body: String,
    pub author_id: u64,
    pub head_sha: String,
    pub head_ref: String,
    /// The repository that holds the head's branch, where GitHub names one:
    /// a fork that is gone has none.
    pub head_repository: Option<String>,
    pub base_ref: String,
    pub merge_commit_sha: Option<String>,
    pub updated_at: Utc,
    /// GitHub's time of the answer.
    pub date: Utc,
}

impl Pull {
    fn read(body: &Value, headers: &[(String, String)]) -> Result<Pull> {
        let missing =
            |name: &str| ForgeError::Failed(format!("GitHub's pull request has no {name}"));
        let text = |value: &Value, name: &str| {
            value
                .as_str()
                .map(String::from)
                .ok_or_else(|| missing(name))
        };
        let date = headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("date"))
            .and_then(|(_, value)| Utc::parse_http_date(value).ok())
            .ok_or_else(|| missing("Date header"))?;
        let head_sha = text(&body["head"]["sha"], "head")?;
        if !is_full_sha(&head_sha) {
            return Err(missing("full head commit SHA"));
        }
        Ok(Pull {
            number: body["number"].as_u64().ok_or_else(|| missing("number"))?,
            state: text(&body["state"], "state")?,
            merged: body["merged"].as_bool().ok_or_else(|| missing("merged"))?,
            title: text(&body["title"], "title")?,
            body: body["body"].as_str().unwrap_or_default().to_string(),
            author_id: body["user"]["id"]
                .as_u64()
                .ok_or_else(|| missing("author"))?,
            head_sha,
            head_ref: text(&body["head"]["ref"], "head branch")?,
            head_repository: body["head"]["repo"]["full_name"].as_str().map(String::from),
            base_ref: text(&body["base"]["ref"], "base branch")?,
            merge_commit_sha: body["merge_commit_sha"].as_str().map(String::from),
            updated_at: Utc::parse(body["updated_at"].as_str().unwrap_or_default())
                .map_err(|_| missing("time of update"))?,
            date,
        })
    }

    /// The contract's status: a draft is open, and one closed without
    /// merging is archived.
    fn status(&self) -> Result<&'static str> {
        match (self.merged, self.state.as_str()) {
            (true, _) => Ok("merged"),
            (false, "open") => Ok("open"),
            (false, "closed") => Ok("archived"),
            (false, other) => failed(format!("unknown pull request state: {other}")),
        }
    }
}

/// A pull request's number, from the identifier the contract carries.
fn number_of(id: &str) -> Result<u64> {
    match id.parse() {
        Ok(number) if number > 0 && id.bytes().all(|b| b.is_ascii_digit()) => Ok(number),
        _ => failed("a pull request number is required"),
    }
}

/// The entries of every page of a list whose pages hold them under `name`, or
/// are themselves arrays where `name` is none.
fn entries<'a>(pages: &'a Value, name: Option<&'a str>) -> impl Iterator<Item = &'a Value> {
    pages
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(move |page| match name {
            Some(name) => page[name].as_array(),
            None => page.as_array(),
        })
        .flatten()
}

/// Whether the checks GitHub Actions ran and the commit statuses, each the
/// newest of its kind, hold a failure, something unfinished, or a success.
#[derive(Debug, Default, PartialEq, Eq)]
struct Checks {
    fail: bool,
    pending: bool,
    pass: bool,
}

impl Checks {
    fn of(runs: &Value, statuses: &Value) -> Checks {
        let mut newest: BTreeMap<(u64, String), &Value> = BTreeMap::new();
        for run in entries(runs, Some("workflow_runs")) {
            let key = (
                run["workflow_id"].as_u64().unwrap_or_default(),
                run["event"].as_str().unwrap_or_default().to_string(),
            );
            let held = newest.entry(key).or_insert(run);
            if order(run) > order(held) {
                *held = run;
            }
        }
        let mut checks = Checks::default();
        for run in newest.values() {
            if run["status"] != "completed" {
                checks.pending = true;
                continue;
            }
            match run["conclusion"].as_str().unwrap_or_default() {
                "failure" | "timed_out" | "cancelled" | "startup_failure" | "action_required"
                | "stale" => checks.fail = true,
                "success" => checks.pass = true,
                _ => {}
            }
        }
        let mut newest: BTreeMap<&str, &Value> = BTreeMap::new();
        for status in entries(statuses, None) {
            let context = status["context"].as_str().unwrap_or_default();
            let held = newest.entry(context).or_insert(status);
            if order(status) > order(held) {
                *held = status;
            }
        }
        for status in newest.values() {
            match status["state"].as_str().unwrap_or_default() {
                "failure" | "error" => checks.fail = true,
                "pending" => checks.pending = true,
                "success" => checks.pass = true,
                _ => {}
            }
        }
        checks
    }
}

/// What orders a run or a status among those of its kind: when it was made,
/// then its number.
fn order(value: &Value) -> (&str, u64) {
    (
        value["created_at"].as_str().unwrap_or_default(),
        value["id"].as_u64().unwrap_or_default(),
    )
}

/// A response with its status line and headers, apart from its body.
fn split_headers(text: &str) -> (Vec<(String, String)>, &str) {
    let mut headers = Vec::new();
    let mut rest = text;
    if !text.starts_with("HTTP/") {
        return (headers, rest);
    }
    while let Some((line, after)) = rest.split_once('\n') {
        rest = after;
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_string(), value.trim().to_string()));
        }
    }
    (headers, rest)
}

/// Read what `gh api` gave.
pub(crate) fn read_answer(output: &Output, include: bool) -> Result<Answer> {
    let (headers, body) = if include {
        split_headers(&output.stdout)
    } else {
        (Vec::new(), output.stdout.as_str())
    };
    let parsed = || -> Result<Value> {
        if body.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(body).or_else(|error| failed(format!("gh api: {error}")))
    };
    if output.status == 0 {
        return Ok(Answer::Ok {
            body: parsed()?,
            headers,
        });
    }
    let code = Regex::new(r"\(HTTP (\d{3})\)")
        .expect("a regex")
        .captures(&output.stderr)
        .and_then(|found| found[1].parse().ok());
    match code {
        Some(code) if output.status == 1 => {
            let body = parsed().unwrap_or(Value::Null);
            let message = body["message"].as_str().unwrap_or_default().to_string();
            Ok(Answer::Http {
                code,
                message,
                body,
            })
        }
        _ => failed(first_line(&output.stderr, output.status)),
    }
}

fn first_line(stderr: &str, status: i32) -> String {
    match stderr.lines().find(|line| !line.trim().is_empty()) {
        Some(line) => line.trim().to_string(),
        None => format!("gh exited {status}"),
    }
}

/// `text` as one part of a URL.
fn encode(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// The owner and name of the repository `url` names on github.com.
fn repository_of(url: &str) -> Result<(String, String)> {
    const NAME: &str = r"([A-Za-z0-9._-]+)/([A-Za-z0-9._-]+?)(?:\.git)?";
    let forms = [
        format!(r"^https://github\.com/{NAME}/?$"),
        format!(r"^git@github\.com:{NAME}$"),
        format!(r"^ssh://git@github\.com/{NAME}$"),
    ];
    for form in &forms {
        if let Some(found) = Regex::new(form).expect("a regex").captures(url) {
            let (owner, name) = (found[1].to_string(), found[2].to_string());
            if [&owner, &name]
                .iter()
                .all(|part| *part != "." && *part != "..")
            {
                return Ok((owner, name));
            }
        }
    }
    // A URL that names a user other than git's own, or a password, is never
    // printed.
    let user = match url.split_once("://") {
        Some((scheme, rest)) => {
            let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
            authority
                .rsplit_once('@')
                .filter(|(user, _)| !(scheme == "ssh" && *user == "git"))
        }
        None => url
            .split(['/', ':'])
            .next()
            .unwrap_or_default()
            .rsplit_once('@')
            .filter(|(user, _)| *user != "git"),
    };
    // `user:password@host:path` has its password before the first colon.
    let password = !url.contains("://")
        && url
            .split('/')
            .next()
            .unwrap_or_default()
            .split_once('@')
            .is_some_and(|(before, _)| before.contains(':'));
    if user.is_some() || password {
        return failed("the origin remote carries credentials");
    }
    failed(format!(
        "the origin remote does not point at github.com: {url}"
    ))
}

/// The token in `file`, which must hold it and a time of expiry more than a
/// minute after `now`.
pub(crate) fn read_token(file: &Path, now: Utc) -> Result<String> {
    let error = |why: String| {
        ForgeError::Failed(format!(
            "the token file {}: {why}; {MINTER} writes it",
            file.display()
        ))
    };
    let text = fs::read_to_string(file).map_err(|e| error(e.to_string()))?;
    let mut lines = text.lines();
    let token = lines.next().unwrap_or_default().trim();
    if token.is_empty() || token.contains(char::is_whitespace) {
        return Err(error("it holds no token".into()));
    }
    let expiry = lines
        .next()
        .and_then(|line| Utc::parse(line.trim()).ok())
        .ok_or_else(|| error("it gives no time of expiry".into()))?;
    if expiry.since(now) <= LAST_MINUTE {
        return Err(error(format!(
            "the token expired at {expiry} or expires within a minute"
        )));
    }
    Ok(token.to_string())
}

/// What of `env` a child of the adapter's is given.
pub(crate) fn passed_env(env: &HashMap<OsString, OsString>) -> HashMap<OsString, OsString> {
    env.iter()
        .filter(|(name, _)| {
            name.to_str()
                .is_some_and(|name| PASSED.contains(&name) || name.starts_with("STUB_"))
        })
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect()
}

/// The environment of the adapter's children: what of `env`, the caller's with
/// `HOME` and `PATH` restored, passes to them, and what they are always given.
pub(crate) fn github_env(
    env: &HashMap<OsString, OsString>,
    token: &str,
    config_dir: &Path,
) -> HashMap<OsString, OsString> {
    let mut given = passed_env(env);
    for (name, value) in GIVEN {
        given.insert(name.into(), value.into());
    }
    given.insert("GH_TOKEN".into(), token.into());
    given.insert("GH_CONFIG_DIR".into(), config_dir.into());
    given
}

/// `gh`'s directory of the factory's own, under the home `passwd` names, made
/// empty where it is absent.
pub(crate) fn config_dir(passwd_home: &str) -> Result<PathBuf> {
    let dir = Path::new(passwd_home).join(".local/state/weforge/gh");
    match fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)
    {
        Ok(()) => Ok(dir),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(dir),
        Err(error) => failed(format!("{}: {error}", dir.display())),
    }
}

/// `text` with the token's own text taken out.
pub(crate) fn redact(text: &str, token: &str) -> String {
    text.replace(token, "<token>")
}

/// The App's side of a call, which needs no checkout: where its children run,
/// what they are given, the token and the settings.
pub(crate) struct App {
    dir: PathBuf,
    env: HashMap<OsString, OsString>,
    token: String,
    settings: Settings,
}

impl App {
    /// The App of the running account's settings, its children run in `repo`,
    /// or without one in `gh`'s own directory.
    pub(crate) fn new(repo: Option<&Path>) -> Result<App> {
        let failed_settings = |error: github_settings::SettingsError| ForgeError::Failed(error.0);
        let entry = passwd();
        let env = children_env(entry.clone(), &[".local/bin"])?;
        let file = github_settings::own_settings_file().map_err(failed_settings)?;
        let settings = Settings::read(&file).map_err(failed_settings)?;
        let now = Utc::now(&std::env::vars_os().collect())
            .map_err(|error| ForgeError::Failed(error.to_string()))?;
        let token = read_token(&settings.token_file, now)?;
        let home = entry.map(|(home, _)| home).unwrap_or_default();
        let config = config_dir(&home)?;
        let env = github_env(&env, &token, &config);
        Ok(App {
            dir: repo.map_or(config, Path::to_path_buf),
            env,
            token,
            settings,
        })
    }

    /// Run `program` under the App's environment, with the token taken out of
    /// whatever it says.
    fn run(
        &self,
        program: &str,
        args: &[String],
        allowed: &[i32],
    ) -> std::result::Result<Output, CommandError> {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        match process::run(OsStr::new(program), &args, &self.dir, &self.env, allowed) {
            Ok(output) => Ok(Output {
                status: output.status,
                stdout: redact(&output.stdout, &self.token),
                stderr: redact(&output.stderr, &self.token),
            }),
            Err(error) => Err(CommandError {
                output: redact(&error.output, &self.token),
                ..error
            }),
        }
    }

    /// Make one REST call by `gh`, here and now.
    fn api(&self, request: &Request) -> Result<Answer> {
        // `gh` is asked for 1 so that an HTTP refusal is read, not raised.
        let output = self.run("gh", &request.args(), &(1..=255).collect::<Vec<_>>())?;
        read_answer(&output, request.include)
    }
}

impl Owner for App {
    fn create_repository(&self, request: &NewRepository) -> Result<Value> {
        // A new repository has no check, so a machine with a sender makes none.
        if send_dir().map_err(ForgeError::Failed)?.is_some() {
            return failed("create-repository is not built for a machine with an outbound check");
        }
        let name = request.name;
        if !is_name(name) {
            return failed(format!(
                "a repository name is letters, digits, '.', '-' and '_', not {name:?}"
            ));
        }
        let mut call = Request::new("POST", "user/repos");
        call.fields = vec![
            Field::Str("name".into(), name.into()),
            Field::Raw("private".into(), request.private.to_string()),
        ];
        if let Some(file) = request.description_file {
            let text = fs::read_to_string(file)
                .map_err(|error| ForgeError::Failed(format!("{file}: {error}")))?;
            call.fields
                .push(Field::Str("description".into(), text.trim_end().into()));
        }
        match self.api(&call)? {
            Answer::Ok { body, .. } => Ok(json!({
                "repository": field(&body, "full_name")?,
                "url": field(&body, "clone_url")?,
            })),
            Answer::Http {
                code: 422, body, ..
            } if body["errors"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|error| error["message"].as_str())
                .any(|message| message.contains("name already exists")) =>
            {
                Err(ForgeError::Exists {
                    reason: "exists".into(),
                    id: format!("{}/{name}", self.settings.owner_login),
                })
            }
            Answer::Http { code, message, .. } => Err(http(code, &message)),
        }
    }
}

/// Whether `part` can be the name of an account or of a repository on GitHub.
fn is_name(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        && part != "."
        && part != ".."
}

pub struct GitHub {
    app: App,
    owner: String,
    name: String,
    /// The HTTPS address every git call that reaches GitHub names.
    address: String,
    /// The API path of the repository, `repos/<owner>/<name>`.
    api_path: String,
    /// Whether the checkout's own configuration has been checked.
    checked: Cell<bool>,
}

impl GitHub {
    pub fn new(repo: &Path) -> Result<GitHub> {
        let app = App::new(Some(repo))?;
        let origin = app.run(
            "git",
            &["config", "--get", "remote.origin.url"].map(String::from),
            &[1],
        )?;
        if origin.status == 1 {
            return failed("the checkout has no origin remote");
        }
        let (owner, name) = repository_of(origin.stdout.trim())?;
        Ok(GitHub {
            app,
            address: format!("https://github.com/{owner}/{name}.git"),
            api_path: format!("repos/{owner}/{name}"),
            owner,
            name,
            checked: Cell::new(false),
        })
    }

    fn issue_repository(&self, repository: Option<&str>) -> Result<String> {
        match repository {
            None => Ok(self.api_path.clone()),
            Some(name) => {
                let mut parts = name.split('/');
                match (parts.next(), parts.next(), parts.next()) {
                    (Some(owner), Some(name), None) if is_name(owner) && is_name(name) => {
                        Ok(format!("repos/{owner}/{name}"))
                    }
                    _ => failed("a GitHub repository must be <owner>/<name>"),
                }
            }
        }
    }

    fn issue_read(&self, request: &Request) -> Result<Value> {
        match self.api(request)? {
            Answer::Ok { body, .. } => Ok(body),
            Answer::Http { code: 410, .. } => Err(ForgeError::Refused("issues-off".into())),
            Answer::Http { code, message, .. } => Err(http(code, &message)),
        }
    }

    fn author(
        &self,
        path: &str,
        user: &Value,
        permissions: &mut HashMap<String, bool>,
    ) -> Result<(String, bool, bool)> {
        let login = user["login"]
            .as_str()
            .ok_or_else(|| ForgeError::Failed("an author has no login".into()))?;
        let id = user["id"]
            .as_u64()
            .ok_or_else(|| ForgeError::Failed("an author has no id".into()))?;
        let kind = user["type"]
            .as_str()
            .ok_or_else(|| ForgeError::Failed("an author has no type".into()))?;
        let factory = id == self.app.settings.bot_id;
        let counts = if factory {
            true
        } else if kind == "Bot" {
            false
        } else if let Some(counts) = permissions.get(login) {
            *counts
        } else {
            let permission = self.read(&Request::new(
                "GET",
                format!("{path}/collaborators/{login}/permission"),
            ))?;
            let counts = matches!(permission["permission"].as_str(), Some("admin" | "write"));
            permissions.insert(login.to_string(), counts);
            counts
        };
        Ok((login.to_string(), factory, counts))
    }

    fn issue_value(
        &self,
        path: &str,
        value: &Value,
        permissions: &mut HashMap<String, bool>,
    ) -> Result<super::issues::Issue> {
        let number = value["number"]
            .as_u64()
            .ok_or_else(|| ForgeError::Failed("an issue has no number".into()))?;
        let (author, factory, counts) = self.author(path, &value["user"], permissions)?;
        let status = match value["state"].as_str() {
            Some("open") => "open",
            Some("closed") if value["state_reason"] == "completed" => "solved",
            Some("closed") => "closed",
            _ => return failed("an issue has unknown status"),
        };
        Ok(super::issues::Issue {
            id: number.to_string(),
            reference: format!("{}#{number}", named_in(path)),
            title: value["title"].as_str().unwrap_or_default().to_string(),
            author,
            factory,
            counts,
            at: value["created_at"].clone(),
            text: value["body"].as_str().unwrap_or_default().to_string(),
            status: status.to_string(),
            labels: value["labels"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|label| label["name"].as_str().map(str::to_string))
                .collect(),
            comments: Vec::new(),
        })
    }

    /// Make one REST call. A 404 or 403 on the repository's own path is
    /// refused `not-installed` where the installation does not hold it.
    fn api(&self, request: &Request) -> Result<Answer> {
        let sender = match request.method {
            "GET" => None,
            _ => self.sender()?,
        };
        let answer = match sender {
            Some(socket) => read_answer(&self.hand_call(&socket, request)?, request.include)?,
            None => self.app.api(request)?,
        };
        if let Answer::Http {
            code: 403 | 404, ..
        } = &answer
            && (request.path == self.api_path
                || request.path.starts_with(&format!("{}/", self.api_path))
                || request.path.starts_with(&format!("{}?", self.api_path)))
        {
            self.require_installed()?;
        }
        Ok(answer)
    }

    /// The body of a call that must succeed.
    fn read(&self, request: &Request) -> Result<Value> {
        match self.api(request)? {
            Answer::Ok { body, .. } => Ok(body),
            Answer::Http { code, message, .. } => Err(http(code, &message)),
        }
    }

    /// The checkout's repository, `<owner>/<name>`.
    fn full_name(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }

    /// Refuse `not-installed` where the App's installation does not hold the
    /// checkout's repository.
    fn require_installed(&self) -> Result<()> {
        self.require_installed_of(&self.full_name())
    }

    /// `require_installed`, of the repository `full` names.
    fn require_installed_of(&self, full: &str) -> Result<()> {
        let mut request = Request::new("GET", "installation/repositories");
        request.paginate = true;
        let pages = self.read(&request)?;
        let held = pages
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|page| page["repositories"].as_array())
            .flatten()
            .filter_map(|repository| repository["full_name"].as_str())
            .any(|name| name.eq_ignore_ascii_case(full));
        if held {
            return Ok(());
        }
        Err(ForgeError::RefusedWith {
            reason: "not-installed".into(),
            message: format!(
                "{full} is not in the App's installation; add it in the App's settings"
            ),
        })
    }

    /// Run a git command that reaches GitHub. The outer error is the
    /// adapter's refusal to run it; the inner is git's own, kept whole for the
    /// caller to classify.
    fn git_remote(&self, args: &[String]) -> Result<std::result::Result<Output, CommandError>> {
        self.check_configuration()?;
        let mut all: Vec<String> = REMOTE_OPTIONS.map(String::from).to_vec();
        all.extend_from_slice(args);
        Ok(self.app.run("git", &all, &[]))
    }

    /// Once a run, stop where the checkout's own configuration could carry a
    /// call to another address or credential.
    fn check_configuration(&self) -> Result<()> {
        if self.checked.get() {
            return Ok(());
        }
        let args = [
            "config",
            "--show-scope",
            "--name-only",
            "--get-regexp",
            r"^(url|http|credential)\.|^core\.askpass$",
        ]
        .map(String::from);
        let found = self.app.run("git", &args, &[1])?;
        for line in found.stdout.lines() {
            if let Some((scope, key)) = line.split_once('\t')
                && (scope == "local" || scope == "worktree")
            {
                return failed(format!(
                    "the checkout's own git configuration sets {key}, which changes how git reaches GitHub"
                ));
            }
        }
        self.checked.set(true);
        Ok(())
    }

    /// The error of a git call that reached for GitHub: `not-installed` where
    /// GitHub refused it and the installation does not hold the repository.
    fn refused_reach(&self, error: &CommandError) -> Result<()> {
        let refused = Regex::new(r"(?i)\b403\b|not found").expect("a regex");
        if refused.is_match(&error.output) {
            self.require_installed()?;
        }
        Ok(())
    }

    /// A git call that must succeed.
    fn reach(&self, args: &[String]) -> Result<Output> {
        match self.git_remote(args)? {
            Ok(output) => Ok(output),
            Err(error) => {
                self.refused_reach(&error)?;
                Err(error.into())
            }
        }
    }

    /// The sender's socket, `socket` in the directory the machine names for
    /// it, or `None` where the machine has no sender.
    fn sender(&self) -> Result<Option<PathBuf>> {
        let dir = send_dir().map_err(ForgeError::Failed)?;
        Ok(dir.map(|dir| dir.join("socket")))
    }

    /// Change one ref at GitHub: by git here, or on a machine with a sender by
    /// the same git command with the sender as the far end. The inner error is
    /// git's own, as [`GitHub::git_remote`] gives it.
    fn push_remote(&self, update: &Update) -> Result<std::result::Result<Output, CommandError>> {
        let push = |options: &[&str], address: String| {
            let mut args: Vec<String> = options.iter().map(|option| option.to_string()).collect();
            args.push("push".into());
            if let Some(expected) = update.lease {
                args.push(format!(
                    "--force-with-lease={}:{}",
                    update.r,
                    expected.unwrap_or_default()
                ));
            }
            args.push(address);
            args.push(format!("{}:{}", update.new.unwrap_or_default(), update.r));
            self.git_remote(&args)
        };
        let Some(socket) = self.sender()? else {
            return push(&[], self.address.clone());
        };
        let repository = self.full_name();
        let request = SenderRequest::Push {
            repository: repository.clone(),
        };
        let stream = self.hand(&socket, &request)?;
        let descriptor = stream.as_raw_fd();
        if process::inherited(&stream, true).is_err() {
            return failed("the sender's socket could not be handed to git");
        }
        let allowed = ["-c", "protocol.fd.allow=always"];
        let pushed = push(&allowed, format!("fd::{descriptor}"))?;
        let Err(error) = &pushed else {
            return Ok(pushed);
        };
        let said = |begins: &str| {
            let mut lines = error.output.lines();
            lines.find_map(|line| Some(line.strip_prefix("remote: ")?.strip_prefix(begins)?.trim()))
        };
        if let Some(message) = said(REFUSED) {
            return Err(outbound_check(message));
        }
        if let Some(why) = said(FAILED) {
            return Err(self.sender_failed(&socket, &repository, why));
        }
        // Git came to no word on the ref, or the sender's git took no pack.
        if error.status == 128 || error.output.contains("(unpacker error)") {
            return Err(self.sender_failed(&socket, &repository, error.output.trim()));
        }
        Ok(pushed)
    }

    /// The error of a sender that failed, or the refusal that explains it:
    /// that the installation lacks `repository`, which the sender was to write.
    fn sender_failed(&self, socket: &Path, repository: &str, why: &str) -> ForgeError {
        match self.require_installed_of(repository) {
            Err(absent @ ForgeError::RefusedWith { .. }) => absent,
            _ => ForgeError::Failed(format!("the sender at {}: {why}", socket.display())),
        }
    }

    /// Connect to the sender and give it a request's line.
    fn hand(&self, socket: &Path, request: &SenderRequest) -> Result<UnixStream> {
        let mut stream = UnixStream::connect(socket).map_err(|error| {
            let at = socket.display();
            ForgeError::Failed(format!("the sender at {at} cannot be reached: {error}"))
        })?;
        // A sender that answers before it has read everything closes its end,
        // and the write fails: its answer is what says why.
        let _ = stream.write_all(format!("{}\n", json!(request)).as_bytes());
        Ok(stream)
    }

    /// Hand the sender a call that writes, and give what `gh` gave it. A
    /// refusal of the project's check is `outbound-check`.
    fn hand_call(&self, socket: &Path, request: &Request) -> Result<Output> {
        // The sender's table has strings alone.
        let fields = request
            .fields
            .iter()
            .map(|field| match field {
                Field::Str(name, value) | Field::Raw(name, value) => (name.clone(), value.clone()),
            })
            .collect();
        // The repository the path writes to, which `--in` may make another
        // than the checkout's: the sender holds the path to the one named.
        let repository = request.path.strip_prefix("repos/").map_or_else(
            || self.full_name(),
            |rest| rest.split('/').take(2).collect::<Vec<_>>().join("/"),
        );
        let call = SenderRequest::Call {
            repository: repository.clone(),
            method: request.method.into(),
            path: request.path.clone(),
            fields,
        };
        let mut line = String::new();
        // What closes after its line with input unread resets the connection,
        // so the line is judged, not the read.
        let _ = BufReader::new(self.hand(socket, &call)?).read_line(&mut line);
        let answer: Value = serde_json::from_str(&line).unwrap_or_default();
        if let (Some(status), Some(stdout), Some(stderr)) = (
            answer["status"].as_i64(),
            answer["stdout"].as_str(),
            answer["stderr"].as_str(),
        ) {
            return Ok(Output {
                status: i32::try_from(status).unwrap_or(-1),
                stdout: redact(stdout, &self.app.token),
                stderr: redact(stderr, &self.app.token),
            });
        }
        if let ("outbound-check", Some(message)) = (
            answer["refused"].as_str().unwrap_or_default(),
            answer["message"].as_str(),
        ) {
            return Err(outbound_check(message));
        }
        let why = answer["error"].as_str().unwrap_or("it gave no answer");
        Err(self.sender_failed(socket, &repository, why))
    }

    /// Push, classifying a rejection. The sender pushes under a lease of its
    /// own on what it fetched, so that one gone stale is a target that moved.
    fn push(&self, update: &Update) -> Result<Output> {
        match self.push_remote(update)? {
            Ok(output) => Ok(output),
            Err(error) if error.output.contains("stale info") => {
                Err(ForgeError::Refused("target-moved".into()))
            }
            Err(error) => {
                self.refused_reach(&error)?;
                Err(classify_push(error))
            }
        }
    }

    /// A local git call that must succeed, its output trimmed.
    fn git(&self, args: &[&str]) -> Result<String> {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        Ok(self.app.run("git", &args, &[])?.stdout.trim().to_string())
    }

    /// The commit `name` names in the checkout.
    fn commit(&self, name: &str) -> Result<String> {
        let commit = self.git(&["rev-parse", "--verify", &format!("{name}^{{commit}}")])?;
        if !is_full_sha(&commit) {
            return failed(format!("{name} names no full commit SHA"));
        }
        Ok(commit)
    }

    /// The default branch's name and head, fetched apart from the caller's
    /// branches.
    fn default_head(&self) -> Result<(String, String)> {
        self.fetch_default(&self.repository()?)
    }

    /// The repository as GitHub describes it.
    fn repository(&self) -> Result<Value> {
        self.read(&Request::new("GET", self.api_path.clone()))
    }

    /// The first method the repository allows of a rebase, a merge commit and a
    /// squash. GitHub's REST answer names them only to a token that can write;
    /// its GraphQL answer names them to one that reads. The query writes
    /// nothing, so it is not the sender's.
    fn merge_method(&self) -> Result<&'static str> {
        let mut request = Request::new("POST", "graphql");
        request.fields = vec![
            Field::Str("query".into(), MERGE_METHODS.into()),
            Field::Str("owner".into(), self.owner.clone()),
            Field::Str("name".into(), self.name.clone()),
        ];
        let body = match self.app.api(&request)? {
            Answer::Ok { body, .. } => body,
            Answer::Http { code, message, .. } => return Err(http(code, &message)),
        };
        let allowed = &body["data"]["repository"];
        for (setting, method) in [
            ("rebaseMergeAllowed", "rebase"),
            ("mergeCommitAllowed", "merge"),
            ("squashMergeAllowed", "squash"),
        ] {
            match allowed[setting].as_bool() {
                Some(true) => return Ok(method),
                Some(false) => {}
                None => {
                    return failed("GitHub does not say which merge methods the repository allows");
                }
            }
        }
        failed("the repository allows no merge method")
    }

    /// Fetch the default branch `repository` names.
    fn fetch_default(&self, repository: &Value) -> Result<(String, String)> {
        let Some(branch) = repository["default_branch"].as_str() else {
            return failed("GitHub names no default branch");
        };
        check_ref(&format!("refs/heads/{branch}"))?;
        let r = format!("refs/weforge/default-branch/{branch}");
        let refspec = format!("refs/heads/{branch}:{r}");
        super::fetch_retrying_ref_lock(&r, || {
            self.reach(&[
                "fetch".into(),
                "--no-tags".into(),
                self.address.clone(),
                refspec.clone(),
            ])
        })?;
        Ok((branch.to_string(), self.commit(&r)?))
    }

    /// What GitHub holds at `r`, or `None` where it holds nothing there.
    fn held(&self, r: &str) -> Result<Option<String>> {
        let listing = self.reach(&["ls-remote".into(), self.address.clone(), r.into()])?;
        Ok(listing
            .stdout
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .find(|(_, name)| *name == r)
            .map(|(sha, _)| sha.to_string()))
    }

    /// Read the pull request once.
    pub(crate) fn pull(&self, number: u64) -> Result<Pull> {
        let mut request = Request::new("GET", format!("{}/pulls/{number}", self.api_path));
        request.include = true;
        match self.api(&request)? {
            Answer::Ok { body, headers } => Pull::read(&body, &headers),
            Answer::Http { code, message, .. } => Err(http(code, &message)),
        }
    }

    /// Whether the checkout holds the commit `name`.
    fn holds(&self, name: &str) -> Result<bool> {
        let args = [
            "rev-parse".into(),
            "--verify".into(),
            "--quiet".into(),
            format!("{name}^{{commit}}"),
        ];
        Ok(self.app.run("git", &args, &[1])?.status == 0)
    }

    /// The `ci` of `pull`'s head.
    fn ci(&self, pull: &Pull) -> Result<&'static str> {
        let head = &pull.head_sha;
        let list = |path: String| {
            let mut request = Request::new("GET", path);
            request.paginate = true;
            self.read(&request)
        };
        let runs = list(format!(
            "{}/actions/runs?head_sha={head}&per_page=100",
            self.api_path
        ))?;
        let statuses = list(format!(
            "{}/commits/{head}/statuses?per_page=100",
            self.api_path
        ))?;
        let checks = Checks::of(&runs, &statuses);
        if checks.fail {
            return Ok("fail");
        }
        if checks.pending {
            return Ok("pending");
        }
        let workflows = self.read(&Request::new(
            "GET",
            format!("{}/actions/workflows?per_page=1", self.api_path),
        ))?;
        let Some(workflows) = workflows["total_count"].as_u64() else {
            return failed("GitHub gives no count of the workflows");
        };
        if workflows > 0 && pull.date.since(pull.updated_at) < SETTLING {
            return Ok("pending");
        }
        Ok(if checks.pass { "pass" } else { "none" })
    }

    /// Read the pull request once, bring its head into the checkout where it
    /// is lacking or `fetch` asks for it, and give with it `state`'s whole
    /// answer.
    pub(crate) fn snapshot(&self, number: u64, fetch: bool) -> Result<(Pull, Value)> {
        let pull = self.pull(number)?;
        let status = pull.status()?;
        let merged_commit = match status {
            "merged" => match &pull.merge_commit_sha {
                Some(commit) => Some(commit.clone()),
                None => return failed("GitHub gives no commit for the merge"),
            },
            _ => None,
        };
        let (_, default_head) = self.default_head()?;
        let head = &pull.head_sha;
        let fetched = format!("refs/weforge/proposals/{number}/head");
        if fetch || !self.holds(head)? {
            self.reach(&[
                "fetch".into(),
                "--no-tags".into(),
                self.address.clone(),
                format!("+refs/pull/{number}/head:{fetched}"),
            ])?;
            if self.commit(&fetched)? != *head {
                return failed(format!(
                    "the head of pull request {number} moved while it was read; read it again"
                ));
            }
        }
        let other = match &merged_commit {
            Some(commit) => format!("{commit}^1"),
            None => default_head,
        };
        let base = self.git(&["merge-base", head, &other])?;
        let mut state = json!({
            "status": status,
            "head": head,
            "merged_commit": merged_commit,
            "ci": self.ci(&pull)?,
            "base": base,
            "title": pull.title,
            "description": pull.body,
            "resolves": super::issues::resolve_ids(&pull.body, true),
            "branch": pull.head_ref,
        });
        if fetch {
            state["fetched"] = json!(fetched);
        }
        Ok((pull, state))
    }

    /// Whose each branch is: the account that last created its name, by
    /// GitHub's activity of branch creations, or none where GitHub names none,
    /// as for an account that is gone.
    fn creators(&self) -> Result<HashMap<String, Option<u64>>> {
        let mut request = Request::new(
            "GET",
            format!(
                "{}/activity?activity_type=branch_creation&per_page=100",
                self.api_path
            ),
        );
        request.paginate = true;
        let pages = self.read(&request)?;
        let mut newest: HashMap<String, ((&str, u64), Option<u64>)> = HashMap::new();
        for entry in entries(&pages, None) {
            let Some(r) = entry["ref"].as_str() else {
                continue;
            };
            let actor = entry["actor"]["id"].as_u64();
            let made = (
                entry["timestamp"].as_str().unwrap_or_default(),
                entry["id"].as_u64().unwrap_or_default(),
            );
            match newest.get(r) {
                Some((held, _)) if *held >= made => {}
                _ => {
                    newest.insert(r.to_string(), (made, actor));
                }
            }
        }
        Ok(newest
            .into_iter()
            .map(|(r, (_, actor))| (r, actor))
            .collect())
    }

    /// Whether the branch `name` is the factory's: the App's bot created it,
    /// and no one has made it again since.
    fn owns_branch(&self, name: &str) -> Result<bool> {
        let creators = self.creators()?;
        Ok(creators.get(&format!("refs/heads/{name}")) == Some(&Some(self.app.settings.bot_id)))
    }

    /// Whether the commit `tip` is one a proposal may push over: held here, and
    /// committed by the factory's bot or already on the default branch.
    fn replaceable(&self, tip: &str, default: &str) -> Result<bool> {
        let held = self.app.run(
            "git",
            &["cat-file".into(), "-e".into(), format!("{tip}^{{commit}}")],
            &[1, 128],
        )?;
        if held.status != 0 {
            return Ok(false);
        }
        let committer = self.git(&["log", "-1", "--format=%ce", tip])?;
        Ok(committer == self.app.settings.identity().1 || self.ancestor(tip, default)?)
    }

    /// Whether `a` is an ancestor of `b`. A commit the checkout lacks is no
    /// ancestor of anything.
    fn ancestor(&self, a: &str, b: &str) -> Result<bool> {
        let args = [
            "merge-base".into(),
            "--is-ancestor".into(),
            a.into(),
            b.into(),
        ];
        Ok(self.app.run("git", &args, &[1, 128])?.status == 0)
    }

    /// Push `head` to `branch`, under a lease on `expected` where one is given
    /// (`Some(None)` leases the branch's absence). False where git rejects it
    /// because the branch is not as it was read.
    fn push_branch(&self, head: &str, branch: &str, lease: Option<Option<&str>>) -> Result<bool> {
        let r = format!("refs/heads/{branch}");
        let update = Update {
            r: &r,
            new: Some(head),
            lease,
        };
        match self.push_remote(&update)? {
            Ok(_) => Ok(true),
            Err(error) if error.output.contains("stale info") => Ok(false),
            Err(error) => {
                self.refused_reach(&error)?;
                match classify_push(error) {
                    ForgeError::Refused(reason) if reason == "target-moved" => Ok(false),
                    other => Err(other),
                }
            }
        }
    }

    /// Open a proposal from `branch`, or give the one already open at `head`.
    fn open_proposal(
        &self,
        proposal: &Proposal,
        branch: &str,
        default: (&str, &str),
        body: &str,
    ) -> Result<Value> {
        let (default_branch, default_head) = default;
        let head = proposal.head;
        check_ref(&format!("refs/heads/{branch}"))?;
        if branch == default_branch {
            return failed("the default branch is not proposed from");
        }
        let found = self.read(&Request::new(
            "GET",
            format!(
                "{}/pulls?head={}:{}&state=open",
                self.api_path,
                self.owner,
                encode(branch)
            ),
        ))?;
        if let Some(open) = found.as_array().and_then(|list| list.first()) {
            let Some(number) = open["number"].as_u64() else {
                return failed("GitHub's pull request has no number");
            };
            if open["head"]["sha"].as_str() == Some(head) {
                return Ok(submitted(number, head));
            }
            return Err(ForgeError::Exists {
                reason: "proposal-exists".into(),
                id: number.to_string(),
            });
        }
        let taken = || ForgeError::Refused("branch-taken".into());
        match self.held(&format!("refs/heads/{branch}"))? {
            None => {
                if !self.push_branch(head, branch, Some(None))? {
                    return Err(taken());
                }
            }
            Some(tip) => {
                // At the proposed head nothing is pushed, so no commit is
                // replaced, whoever committed it.
                if (tip != head && !self.replaceable(&tip, default_head)?)
                    || !self.owns_branch(branch)?
                {
                    return Err(taken());
                }
                if tip != head {
                    let lease = (!self.ancestor(&tip, head)?).then_some(Some(tip.as_str()));
                    if !self.push_branch(head, branch, lease)? {
                        return Err(taken());
                    }
                }
            }
        }
        let mut request = Request::new("POST", format!("{}/pulls", self.api_path));
        request.fields = vec![
            Field::Str("title".into(), proposal.title.into()),
            Field::Str("head".into(), branch.into()),
            Field::Str("base".into(), default_branch.into()),
            Field::Str("body".into(), body.into()),
        ];
        let opened = self.read(&request)?;
        let Some(number) = opened["number"].as_u64() else {
            return failed("GitHub's pull request has no number");
        };
        Ok(submitted(number, head))
    }

    /// Bring the open proposal `number` to `proposal`'s head, title and
    /// description. The words are written first and the head last, so that a
    /// proposal found at the new head was updated whole.
    fn update_proposal(
        &self,
        number: u64,
        proposal: &Proposal,
        default_branch: &str,
        body: &str,
    ) -> Result<Value> {
        let head = proposal.head;
        let pull = self.pull(number)?;
        let status = pull.status()?;
        if status != "open" {
            return Err(ForgeError::Refused(status.into()));
        }
        // Its branch's name means another branch here.
        let ours = format!("{}/{}", self.owner, self.name);
        let theirs = pull.head_repository.as_deref();
        if !theirs.is_some_and(|theirs| theirs.eq_ignore_ascii_case(&ours)) {
            let theirs = theirs.unwrap_or("a repository GitHub does not name");
            return failed(format!(
                "pull request {number} comes from {theirs}, not {ours}"
            ));
        }
        if let Some(branch) = proposal.branch
            && branch != pull.head_ref
        {
            return failed(format!(
                "pull request {number} comes from {}, not {branch}",
                pull.head_ref
            ));
        }
        if pull.head_ref == default_branch {
            return failed("the default branch is not proposed from");
        }
        let present = pull.head_sha.as_str();
        let descends = self.ancestor(present, head)?;
        if !descends && proposal.lease != Some(present) {
            return Err(ForgeError::ProposalMoved(present.to_string()));
        }
        let body = super::issues::add_resolutions(body, proposal.resolves, &pull.body, true)?;
        let mut request = Request::new("PATCH", format!("{}/pulls/{number}", self.api_path));
        request.fields = vec![
            Field::Str("title".into(), proposal.title.into()),
            Field::Str("body".into(), body),
        ];
        self.read(&request)?;
        if present != head {
            let lease = (!descends).then_some(Some(present));
            if !self.push_branch(head, &pull.head_ref, lease)? {
                let held = self.held(&format!("refs/heads/{}", pull.head_ref))?;
                return Err(ForgeError::ProposalMoved(held.unwrap_or_default()));
            }
        }
        Ok(submitted(number, head))
    }

    /// Delete `r` from GitHub under git's lease on `lease`: true where this
    /// deleted it, false where it was already absent. A ref that holds another
    /// commit is a stale lease with it.
    fn delete_leased(&self, r: &str, lease: &str) -> Result<bool> {
        let update = Update {
            r,
            new: None,
            lease: Some(Some(lease)),
        };
        let Err(error) = self.push_remote(&update)? else {
            return Ok(true);
        };
        if !error.output.contains("stale info") {
            self.refused_reach(&error)?;
        }
        match self.held(r)? {
            None => Ok(false),
            Some(held) if held != lease => Err(ForgeError::StaleLease(Some(held))),
            Some(_) => Err(classify_push(error)),
        }
    }

    /// Whether `pull`'s branch is one the factory opened and may delete: the
    /// App's own pull request, from a branch the App made.
    fn own_pull_branch(&self, pull: &Pull) -> Result<bool> {
        Ok(pull.author_id == self.app.settings.bot_id
            && pull.head_ref != pull.base_ref
            && self.owns_branch(&pull.head_ref)?)
    }

    /// Delete the branch of the merged `pull`, under a lease on its head. True
    /// where it is gone; false where it is not the App's, has moved or could
    /// not be deleted, which is no failure of the merge.
    fn delete_merged_branch(&self, pull: &Pull) -> bool {
        let gone = || -> Result<bool> {
            if !self.own_pull_branch(pull)? {
                return Ok(false);
            }
            self.delete_leased(&format!("refs/heads/{}", pull.head_ref), &pull.head_sha)?;
            Ok(true)
        };
        gone().unwrap_or(false)
    }

    /// The tree of `commit`.
    fn tree(&self, commit: &str) -> Result<String> {
        self.git(&["rev-parse", "--verify", &format!("{commit}^{{tree}}")])
    }

    fn push_ref_leased(&self, r: &str, lease: &str) -> Result<Value> {
        if !is_full_sha(lease) {
            return failed("a lease must be a full commit SHA");
        }
        if r.starts_with("refs/heads/") {
            return failed("a lease is refused for a branch, which only a merge moves");
        }
        let held = self.held(r)?;
        if held.as_deref() != Some(lease) {
            return Err(ForgeError::StaleLease(held));
        }
        let local = self.commit(r)?;
        let update = Update {
            r,
            new: Some(r),
            lease: Some(Some(lease)),
        };
        if let Err(error) = self.push_remote(&update)? {
            if error.output.contains("stale info") {
                return Err(ForgeError::StaleLease(self.held(r)?));
            }
            self.refused_reach(&error)?;
            return Err(classify_push(error));
        }
        if self.held(r)?.as_deref() != Some(local.as_str()) {
            return failed("push succeeded but the forge did not confirm the replaced ref");
        }
        Ok(json!({"announced": true, "replaced": lease}))
    }
}

/// The `<owner>/<name>` of an API path `repos/<owner>/<name>`.
fn named_in(path: &str) -> &str {
    path.strip_prefix("repos/").unwrap_or(path)
}

/// The project's check refused what the sender was handed.
fn outbound_check(message: &str) -> ForgeError {
    ForgeError::RefusedWith {
        reason: "outbound-check".into(),
        message: message.into(),
    }
}

/// The answer of a proposal submitted.
fn submitted(number: u64, head: &str) -> Value {
    json!({"id": number.to_string(), "revision": head, "announced": true})
}

/// An HTTP refusal that no verb gives a reason of its own.
fn http(code: u16, message: &str) -> ForgeError {
    ForgeError::Failed(format!("GitHub refused the call: {message} (HTTP {code})"))
}

fn unbuilt<T>(verb: &str) -> Result<T> {
    failed(format!("{verb} is not built yet for GitHub"))
}

impl Adapter for GitHub {
    fn issue(&self, repository: Option<&str>, id: &str) -> Result<super::issues::Issue> {
        let path = self.issue_repository(repository)?;
        let number = id
            .parse::<u64>()
            .ok()
            .filter(|n| *n > 0 && id.bytes().all(|b| b.is_ascii_digit()))
            .ok_or_else(|| ForgeError::Failed("an issue number is required".into()))?;
        let value = self.issue_read(&Request::new("GET", format!("{path}/issues/{number}")))?;
        if value.get("pull_request").is_some() {
            return failed(format!("{number} is a pull request, not an issue"));
        }
        let mut permissions = HashMap::new();
        let mut issue = self.issue_value(&path, &value, &mut permissions)?;
        let mut request = Request::new(
            "GET",
            format!("{path}/issues/{number}/comments?per_page=100"),
        );
        request.paginate = true;
        let pages = self.issue_read(&request)?;
        for comment in entries(&pages, None) {
            let (author, factory, counts) =
                self.author(&path, &comment["user"], &mut permissions)?;
            issue.comments.push(super::issues::IssueComment {
                id: comment["id"].to_string(),
                author,
                factory,
                counts,
                at: comment["created_at"].clone(),
                text: comment["body"].as_str().unwrap_or_default().to_string(),
            });
        }
        Ok(issue)
    }

    fn issues(&self, repository: Option<&str>, all: bool) -> Result<Vec<super::issues::Issue>> {
        let path = self.issue_repository(repository)?;
        let state = if all { "all" } else { "open" };
        let mut request = Request::new("GET", format!("{path}/issues?state={state}&per_page=100"));
        request.paginate = true;
        let pages = self.issue_read(&request)?;
        let mut permissions = HashMap::new();
        entries(&pages, None)
            .filter(|issue| issue.get("pull_request").is_none())
            .map(|value| self.issue_value(&path, value, &mut permissions))
            .collect()
    }

    fn may_write_issues(&self, repository: Option<&str>) -> Result<()> {
        // GitHub would let the App open an issue on any public repository, so
        // the installation is asked first and not left to GitHub's refusal.
        let path = self.issue_repository(repository)?;
        self.require_installed_of(named_in(&path))
    }

    fn open_issue(&self, repository: Option<&str>, title: &str, body: &str) -> Result<String> {
        let path = self.issue_repository(repository)?;
        let mut request = Request::new("POST", format!("{path}/issues"));
        request.fields = vec![
            Field::Str("title".into(), title.into()),
            Field::Str("body".into(), body.into()),
        ];
        match self.issue_read(&request)?["number"].as_u64() {
            Some(number) => Ok(number.to_string()),
            None => failed("GitHub gives no number for the new issue"),
        }
    }

    fn write_on_issue(&self, repository: Option<&str>, id: &str, text: &str) -> Result<()> {
        let path = self.issue_repository(repository)?;
        let mut request = Request::new("POST", format!("{path}/issues/{id}/comments"));
        request.fields = vec![Field::Str("body".into(), text.into())];
        self.issue_read(&request)?;
        Ok(())
    }

    fn label_issue(&self, _repository: Option<&str>, _id: &str, _slug: &str) -> Result<()> {
        Ok(())
    }

    fn end_issue(&self, repository: Option<&str>, id: &str, solved: bool) -> Result<()> {
        let path = self.issue_repository(repository)?;
        let reason = if solved { "completed" } else { "not_planned" };
        let mut request = Request::new("PATCH", format!("{path}/issues/{id}"));
        request.fields = vec![
            Field::Str("state".into(), "closed".into()),
            Field::Str("state_reason".into(), reason.into()),
        ];
        self.issue_read(&request)?;
        Ok(())
    }

    /// GitHub holds what it accepted.
    fn announce_issue(&self, _repository: Option<&str>) -> bool {
        true
    }

    fn issue_reference(&self, repository: Option<&str>, id: &str) -> Result<String> {
        let path = self.issue_repository(repository)?;
        Ok(format!("{}#{id}", named_in(&path)))
    }

    fn resolution(
        &self,
        repository: Option<&str>,
        proposal: &str,
        commit: &str,
    ) -> Result<(String, String)> {
        let number = number_of(proposal)?;
        let path = self.issue_repository(repository)?;
        if path.eq_ignore_ascii_case(&self.api_path) {
            return Ok((format!("#{number}"), commit.into()));
        }
        let own = self.full_name();
        Ok((format!("{own}#{number}"), format!("{own}@{commit}")))
    }

    fn default_branch(&self) -> Result<Value> {
        let (branch, head) = self.default_head()?;
        Ok(json!({"branch": branch, "head": head}))
    }

    fn state(&self, id: &str, fetch: bool, newest: bool) -> Result<Value> {
        if newest {
            return failed("state --newest is Radicle's");
        }
        Ok(self.snapshot(number_of(id)?, fetch)?.1)
    }

    fn propose(&self, proposal: &Proposal) -> Result<Value> {
        if !is_full_sha(proposal.head) {
            return failed("a full head commit SHA is required");
        }
        if !is_full_sha(proposal.base) {
            return failed("a full base commit SHA is required");
        }
        let title = proposal.title;
        if title.trim().is_empty() || title.contains('\n') || title.contains('\r') {
            return failed("a pull request title must be a nonempty single line");
        }
        let number = proposal
            .id
            .filter(|id| !id.is_empty())
            .map(number_of)
            .transpose()?;
        if let Some(lease) = proposal.lease {
            if number.is_none() {
                return failed("a lease is for updating a pull request, which takes --id");
            }
            if !is_full_sha(lease) {
                return failed("a lease must be a full commit SHA");
            }
        }
        if number.is_none() && proposal.branch.is_none() {
            return failed("propose on GitHub needs --branch");
        }
        let body = fs::read_to_string(proposal.body_file)
            .map_err(|error| ForgeError::Failed(format!("{}: {error}", proposal.body_file)))?;
        let (default_branch, default_head) = self.default_head()?;
        let tracked = format!("refs/weforge/default-branch/{default_branch}");
        let on_default = [
            "merge-base".into(),
            "--is-ancestor".into(),
            proposal.base.into(),
            tracked,
        ];
        if self.app.run("git", &on_default, &[1])?.status != 0 {
            return failed("the base is not on the default branch");
        }
        match (number, proposal.branch) {
            (Some(number), _) => self.update_proposal(number, proposal, &default_branch, &body),
            (None, Some(branch)) => {
                let body = super::issues::add_resolutions(&body, proposal.resolves, "", true)?;
                self.open_proposal(proposal, branch, (&default_branch, &default_head), &body)
            }
            (None, None) => failed("propose on GitHub needs --branch"),
        }
    }

    fn merge(&self, id: &str, head: Option<&str>) -> Result<Value> {
        let number = number_of(id)?;
        let (pull, state) = self.snapshot(number, false)?;
        let status = state["status"].as_str().unwrap_or_default();
        if status == "merged" {
            return Ok(json!({"merged_commit": state["merged_commit"]}));
        }
        if status != "open" {
            return Err(ForgeError::Refused(status.into()));
        }
        may_merge(&state, head)?;
        let repository = self.repository()?;
        let (branch, default_head) = self.fetch_default(&repository)?;
        if pull.base_ref != branch {
            return failed(format!(
                "pull request {number} targets {}, not the default branch {branch}",
                pull.base_ref
            ));
        }
        if state["base"] != default_head {
            return Err(ForgeError::Refused("target-moved".into()));
        }
        let method = self.merge_method()?;
        let mut request = Request::new("PUT", format!("{}/pulls/{number}/merge", self.api_path));
        request.fields = vec![
            Field::Str("merge_method".into(), method.into()),
            Field::Str("sha".into(), pull.head_sha.clone()),
        ];
        let merged = match self.api(&request)? {
            Answer::Ok { body, .. } => match body["sha"].as_str() {
                Some(sha) if is_full_sha(sha) => sha.to_string(),
                _ => return failed("GitHub merged and named no commit"),
            },
            Answer::Http { code: 409, .. } => {
                return Err(ForgeError::Refused("head-moved".into()));
            }
            Answer::Http {
                code: 405, message, ..
            } if message.to_lowercase().contains("merge conflicts") => {
                return Err(ForgeError::Refused("target-moved".into()));
            }
            // These say GitHub will not merge: what the repository's rules
            // withhold, a draft among them. An outage, a rejected token, a
            // missing pull request or a rate limit says nothing of them.
            Answer::Http {
                code: code @ (403 | 405 | 422),
                message,
                ..
            } if !(code == 403 && message.to_lowercase().contains("rate limit")) => {
                return Err(ForgeError::RefusedWith {
                    reason: "blocked".into(),
                    message,
                });
            }
            Answer::Http { code, message, .. } => return Err(http(code, &message)),
        };
        self.fetch_default(&repository)?;
        if self.tree(&pull.head_sha)? != self.tree(&merged)? {
            return failed(format!(
                "GitHub merged {number} as {merged} onto a default branch that moved: its tree differs from the tested tree; the merge stands"
            ));
        }
        let deleted = self.delete_merged_branch(&pull);
        Ok(json!({"merged_commit": merged, "announced": true, "branch_deleted": deleted}))
    }

    fn delete(&self, id: &str) -> Result<Value> {
        let number = number_of(id)?;
        let (pull, state) = self.snapshot(number, false)?;
        if state["status"] == "open" {
            let mut request = Request::new("PATCH", format!("{}/pulls/{number}", self.api_path));
            request.fields = vec![Field::Str("state".into(), "closed".into())];
            self.read(&request)?;
        }
        if self.own_pull_branch(&pull)? {
            let r = format!("refs/heads/{}", pull.head_ref);
            match self.delete_leased(&r, &pull.head_sha) {
                // A branch that moved, or is gone, is no failure.
                Ok(_) | Err(ForgeError::StaleLease(_)) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(json!({"announced": true}))
    }

    fn push_ref(&self, r: &str, lease: Option<&str>) -> Result<Value> {
        check_ref(r)?;
        match lease {
            Some(lease) => self.push_ref_leased(r, lease),
            None => {
                // The default branch moves by `merge` alone, which the city's
                // line holds.
                if let Some(branch) = r.strip_prefix("refs/heads/") {
                    let repository = self.read(&Request::new("GET", self.api_path.clone()))?;
                    let Some(default) = repository["default_branch"].as_str() else {
                        return failed("GitHub names no default branch");
                    };
                    if branch == default {
                        return Err(ForgeError::Refused(
                            "default-branch: only `merge` moves it".into(),
                        ));
                    }
                }
                self.push(&Update {
                    r,
                    new: Some(r),
                    lease: None,
                })?;
                Ok(json!({"announced": true}))
            }
        }
    }

    fn delete_ref(&self, r: &str, lease: &str) -> Result<Value> {
        check_ref(r)?;
        if !is_full_sha(lease) {
            return failed("a lease must be a full commit SHA");
        }
        if let Some(name) = r.strip_prefix("refs/heads/") {
            let repository = self.repository()?;
            if repository["default_branch"].as_str() == Some(name) {
                return failed("the default branch is not deleted");
            }
            if !self.owns_branch(name)? {
                return match self.held(r)? {
                    None => Ok(json!({"deleted": false, "announced": true})),
                    Some(_) => failed(format!("{r} is not a branch the factory made")),
                };
            }
        }
        let deleted = self.delete_leased(r, lease)?;
        Ok(json!({"deleted": deleted, "announced": true}))
    }

    fn branches(&self) -> Result<Value> {
        let repository = self.repository()?;
        let default = repository["default_branch"].as_str().unwrap_or_default();
        let mut request = Request::new("GET", format!("{}/branches?per_page=100", self.api_path));
        request.paginate = true;
        let pages = self.read(&request)?;
        let creators = self.creators()?;
        let branches: Vec<Value> = entries(&pages, None)
            .filter_map(|branch| {
                Some((branch["name"].as_str()?, branch["commit"]["sha"].as_str()?))
            })
            .filter(|(name, _)| {
                *name != default
                    && creators.get(&format!("refs/heads/{name}"))
                        == Some(&Some(self.app.settings.bot_id))
            })
            .map(|(name, head)| json!({"name": name, "head": head}))
            .collect();
        Ok(json!({"branches": branches}))
    }

    fn review(&self, id: &str, review: &Review) -> Result<Value> {
        let body = checked_review(review)?;
        let number = number_of(id)?;
        let (pull, state) = self.snapshot(number, false)?;
        let status = state["status"].as_str().unwrap_or_default();
        if status != "open" {
            return Err(ForgeError::Refused(status.into()));
        }
        if pull.head_sha != review.head {
            return Err(ForgeError::Refused("head-moved".into()));
        }
        let mut request = Request::new(
            "POST",
            format!("{}/issues/{number}/comments", self.api_path),
        );
        request.fields = vec![Field::Str(
            "body".into(),
            review_record(review.verdict, review.head, review.fingerprint, &body),
        )];
        self.read(&request)?;
        Ok(json!({"announced": true}))
    }

    fn reviews(&self, id: &str) -> Result<Value> {
        let number = number_of(id)?;
        let mut request = Request::new(
            "GET",
            format!("{}/issues/{number}/comments?per_page=100", self.api_path),
        );
        request.paginate = true;
        let pages = self.read(&request)?;
        let mut permissions = HashMap::new();
        let mut reviews = Vec::new();
        for comment in entries(&pages, None) {
            let Some((verdict, head, fingerprint)) =
                comment["body"].as_str().and_then(read_review_record)
            else {
                continue;
            };
            let (login, _, counts) =
                self.author(&self.api_path, &comment["user"], &mut permissions)?;
            reviews.push(json!({"verdict": verdict, "head": head, "fingerprint": fingerprint, "author": login, "counts": counts}));
        }
        Ok(json!({"reviews": reviews}))
    }

    fn unread(&self, _id: &str, _head: &str, _to: &str) -> Result<Value> {
        unbuilt("unread")
    }

    fn announce_refs(&self) -> Result<Value> {
        failed("announce is Radicle's")
    }

    fn push_home(&self, _replace: bool) -> Result<Value> {
        failed("push-home is Radicle's")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(status: i32, stdout: &str, stderr: &str) -> Output {
        Output {
            status,
            stdout: stdout.into(),
            stderr: stderr.into(),
        }
    }

    const HEADERS: &str = include_str!("../../tests/fixtures/github/include-headers.txt");
    const MOVED: &str = include_str!("../../tests/fixtures/github/merge-head-modified.json");
    const MOVED_ERR: &str = include_str!("../../tests/fixtures/github/merge-head-modified.err");

    #[test]
    fn an_answer_with_headers_gives_the_date_and_the_body() {
        let text = format!("{}\n\n{{\"number\": 1}}", HEADERS.trim_end());
        let Answer::Ok { body, headers } = read_answer(&output(0, &text, ""), true).unwrap() else {
            panic!("an answer");
        };
        assert_eq!(body, json!({"number": 1}));
        assert!(headers.contains(&(
            "Date".to_string(),
            "Thu, 12 Nov 2026 00:52:41 GMT".to_string()
        )));
        // Carriage returns end the lines of a real response.
        let text = text.replace('\n', "\r\n");
        let Answer::Ok { body, headers } = read_answer(&output(0, &text, ""), true).unwrap() else {
            panic!("an answer");
        };
        assert_eq!(body, json!({"number": 1}));
        assert_eq!(headers.len(), 2);
    }

    #[test]
    fn a_slurped_answer_gives_the_pages() {
        let answer = read_answer(&output(0, "[[1, 2], [3]]", ""), false).unwrap();
        assert_eq!(
            answer,
            Answer::Ok {
                body: json!([[1, 2], [3]]),
                headers: Vec::new()
            }
        );
    }

    #[test]
    fn an_http_error_gives_its_code_and_message() {
        let answer = read_answer(&output(1, MOVED, MOVED_ERR), false).unwrap();
        let Answer::Http {
            code,
            message,
            body,
        } = answer
        else {
            panic!("an HTTP error");
        };
        assert_eq!(code, 409);
        assert_eq!(
            message,
            "Head branch was modified. Review and try the merge again."
        );
        assert_eq!(body["status"], "409");
    }

    #[test]
    fn an_empty_answer_is_null_and_any_other_failure_is_an_error() {
        let answer = read_answer(&output(0, "", ""), false).unwrap();
        assert_eq!(
            answer,
            Answer::Ok {
                body: Value::Null,
                headers: Vec::new()
            }
        );
        assert_eq!(
            read_answer(&output(4, "", "\nnot logged in\nmore\n"), false),
            Err(ForgeError::Failed("not logged in".into()))
        );
        // As `gh` gives a GraphQL error.
        assert_eq!(
            read_answer(&output(1, r#"{"errors":[{}]}"#, "gh: no such\n"), false),
            Err(ForgeError::Failed("gh: no such".into()))
        );
    }

    #[test]
    fn a_request_writes_strings_and_numbers_apart() {
        let mut request = Request::new("PUT", "repos/o/r/pulls/1/merge");
        request.fields = vec![
            Field::Str("sha".into(), "abc".into()),
            Field::Raw("force".into(), "true".into()),
        ];
        request.include = true;
        request.paginate = true;
        assert_eq!(
            request.args(),
            [
                "api",
                "-X",
                "PUT",
                "repos/o/r/pulls/1/merge",
                "-f",
                "sha=abc",
                "-F",
                "force=true",
                "--include",
                "--paginate",
                "--slurp"
            ]
        );
    }
}

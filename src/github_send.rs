//! The sender: the one way a session's write reaches GitHub on a machine that
//! has one. It takes one request a connection and runs the project's check on
//! what it would send. A call it makes itself; a push it gives to git's own
//! `receive-pack`, whose hook ([`hook`]) asks the check and sends it on. What a
//! check prints is never read, and neither an answer nor the journal quotes the
//! request. `docs/delivery.md` says how a check is placed and asked.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{BufRead, Read};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::json;

use crate::clock::Utc;
use crate::forge::github::{self, Answer, Field, SenderRequest, read_answer};
use crate::forge::{self, check_ref, is_full_sha};
use crate::github_token::{send_dir, send_token_file};
use crate::process::{self, Output};

/// The variable that names another home for the sender's account, for the
/// tests alone.
pub const HOME_VARIABLE: &str = "WEFORGE_GITHUB_SEND_HOME";

/// The seconds a check is given.
const TIMEOUT_VARIABLE: &str = "WEFORGE_OUTBOUND_CHECK_TIMEOUT";
const TIMEOUT: u64 = 120;

/// The account the sender runs as, which takes no place from its environment.
const ACCOUNT: &str = "weforge-github-send";

/// The most bytes of a request's line.
const LINE: usize = 1 << 20;

/// The largest pack git takes, which is the largest GitHub does.
const PACK: &str = "receive.maxInputSize=2g";

/// The variables that tell the check, and the hook, the repository's name and
/// number.
const REPOSITORY: &str = "WEFORGE_REPOSITORY";
const NUMBER: &str = "WEFORGE_REPOSITORY_ID";

/// The file in a mirror in which the hook leaves the journal its verdict.
const VERDICT: &str = "verdict";

/// What came of a write.
#[derive(Debug, Clone)]
pub enum Reply {
    /// What the program that sent gave.
    Ran(Output),
    /// The project's check refused a part, which the message names.
    Refused(String),
    Error(String),
}

impl Reply {
    /// The answer's one line, to a call.
    fn line(&self) -> String {
        let answer = match self {
            Reply::Ran(output) => json!({
                "status": output.status,
                "stdout": output.stdout,
                "stderr": output.stderr,
            }),
            Reply::Refused(message) => {
                json!({"refused": "outbound-check", "message": message})
            }
            Reply::Error(error) => json!({"error": error}),
        };
        format!("{answer}\n")
    }

    /// Its word in the journal.
    fn verdict(&self) -> &'static str {
        match self {
            Reply::Ran(_) => "passed",
            Reply::Refused(_) => "refused",
            Reply::Error(_) => "error",
        }
    }
}

/// The ref a push writes: a full name, and no tag's, since the check's design
/// sends none.
fn reference(r: &str) -> Result<(), String> {
    check_ref(r).map_err(|_| "the ref is not a ref's full name")?;
    if r.split('/').nth(1) == Some("tags") {
        return Err("the sender pushes and deletes no tag".into());
    }
    Ok(())
}

/// `<owner>/<name>`, as GitHub allows them.
fn repository(named: &str) -> Result<(), String> {
    let part = |part: &str| {
        !["", ".", ".."].contains(&part)
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    if named
        .split_once('/')
        .is_some_and(|(owner, name)| part(owner) && part(name))
    {
        Ok(())
    } else {
        Err("the repository is not <owner>/<name>".into())
    }
}

/// The row of a call in the table, or an error outside it, which names the
/// part that is wrong. A verb that writes adds its row here.
pub fn row(
    repository: &str,
    method: &str,
    path: &str,
    fields: &[(String, String)],
) -> Result<(), String> {
    let number = |text: &str| {
        !text.is_empty() && !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit())
    };
    let pulls = path.strip_prefix(&format!("repos/{repository}/pulls"));
    let issues = path.strip_prefix(&format!("repos/{repository}/issues"));
    let issue = issues
        .and_then(|rest| rest.strip_prefix('/'))
        .is_some_and(number);
    let comment = issues
        .and_then(|rest| rest.strip_prefix('/')?.strip_suffix("/comments"))
        .is_some_and(number);
    let rows: &[&[&str]] = match (method, pulls) {
        ("POST", _) if comment => &[&["body"]],
        ("POST", _) if issues == Some("") => &[&["title", "body"]],
        ("PATCH", _) if issue => &[&["state", "state_reason"]],
        ("POST", Some("")) => &[&["title", "head", "base", "body"]],
        ("PATCH", Some(rest)) if rest.strip_prefix('/').is_some_and(number) => {
            &[&["title", "body"], &["state"]]
        }
        ("PUT", Some(rest))
            if rest
                .strip_prefix('/')
                .and_then(|one| one.strip_suffix("/merge"))
                .is_some_and(number) =>
        {
            &[&["merge_method", "sha"]]
        }
        _ => return Err("the method or the path".into()),
    };
    let fits = |row: &&[&str]| {
        fields.len() == row.len()
            && row
                .iter()
                .all(|name| fields.iter().filter(|(field, _)| field == name).count() == 1)
    };
    if !rows.iter().any(fits) {
        return Err("the fields".into());
    }
    for (name, value) in fields {
        let holds = match name.as_str() {
            "head" | "base" => check_ref(&format!("refs/heads/{value}")).is_ok(),
            "state" => value == "closed",
            "state_reason" => ["completed", "not_planned"].contains(&value.as_str()),
            "merge_method" => ["merge", "squash", "rebase"].contains(&value.as_str()),
            "sha" => is_full_sha(value),
            _ => true,
        };
        if !holds {
            return Err(format!("the field {name}"));
        }
    }
    Ok(())
}

fn check_file(home: &Path, id: u64) -> PathBuf {
    home.join(format!("checks/{id}/check"))
}

/// The variable by which the sender's own account would take a place from its
/// environment, where one is set. An account that cannot be told may be it.
pub fn place_named(
    account: Option<&str>,
    env: &HashMap<OsString, OsString>,
) -> Option<&'static str> {
    if account.is_some_and(|name| name != ACCOUNT) {
        return None;
    }
    [crate::github_token::SEND_VARIABLE, HOME_VARIABLE]
        .into_iter()
        .find(|name| env.contains_key(OsStr::new(name)))
}

/// What one run sends with.
struct Sender {
    home: PathBuf,
    /// The environment of the programs that reach GitHub, the token in it.
    env: HashMap<OsString, OsString>,
    token: String,
    timeout: Duration,
}

impl Sender {
    fn new() -> Result<Sender, String> {
        let said = |error: forge::ForgeError| error.to_string();
        let own: HashMap<OsString, OsString> = std::env::vars_os().collect();
        let entry = forge::passwd();
        let account = entry.as_ref().map(|(_, name)| name.as_str());
        if let Some(name) = place_named(account, &own) {
            return Err(format!(
                "{name} is set, and the account {ACCOUNT} takes no place from its environment"
            ));
        }
        let home = own
            .get(OsStr::new(HOME_VARIABLE))
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| entry.as_ref().map(|(home, _)| PathBuf::from(home)))
            .ok_or("the running account has no home")?;
        let dir = send_dir()?.ok_or("this machine names no directory of a sender")?;
        let now = Utc::now(&own).map_err(|error| error.to_string())?;
        let token = github::read_token(&send_token_file(&dir), now).map_err(said)?;
        let mut env = forge::children_env(entry, &[".local/bin"]).map_err(said)?;
        env.insert("HOME".into(), home.clone().into());
        let config = github::config_dir(&home.display().to_string()).map_err(said)?;
        let env = github::github_env(&env, &token, &config);
        let timeout = match own.get(OsStr::new(TIMEOUT_VARIABLE)) {
            None => TIMEOUT,
            Some(seconds) => seconds
                .to_str()
                .and_then(|seconds| seconds.parse().ok())
                .ok_or_else(|| format!("{TIMEOUT_VARIABLE} is not a number of seconds"))?,
        };
        Ok(Sender {
            home,
            env,
            token,
            timeout: Duration::from_secs(timeout),
        })
    }

    /// Run `gh` for `request`, the token taken out of what it says.
    fn gh(&self, request: &github::Request) -> Result<Output, String> {
        let args: Vec<OsString> = request.args().into_iter().map(OsString::from).collect();
        let all: Vec<i32> = (1..=255).collect();
        let output = process::run(OsStr::new("gh"), &args, &self.home, &self.env, &all)
            .map_err(|_| "gh could not run")?;
        Ok(self.redacted(output))
    }

    /// `output` with the token taken out of what it says.
    fn redacted(&self, output: Output) -> Output {
        Output {
            status: output.status,
            stdout: github::redact(&output.stdout, &self.token),
            stderr: github::redact(&output.stderr, &self.token),
        }
    }

    /// The number GitHub gives the repository now named `repository`.
    fn number(&self, repository: &str) -> Result<u64, String> {
        let output = self.gh(&github::Request::new("GET", format!("repos/{repository}")))?;
        let refused = "GitHub did not give the repository's number";
        match read_answer(&output, false) {
            Ok(Answer::Ok { body, .. }) => body["id"].as_u64().ok_or_else(|| refused.into()),
            Ok(Answer::Http { code, .. }) => Err(format!("{refused} (HTTP {code})")),
            Err(_) => Err(refused.into()),
        }
    }

    /// That `repository` is still the one numbered `id`, just before a send.
    fn same(&self, repository: &str, id: u64) -> Result<(), String> {
        if self.number(repository)? == id {
            Ok(())
        } else {
            Err("the repository's name went to another repository; nothing was sent".into())
        }
    }

    /// The environment of the check: the sender's children's, without the
    /// token, and the repository it is asked for.
    fn check_env(&self, repository: &str, id: u64) -> HashMap<OsString, OsString> {
        let mut env = self.env.clone();
        env.remove(OsStr::new("GH_TOKEN"));
        env.insert(REPOSITORY.into(), repository.into());
        env.insert(NUMBER.into(), id.to_string().into());
        env
    }

    /// Run `<home>/checks/<id>/check` with `mode` as its arguments and ask it
    /// about `part`: nothing where it passes, the answer where it refuses.
    fn check(
        &self,
        id: u64,
        mode: &[&str],
        input: &[u8],
        env: &HashMap<OsString, OsString>,
        part: &str,
    ) -> Result<Option<Reply>, String> {
        let args: Vec<OsString> = mode.iter().map(OsString::from).collect();
        let program = check_file(&self.home, id);
        let program = program.as_os_str();
        let why = match process::run_silent(program, &args, &self.home, env, input, self.timeout) {
            Ok(0) => return Ok(None),
            Ok(1) => {
                let refused = format!("the project's check refused {part}");
                return Ok(Some(Reply::Refused(refused)));
            }
            Ok(_) => "it exited with neither 0 nor 1",
            Err(why) => why,
        };
        Err(format!("the project's check failed on {part}: {why}"))
    }

    /// Run git on the repository `env` names, which it does not leave, and give
    /// what it says where it succeeds.
    fn git(&self, env: &HashMap<OsString, OsString>, args: &[&str]) -> Result<String, String> {
        let owned: Vec<OsString> = args.iter().map(OsString::from).collect();
        process::run(OsStr::new("git"), &owned, &self.home, env, &[])
            .map(|output| output.stdout.trim().to_string())
            .map_err(|_| format!("git {} failed on what was handed over", args[0]))
    }

    /// Run a git command that reaches GitHub, with the adapter's options and
    /// following no redirect.
    fn reach(&self, env: &HashMap<OsString, OsString>, args: &[&str]) -> Result<Output, String> {
        let owned: Vec<OsString> = github::REMOTE_OPTIONS
            .iter()
            .chain(&["-c", "http.followRedirects=false"])
            .chain(args)
            .map(OsString::from)
            .collect();
        let all: Vec<i32> = (1..=255).collect();
        process::run(OsStr::new("git"), &owned, &self.home, env, &all)
            .map(|output| self.redacted(output))
            .map_err(|_| "git could not run".into())
    }

    /// Bring the mirror `dir` to what GitHub holds now, with this program as
    /// its hook: false where GitHub's refs could not be fetched into it. They
    /// are kept as the namespace `github`, so that no name among them means
    /// anything to a git that reads the mirror.
    fn fetch(&self, dir: &Path, repository: &str) -> Result<bool, String> {
        let mut env = self.env.clone();
        env.insert("GIT_DIR".into(), dir.into());
        self.git(&env, &["init", "--quiet", "--bare"])?;
        // Renamed into place: git takes a push where it finds no hook.
        let hooks = dir.join("hooks");
        let new = hooks.join("new");
        let _ = fs::remove_file(&new);
        fs::create_dir_all(&hooks)
            .and_then(|()| std::env::current_exe())
            .and_then(|program| symlink(program, &new))
            .and_then(|()| fs::rename(&new, hooks.join(HOOK)))
            .map_err(|_| "the mirror's hook could not be put in place")?;
        let fetch = [
            "-c",
            UPKEEP,
            "fetch",
            "--quiet",
            "--no-tags",
            "--prune",
            &address(repository),
            "+refs/*:refs/namespaces/github/refs/*",
        ];
        Ok(self.reach(&env, &fetch)?.status == 0)
    }

    /// Clear every mirror that no run holds now.
    fn clear(&self) {
        for lock in entries(&self.home.join("mirror")) {
            if lock.extension() == Some(OsStr::new("lock"))
                && let Ok(file) = fs::File::open(&lock)
                && file.try_lock().is_ok()
            {
                clear(&lock.with_extension("git"));
            }
        }
    }

    /// Let git take the push that is on standard input into the mirror of
    /// repository `id`, and give the verdict its hook left. Every program of
    /// the run holds the mirror's lock, so that it is free once all are gone.
    fn receive(&self, repository: &str, id: u64) -> Result<String, String> {
        let mirrors = self.home.join("mirror");
        let _lock = fs::create_dir_all(&mirrors)
            .and_then(|()| fs::File::create(mirrors.join(format!("{id}.lock"))))
            .and_then(|file| {
                file.lock()?;
                process::inherited(&file, true)?;
                Ok(file)
            })
            .map_err(|_| "the mirror could not be locked")?;
        let dir = mirrors.join(format!("{id}.git"));
        clear(&dir);
        // The mirror is a cache: one that a killed run broke is made again.
        if !self.fetch(&dir, repository).unwrap_or(false) {
            let _ = fs::remove_dir_all(&dir);
            if !self.fetch(&dir, repository)? {
                return Err("GitHub's refs could not be fetched".into());
            }
        }
        let verdict = dir.join(VERDICT);
        let _ = fs::remove_file(&verdict);
        // What git says outside the protocol may quote the push.
        Command::new("git")
            .args(["-c", PACK, "-c", "receive.fsckObjects=true", "-c", UPKEEP])
            .arg("receive-pack")
            .arg(&dir)
            .envs(self.check_env(repository, id))
            .env("GIT_NAMESPACE", "github")
            .stderr(Stdio::null())
            .status()
            .map_err(|_| "git could not run")?;
        Ok(fs::read_to_string(verdict).unwrap_or_else(|_| "nothing sent".into()))
    }

    /// Ask the check about the one update `line` holds, which git has in
    /// quarantine, and make it at GitHub under a lease on the commit it was
    /// checked against.
    fn update(&self, repository: &str, id: u64, line: &str) -> Result<Reply, String> {
        let [old, new, r] = line.splitn(3, ' ').collect::<Vec<_>>()[..] else {
            return Err("git gave its hook no update".into());
        };
        reference(r)?;
        let mut env = self.check_env(repository, id);
        let dir = std::env::current_dir().map_err(|_| "the mirror is gone")?;
        env.insert("GIT_DIR".into(), dir.into());
        // The quarantine, which a deletion has none of.
        for name in ["GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES"] {
            env.extend(std::env::var_os(name).map(|value| (name.into(), value)));
        }
        let commit = |name: &str| if name == ZEROS { "" } else { name }.to_string();
        if new != ZEROS {
            if self.git(&env, &["cat-file", "-t", new])? != "commit" {
                return Err("what is pushed is no commit".into());
            }
            // A check that loses a failed listing in a pipe would see nothing
            // to refuse, and git lets a shallow push through to its hook.
            self.git(
                &env,
                &["rev-list", "--objects", "--quiet", new, "--not", "--all"],
            )?;
        }
        let asked = format!("{line}\n");
        if let Some(refused) = self.check(id, &["push"], asked.as_bytes(), &env, "the push")? {
            return Ok(refused);
        }
        self.same(repository, id)?;
        env.extend(self.env.clone());
        let lease = format!("--force-with-lease={r}:{}", commit(old));
        let update = format!("{}:{r}", commit(new));
        let push = ["push", &lease, &address(repository), &update];
        Ok(Reply::Ran(self.reach(&env, &push)?))
    }

    /// Check every value of a call of the table, then make it.
    fn call(
        &self,
        repository: &str,
        id: u64,
        method: &str,
        path: &str,
        fields: &[(String, String)],
    ) -> Result<Reply, String> {
        row(repository, method, path, fields)
            .map_err(|part| format!("the call is outside the sender's table: {part}"))?;
        let env = self.check_env(repository, id);
        for (name, value) in fields {
            let mode = ["text", name];
            if let Some(refused) = self.check(id, &mode, value.as_bytes(), &env, name)? {
                return Ok(refused);
            }
        }
        self.same(repository, id)?;
        let mut request = github::Request::new(method, path);
        request.fields = fields
            .iter()
            .map(|(name, value)| Field::Str(name.clone(), value.clone()))
            .collect();
        Ok(Reply::Ran(self.gh(&request)?))
    }
}

/// A commit's name that stands for none, as git writes it to a hook.
const ZEROS: &str = "0000000000000000000000000000000000000000";

/// The name under which git runs this program as a mirror's hook.
pub const HOOK: &str = "pre-receive";

/// Git's own upkeep of a mirror ends within the run, under its lock.
const UPKEEP: &str = "maintenance.autoDetach=false";

/// The paths directly under `dir`, none where it cannot be read.
fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> {
    let read = fs::read_dir(dir).into_iter().flatten().flatten();
    read.map(|entry| entry.path())
}

/// Remove from `mirror`, whose lock is held, what git had there for the time of
/// a run that was killed: its temporary files, and the marks that keep a pack.
fn clear(mirror: &Path) {
    let left = |path: &PathBuf| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        name.starts_with("tmp_") || name.starts_with(".tmp-") || name.ends_with(".keep")
    };
    for place in entries(&mirror.join("objects")) {
        if left(&place) {
            let _ = fs::remove_dir_all(&place).or_else(|_| fs::remove_file(&place));
        }
        for file in entries(&place).filter(left) {
            let _ = fs::remove_file(file);
        }
    }
}

fn address(repository: &str) -> String {
    format!("https://github.com/{repository}.git")
}

/// The request's line, of which no more than [`LINE`] bytes are read.
fn line(input: &mut dyn BufRead) -> Result<String, String> {
    let mut line = Vec::new();
    input
        .take(LINE as u64 + 1)
        .read_until(b'\n', &mut line)
        .map_err(|_| "the request could not be read")?;
    if line.pop() != Some(b'\n') {
        return Err("the request's line is over 1 MiB or has no end".into());
    }
    String::from_utf8(line).map_err(|_| "the request is not UTF-8".into())
}

/// The sender, and the number of `repository`, for which it has a check.
fn sender(repository: &str, number: &mut Option<u64>) -> Result<(Sender, u64), String> {
    let sender = Sender::new()?;
    let id = sender.number(repository)?;
    *number = Some(id);
    let runnable = fs::metadata(check_file(&sender.home, id))
        .is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0);
    if !runnable {
        return Err(format!(
            "there is no check the sender can run for repository {id}; nothing is sent"
        ));
    }
    sender.clear();
    Ok((sender, id))
}

/// Take the one request on `input`, which is standard input: what is still to
/// be answered, and the journal's line, which holds the repository's number,
/// the kind and the verdict, and nothing of what the request holds.
pub fn serve(input: &mut dyn BufRead) -> (String, String) {
    let request = line(input).and_then(|line| {
        let request: SenderRequest =
            serde_json::from_str(&line).map_err(|_| "the request is none the sender takes")?;
        let (SenderRequest::Push { repository: named }
        | SenderRequest::Call {
            repository: named, ..
        }) = &request;
        repository(named).map(|()| request)
    });
    let mut number = None;
    let (kind, verdict, answer) = match request {
        Err(error) => ("-", "error".into(), Reply::Error(error).line()),
        Ok(SenderRequest::Push { repository }) => {
            match sender(&repository, &mut number)
                .and_then(|(sender, id)| sender.receive(&repository, id))
            {
                Ok(verdict) => ("push", verdict, String::new()),
                // Git's own form of an error in place of the refs it waits for.
                Err(error) => {
                    let answer = format!("{:04x}ERR {error}", error.len() + 8);
                    ("push", "error".into(), answer)
                }
            }
        }
        Ok(SenderRequest::Call {
            repository,
            method,
            path,
            fields,
        }) => {
            let reply = sender(&repository, &mut number)
                .and_then(|(sender, id)| sender.call(&repository, id, &method, &path, &fields))
                .unwrap_or_else(Reply::Error);
            ("call", reply.verdict().into(), reply.line())
        }
    };
    let number = number.map_or("-".to_string(), |number| number.to_string());
    (
        answer,
        format!("weforge-github-send: repository {number}, {kind}, {verdict}"),
    )
}

/// The hook of the sender's mirrors: whether git may take the push, whose
/// updates are on `input`, which is so once it is at GitHub. What it says
/// reaches the session.
pub fn hook(input: &mut dyn BufRead) -> bool {
    let named = |name: &str| std::env::var(name).map_err(|_| "git ran the hook by itself");
    let reply = line(input)
        .and_then(|line| {
            if !input.fill_buf().is_ok_and(|rest| rest.is_empty()) {
                return Err("a push through the sender writes one ref".into());
            }
            let id = named(NUMBER)?.parse().map_err(|_| "no number")?;
            Sender::new()?.update(&named(REPOSITORY)?, id, &line)
        })
        .unwrap_or_else(Reply::Error);
    let _ = fs::write(VERDICT, reply.verdict());
    match reply {
        Reply::Ran(output) => {
            eprint!("{}{}", output.stdout, output.stderr);
            output.status == 0
        }
        Reply::Refused(message) => {
            eprintln!("{}{message}", github::REFUSED);
            false
        }
        Reply::Error(error) => {
            eprintln!("{}{error}", github::FAILED);
            false
        }
    }
}

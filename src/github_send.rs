//! The sender: the one way a session's write reaches GitHub on a machine that
//! has one. It takes one request a connection, runs the project's check on
//! every byte it would send and sends those bytes itself, or nothing. What a
//! check prints is never read, and neither an answer nor the journal quotes the
//! request. `docs/delivery.md` says how a check is placed and asked.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, BufRead, Read};
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;

use crate::clock::Utc;
use crate::forge::github::{self, Answer, Field, Lease, SenderRequest, read_answer};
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

impl SenderRequest {
    /// Its kind, as the journal names it.
    fn kind(&self) -> &'static str {
        match self {
            SenderRequest::Push { .. } => "push",
            SenderRequest::Delete { .. } => "delete",
            SenderRequest::Call { .. } => "call",
        }
    }

    fn repository(&self) -> &str {
        match self {
            SenderRequest::Push { repository, .. }
            | SenderRequest::Delete { repository, .. }
            | SenderRequest::Call { repository, .. } => repository,
        }
    }
}

/// The sender's one answer.
#[derive(Debug, Clone)]
pub enum Reply {
    /// What the program that sent gave.
    Ran(Output),
    /// The project's check refused a part, which the message names.
    Refused(String),
    Error(String),
}

impl Reply {
    /// The answer's one line.
    pub fn line(&self) -> String {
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
}

fn sha(sha: &str, part: &str) -> Result<(), String> {
    if is_full_sha(sha) {
        Ok(())
    } else {
        Err(format!("{part} is no full commit SHA"))
    }
}

const NO_TAG: &str = "the sender pushes and deletes no tag";

/// The ref a push or a deletion writes: a full name, and no tag's, since the
/// check's design sends none.
fn reference(r: &str) -> Result<(), String> {
    check_ref(r).map_err(|_| "the ref is not a ref's full name")?;
    if r.split('/').nth(1) == Some("tags") {
        return Err(NO_TAG.into());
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

/// The request `line` holds, its repository, ref and commits as they must be.
/// No error quotes it.
fn parse(line: &str) -> Result<SenderRequest, String> {
    let request: SenderRequest =
        serde_json::from_str(line).map_err(|_| "the request is none the sender takes")?;
    repository(request.repository())?;
    match &request {
        SenderRequest::Push { r, new, lease, .. } => {
            reference(r)?;
            sha(new, "new")?;
            if let Lease::Held(held) = lease {
                sha(held, "the lease")?;
            }
        }
        SenderRequest::Delete { r, lease, .. } => {
            reference(r)?;
            sha(lease, "the lease")?;
        }
        SenderRequest::Call { .. } => {}
    }
    Ok(request)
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
    let rest = path
        .strip_prefix(&format!("repos/{repository}/pulls"))
        .ok_or("the path")?;
    let one = rest.strip_prefix('/');
    let rows: &[&[&str]] = match method {
        "POST" if rest.is_empty() => &[&["title", "head", "base", "body"]],
        "PATCH" if one.is_some_and(number) => &[&["title", "body"], &["state"]],
        "PUT"
            if one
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
        env.insert("WEFORGE_REPOSITORY".into(), repository.into());
        env.insert("WEFORGE_REPOSITORY_ID".into(), id.to_string().into());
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

    /// Ask the check about one ref's change in `mirror`, as [`Sender::check`]
    /// does.
    fn check_update(
        &self,
        mirror: &Mirror,
        repository: &str,
        id: u64,
        update: [&str; 3],
        part: &str,
    ) -> Result<Option<Reply>, String> {
        // Git takes a branch's full name for a tag GitHub advertises under it.
        if mirror.held(&format!("refs/tags/{}", update[2]))? != ZEROS {
            return Err(NO_TAG.into());
        }
        let mut env = self.check_env(repository, id);
        for name in [
            "GIT_DIR",
            "GIT_OBJECT_DIRECTORY",
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        ] {
            let value = mirror.local[OsStr::new(name)].clone();
            env.insert(name.into(), value);
        }
        let [old, new, r] = update;
        let line = format!("{old} {new} {r}\n");
        self.check(id, &["push"], line.as_bytes(), &env, part)
    }

    /// Take the pack left of `input`, check the push in quarantine and send it
    /// from there.
    fn push(
        &self,
        repository: &str,
        id: u64,
        r: &str,
        new: &str,
        lease: &Lease,
        input: &mut dyn BufRead,
    ) -> Result<Reply, String> {
        let mirror = Mirror::open(self, repository, id)?;
        mirror.take_pack(input)?;
        if mirror.git(&["cat-file", "-t", new])? != "commit" {
            return Err("new is no commit".into());
        }
        // A check that loses a failed listing in a pipe would see nothing to
        // refuse.
        mirror.git(&[
            "rev-list",
            "--objects",
            "--quiet",
            new,
            "--not",
            "--glob=refs/github/*",
        ])?;
        let old = mirror.held(r)?;
        if let Some(refused) =
            self.check_update(&mirror, repository, id, [&old, new, r], "the push")?
        {
            return Ok(refused);
        }
        self.same(repository, id)?;
        let lease = match lease {
            Lease::None => None,
            Lease::Absent => Some(format!("--force-with-lease={r}:")),
            Lease::Held(held) => Some(format!("--force-with-lease={r}:{held}")),
        };
        let update = format!("{new}:{r}");
        let mut args = vec!["push"];
        args.extend(lease.as_deref());
        args.extend([mirror.address.as_str(), update.as_str()]);
        Ok(Reply::Ran(self.redacted(mirror.reach(&args)?)))
    }

    /// Check the deletion of `r`, and make it under the lease on `lease`.
    fn delete(&self, repository: &str, id: u64, r: &str, lease: &str) -> Result<Reply, String> {
        let mirror = Mirror::open(self, repository, id)?;
        if let Some(refused) =
            self.check_update(&mirror, repository, id, [lease, ZEROS, r], "the deletion")?
        {
            return Ok(refused);
        }
        self.same(repository, id)?;
        let leased = format!("--force-with-lease={r}:{lease}");
        let update = format!(":{r}");
        let args = ["push", &leased, &mirror.address, &update];
        Ok(Reply::Ran(self.redacted(mirror.reach(&args)?)))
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

/// The sender's mirror of one repository, locked for as long as this or a git
/// it started lives, and the quarantine that holds what a push brought, which
/// goes with it.
struct Mirror {
    dir: PathBuf,
    quarantine: PathBuf,
    address: String,
    /// The environment of the git that reaches GitHub.
    remote: HashMap<OsString, OsString>,
    /// The environment of every other git, without the token.
    local: HashMap<OsString, OsString>,
    lock: fs::File,
}

impl Drop for Mirror {
    fn drop(&mut self) {
        // What stays is removed by the next run, and was never sent.
        let _ = fs::remove_dir_all(&self.quarantine);
    }
}

impl Mirror {
    /// Lock the mirror of repository `id`, bring it to what GitHub holds now
    /// and open a quarantine beside it.
    fn open(sender: &Sender, repository: &str, id: u64) -> Result<Mirror, String> {
        let mirrors = sender.home.join("mirror");
        let made = |path: &Path| {
            fs::create_dir_all(path).map_err(|_| "a directory of the mirror could not be made")
        };
        made(&mirrors)?;
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(mirrors.join(format!("{id}.lock")))
            .and_then(|file| file.lock().map(|()| file))
            .map_err(|_| "the mirror could not be locked")?;
        let dir = mirrors.join(format!("{id}.git"));
        let quarantine = dir.join(format!("objects/incoming-{}", std::process::id()));

        let mut remote = sender.env.clone();
        remote.insert("GIT_DIR".into(), dir.clone().into());
        let mut local = remote.clone();
        local.remove(OsStr::new("GH_TOKEN"));
        let mut mirror = Mirror {
            dir: dir.clone(),
            quarantine: quarantine.clone(),
            address: format!("https://github.com/{repository}.git"),
            remote,
            local,
            lock,
        };

        made(&dir)?;
        unlock(&dir).map_err(|_| "what a dead run left could not be removed")?;
        // Harmless where it stands, and whole again where a run died in it.
        mirror.git(&["init", "--quiet", "--bare"])?;
        // Git's upkeep ends within this run, under its lock.
        mirror.git(&["config", "gc.autoDetach", "false"])?;
        mirror.git(&["config", "maintenance.autoDetach", "false"])?;
        for entry in fs::read_dir(dir.join("objects")).map_err(|_| "the mirror has no objects")? {
            let entry = entry.map_err(|_| "the mirror could not be read")?;
            if entry.file_name().to_string_lossy().starts_with("incoming-") {
                fs::remove_dir_all(entry.path())
                    .map_err(|_| "what a dead run left could not be removed")?;
            }
        }
        let fetch = [
            "fetch",
            "--quiet",
            "--no-tags",
            "--prune",
            &mirror.address,
            "+refs/*:refs/github/*",
        ];
        if mirror.reach(&fetch)?.status != 0 {
            return Err("GitHub's refs could not be fetched".into());
        }

        made(&quarantine.join("pack"))?;
        let mirrored = dir.join("objects");
        for env in [&mut mirror.remote, &mut mirror.local] {
            env.insert("GIT_OBJECT_DIRECTORY".into(), quarantine.clone().into());
            env.insert(
                "GIT_ALTERNATE_OBJECT_DIRECTORIES".into(),
                mirrored.clone().into(),
            );
        }
        Ok(mirror)
    }

    /// Run `program`, which starts one git, with the descriptor of the
    /// mirror's lock handed on to it. The lock then holds while that git or
    /// anything it started lives, although the sender is gone, and no other
    /// program the sender starts is given it.
    fn locked<T>(&self, program: impl FnOnce() -> T) -> Result<T, String> {
        let hand = |flags: libc::c_int| {
            // SAFETY: fcntl(2) sets a flag of a descriptor that `lock` holds open.
            match unsafe { libc::fcntl(self.lock.as_raw_fd(), libc::F_SETFD, flags) } {
                -1 => Err("the mirror's lock could not be handed on".to_string()),
                _ => Ok(()),
            }
        };
        hand(0)?;
        let ran = program();
        hand(libc::FD_CLOEXEC)?;
        Ok(ran)
    }

    /// What a git command that stays in the mirror says, where it succeeds.
    fn git(&self, args: &[&str]) -> Result<String, String> {
        let owned: Vec<OsString> = args.iter().map(OsString::from).collect();
        self.locked(|| process::run(OsStr::new("git"), &owned, &self.dir, &self.local, &[]))?
            .map(|output| output.stdout.trim().to_string())
            .map_err(|_| format!("git {} failed on what was handed over", args[0]))
    }

    /// Run a git command that reaches GitHub, with the adapter's options and
    /// following no redirect.
    fn reach(&self, args: &[&str]) -> Result<Output, String> {
        let owned: Vec<OsString> = github::REMOTE_OPTIONS
            .iter()
            .chain(&["-c", "http.followRedirects=false"])
            .chain(args)
            .map(OsString::from)
            .collect();
        let all: Vec<i32> = (1..=255).collect();
        self.locked(|| process::run(OsStr::new("git"), &owned, &self.dir, &self.remote, &all))?
            .map_err(|_| "git could not run".into())
    }

    /// Take the pack that is left of `input` into the quarantine.
    fn take_pack(&self, input: &mut dyn BufRead) -> Result<(), String> {
        let args = ["index-pack", "--stdin", "--strict"].map(OsString::from);
        let program = OsStr::new("git");
        match self.locked(|| process::run_fed(program, &args, &self.dir, &self.local, input))? {
            Ok(true) => Ok(()),
            _ => Err("the pack could not be taken".into()),
        }
    }

    /// What GitHub holds at `r`, as of the fetch.
    fn held(&self, r: &str) -> Result<String, String> {
        let mirrored = format!("refs/github/{}", r.strip_prefix("refs/").unwrap_or(r));
        let listed = self.git(&[
            "for-each-ref",
            "--format=%(objectname) %(refname)",
            &mirrored,
        ])?;
        Ok(listed
            .lines()
            .filter_map(|line| line.split_once(' '))
            .find(|(_, name)| *name == mirrored)
            .map_or(ZEROS, |(commit, _)| commit)
            .to_string())
    }
}

/// Remove git's lock files under `dir`, which only a git that died in one of
/// its writes can have left: the caller holds the mirror's own lock, which
/// every git that writes there holds as long as it lives. No ref's name ends
/// so.
fn unlock(dir: &Path) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            unlock(&entry.path())?;
        } else if entry.path().extension().is_some_and(|end| end == "lock") {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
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

/// Take the one request on `input`, and say in `kind` and `number` what it
/// was about as far as it is read.
fn take(
    input: &mut dyn BufRead,
    kind: &mut &'static str,
    number: &mut Option<u64>,
) -> Result<Reply, String> {
    let request = parse(&line(input)?)?;
    *kind = request.kind();
    let sender = Sender::new()?;
    let id = sender.number(request.repository())?;
    *number = Some(id);
    let runnable = fs::metadata(check_file(&sender.home, id))
        .is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0);
    if !runnable {
        return Err(format!(
            "there is no check the sender can run for repository {id}; nothing is sent"
        ));
    }
    match &request {
        SenderRequest::Call {
            repository,
            method,
            path,
            fields,
        } => sender.call(repository, id, method, path, fields),
        SenderRequest::Push {
            repository,
            r,
            new,
            lease,
        } => sender.push(repository, id, r, new, lease, input),
        SenderRequest::Delete {
            repository,
            r,
            lease,
        } => sender.delete(repository, id, r, lease),
    }
}

/// Take the one request on `input` and answer it; the answer, and the
/// journal's line for it: the repository's number, the kind and the verdict,
/// and nothing of what the request holds.
pub fn serve(input: &mut dyn BufRead) -> (Reply, String) {
    let (mut kind, mut number) = ("-", None);
    let reply = take(input, &mut kind, &mut number).unwrap_or_else(Reply::Error);
    let verdict = match &reply {
        Reply::Ran(_) => "passed",
        Reply::Refused(_) => "refused",
        Reply::Error(_) => "error",
    };
    let number = number.map_or("-".to_string(), |number| number.to_string());
    (
        reply,
        format!("weforge-github-send: repository {number}, {kind}, {verdict}"),
    )
}

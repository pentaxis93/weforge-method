//! Publish each scope to its own hub, and push only the named scopes to their forge.
//!
//! Every scope must be proxied, and is published through `bd sql` with Dolt's
//! own procedures, since proxied mode refuses `bd sync` and `bd dolt push`.
//! Scopes run one after another, so one scope's failure is reported and the
//! next still runs. The city already has its hub; rigs acquire theirs before
//! their first push. `WEFORGE_BRIDGE_PUSH` is a comma-separated allowlist;
//! empty means no forge pushes. The forge is `weforge-forge` found on `PATH`;
//! `WEFORGE_FORGE_CMD` overrides it with one executable path.
//!
//! Dolt's git remote cuts a hub's history when it prunes, so a forge's plain
//! push is then refused as `target-moved`. The bridge records what each
//! accepted push published, and on such a refusal mirrors the hub: it asks the
//! scope's Dolt server whether the newly pushed history holds what it last
//! published, then replaces the forge's ref under a lease on that commit. A
//! refusal it cannot resolve fails the scope and mails `human` once.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::process::{self, CommandError, Output};

pub const RECLAIM_GRACE: &str = "16h";
pub const DOLT_REF: &str = "refs/dolt/data";
pub const COMMIT_MESSAGE: &str = "Commit gc's configuration";
const ORIGIN_QUERY: &str = "SELECT url FROM dolt_remotes WHERE name = 'origin'";
const PUSH: &str = "CALL DOLT_PUSH('origin', 'main')";
const OK: i32 = 0;
const DEFAULT_FORGE: &str = "weforge-forge";

/// Every exit status a program may end with and still be inspected by the caller.
fn any_status() -> Vec<i32> {
    (1..=255).collect()
}

type Env = HashMap<OsString, OsString>;

/// What the bridge was asked to do.
#[derive(Debug, Clone)]
pub struct Args {
    /// The city; defaults to `GC_CITY`.
    pub city: Option<PathBuf>,
    pub hubs: PathBuf,
    /// The scopes to push to their forge; `None` takes `WEFORGE_BRIDGE_PUSH`.
    pub push: Option<Vec<String>>,
}

/// Why a scope could not be published.
#[derive(Debug)]
pub enum BridgeError {
    Command(CommandError),
    Failed(String),
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BridgeError::Command(error) => error.fmt(f),
            BridgeError::Failed(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for BridgeError {}

impl From<CommandError> for BridgeError {
    fn from(error: CommandError) -> BridgeError {
        BridgeError::Command(error)
    }
}

impl From<std::io::Error> for BridgeError {
    fn from(error: std::io::Error) -> BridgeError {
        BridgeError::Failed(error.to_string())
    }
}

impl From<serde_json::Error> for BridgeError {
    fn from(error: serde_json::Error) -> BridgeError {
        BridgeError::Failed(error.to_string())
    }
}

type Result<T> = std::result::Result<T, BridgeError>;

fn failed<T>(message: impl Into<String>) -> Result<T> {
    Err(BridgeError::Failed(message.into()))
}

fn process_env() -> Env {
    std::env::vars_os().collect()
}

fn flush() {
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
}

/// How much of a finished child's output the bridge passes on when it succeeds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Streams {
    /// Both streams pass through.
    Inherit,
    /// The caller reads stdout; stderr passes through.
    Stdout,
    /// The caller reads both.
    Captured,
}

/// Echo and run `command` in `root` with the environment and `BEADS_DIR` set to
/// the root's own store.
fn exec(
    env: &Env,
    root: &Path,
    command: &[String],
    allowed: &[i32],
    streams: Streams,
) -> std::result::Result<Output, CommandError> {
    println!("+ {}", command.join(" "));
    flush();
    let mut child_env = env.clone();
    child_env.insert("BEADS_DIR".into(), root.join(".beads").into());
    let args: Vec<OsString> = command[1..].iter().map(OsString::from).collect();
    let output = process::run(OsStr::new(&command[0]), &args, root, &child_env, allowed)?;
    if streams == Streams::Inherit {
        print!("{}", output.stdout);
    }
    if streams != Streams::Captured {
        eprint!("{}", output.stderr);
    }
    flush();
    Ok(output)
}

fn cmd(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| part.to_string()).collect()
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn scopes(env: &Env, city: &Path) -> Result<Vec<(String, PathBuf)>> {
    let command = cmd(&["gc", "--city", &text(city), "rig", "list", "--json"]);
    let listed = exec(env, city, &command, &[], Streams::Stdout)?;
    let value: Value = serde_json::from_str(&listed.stdout)?;
    let rigs = value
        .get("rigs")
        .and_then(Value::as_array)
        .ok_or_else(|| BridgeError::Failed("no rigs in the listing".into()))?;
    let name = city
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut found = vec![(name, city.to_path_buf())];
    for rig in rigs {
        let field = |key: &str| {
            rig.get(key)
                .ok_or_else(|| BridgeError::Failed(format!("rig has no {key:?}")))
        };
        // A null `hq` is not the city's alias, as `not None` was for the Python.
        let hq = match field("hq")? {
            Value::Null => false,
            Value::Bool(flag) => *flag,
            _ => true,
        };
        if hq {
            continue;
        }
        let name = field("name")?
            .as_str()
            .ok_or_else(|| BridgeError::Failed("rig name is not a string".into()))?;
        let path = field("path")?
            .as_str()
            .ok_or_else(|| BridgeError::Failed("rig path is not a string".into()))?;
        found.push((name.to_string(), resolve(Path::new(path))));
    }
    Ok(found)
}

/// `'value'` for a SQL statement, quotes doubled.
pub fn sql_string(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn sql(env: &Env, root: &Path, query: &str, allowed: &[i32], streams: Streams) -> Result<Output> {
    Ok(exec(
        env,
        root,
        &cmd(&["bd", "sql", query]),
        allowed,
        streams,
    )?)
}

fn origin(env: &Env, root: &Path) -> Result<String> {
    let command = cmd(&["bd", "sql", "--json", ORIGIN_QUERY]);
    let listed = exec(env, root, &command, &[], Streams::Stdout)?;
    let rows: Value = serde_json::from_str(&listed.stdout)?;
    let rows = rows
        .as_array()
        .ok_or_else(|| BridgeError::Failed("origin listing is not a list".into()))?;
    match rows.first() {
        None => Ok(String::new()),
        Some(row) => row
            .get("url")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| BridgeError::Failed("origin row has no url".into())),
    }
}

fn require_proxied(root: &Path) -> Result<()> {
    let metadata = fs::read_to_string(root.join(".beads/metadata.json"))?;
    let metadata: Value = serde_json::from_str(&metadata)?;
    let object = metadata
        .as_object()
        .ok_or_else(|| BridgeError::Failed("metadata.json is not an object".into()))?;
    match object.get("dolt_mode") {
        Some(Value::String(mode)) if mode == "proxied-server" => Ok(()),
        Some(Value::String(mode)) => failed(format!("dolt_mode is '{mode}', not 'proxied-server'")),
        Some(Value::Null) | None => failed("dolt_mode is None, not 'proxied-server'"),
        Some(other) => failed(format!("dolt_mode is {other}, not 'proxied-server'")),
    }
}

fn sync_remote(env: &Env, root: &Path) -> Result<String> {
    let command = cmd(&["bd", "config", "get", "sync.remote"]);
    let got = exec(env, root, &command, &[], Streams::Stdout)?;
    Ok(got.stdout.trim().to_string())
}

fn commit_configuration(env: &Env, root: &Path) -> Result<()> {
    let command = cmd(&["bd", "dolt", "commit", "-m", COMMIT_MESSAGE]);
    let committed = exec(env, root, &command, &any_status(), Streams::Captured)?;
    let both = format!("{}{}", committed.stdout, committed.stderr);
    if committed.status != 0 && !both.to_lowercase().contains("nothing to commit") {
        return Err(CommandError {
            program: "bd".into(),
            status: committed.status,
            output: both,
        }
        .into());
    }
    if !committed.stdout.is_empty() {
        print!("{}", committed.stdout);
        flush();
    }
    Ok(())
}

/// `path` made absolute, with every symbolic link in its existing part resolved.
fn resolve(path: &Path) -> PathBuf {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    };
    let mut tail = Vec::new();
    let mut head = absolute.clone();
    loop {
        if let Ok(real) = fs::canonicalize(&head) {
            return tail.iter().rev().fold(real, |base, part| base.join(part));
        }
        match (head.file_name().map(OsStr::to_owned), head.parent()) {
            (Some(name), Some(parent)) => {
                tail.push(name);
                head = parent.to_path_buf();
            }
            _ => return absolute,
        }
    }
}

fn expand_user(path: &Path, env: &Env) -> PathBuf {
    let home = env.get(OsStr::new("HOME")).filter(|home| !home.is_empty());
    match (path.strip_prefix("~"), home) {
        (Ok(rest), Some(home)) => Path::new(home).join(rest),
        _ => path.to_path_buf(),
    }
}

/// `file://` URI of an absolute path, percent-encoded as Python's `as_uri`.
fn file_uri(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut uri = String::from("file://");
    for &byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/_.-~".contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

/// A private directory that is removed when it goes out of scope.
struct TempDir(PathBuf);

impl TempDir {
    fn new(env: &Env) -> std::io::Result<TempDir> {
        let base = env
            .get(OsStr::new("TMPDIR"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/tmp"));
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        for attempt in 0..100u32 {
            let path = base.join(format!(
                "weforge-hub-{}-{nanos}-{attempt}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(TempDir(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(std::io::Error::other("no unused temporary directory"))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Give a rig the hub of its own, then point its origin and `sync.remote` at it.
pub fn ensure_hub(name: &str, root: &Path, hubs: &Path) -> Result<()> {
    ensure_hub_with(&process_env(), name, root, hubs)
}

fn ensure_hub_with(env: &Env, name: &str, root: &Path, hubs: &Path) -> Result<()> {
    let hub = hubs.join(format!("{name}.git"));
    let remote = format!("git+{}", file_uri(&hub));
    let current = origin(env, root)?;
    if sync_remote(env, root)? == remote && current == remote {
        return Ok(());
    }
    if !hub.exists() {
        fs::create_dir_all(hubs)?;
        let command = cmd(&["git", "init", "--bare", "-b", "main", &text(&hub)]);
        exec(env, root, &command, &[], Streams::Inherit)?;
    }
    // An interrupted seed push leaves a bare directory without its required main.
    let command = cmd(&[
        "git",
        "-C",
        &text(&hub),
        "show-ref",
        "--verify",
        "--quiet",
        "refs/heads/main",
    ]);
    let seeded = exec(env, root, &command, &[1], Streams::Inherit)?;
    if seeded.status == 1 {
        let directory = TempDir::new(env)?;
        let seed = directory.0.as_path();
        exec(
            env,
            seed,
            &cmd(&["git", "init", "-q", "-b", "main"]),
            &[],
            Streams::Inherit,
        )?;
        let commit = cmd(&[
            "git",
            "-c",
            "user.name=WeForge beads bridge",
            "-c",
            "user.email=git@pentaxis93.dev",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "Start the planning hub",
        ]);
        exec(env, seed, &commit, &[], Streams::Inherit)?;
        let push = cmd(&["git", "push", "-q", &text(&hub), "main"]);
        exec(env, seed, &push, &[], Streams::Inherit)?;
    }
    if !current.is_empty() {
        sql(
            env,
            root,
            "CALL DOLT_REMOTE('remove', 'origin')",
            &[],
            Streams::Inherit,
        )?;
    }
    let add = format!("CALL DOLT_REMOTE('add', 'origin', {})", sql_string(&remote));
    sql(env, root, &add, &[], Streams::Inherit)?;
    commit_configuration(env, root)?;
    sql(env, root, PUSH, &[], Streams::Inherit)?;
    let set = cmd(&["bd", "config", "set", "sync.remote", &remote]);
    exec(env, root, &set, &[], Streams::Inherit)?;
    Ok(())
}

/// Publish one scope to its hub and, when `push`, its hub's Dolt ref to the forge.
/// Returns the status of a refused hub push; any other failure is an error.
pub fn sync_scope(city: &Path, name: &str, root: &Path, push: bool) -> Result<i32> {
    sync_scope_with(&process_env(), city, name, root, push)
}

fn sync_scope_with(env: &Env, city: &Path, name: &str, root: &Path, push: bool) -> Result<i32> {
    commit_configuration(env, root)?;
    let remote = sync_remote(env, root)?;
    let current = origin(env, root)?;
    if remote.is_empty() {
        return failed("sync.remote is unset");
    }
    if current != remote {
        return failed(format!("origin '{current}' is not sync.remote '{remote}'"));
    }
    if !remote.starts_with("git+file://") {
        return failed(format!("sync.remote '{remote}' is not a git+file:// hub"));
    }
    let pushed = sql(env, root, PUSH, &any_status(), Streams::Captured)?;
    if pushed.status != OK {
        eprint!("{}", pushed.stderr);
        eprintln!("{name}: DOLT_PUSH failed ({})", pushed.status);
        flush();
        return Ok(pushed.status);
    }
    if !pushed.stdout.is_empty() {
        print!("{}", pushed.stdout);
        flush();
    }
    let reclaim = cmd(&["bd", "reclaim", "--older-than", RECLAIM_GRACE]);
    exec(env, root, &reclaim, &[], Streams::Inherit)?;
    let hub = remote.strip_prefix("git+").unwrap_or(&remote);
    let fetch = cmd(&[
        "git",
        "-C",
        &text(root),
        "fetch",
        hub,
        &format!("+{DOLT_REF}:{DOLT_REF}"),
    ]);
    exec(env, root, &fetch, &[], Streams::Inherit)?;
    if push {
        return Publication::open(env, city, name, root)?.publish();
    }
    Ok(OK)
}

/// The Dolt commit a scope last pushed to its hub, as Dolt's server names it.
pub const PUSHED_QUERY: &str =
    "SELECT hash FROM dolt_remote_branches WHERE name = 'remotes/origin/main'";

/// One row whose `n` is 1 when Dolt commit `old` is in the history of `new`.
pub fn history_query(new: &str, old: &str) -> String {
    format!("SELECT COUNT(*) AS n FROM dolt_log('{new}') WHERE commit_hash = '{old}'")
}

/// The key that keeps a refusal to one mail while it lasts: the scope, the
/// commit the forge holds, and the first commit of the hub's chain. The hub's
/// head moves every run, so it is not part of the key.
pub fn dedup_key(scope: &str, held: Option<&str>, chain_root: &str) -> String {
    format!(
        "weforge-bridge:{scope}:{}:{chain_root}",
        held.unwrap_or("none")
    )
}

/// What the bridge last published to a scope's forge: the git commit of
/// `refs/dolt/data` and the Dolt commit it carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Published {
    #[serde(rename = "ref")]
    pub r#ref: String,
    pub commit: String,
    pub dolt: String,
}

fn is_commit(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_dolt_hash(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'v'))
}

/// The first row's `key` of a `bd sql --json` result.
fn first_row(listed: &Output, key: &str) -> Result<Value> {
    let rows: Value = serde_json::from_str(&listed.stdout)?;
    rows.get(0)
        .and_then(|row| row.get(key))
        .cloned()
        .ok_or_else(|| BridgeError::Failed(format!("no {key} in {}", listed.stdout.trim())))
}

/// A SQL count as `bd sql --json` renders it: a number, or its text. Any other
/// shape is an error, so that it never reads as a history that lacks a commit.
fn count(value: &Value) -> Result<i64> {
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
        .ok_or_else(|| BridgeError::Failed(format!("not a count: {value}")))
}

/// A forge's answer to a push of the scope's Dolt ref.
enum Pushed {
    Accepted,
    /// The refusal's reason, and the commit the forge says it holds.
    Refused(String, Option<String>),
}

/// One pushed scope's publication to its forge.
struct Publication<'a> {
    env: &'a Env,
    city: &'a Path,
    name: &'a str,
    root: &'a Path,
    forge: String,
    record: PathBuf,
    now: Published,
    last: Option<Published>,
}

impl<'a> Publication<'a> {
    fn open(
        env: &'a Env,
        city: &'a Path,
        name: &'a str,
        root: &'a Path,
    ) -> Result<Publication<'a>> {
        let pushed = exec(
            env,
            root,
            &cmd(&["bd", "sql", "--json", PUSHED_QUERY]),
            &[],
            Streams::Stdout,
        )?;
        let dolt = first_row(&pushed, "hash")?
            .as_str()
            .unwrap_or_default()
            .to_string();
        if !is_dolt_hash(&dolt) {
            return failed(format!("the hub's Dolt head is not a Dolt commit: {dolt}"));
        }
        let command = cmd(&["git", "-C", &text(root), "rev-parse", "--verify", DOLT_REF]);
        let head = exec(env, root, &command, &[], Streams::Stdout)?
            .stdout
            .trim()
            .to_string();
        if !is_commit(&head) {
            return failed(format!("{DOLT_REF} names no full commit: {head}"));
        }
        let command = cmd(&[
            "git",
            "-C",
            &text(root),
            "rev-parse",
            "--path-format=absolute",
            "--git-common-dir",
        ]);
        let git_dir = exec(env, root, &command, &[], Streams::Stdout)?
            .stdout
            .trim()
            .to_string();
        let record = Path::new(&git_dir).join("weforge").join("bridge.json");
        let last = read_record(&record)?;
        let forge = env
            .get(OsStr::new("WEFORGE_FORGE_CMD"))
            .filter(|forge| !forge.is_empty())
            .map(|forge| forge.to_string_lossy().into_owned())
            .unwrap_or_else(|| DEFAULT_FORGE.to_string());
        Ok(Publication {
            env,
            city,
            name,
            root,
            forge,
            record,
            now: Published {
                r#ref: DOLT_REF.into(),
                commit: head,
                dolt,
            },
            last,
        })
    }

    /// Push the scope's Dolt ref, mirroring the hub when Dolt has cut its
    /// history; 0, or 1 for a refusal the bridge mailed about.
    fn publish(&self) -> Result<i32> {
        match self.push(None)? {
            Pushed::Accepted => return self.recorded(),
            Pushed::Refused(reason, _) if reason == "target-moved" => {}
            Pushed::Refused(reason, _) => {
                let last = self.last.as_ref().map(|last| last.commit.as_str());
                return self.refuse(&format!("the forge refused the push as {reason}"), last);
            }
        }
        let Some(last) = &self.last else {
            return self.refuse(
                "the forge refused the push as target-moved, and no record says what the \
                 bridge last published, so a replace cannot be checked",
                None,
            );
        };
        if !self.holds(&last.dolt)? {
            return self.refuse(
                &format!(
                    "the forge refused the push as target-moved, and the hub's new head \
                     does not hold Dolt commit {} that the bridge last published",
                    last.dolt
                ),
                Some(&last.commit),
            );
        }
        match self.push(Some(&last.commit))? {
            Pushed::Accepted => {
                println!(
                    "{}: mirrored the hub's new history over {}",
                    self.name, last.commit
                );
                self.recorded()
            }
            Pushed::Refused(reason, held) if reason == "stale-lease" => self.refuse(
                &format!(
                    "the forge refused the replace: it holds {}, not {} that the bridge \
                     last published",
                    held.as_deref().unwrap_or("nothing"),
                    last.commit
                ),
                held.as_deref(),
            ),
            Pushed::Refused(reason, _) => self.refuse(
                &format!("the forge refused the replace as {reason}"),
                Some(&last.commit),
            ),
        }
    }

    fn push(&self, lease: Option<&str>) -> Result<Pushed> {
        let mut command = cmd(&[
            &self.forge,
            "--repo",
            &text(self.root),
            "push-ref",
            DOLT_REF,
        ]);
        if let Some(lease) = lease {
            command.extend(["--lease".to_string(), lease.to_string()]);
        }
        let pushed = exec(
            self.env,
            self.root,
            &command,
            &any_status(),
            Streams::Captured,
        )?;
        print!("{}", pushed.stdout);
        eprint!("{}", pushed.stderr);
        flush();
        match pushed.status {
            OK => Ok(Pushed::Accepted),
            3 => {
                let answer: Value = serde_json::from_str(pushed.stdout.trim())?;
                let Some(reason) = answer.get("refused").and_then(Value::as_str) else {
                    return failed(format!(
                        "a refusal without a reason: {}",
                        pushed.stdout.trim()
                    ));
                };
                let held = answer
                    .get("held")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                Ok(Pushed::Refused(reason.to_string(), held))
            }
            status => Err(CommandError {
                program: self.forge.clone(),
                status,
                output: format!("{}{}", pushed.stdout, pushed.stderr),
            }
            .into()),
        }
    }

    /// Whether the Dolt commit just pushed to the hub holds `old` in its history.
    fn holds(&self, old: &str) -> Result<bool> {
        let query = history_query(&self.now.dolt, old);
        let counted = exec(
            self.env,
            self.root,
            &cmd(&["bd", "sql", "--json", &query]),
            &[],
            Streams::Stdout,
        )?;
        Ok(count(&first_row(&counted, "n")?)? > 0)
    }

    fn recorded(&self) -> Result<i32> {
        write_record(&self.record, &self.now)?;
        Ok(OK)
    }

    /// Fail the scope's push and mail `human`, once while the refusal lasts.
    fn refuse(&self, reason: &str, held: Option<&str>) -> Result<i32> {
        let command = cmd(&[
            "git",
            "-C",
            &text(self.root),
            "rev-list",
            "--max-parents=0",
            DOLT_REF,
        ]);
        let listed = exec(self.env, self.root, &command, &[], Streams::Stdout)?;
        let chain_root = listed.stdout.lines().next().unwrap_or_default().trim();
        if !is_commit(chain_root) {
            return failed(format!("{DOLT_REF} has no first commit: {chain_root}"));
        }
        let last = match &self.last {
            Some(last) => format!("{} (Dolt {})", last.commit, last.dolt),
            None => "nothing recorded".into(),
        };
        let subject = format!("{}: the bridge could not publish to the forge", self.name);
        let body = format!(
            "The bridge could not publish scope {name}'s Dolt history to its forge: {reason}.\n\n\
             The forge holds, as far as the bridge knows: {held}\n\
             Last published: {last}\n\
             The hub's head: {head} (Dolt {dolt}), on the chain that starts at {chain_root}\n\n\
             Each run still publishes the scope to its hub, and fails its push to the forge \
             until this is resolved, as weforge-method's docs/delivery.md describes.",
            name = self.name,
            held = held.unwrap_or("unknown"),
            head = self.now.commit,
            dolt = self.now.dolt,
        );
        let key = dedup_key(self.name, held, chain_root);
        let city = text(self.city);
        let command = cmd(&[
            "gc", "--city", &city, "mail", "send", "human", "-s", &subject, "-m", &body, "--dedup",
            &key,
        ]);
        exec(self.env, self.city, &command, &[], Streams::Inherit)?;
        eprintln!("{}: {reason}", self.name);
        flush();
        Ok(1)
    }
}

/// The record at `path`, or `None` when the bridge has published nothing yet.
fn read_record(path: &Path) -> Result<Option<Published>> {
    let recorded = match fs::read_to_string(path) {
        Ok(recorded) => recorded,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let record: Published = serde_json::from_str(&recorded)?;
    if record.r#ref != DOLT_REF || !is_commit(&record.commit) || !is_dolt_hash(&record.dolt) {
        return failed(format!("{} is not a record of {DOLT_REF}", path.display()));
    }
    Ok(Some(record))
}

/// Replace the record whole, so that an interrupted write leaves the old one.
fn write_record(path: &Path, record: &Published) -> Result<()> {
    let Some(dir) = path.parent() else {
        return failed(format!("{} has no directory", path.display()));
    };
    fs::create_dir_all(dir)?;
    let partial = dir.join(format!(".bridge.json.{}", std::process::id()));
    fs::write(&partial, serde_json::to_string(record)? + "\n")?;
    fs::rename(&partial, path)?;
    Ok(())
}

fn push_allowlist(args: &Args, env: &Env) -> HashSet<String> {
    match &args.push {
        Some(named) => named.iter().cloned().collect(),
        None => env
            .get(OsStr::new("WEFORGE_BRIDGE_PUSH"))
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .collect(),
    }
}

/// Publish the city, then each rig; returns the first failing status.
pub fn run(args: Args, env: &Env) -> i32 {
    let city = args.city.clone().or_else(|| {
        env.get(OsStr::new("GC_CITY"))
            .filter(|city| !city.is_empty())
            .map(PathBuf::from)
    });
    let Some(city) = city else {
        eprintln!("bridge: --city or GC_CITY is required");
        return 2;
    };
    let city = resolve(&expand_user(&city, env));
    let hubs = resolve(&expand_user(&args.hubs, env));
    let push = push_allowlist(&args, env);
    let discovered = match scopes(env, &city) {
        Ok(discovered) => discovered,
        Err(error) => {
            eprintln!("bridge: cannot list scopes: {error}");
            flush();
            return 1;
        }
    };
    let mut first_failure = OK;
    for (index, (name, root)) in discovered.iter().enumerate() {
        let result = require_proxied(root).and_then(|()| {
            if index > 0 {
                ensure_hub_with(env, name, root, &hubs)?;
            }
            sync_scope_with(env, &city, name, root, push.contains(name))
        });
        let status = result.unwrap_or_else(|error| {
            eprintln!("{name}: {error}");
            flush();
            1
        });
        if status != OK && first_failure == OK {
            first_failure = status;
        }
    }
    first_failure
}

/// The process environment, as `run` takes it.
pub fn current_env() -> Env {
    process_env()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_count_is_a_number_or_its_text_and_nothing_else() {
        // A count bd renders as text must not read as "the history lacks it".
        assert_eq!(count(&json!(1)).unwrap(), 1);
        assert_eq!(count(&json!(0)).unwrap(), 0);
        assert_eq!(count(&json!("1")).unwrap(), 1);
        assert!(count(&json!("one")).is_err());
        assert!(count(&json!(null)).is_err());
        assert!(count(&json!(true)).is_err());
    }
}

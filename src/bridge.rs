//! Publish each scope to its own hub, and push only the named scopes to their forge.
//!
//! Every scope must be proxied, and is published through `bd sql` with Dolt's
//! own procedures, since proxied mode refuses `bd sync` and `bd dolt push`.
//! Scopes run one after another, so one scope's failure is reported and the
//! next still runs. The city already has its hub; rigs acquire theirs before
//! their first push. `WEFORGE_BRIDGE_PUSH` is a comma-separated allowlist;
//! empty means no forge pushes. The forge is `weforge-forge` found on `PATH`;
//! `WEFORGE_FORGE_CMD` overrides it with one executable path.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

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
pub fn sync_scope(name: &str, root: &Path, push: bool) -> Result<i32> {
    sync_scope_with(&process_env(), name, root, push)
}

fn sync_scope_with(env: &Env, name: &str, root: &Path, push: bool) -> Result<i32> {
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
        let forge = env
            .get(OsStr::new("WEFORGE_FORGE_CMD"))
            .filter(|forge| !forge.is_empty())
            .map(|forge| forge.to_string_lossy().into_owned())
            .unwrap_or_else(|| DEFAULT_FORGE.to_string());
        let command = cmd(&[&forge, "--repo", &text(root), "push-ref", DOLT_REF]);
        exec(env, root, &command, &[], Streams::Inherit)?;
    }
    Ok(OK)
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
            sync_scope_with(env, name, root, push.contains(name))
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

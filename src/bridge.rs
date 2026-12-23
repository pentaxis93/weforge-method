//! Publish each scope to its own hub, and push only the named scopes to their forge.
//! The bridge publishes scopes and does little else: gc's orphan sweep and lease
//! recovery release claims, and after each scope it tidies the scope's Dolt
//! directory (`crate::tidy`) of the files its push leaves.
//!
//! Every scope must be proxied, and is published through `bd sql` with Dolt's
//! own procedures, since proxied mode refuses `bd sync` and `bd dolt push`.
//! Scopes run one after another, so one scope's failure is reported and the
//! next still runs. Rigs acquire their hubs before their first push. The city
//! keeps the hub it declares; one that declares no `sync.remote` and has no
//! origin but the hub made for it, as a city made from the factory's template,
//! is given one as a rig is, named by the city's path as well as its name, so
//! that it is no other scope's. The scopes pushed to their forge are those
//! `[autonomy] publish_stores` names in the city's `weforge.toml`, and no
//! others: without the line, and under an invalid file, no forge push happens.
//! A push publishes the whole scope, every comment in it, to the forge's seeds.
//! The forge is `weforge-forge` found on `PATH`;
//! `WEFORGE_FORGE_CMD` overrides it with one executable path.
//!
//! Dolt's git remote cuts a hub's history when it prunes, so a forge's plain
//! push is then refused as `target-moved`. The bridge records what each
//! accepted push published, and on such a refusal mirrors the hub: it asks the
//! scope's Dolt server whether the newly pushed history holds what it last
//! published, then replaces the forge's ref under a lease on that commit. On
//! Radicle the forge reads the ref and replaces it in two steps, so the bridge
//! must be the ref's one writer; its lock holds that on one host. A refusal it
//! cannot resolve fails the scope and mails the Mayor once.
//!
//! Any other failure of a scope is printed, and the bridge fingerprints it and
//! keeps the fingerprint in the scope's record with the count of runs that
//! failed the same way. On the third such run in a row it mails the Mayor once;
//! a run in which the scope succeeds clears the count. A run that has gone
//! through every scope exits 0 and, when a scope failed and gc named an outcome
//! file in `GC_ORDER_OUTCOME_FILE`, declares the failed scopes there as core's
//! order outcome does (gascity `2e643dc`,
//! `internal/bootstrap/packs/core/assets/scripts/order_outcome.sh`, decoded by
//! `cmd/gc/order_outcome.go`): `skipped` when no scope succeeded, `partial`
//! when one did. gc decodes a declaration only from a run that exits 0, so the
//! bridge exits 1 only when it cannot run: with no city, or when the scopes
//! cannot be listed, which it declares `skipped` too. Without an outcome file,
//! as when run by hand, a failed scope fails the run.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ORDER_MAIL_SENDER;
use crate::clock::{self, Utc};
use crate::outcome::{self, Outcome};
use crate::process::{self, CommandError, Output};
use crate::rigs;
use crate::settings;
use crate::supervisor_api::{Readiness, city_ready, skip_for_start};
use crate::tidy;

pub const DOLT_REF: &str = "refs/dolt/data";
pub const COMMIT_MESSAGE: &str = "Commit gc's configuration";
const ORIGIN_QUERY: &str = "SELECT url FROM dolt_remotes WHERE name = 'origin'";
const PUSH: &str = "CALL DOLT_PUSH('origin', 'main')";
/// What a store is asked after a tidy removed files from under it.
const ANSWERS: &str = "SELECT 1";
const OK: i32 = 0;
const DEFAULT_FORGE: &str = "weforge-forge";
/// Runs in a row that fail with one fingerprint before the Mayor is mailed.
const MAIL_AFTER_RUNS: u64 = 3;

/// What `git` is given for a hub's first commit where the person has set no
/// identity of their own.
const BRIDGE_IDENTITY: [&str; 4] = [
    "-c",
    "user.name=WeForge beads bridge",
    "-c",
    "user.email=beads-bridge@localhost.invalid",
];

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
    /// Publish and push nothing: only tidy each scope's Dolt directory, as the
    /// run does after its push.
    pub tidy_only: bool,
}

/// Why a scope could not be published.
#[derive(Debug)]
pub enum BridgeError {
    Command(CommandError),
    Failed(String),
    MissingObject { hub: PathBuf, reference: String },
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BridgeError::Command(error) => error.fmt(f),
            BridgeError::Failed(message) => f.write_str(message),
            BridgeError::MissingObject { hub, reference } => write!(
                f,
                "hub {}: ref {reference} does not resolve to an object",
                hub.display()
            ),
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

/// Which child output the bridge passes on and which the caller reads.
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
    if streams == Streams::Inherit {
        return process::run_streaming(
            OsStr::new(&command[0]),
            &args,
            root,
            &child_env,
            allowed,
            Redacted::new(std::io::stdout()),
            Redacted::new(std::io::stderr()),
        );
    }
    let output = process::run(OsStr::new(&command[0]), &args, root, &child_env, allowed)?;
    if streams != Streams::Captured {
        eprint!("{}", redact(&output.stderr));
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
    let value: Value = match rigs::listing(city) {
        Some(found) => found,
        None => {
            let command = cmd(&["gc", "--city", &text(city), "rig", "list", "--json"]);
            let listed = exec(env, city, &command, &[], Streams::Stdout)?;
            serde_json::from_str(&listed.stdout)?
        }
    };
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
        // A null or false `hq` denotes a rig rather than the city's alias.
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

/// The store's `sync.remote`, empty when none is set.
fn sync_remote(env: &Env, root: &Path) -> Result<String> {
    let command = cmd(&["bd", "config", "get", "sync.remote"]);
    let got = exec(env, root, &command, &[], Streams::Stdout)?;
    let remote = got.stdout.trim();
    // For an unset key bd says so in words, and exits 0.
    if remote.starts_with("sync.remote (not set") {
        return Ok(String::new());
    }
    Ok(remote.to_string())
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
        print!("{}", redact(&committed.stdout));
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

/// `file://` URI of an absolute path, every byte but ASCII letters, digits and
/// `/_.-~` percent-encoded. Each rig's origin and `sync.remote` hold `git+`
/// and this form, and `ensure_hub_with` leaves a rig alone only while they
/// equal it exactly.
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

fn hub_path(remote: &str) -> Result<PathBuf> {
    let path = remote
        .strip_prefix("git+file://")
        .filter(|path| path.starts_with('/'))
        .ok_or_else(|| {
            BridgeError::Failed(format!("sync.remote '{remote}' is not a git+file:// hub"))
        })?;
    let mut bytes = Vec::new();
    let mut rest = path.as_bytes();
    while let Some((&byte, after)) = rest.split_first() {
        if byte == b'%' {
            let decoded = after
                .get(..2)
                .and_then(|hex| {
                    let high = (hex[0] as char).to_digit(16)?;
                    let low = (hex[1] as char).to_digit(16)?;
                    Some((high * 16 + low) as u8)
                })
                .ok_or_else(|| BridgeError::Failed(format!("invalid hub URL '{remote}'")))?;
            bytes.push(decoded);
            rest = &after[2..];
        } else {
            bytes.push(byte);
            rest = after;
        }
    }
    Ok(PathBuf::from(OsString::from_vec(bytes)))
}

fn hub_git(env: &Env, root: &Path, hub: &Path, args: &[&str], allowed: &[i32]) -> Result<Output> {
    let mut command = cmd(&["git", "-C", &text(hub)]);
    command.extend(args.iter().map(|arg| arg.to_string()));
    Ok(exec(env, root, &command, allowed, Streams::Captured)?)
}

/// Disable every automatic entry point before a seed or Dolt push can write.
fn configure_hub(env: &Env, root: &Path, hub: &Path) -> Result<()> {
    for (key, value) in [
        ("gc.auto", "0"),
        ("maintenance.auto", "false"),
        ("receive.autoGc", "false"),
    ] {
        let current = hub_git(env, root, hub, &["config", "--local", "--get", key], &[1])?;
        if current.status != 0 || current.stdout.trim() != value {
            hub_git(env, root, hub, &["config", "--local", key, value], &[])?;
        }
    }
    Ok(())
}

fn check_hub_refs(env: &Env, root: &Path, hub: &Path) -> Result<()> {
    let check = |name: &str| -> Result<()> {
        let found = hub_git(env, root, hub, &["cat-file", "-e", name], &any_status())?;
        if found.status != 0 {
            return Err(BridgeError::MissingObject {
                hub: hub.to_path_buf(),
                reference: name.to_string(),
            });
        }
        Ok(())
    };
    check(DOLT_REF)?;
    let branches = hub_git(
        env,
        root,
        hub,
        &["for-each-ref", "--format=%(refname)", "refs/heads/"],
        &[],
    )?;
    for name in branches.stdout.lines().filter(|name| !name.is_empty()) {
        check(name)?;
    }
    Ok(())
}

/// A corrupt ref can stop setup, push, fetch or gc before the scheduled ref check.
fn hub_failure(env: &Env, root: &Path, hub: &Path, error: BridgeError) -> BridgeError {
    match check_hub_refs(env, root, hub) {
        Err(error @ BridgeError::MissingObject { .. }) => error,
        _ => error,
    }
}

fn push_to_hub(env: &Env, root: &Path, hub: &Path) -> Result<()> {
    let pushed = sql(env, root, PUSH, &any_status(), Streams::Inherit)?;
    if pushed.status != OK {
        let error = CommandError {
            program: "bd".into(),
            status: pushed.status,
            output: pushed.stderr,
        }
        .into();
        return Err(hub_failure(env, root, hub, error));
    }
    Ok(())
}

fn maintain_hub(env: &Env, root: &Path, hub: &Path) -> Result<()> {
    let counts = hub_git(env, root, hub, &["count-objects", "-v"], &[])?;
    let count = |key: &str| -> Result<u64> {
        counts
            .stdout
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                (name == key)
                    .then(|| value.trim().parse::<u64>().ok())
                    .flatten()
            })
            .ok_or_else(|| {
                BridgeError::Failed(format!(
                    "hub {}: invalid {key} in count-objects",
                    hub.display()
                ))
            })
    };
    if count("count")? > 0 || count("packs")? > 1 {
        hub_git(env, root, hub, &["gc", "--quiet"], &[])
            .map_err(|error| hub_failure(env, root, hub, error))?;
    }
    check_hub_refs(env, root, hub)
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

/// What a scope's origin and `sync.remote` hold for its hub under `hubs`.
fn hub_of(name: &str, hubs: &Path) -> (PathBuf, String) {
    let hub = hubs.join(format!("{name}.git"));
    let remote = format!("git+{}", file_uri(&hub));
    (hub, remote)
}

/// Give a scope the hub of its own, then point its origin and `sync.remote` at it.
pub fn ensure_hub(name: &str, root: &Path, hubs: &Path) -> Result<()> {
    ensure_hub_with(&process_env(), name, root, hubs)
}

fn ensure_hub_with(env: &Env, name: &str, root: &Path, hubs: &Path) -> Result<()> {
    let (hub, remote) = hub_of(name, hubs);
    let current = origin(env, root)?;
    if sync_remote(env, root)? == remote && current == remote {
        return Ok(());
    }
    if !hub.exists() {
        fs::create_dir_all(hubs)?;
        let command = cmd(&["git", "init", "--bare", "-b", "main", &text(&hub)]);
        exec(env, root, &command, &[], Streams::Inherit)?;
    }
    configure_hub(env, root, &hub)?;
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
    let seeded = exec(env, root, &command, &[1], Streams::Inherit)
        .map_err(|error| hub_failure(env, root, &hub, error.into()))?;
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
        // The person's own git identity, or the bridge's where they have none.
        let email = cmd(&["git", "config", "user.email"]);
        let unset = exec(env, seed, &email, &[1], Streams::Captured)?.status != OK;
        let identity: &[&str] = if unset { &BRIDGE_IDENTITY } else { &[] };
        let commit = cmd(&[
            &["git"],
            identity,
            &[
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "Start the planning hub",
            ],
        ]
        .concat());
        exec(env, seed, &commit, &[], Streams::Inherit)?;
        let push = cmd(&["git", "push", "-q", &text(&hub), "main"]);
        exec(env, seed, &push, &[], Streams::Inherit)
            .map_err(|error| hub_failure(env, root, &hub, error.into()))?;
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
    push_to_hub(env, root, &hub)?;
    let set = cmd(&["bd", "config", "set", "sync.remote", &remote]);
    exec(env, root, &set, &[], Streams::Inherit)?;
    Ok(())
}

/// How a scope's run ended when it ran through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    /// The scope is published to its hub; the forge took the push when `Some`.
    Done(Option<Published>),
    /// The forge refused the push, for this reason, and the Mayor was mailed.
    Refused(String),
}

/// Publish one scope to its hub and, when `push`, its hub's Dolt ref to the forge.
/// A refused hub push is an error, as is any other failure.
pub fn sync_scope(city: &Path, name: &str, root: &Path, push: bool) -> Result<Ended> {
    sync_scope_with(&process_env(), city, name, root, push, None)
}

/// `own_hubs` is given for the city alone: where to make its hub when it has
/// declared none. A rig has had `ensure_hub_with` before it comes here.
fn sync_scope_with(
    env: &Env,
    city: &Path,
    name: &str,
    root: &Path,
    push: bool,
    own_hubs: Option<&Path>,
) -> Result<Ended> {
    commit_configuration(env, root)?;
    let mut remote = sync_remote(env, root)?;
    let mut current = origin(env, root)?;
    if remote.is_empty()
        && let Some(hubs) = own_hubs
    {
        // A rig's hub is named for the rig alone, and so may another city be
        // named: the path keeps this one out of every other scope's hub.
        let made = format!("{name}-city-{}", fnv1a(&text(root)));
        let (_, own) = hub_of(&made, hubs);
        // An origin at its own hub is a setup that stopped before it declared
        // it. Any other origin is someone's, and is left as it is.
        if current.is_empty() || current == own {
            ensure_hub_with(env, &made, root, hubs)?;
            (remote, current) = (own.clone(), own);
        }
    }
    if remote.is_empty() {
        return failed("sync.remote is unset");
    }
    if current != remote {
        return failed(format!("origin '{current}' is not sync.remote '{remote}'"));
    }
    let hub_path = hub_path(&remote)?;
    configure_hub(env, root, &hub_path)?;
    push_to_hub(env, root, &hub_path)?;
    let hub = remote.strip_prefix("git+").unwrap_or(&remote);
    let fetch = cmd(&[
        "git",
        "-C",
        &text(root),
        "fetch",
        hub,
        &format!("+{DOLT_REF}:{DOLT_REF}"),
    ]);
    exec(env, root, &fetch, &[], Streams::Inherit)
        .map_err(|error| hub_failure(env, root, &hub_path, error.into()))?;
    maintain_hub(env, root, &hub_path)?;
    if push {
        return Publication::open(env, city, name, root)?.publish();
    }
    Ok(Ended::Done(None))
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
        let record = record_path(env, root)?;
        let last = read_record(&record)?.published;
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
            now: Published {
                r#ref: DOLT_REF.into(),
                commit: head,
                dolt,
            },
            last,
        })
    }

    /// Push the scope's Dolt ref, mirroring the hub when Dolt has cut its
    /// history; a refusal ends the run with the Mayor mailed about it.
    fn publish(&self) -> Result<Ended> {
        match self.push(None)? {
            Pushed::Accepted => return Ok(self.recorded()),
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
                Ok(self.recorded())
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
        print!("{}", redact(&pushed.stdout));
        eprint!("{}", redact(&pushed.stderr));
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

    /// What the forge took, for the scope's record.
    fn recorded(&self) -> Ended {
        Ended::Done(Some(self.now.clone()))
    }

    /// Fail the scope's push and mail the Mayor, once while the refusal lasts.
    fn refuse(&self, reason: &str, held: Option<&str>) -> Result<Ended> {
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
        send_mail(self.env, self.city, &subject, &body, &key)?;
        eprintln!("{}: {reason}", self.name);
        flush();
        Ok(Ended::Refused(reason.to_string()))
    }
}

/// Mail the Mayor, with `--notify`, once for `key` while it lasts. The mail goes
/// through the city, since gc reads a mail sent with a rig's store as the rig's.
fn send_mail(env: &Env, city: &Path, subject: &str, body: &str, key: &str) -> Result<()> {
    let command = cmd(&[
        "gc",
        "--city",
        &text(city),
        "mail",
        "send",
        "mayor",
        "--notify",
        "--from",
        ORDER_MAIL_SENDER,
        "-s",
        subject,
        "-m",
        body,
        "--dedup",
        key,
    ]);
    exec(env, city, &command, &[], Streams::Inherit)?;
    Ok(())
}

/// Why a scope keeps failing: the fingerprint of its error, the text it was made
/// from, how many runs in a row failed with it, when the first and the last
/// did, and whether the Mayor has been mailed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeError {
    pub fingerprint: String,
    pub text: String,
    pub runs: u64,
    pub first_at: String,
    pub last_at: String,
    pub mailed: bool,
}

/// What the bridge keeps of a scope in `weforge/bridge.json` of its git
/// directory: what it last published to the forge and the error that lasts. A
/// scope that never published holds an error alone, and one with neither has no
/// file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Record {
    published: Option<Published>,
    error: Option<ScopeError>,
}

/// The record as it is written: the publication's three fields stay together.
#[derive(Serialize, Deserialize)]
struct RecordFile {
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    r#ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    commit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dolt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    error: Option<ScopeError>,
}

/// Where a scope's record is. A scope whose `.git` is a directory has it there;
/// any other (a worktree) asks git, which a scope that failed before its fetch
/// has no need of when it is a directory.
fn record_path(env: &Env, root: &Path) -> Result<PathBuf> {
    let dot_git = root.join(".git");
    let git_dir = if dot_git.is_dir() {
        dot_git
    } else {
        let command = cmd(&[
            "git",
            "-C",
            &text(root),
            "rev-parse",
            "--path-format=absolute",
            "--git-common-dir",
        ]);
        let found = exec(env, root, &command, &[], Streams::Stdout)?;
        PathBuf::from(found.stdout.trim())
    };
    Ok(git_dir.join("weforge").join("bridge.json"))
}

/// The record at `path`, empty when the bridge has kept nothing yet.
fn read_record(path: &Path) -> Result<Record> {
    let recorded = match fs::read_to_string(path) {
        Ok(recorded) => recorded,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Record::default()),
        Err(error) => return Err(error.into()),
    };
    let not_a_record = |why: &dyn fmt::Display| {
        BridgeError::Failed(format!(
            "{} is not a record of {DOLT_REF}: {why}",
            path.display()
        ))
    };
    let file: RecordFile = serde_json::from_str(&recorded).map_err(|e| not_a_record(&e))?;
    let published = match (file.r#ref, file.commit, file.dolt) {
        (None, None, None) => None,
        (Some(r#ref), Some(commit), Some(dolt)) => {
            if r#ref != DOLT_REF || !is_commit(&commit) || !is_dolt_hash(&dolt) {
                return Err(not_a_record(&"its publication is not one"));
            }
            Some(Published {
                r#ref,
                commit,
                dolt,
            })
        }
        _ => return Err(not_a_record(&"its publication is incomplete")),
    };
    if let Some(error) = &file.error
        && (!is_fingerprint(&error.fingerprint) || error.runs == 0)
    {
        return Err(not_a_record(&"its error is not one"));
    }
    Ok(Record {
        published,
        error: file.error,
    })
}

/// Replace the record whole, so that an interrupted write leaves the old one;
/// a record with nothing in it is removed.
fn write_record(path: &Path, record: &Record) -> Result<()> {
    if record.published.is_none() && record.error.is_none() {
        return match fs::remove_file(path) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        };
    }
    let Some(dir) = path.parent() else {
        return failed(format!("{} has no directory", path.display()));
    };
    fs::create_dir_all(dir)?;
    let file = RecordFile {
        r#ref: record.published.as_ref().map(|p| p.r#ref.clone()),
        commit: record.published.as_ref().map(|p| p.commit.clone()),
        dolt: record.published.as_ref().map(|p| p.dolt.clone()),
        error: record.error.clone(),
    };
    let partial = dir.join(format!(".bridge.json.{}", std::process::id()));
    fs::write(&partial, serde_json::to_string(&file)? + "\n")?;
    fs::rename(&partial, path)?;
    Ok(())
}

fn is_fingerprint(text: &str) -> bool {
    text.len() == 16 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The 64-bit FNV-1a of `text` as 16 hexadecimal digits.
pub fn fnv1a(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// `text` without the userinfo of any URL in it (`scheme://user:secret@host`).
pub fn redact(text: &str) -> String {
    let userinfo = Regex::new(r#"([A-Za-z][A-Za-z0-9+.-]*://)[^/\s'"?#]*@"#).expect("a regex");
    userinfo.replace_all(text, "${1}").into_owned()
}

#[derive(Clone, Copy)]
enum UrlPrefix {
    None,
    Scheme,
    Colon,
    Slash,
}

/// Forward bytes without URL userinfo, even across read boundaries. Only a
/// possible URL authority is held back; ordinary partial lines pass immediately.
struct Redacted<W: Write> {
    sink: W,
    prefix: UrlPrefix,
    authority: Option<Vec<u8>>,
}

impl<W: Write> Redacted<W> {
    fn new(sink: W) -> Self {
        Self {
            sink,
            prefix: UrlPrefix::None,
            authority: None,
        }
    }
}

impl<W: Write> Write for Redacted<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let mut safe = Vec::new();
        for &byte in bytes {
            if let Some(authority) = &mut self.authority {
                if byte == b'@' {
                    authority.clear();
                } else if byte.is_ascii_whitespace()
                    || matches!(byte, b'/' | b'\'' | b'"' | b'?' | b'#')
                {
                    safe.append(authority);
                    safe.push(byte);
                    self.authority = None;
                } else {
                    authority.push(byte);
                }
                continue;
            }
            safe.push(byte);
            self.prefix = match (self.prefix, byte) {
                (UrlPrefix::Scheme, b':') => UrlPrefix::Colon,
                (UrlPrefix::Colon, b'/') => UrlPrefix::Slash,
                (UrlPrefix::Slash, b'/') => {
                    self.authority = Some(Vec::new());
                    UrlPrefix::None
                }
                (UrlPrefix::Scheme, byte)
                    if byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'.' | b'-') =>
                {
                    UrlPrefix::Scheme
                }
                (_, byte) if byte.is_ascii_alphabetic() => UrlPrefix::Scheme,
                _ => UrlPrefix::None,
            };
        }
        self.sink.write_all(&safe)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.sink.flush()
    }
}

impl<W: Write> Drop for Redacted<W> {
    fn drop(&mut self) {
        // EOF completes a URL with no following path or delimiter.
        if let Some(authority) = &self.authority {
            let _ = self.sink.write_all(authority);
        }
        let _ = self.sink.flush();
    }
}

/// `text` with what changes from one run to the next taken out: the userinfo of
/// a URL (`scheme://user:secret@`), paths under `/tmp` or `$TMPDIR` as `<tmp>`,
/// RFC 3339 and `HH:MM:SS` times as `<time>`, and `pid` or `process` followed by
/// a number as `pid <n>`.
pub fn normalize(text: &str, tmpdir: Option<&str>) -> String {
    let mut roots = vec!["/tmp".to_string()];
    if let Some(dir) = tmpdir
        .map(|dir| dir.trim_end_matches('/'))
        .filter(|dir| !dir.is_empty())
    {
        roots.push(dir.to_string());
    }
    // A root ends at a word boundary, or at a non-boundary when it ends in a
    // character that is not part of a word. The text after it stays unconsumed,
    // so that a second path after a single separator is found as well.
    let roots: Vec<String> = roots
        .iter()
        .map(|root| {
            let ends = if root.ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                r"\b"
            } else {
                r"\B"
            };
            format!(r#"{}(?:/[^\s'"`:,;)\]>]*|{ends})"#, regex::escape(root))
        })
        .collect();
    let temporary = Regex::new(&format!(r"(^|[^\w./~-])(?:{})", roots.join("|"))).expect("a regex");
    let dated = Regex::new(
        r"\d{4}-\d{2}-\d{2}[Tt ]\d{2}:\d{2}:\d{2}(?:[.,]\d+)?(?:[Zz]|[+-]\d{2}:?\d{2})?",
    )
    .expect("a regex");
    let clock = Regex::new(r"\b\d{2}:\d{2}:\d{2}(?:\.\d+)?").expect("a regex");
    let process = Regex::new(r"(?i)\b(?:pid|process)[\s=:#]*\d+").expect("a regex");
    let text = redact(text);
    let text = temporary.replace_all(&text, "${1}<tmp>");
    let text = dated.replace_all(&text, "<time>");
    let text = clock.replace_all(&text, "<time>");
    process.replace_all(&text, "pid <n>").into_owned()
}

/// The first line of `output` that says anything.
fn first_line(output: &str) -> &str {
    output
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
}

/// The text an error is fingerprinted and declared by.
fn error_text(error: &BridgeError, env: &Env) -> String {
    let said = match error {
        BridgeError::Command(error) => format!(
            "{} exited {}: {}",
            error.program,
            error.status,
            first_line(&error.output)
        ),
        BridgeError::Failed(message) => format!("bridge: {}", first_line(message)),
        // Hub locations and ref names are stable identifiers, even when a
        // configured hub is under TMPDIR; keep both in the outcome and mail.
        BridgeError::MissingObject { .. } => return redact(&format!("bridge: {error}")),
    };
    let tmpdir = env
        .get(OsStr::new("TMPDIR"))
        .map(|dir| dir.to_string_lossy());
    normalize(&said, tmpdir.as_deref())
}

/// Count one more run in which `error` ended the scope, and mail the Mayor on
/// the third in a row; returns the scope's record changed to say so.
fn track(
    env: &Env,
    city: &Path,
    name: &str,
    error: &BridgeError,
    now: Utc,
    mut record: Record,
) -> Record {
    let text = error_text(error, env);
    let fingerprint = fnv1a(&text);
    let stamp = now.to_string();
    let mut tracked = match record.error.take() {
        Some(last) if last.fingerprint == fingerprint => ScopeError {
            runs: last.runs.saturating_add(1),
            last_at: stamp,
            text,
            ..last
        },
        _ => ScopeError {
            fingerprint,
            text,
            runs: 1,
            first_at: stamp.clone(),
            last_at: stamp,
            mailed: false,
        },
    };
    if tracked.runs >= MAIL_AFTER_RUNS && !tracked.mailed {
        let subject = format!("{name}: the bridge has failed three runs in a row");
        let body = format!(
            "The bridge has failed scope {name} {} runs in a row with the same error: {}\n\n\
             First failed: {}\nLast failed: {}\n\n\
             Each run still publishes the other scopes to their hubs, and tries this scope \
             again; it mails no more about this error, and a run in which the scope \
             succeeds clears it.",
            tracked.runs, tracked.text, tracked.first_at, tracked.last_at
        );
        let key = format!("weforge-bridge:{name}:error:{}", tracked.fingerprint);
        match send_mail(env, city, &subject, &body, &key) {
            Ok(()) => tracked.mailed = true,
            Err(error) => {
                eprintln!("{name}: cannot mail the Mayor: {error}");
                flush();
            }
        }
    }
    record.error = Some(tracked);
    record
}

/// Keep the scope's record true to how its run ended. A scope that ran through
/// publishes its forge's push when it had one and has no error; a forge refusal
/// has its own mail and breaks the run of an error too.
fn keep(env: &Env, root: &Path, ended: &Ended) -> Result<()> {
    let path = record_path(env, root)?;
    let before = read_record(&path)?;
    let mut record = before.clone();
    if let Ended::Done(Some(published)) = ended {
        record.published = Some(published.clone());
    }
    record.error = None;
    if record != before {
        write_record(&path, &record)?;
    }
    Ok(())
}

/// Keep the error that ended a scope's run in its record.
fn keep_error(
    env: &Env,
    city: &Path,
    name: &str,
    root: &Path,
    error: &BridgeError,
    now: Utc,
) -> Result<()> {
    let path = record_path(env, root)?;
    let record = read_record(&path)?;
    write_record(&path, &track(env, city, name, error, now, record))
}

/// The stable inode stays in place; the kernel releases its lock on exit.
fn run_lock(hubs: &Path) -> Result<Option<File>> {
    let directory = hubs
        .parent()
        .ok_or_else(|| BridgeError::Failed("hubs directory has no parent".into()))?;
    fs::create_dir_all(directory)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.join("bridge.lock"))?;
    loop {
        // SAFETY: file owns a live descriptor; flock only changes its lock.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(Some(file));
        }
        let error = std::io::Error::last_os_error();
        match error.kind() {
            ErrorKind::Interrupted => continue,
            ErrorKind::WouldBlock => return Ok(None),
            _ => return Err(error.into()),
        }
    }
}

/// Tidy one scope's Dolt directory (`crate::tidy`), as the run does after each
/// scope's push, and ask the store whether it answers when files were removed.
/// A failure is printed and returned as `false`; it never fails the scope, whose
/// publication has ended.
fn tidy_after(env: &Env, name: &str, root: &Path) -> bool {
    let (tidied, error) = tidy::tidy_scope(root);
    let mut well = error.is_none();
    if let Some(line) = tidied.line(name) {
        println!("{line}");
    }
    if let Some(error) = error {
        eprintln!("{name}: tidy: {error}");
    }
    if tidied.removed > 0
        && let Err(error) = sql(env, root, ANSWERS, &[], Streams::Captured)
    {
        eprintln!(
            "{name}: the store did not answer after the tidy: {}",
            redact(&error.to_string())
        );
        well = false;
    }
    flush();
    well
}

/// Publish the city, then each rig; returns 0 once every scope has run.
pub fn run(args: Args, env: &Env) -> i32 {
    let outcome_file = outcome::file(env);
    // The bridge cannot run: say so, declare it skipped, and fail.
    let cannot_run = |why: &str, reason: &str| {
        eprintln!("{why}");
        flush();
        if let Some(file) = &outcome_file
            && let Err(error) = outcome::declare(env, Outcome::Skipped, reason, &[])
        {
            eprintln!("bridge: cannot write {}: {error}", file.display());
        }
        1
    };
    let city = args.city.clone().or_else(|| {
        env.get(OsStr::new("GC_CITY"))
            .filter(|city| !city.is_empty())
            .map(PathBuf::from)
    });
    let Some(city) = city else {
        let why = "bridge: --city or GC_CITY is required";
        return cannot_run(why, why);
    };
    let now = match clock::now(env) {
        Ok(now) => now,
        Err(error) => {
            let why = format!("bridge: {error}");
            return cannot_run(&why, &why);
        }
    };
    let city = resolve(&expand_user(&city, env));
    if city_ready(&city, env) == Readiness::NotYet {
        return skip_for_start("bridge", env);
    }
    let hubs = resolve(&expand_user(&args.hubs, env));
    let _lock = match run_lock(&hubs) {
        Ok(Some(lock)) => lock,
        Ok(None) => {
            println!("bridge: another run holds the lock");
            return OK;
        }
        Err(error) => {
            let why = format!("bridge: cannot lock hubs: {error}");
            return cannot_run(&why, &why);
        }
    };
    // The city's line alone says what is published.
    let push: HashSet<String> = settings::load_or_report(&city)
        .autonomy
        .publish_stores
        .into_iter()
        .collect();
    let discovered = match scopes(env, &city) {
        Ok(discovered) => discovered,
        Err(error) => {
            let why = format!("bridge: cannot list scopes: {}", redact(&error.to_string()));
            let reason = format!("bridge: cannot list scopes: {}", error_text(&error, env));
            return cannot_run(&why, &reason);
        }
    };
    if args.tidy_only {
        let mut well = true;
        for (name, root) in &discovered {
            well &= tidy_after(env, name, root);
        }
        return if well { OK } else { 1 };
    }
    let mut failed: Vec<(String, String)> = Vec::new();
    for (index, (name, root)) in discovered.iter().enumerate() {
        let ended = require_proxied(root)
            .and_then(|()| {
                // The city is first; its hub is made only where it declares none.
                let own_hubs = (index == 0).then_some(hubs.as_path());
                if index > 0 {
                    ensure_hub_with(env, name, root, &hubs)?;
                }
                sync_scope_with(env, &city, name, root, push.contains(name), own_hubs)
            })
            // Failing to keep the record is the scope's own failure.
            .and_then(|ended| keep(env, root, &ended).map(|()| ended));
        // The push leaves Dolt's spool files whether or not the scope ended well.
        tidy_after(env, name, root);
        match ended {
            Ok(Ended::Done(_)) => {}
            Ok(Ended::Refused(reason)) => failed.push((name.clone(), reason)),
            Err(error) => {
                eprintln!("{name}: {}", redact(&error.to_string()));
                flush();
                if let Err(unkept) = keep_error(env, &city, name, root, &error, now) {
                    eprintln!(
                        "{name}: cannot keep its record: {}",
                        redact(&unkept.to_string())
                    );
                    flush();
                }
                failed.push((name.clone(), error_text(&error, env)));
            }
        }
    }
    if failed.is_empty() {
        return OK;
    }
    let Some(file) = outcome_file else {
        return 1;
    };
    // Written last, so that a run that is interrupted declares nothing.
    let (outcome, reason) = if failed.len() == discovered.len() {
        (Outcome::Skipped, "every scope failed".to_string())
    } else {
        (
            Outcome::Partial,
            format!("{} of {} scopes failed", failed.len(), discovered.len()),
        )
    };
    match outcome::declare(env, outcome, &reason, &failed) {
        Ok(()) => OK,
        Err(error) => {
            eprintln!("bridge: cannot write {}: {error}", file.display());
            flush();
            1
        }
    }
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
    fn the_fingerprint_is_the_64_bit_fnv_1a_in_sixteen_digits() {
        // The reference vectors of the algorithm's authors.
        assert_eq!(fnv1a(""), "cbf29ce484222325");
        assert_eq!(fnv1a("a"), "af63dc4c8601ec8c");
        assert_eq!(fnv1a("foobar"), "85944171f73967e8");
    }

    #[test]
    fn a_text_loses_what_changes_from_run_to_run() {
        let said = |text: &str| normalize(text, Some("/scratch/tmp/"));
        assert_eq!(
            said("at 2026-11-07T10:00:00Z, 2026-11-07 10:00:00.25+01:00 and 10:00:01"),
            "at <time>, <time> and <time>"
        );
        assert_eq!(
            said("pid 12, PID=7, process: 9, rapid 5, process exited 5"),
            "pid <n>, pid <n>, pid <n>, rapid 5, process exited 5"
        );
        assert_eq!(
            said("'/tmp/a/b.json' and /scratch/tmp/x: /tmpfile /var/tmp/y /foo/tmp/z /tmp"),
            "'<tmp>' and <tmp>: /tmpfile /var/tmp/y /foo/tmp/z <tmp>"
        );
        // Go's `rename <old> <new>: <err>` puts a second path after one separator.
        assert_eq!(
            said("rename /tmp/a1 /tmp/b2: no space left"),
            "rename <tmp> <tmp>: no space left"
        );
        assert_eq!(said("x /tmp/a,/tmp/b"), "x <tmp>,<tmp>");
        assert_eq!(said("rename /tmp/a1 to /tmp/b2"), "rename <tmp> to <tmp>");
        assert_eq!(said("/tmp/a /scratch/tmp/b /tmp"), "<tmp> <tmp> <tmp>");
        // A root that ends in a character outside a word still ends at the path's end.
        let odd = |text: &str| normalize(text, Some("/scratch/tmp-"));
        assert_eq!(
            odd("a /scratch/tmp-/x /scratch/tmp-y /scratch/tmp- b"),
            "a <tmp> /scratch/tmp-y <tmp> b"
        );
        assert_eq!(
            said(
                "fatal: https://user:s3cret@forge.example/x.git and ssh://git@host/r https://h/p@q"
            ),
            "fatal: https://forge.example/x.git and ssh://host/r https://h/p@q"
        );
        assert_eq!(
            said("git@host:path is not a URL"),
            "git@host:path is not a URL"
        );
    }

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

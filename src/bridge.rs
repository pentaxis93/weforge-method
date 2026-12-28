//! Publish each scope's store to its hub, and the scopes the city names on to
//! their forge.
//!
//! The scopes run side by side, so that a slow one or a failing one leaves no
//! other undone. Each is published through `bd sql` with Dolt's own push: the
//! city to the hub it declares, or to one made for it where it declares none,
//! and each rig to a hub of its own name. A push to the forge publishes the
//! whole scope, every comment in it, and happens only for a scope that
//! `[autonomy] publish_stores` in the city's `weforge.toml` names. The forge is
//! `weforge-forge` found on `PATH`; `WEFORGE_FORGE_CMD` names another.
//!
//! Dolt cuts a hub's history when it prunes, and the forge then refuses the
//! plain push as `target-moved`. The bridge replaces the forge's ref, under a
//! lease on what it last published, once the scope's Dolt server says the new
//! history holds that. Radicle reads the ref and replaces it in two steps, so
//! the bridge must be the ref's one writer; its lock holds that on one host.
//!
//! The bridge is also the hubs' one keeper: a hub runs no maintenance of its
//! own, so that none runs beside a push.
//!
//! Each scope keeps `weforge/bridge.json` in its git directory: what the forge
//! last accepted, and how many runs in a row have failed. The Mayor gets one
//! mail while a scope keeps failing: at once for a push the forge refuses,
//! which no later run resolves, and on the third run otherwise. A run that has
//! been through every scope exits 0 and declares the failed ones to gc in the
//! order's outcome, which gc reads only from a run that exits 0.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::SystemTime;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ORDER_MAIL_SENDER;
use crate::outcome::{self, Outcome};
use crate::process::{self, Output};
use crate::rigs;
use crate::settings;
use crate::supervisor_api::{Readiness, city_ready, skip_for_start};
use crate::tidy;

const DOLT_REF: &str = "refs/dolt/data";
const PUSH: &str = "CALL DOLT_PUSH('origin', 'main')";
/// The Dolt commit a scope last pushed to its hub, as Dolt's server names it.
pub const PUSHED_QUERY: &str =
    "SELECT hash FROM dolt_remote_branches WHERE name = 'remotes/origin/main'";
/// Who signs the commit that gives a new hub its branch; it never leaves the hub.
const IDENTITY: [&str; 4] = [
    "-c",
    "user.name=WeForge beads bridge",
    "-c",
    "user.email=beads-bridge@localhost.invalid",
];
/// Runs in a row that fail before the Mayor is mailed.
const MAIL_AFTER_RUNS: u64 = 3;

/// One row when Dolt commit `old` is in the history of `new`, else none.
pub fn history_query(new: &str, old: &str) -> String {
    format!("SELECT 1 FROM dolt_log('{new}') WHERE commit_hash = '{old}'")
}

type Env = HashMap<OsString, OsString>;

/// Why a scope's run failed.
struct Fault {
    cause: String,
    /// The forge refused what was sent, which no later run resolves by itself.
    refused: bool,
}

impl<E: std::fmt::Display> From<E> for Fault {
    fn from(error: E) -> Fault {
        Fault {
            cause: error.to_string(),
            refused: false,
        }
    }
}

fn fault<T>(cause: impl Into<String>) -> Result<T, Fault> {
    Err(Fault::from(cause.into()))
}

/// What the forge last accepted of a scope: the git commit of `refs/dolt/data`
/// and the Dolt commit it carries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Published {
    /// `refs/dolt/data`, written for the release before this one, which reads no
    /// record without it, should the factory be rolled back.
    #[serde(rename = "ref", default)]
    name: String,
    commit: String,
    dolt: String,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Record {
    #[serde(flatten)]
    published: Option<Published>,
    failures: u64,
    mailed: bool,
}

/// `text` without the secrets a program may print: a URL's userinfo, GitHub's
/// tokens, and what follows a word that names a credential.
fn redact(text: &str) -> String {
    let mut text = text.to_string();
    for (secret, kept) in [
        (r#"([A-Za-z][A-Za-z0-9+.-]*://)[^/\s'"?#]*@"#, "${1}"),
        (r"\b(?:gh[a-z]_|github_pat_)[A-Za-z0-9_]+", "<secret>"),
        (
            r#"(?i)((?:authorization|password|token|secret)["']?\s*[:=]\s*["']?(?:(?:bearer|basic|token)\s+)?)[^\s'",]+"#,
            "${1}<secret>",
        ),
    ] {
        let secret = Regex::new(secret).expect("a regex");
        text = secret.replace_all(&text, kept).into_owned();
    }
    text
}

/// The end of what a failed program printed, where it says why it failed.
fn tail(output: &str) -> String {
    let lines: Vec<&str> = output
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    lines[lines.len().saturating_sub(12)..].join("\n")
}

/// `file://` URI of an absolute path, every byte but ASCII letters, digits and
/// `/_.-~` percent-encoded. A scope's origin and `sync.remote` hold `git+` and
/// this form, and a rig is left alone only while they equal it exactly.
fn file_uri(path: &Path) -> String {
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

/// The directory a `git+file://` remote names.
fn hub_path(remote: &str) -> Result<PathBuf, Fault> {
    let path = remote.strip_prefix("git+file://");
    let Some(path) = path.filter(|path| path.starts_with('/')) else {
        return fault(format!("sync.remote '{remote}' is not a git+file:// hub"));
    };
    let mut parts = path.split('%');
    let mut bytes = parts.next().unwrap_or_default().as_bytes().to_vec();
    for part in parts {
        let byte = part
            .get(..2)
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        let Some(byte) = byte else {
            return fault(format!("invalid hub URL '{remote}'"));
        };
        bytes.push(byte);
        bytes.extend_from_slice(&part.as_bytes()[2..]);
    }
    Ok(PathBuf::from(OsString::from_vec(bytes)))
}

/// The 64-bit FNV-1a of `text` as 16 hexadecimal digits.
pub fn fnv1a(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// One scope of a run: the city's store or a rig's.
struct Scope<'a> {
    env: &'a Env,
    city: &'a Path,
    hubs: &'a Path,
    /// Held by the one scope that is repacking.
    repack: &'a Mutex<()>,
    name: String,
    root: PathBuf,
}

impl Scope<'_> {
    fn say(&self, text: &str) {
        for line in redact(text).lines() {
            println!("{}: {line}", self.name);
        }
    }

    /// Run `command` in the scope's directory, with its own store.
    fn run(&self, command: &[&str], allowed: &[i32]) -> Result<Output, Fault> {
        self.run_in(&self.root, command, allowed)
    }

    /// Run `command` in `root`, with that directory's store, and say what it
    /// printed. A status that is neither 0 nor in `allowed` is a fault that
    /// names the command and holds the end of its output.
    fn run_in(&self, root: &Path, command: &[&str], allowed: &[i32]) -> Result<Output, Fault> {
        self.say(&format!("+ {}", command.join(" ")));
        let mut env = self.env.clone();
        env.insert("BEADS_DIR".into(), root.join(".beads").into());
        let args: Vec<OsString> = command[1..].iter().map(OsString::from).collect();
        match process::run(OsStr::new(command[0]), &args, root, &env, allowed) {
            Ok(output) => {
                self.say(&output.stdout);
                self.say(&output.stderr);
                Ok(output)
            }
            Err(error) => fault(format!(
                "`{}` exited {}: {}",
                command.join(" "),
                error.status,
                tail(&error.output)
            )),
        }
    }

    fn git(&self, repo: &Path, args: &[&str], allowed: &[i32]) -> Result<Output, Fault> {
        let repo = repo.to_string_lossy();
        self.run(&[&["git", "-C", &repo], args].concat(), allowed)
    }

    fn rows(&self, query: &str) -> Result<Value, Fault> {
        let listed = self.run(&["bd", "sql", "--json", query], &[])?;
        Ok(serde_json::from_str(&listed.stdout)?)
    }

    /// The first row's `column`, a string.
    fn value(&self, query: &str, column: &str) -> Result<Option<String>, Fault> {
        Ok(self.rows(query)?[0][column].as_str().map(str::to_string))
    }

    /// Commit what gc wrote to the store's configuration and left uncommitted.
    fn commit(&self) -> Result<(), Fault> {
        let command = ["bd", "dolt", "commit", "-m", "Commit gc's configuration"];
        match self.run(&command, &[]) {
            Err(error) if !error.cause.to_lowercase().contains("nothing to commit") => Err(error),
            _ => Ok(()),
        }
    }

    /// The scope's hub, and the remote to declare as its `sync.remote` once a
    /// push has reached it. A rig is pointed at the hub of its own name; the
    /// city keeps the one it declares, and is given one, named by its path as
    /// well, where it declares none and has no origin but that.
    fn hub(&self) -> Result<(PathBuf, Option<String>), Fault> {
        let got = self.run(&["bd", "config", "get", "sync.remote"], &[])?;
        // For an unset key bd says so in words, and exits 0.
        let declared = Some(got.stdout.trim())
            .filter(|remote| !remote.starts_with("sync.remote (not set"))
            .unwrap_or_default()
            .to_string();
        let origin = self
            .value("SELECT url FROM dolt_remotes WHERE name = 'origin'", "url")?
            .unwrap_or_default();
        let is_city = self.root == self.city;
        if is_city && !declared.is_empty() {
            if origin != declared {
                return fault(format!("origin '{origin}' is not sync.remote '{declared}'"));
            }
            return Ok((hub_path(&declared)?, None));
        }
        let name = if is_city {
            let path = self.root.to_string_lossy();
            format!("{}-city-{}", self.name, fnv1a(&path))
        } else {
            self.name.clone()
        };
        let hub = self.hubs.join(format!("{name}.git"));
        let own = format!("git+{}", file_uri(&hub));
        // Any origin of the city's but its own hub is someone's.
        if is_city && !origin.is_empty() && origin != own {
            return fault("sync.remote is unset");
        }
        if declared == own && origin == own {
            return Ok((hub, None));
        }
        self.set_up(&hub, &own, &origin)?;
        Ok((hub, Some(own)))
    }

    /// Make the hub and point the store at it. It is declared only after a
    /// push, so that a setup cut off anywhere is taken up by the next run.
    fn set_up(&self, hub: &Path, remote: &str, origin: &str) -> Result<(), Fault> {
        let path = hub.to_string_lossy();
        self.run(&["git", "init", "-q", "--bare", "-b", "main", &path], &[])?;
        // Dolt cannot push to a repository with no branch.
        let seeded = self.git(
            hub,
            &["show-ref", "--verify", "-q", "refs/heads/main"],
            &[1],
        )?;
        if seeded.status != 0 {
            let tree = self.git(hub, &["mktree"], &[])?.stdout;
            let commit = ["commit-tree", tree.trim(), "-m", "Start the planning hub"];
            let commit = self.git(hub, &[&IDENTITY[..], &commit].concat(), &[])?;
            self.git(
                hub,
                &["update-ref", "refs/heads/main", commit.stdout.trim()],
                &[],
            )?;
        }
        if origin != remote {
            if !origin.is_empty() {
                self.run(&["bd", "sql", "CALL DOLT_REMOTE('remove', 'origin')"], &[])?;
            }
            // A file URI holds no quote to escape.
            let add = format!("CALL DOLT_REMOTE('add', 'origin', '{remote}')");
            self.run(&["bd", "sql", &add], &[])?;
            self.commit()?;
        }
        Ok(())
    }

    /// Remove what has been unreachable for an hour or more, and make the hub
    /// one pack once a push has added another, which can hold the whole store
    /// again. What was replaced stays loose until its hour is past: a pack of
    /// its own would count as a second and have every run repack. A hub's large
    /// files are compressed already, so none is searched for deltas. One hub is
    /// repacked at a time, so that the volume needs room for one new pack and
    /// not one for each.
    fn keep_hub(&self, hub: &Path) -> Result<(), Fault> {
        self.git(hub, &["prune", "--expire=1.hour.ago"], &[])?;
        let repack = [
            "-c",
            "core.bigFileThreshold=1m",
            "-c",
            "gc.auto=1000",
            "-c",
            "gc.autoPackLimit=1",
            "-c",
            "gc.cruftPacks=false",
            "-c",
            "gc.autoDetach=false",
            "-c",
            "gc.pruneExpire=1.hour.ago",
            "gc",
            "--auto",
            "--quiet",
        ];
        // A scope that panicked left nothing here to distrust.
        let _one = self.repack.lock().unwrap_or_else(PoisonError::into_inner);
        self.git(hub, &repack, &[])?;
        Ok(())
    }

    fn record_path(&self) -> Result<PathBuf, Fault> {
        let args = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
        let found = self.git(&self.root, &args, &[])?;
        Ok(Path::new(found.stdout.trim()).join("weforge/bridge.json"))
    }

    /// The scope's record; one that is missing or unreadable holds nothing,
    /// which mirrors nothing.
    fn record(&self, path: &Path) -> Record {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Push `refs/dolt/data` to the forge, over `lease` when given. `Some` is a
    /// refusal: its reason, and the commit the forge says it holds.
    fn forge_push(&self, lease: Option<&str>) -> Result<Option<(String, String)>, Fault> {
        let forge = self
            .env
            .get(OsStr::new("WEFORGE_FORGE_CMD"))
            .filter(|forge| !forge.is_empty())
            .map_or("weforge-forge".into(), |forge| forge.to_string_lossy());
        let root = self.root.to_string_lossy();
        let mut command = vec![&*forge, "--repo", &root, "push-ref", DOLT_REF];
        if let Some(lease) = lease {
            command.extend(["--lease", lease]);
        }
        let pushed = self.run(&command, &[3])?;
        if pushed.status == 0 {
            return Ok(None);
        }
        let answer: Value = serde_json::from_str(pushed.stdout.trim())?;
        let Some(reason) = answer["refused"].as_str() else {
            return fault(format!("a refusal without a reason: {}", pushed.stdout));
        };
        let held = answer["held"].as_str().unwrap_or("unknown");
        Ok(Some((reason.to_string(), held.to_string())))
    }

    /// Push what the hub holds to the forge, where `last` is what it accepted
    /// before.
    fn publish(&self, hub: &Path, last: Option<&Published>) -> Result<Published, Fault> {
        let from = file_uri(hub);
        let refspec = format!("+{DOLT_REF}:{DOLT_REF}");
        self.git(&self.root, &["fetch", &from, &refspec], &[])?;
        let head = self.git(&self.root, &["rev-parse", "--verify", DOLT_REF], &[])?;
        let Some(dolt) = self.value(PUSHED_QUERY, "hash")? else {
            return fault("Dolt names no commit it pushed to the hub");
        };
        let now = Published {
            name: DOLT_REF.into(),
            commit: head.stdout.trim().to_string(),
            dolt,
        };
        let mut refusal = self.forge_push(None)?;
        let mut why = "";
        if refusal.as_ref().is_some_and(|r| r.0 == "target-moved") {
            match last {
                None => why = ", and no record says what the bridge last published",
                Some(last) => {
                    let held = self.rows(&history_query(&now.dolt, &last.dolt))?;
                    if held.as_array().is_some_and(|rows| !rows.is_empty()) {
                        refusal = self.forge_push(Some(&last.commit))?;
                    } else {
                        why = ", and the hub's new history lacks what the bridge last published";
                    }
                }
            }
        }
        let Some((reason, held)) = refusal else {
            return Ok(now);
        };
        let last = last.map_or("nothing".into(), |last| {
            format!("{} (Dolt {})", last.commit, last.dolt)
        });
        Err(Fault {
            cause: format!(
                "the forge refused the push as {reason}{why}.\nThe forge holds: {held}\n\
                 Last published: {last}\nThe hub's head: {} (Dolt {})\n\
                 weforge-method's docs/delivery.md says how to resolve it.",
                now.commit, now.dolt
            ),
            refused: true,
        })
    }

    /// Publish the scope, keep its hub, and record how that ended.
    fn sync(&self, push: bool) -> Result<(), Fault> {
        let path = self.record_path()?;
        let before = self.record(&path);
        let mut record = before.clone();
        let ready = self.commit().and_then(|()| self.hub());
        let ended = ready.and_then(|(hub, declare)| {
            let pushed = (|| {
                // Set before every push, so that no push repacks beside it.
                self.git(&hub, &["config", "receive.autoGc", "false"], &[])?;
                self.run(&["bd", "sql", PUSH], &[])?;
                if let Some(remote) = &declare {
                    self.run(&["bd", "config", "set", "sync.remote", remote], &[])?;
                }
                Ok(())
            })();
            // Also after a failed push, which is what leaves the most behind.
            let kept = self.keep_hub(&hub);
            pushed.and(kept)?;
            // Last, so that nothing slow stands between what the forge accepts
            // and the record of it.
            push.then(|| self.publish(&hub, record.published.as_ref()))
                .transpose()
        });
        match &ended {
            Ok(published) => {
                record.published = published.clone().or(record.published);
                (record.failures, record.mailed) = (0, false);
            }
            Err(error) => {
                record.failures += 1;
                if !record.mailed && (error.refused || record.failures >= MAIL_AFTER_RUNS) {
                    match self.mail(&error.cause, record.failures) {
                        Ok(()) => record.mailed = true,
                        Err(unsent) => self.say(&format!("cannot mail: {}", unsent.cause)),
                    }
                }
            }
        }
        if record != before {
            let partial = path.with_extension("partial");
            fs::create_dir_all(path.parent().expect("a file in a directory"))?;
            fs::write(&partial, serde_json::to_string(&record)?)?;
            fs::rename(&partial, &path)?;
        }
        ended.map(|_| ())
    }

    /// Tell the Mayor, through the city, since gc reads a mail sent with a
    /// rig's store as the rig's.
    fn mail(&self, cause: &str, runs: u64) -> Result<(), Fault> {
        let name = &self.name;
        let subject = format!("{name}: the bridge could not publish this scope");
        let body = redact(&format!(
            "Scope {name} failed, {runs} in a row, with:\n\n{cause}\n\n\
             Each run tries it again and publishes the other scopes; no more mail comes \
             until it has succeeded once."
        ));
        let city = self.city.to_string_lossy();
        let command = [
            "gc",
            "--city",
            &city,
            "mail",
            "send",
            "mayor",
            "--notify",
            "--from",
            ORDER_MAIL_SENDER,
            "-s",
            &subject,
            "-m",
            &body,
        ];
        self.run_in(self.city, &command, &[])?;
        Ok(())
    }

    /// Clear what Dolt's pushes leave in the scope's own directory. A failure
    /// here is said and does not fail the scope, whose publication has ended.
    fn tidy(&self) {
        match tidy::tidy_scope(&self.root) {
            Ok(0) => {}
            Ok(removed) => self.say(&format!("removed {removed} idle spool files")),
            Err(error) => self.say(&format!("tidy: {error}")),
        }
        for cache in tidy::remote_caches(&self.root) {
            if let Err(error) = self.git(&cache, &["prune", "--expire=1.day.ago"], &[]) {
                self.say(&format!("tidy: {}", error.cause));
            }
        }
    }

    /// The scope's whole run; the cause, where it failed.
    fn pass(&self, push: bool) -> Option<String> {
        let ended = self.sync(push);
        // A push leaves files behind whether or not it ended well.
        self.tidy();
        let cause = redact(&ended.err()?.cause);
        for line in cause.lines() {
            eprintln!("{}: {line}", self.name);
        }
        Some(cause)
    }
}

/// The city's scope, then each rig's.
fn scopes(env: &Env, city: &Path) -> Result<Vec<(String, PathBuf)>, Fault> {
    let listing = rigs::listing_or(city, || {
        let args: Vec<OsString> = ["--city".as_ref(), city.as_os_str()]
            .into_iter()
            .chain(["rig", "list", "--json"].map(OsStr::new))
            .map(OsStr::to_owned)
            .collect();
        let listed = process::run(OsStr::new("gc"), &args, city, env, &[])?;
        Ok::<Value, Fault>(serde_json::from_str(&listed.stdout)?)
    })?;
    let Some(listed) = listing["rigs"].as_array() else {
        return fault("no rigs in the listing");
    };
    let name = city.file_name().unwrap_or_default().to_string_lossy();
    let mut found = vec![(name.into_owned(), city.to_path_buf())];
    // The listing names the city among the rigs, marked `hq`.
    for rig in listed.iter().filter(|rig| rig["hq"] != true) {
        let (Some(name), Some(path)) = (rig["name"].as_str(), rig["path"].as_str()) else {
            return fault(format!("a rig without a name and a path: {rig}"));
        };
        let path = fs::canonicalize(path).unwrap_or_else(|_| path.into());
        found.push((name.to_string(), path));
    }
    Ok(found)
}

/// The one run's lock, beside the hubs, which the host's backup takes too.
/// `None` when another holds it; the kernel releases it when the holder ends.
fn run_lock(hubs: &Path) -> std::io::Result<Option<File>> {
    let path = hubs.with_file_name("bridge.lock");
    let file = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    // SAFETY: file owns a live descriptor; flock only changes its lock.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
        return Ok(Some(file));
    }
    match std::io::Error::last_os_error() {
        error if error.kind() == ErrorKind::WouldBlock => Ok(None),
        error => Err(error),
    }
}

/// Publish every scope; 0 once each has run.
pub fn run(city: Option<PathBuf>, hubs: &Path, env: &Env) -> i32 {
    // The bridge cannot run: say so, declare it skipped, and fail.
    let cannot_run = |why: String| {
        let why = redact(&why);
        eprintln!("bridge: {why}");
        if let Err(error) = outcome::declare(env, Outcome::Skipped, &why, &[]) {
            eprintln!("bridge: cannot declare that: {error}");
        }
        1
    };
    let city = city.or_else(|| {
        env.get(OsStr::new("GC_CITY"))
            .filter(|city| !city.is_empty())
            .map(PathBuf::from)
    });
    let Some(city) = city else {
        return cannot_run("--city or GC_CITY is required".into());
    };
    let city = fs::canonicalize(&city).unwrap_or(city);
    if city_ready(&city, env) == Readiness::NotYet {
        return skip_for_start("bridge", env);
    }
    let hubs = match env.get(OsStr::new("HOME")).zip(hubs.strip_prefix("~").ok()) {
        Some((home, rest)) => Path::new(home).join(rest),
        None => hubs.to_path_buf(),
    };
    // Resolved, so that a hub's URL is the same however its path was given.
    let locked = fs::create_dir_all(&hubs)
        .and_then(|()| fs::canonicalize(&hubs))
        .and_then(|hubs| Ok((run_lock(&hubs)?, hubs)));
    let (_lock, hubs) = match locked {
        Ok((Some(lock), hubs)) => (lock, hubs),
        Ok((None, _)) => {
            println!("bridge: another run holds the lock");
            return 0;
        }
        Err(error) => return cannot_run(format!("cannot lock the hubs: {error}")),
    };
    // The city's line alone says what is published.
    let set = settings::load_or_report(&city);
    let publish: HashSet<String> = set.autonomy.publish_stores.into_iter().collect();
    let found = match scopes(env, &city) {
        Ok(found) => found,
        Err(error) => return cannot_run(format!("cannot list scopes: {}", error.cause)),
    };
    let (env, city, hubs, publish) = (env, city.as_path(), hubs.as_path(), &publish);
    let repack = &Mutex::new(());
    let total = found.len();
    let named: HashSet<String> = found.iter().map(|(name, _)| name.clone()).collect();
    let failed: Vec<(String, String)> = thread::scope(|threads| {
        let running: Vec<_> = found
            .into_iter()
            .map(|(name, root)| {
                threads.spawn(move || {
                    let push = publish.contains(&name);
                    let scope = Scope {
                        env,
                        city,
                        hubs,
                        repack,
                        name,
                        root,
                    };
                    scope.pass(push).map(|cause| (scope.name, cause))
                })
            })
            .collect();
        running
            .into_iter()
            .filter_map(|scope| scope.join().expect("a scope's thread panicked"))
            .collect()
    });
    // The watcher tells when this mark grows old: it is touched only where the
    // city publishes something and every store of it was confirmed.
    let confirmed = !publish.is_empty()
        && publish.is_subset(&named)
        && failed.iter().all(|(name, _)| !publish.contains(name));
    if let Some(mark) = set.watch.published.as_ref().filter(|_| confirmed)
        && let Err(error) = fs::File::options()
            .append(true)
            .create(true)
            .open(&mark.mark)
            .and_then(|file| file.set_modified(SystemTime::now()))
    {
        eprintln!("bridge: cannot touch {}: {error}", mark.mark.display());
    }
    if failed.is_empty() {
        return 0;
    }
    let (outcome, reason) = if failed.len() == total {
        (Outcome::Skipped, "every scope failed".to_string())
    } else {
        let count = failed.len();
        (
            Outcome::Partial,
            format!("{count} of {total} scopes failed"),
        )
    };
    // Declared last, so that a run that is cut off declares nothing. Without
    // an outcome file, as when run by hand, a failed scope fails the run.
    match outcome::declare(env, outcome, &reason, &failed) {
        Ok(()) if outcome::file(env).is_some() => 0,
        Ok(()) => 1,
        Err(error) => {
            eprintln!("bridge: cannot declare the outcome: {error}");
            1
        }
    }
}

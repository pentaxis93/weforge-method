//! The trigger: after the watch, it starts one timed reading where one is due
//! (the spec's layer 3, Decision 20).
//!
//! A reading is due where the kept results hold no judged reading, where the
//! newest judged reading is seven days old, or where none of the judged readings
//! is of the deploy side the city is on now. A reading that ended at its load
//! check timed nothing and is kept as not judged, so it satisfies none of these,
//! and the next run tries again. None is due while a reading's lock is held by a
//! live process.
//!
//! The deploy side is `gc version`'s first line with the pack's pin and the
//! supervisor's proxied-native lane, which no file
//! the city writes holds. `gc version` loads the whole city config, so the order
//! does not ask it at every run: it keeps the side it last asked beside the watch
//! state, keyed to the `gc` binary on `PATH` (its resolved path, size and
//! modification time), the pack's pin in `packs.lock`, and the supervisor's
//! pid and start time. These are read without starting a process; a deploy or
//! supervisor restart causes a fresh ask, including after a lane change.
//!
//! The reading is started by name on `PATH`, as the pack starts its programs, in a
//! session of its own with its standard streams closed, so that the order's run
//! ends within its timeout and a timeout does not take the reading with it.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::benchmark::ledger;
use crate::benchmark::reading;
use crate::benchmark::result::{self, Reading};
use crate::clock::Utc;
use crate::state;
use serde::{Deserialize, Serialize};

type Env = HashMap<OsString, OsString>;

/// How old the newest judged reading is when another is started, in seconds.
const WEEK: i64 = 7 * 24 * 60 * 60;

/// Why a reading is started, or why it is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// No judged reading is kept.
    NoJudgedReading,
    /// None of the judged readings is of the side the city is on.
    NewSide,
    /// The newest judged reading is a week old.
    Week,
    /// The side the city is on has a judged reading, and it is not a week old.
    SideJudged,
    /// A reading is running.
    Running,
}

/// What the trigger decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Start(Cause),
    Leave(Cause),
}

impl fmt::Display for Decision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (verb, cause) = match self {
            Decision::Start(cause) => ("start", cause),
            Decision::Leave(cause) => ("leave", cause),
        };
        let why = match cause {
            Cause::NoJudgedReading => "no judged reading is kept",
            Cause::NewSide => "the deploy side has no judged reading",
            Cause::Week => "the newest judged reading is a week old",
            Cause::SideJudged => "the deploy side has a judged reading",
            Cause::Running => "a reading is running",
        };
        write!(f, "trigger: {verb} a reading: {why}")
    }
}

/// Decide, and start the reading where one is due. An error starts nothing: a
/// result that cannot be read, or a deploy side that cannot be asked, is told
/// and tried again at the next run.
pub fn run(city: &Path, env: &Env) -> Result<Decision, String> {
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    let decision = decide(city, env, now)?;
    if matches!(decision, Decision::Start(_)) {
        start(city, env)?;
    }
    Ok(decision)
}

/// The decision, from the kept results, the reading's lock and, where those do
/// not settle it, the deploy side. Where the `gc` binary or the pin has changed
/// since the side was last kept, this asks `gc version` and writes the answer to
/// `trigger.json`.
pub fn decide(city: &Path, env: &Env, now: Utc) -> Result<Decision, String> {
    if reading::running(city) {
        return Ok(Decision::Leave(Cause::Running));
    }
    let dir = result::directory(city);
    let kept = result::read_all(&dir)
        .map_err(|error| format!("the kept results cannot be read: {error}"))?;
    let judged: Vec<&Reading> = kept.iter().filter(|reading| reading.judged).collect();
    // `read_all` is oldest first by start.
    let Some(newest) = judged.last() else {
        return Ok(Decision::Start(Cause::NoJudgedReading));
    };
    let started = Utc::parse(&newest.started)
        .map_err(|error| format!("a kept result's start {}: {error}", newest.started))?;
    if now.since(started) >= WEEK {
        return Ok(Decision::Start(Cause::Week));
    }
    let side = deploy_side(city, env)?;
    if judged
        .iter()
        .any(|reading| reading.context.deploy_side == side)
    {
        Ok(Decision::Leave(Cause::SideJudged))
    } else {
        Ok(Decision::Start(Cause::NewSide))
    }
}

/// The signals that a deploy changes, read without a process: the `gc` binary
/// `PATH` resolves to, the pack's pin and the supervisor's identity.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Key {
    gc: String,
    size: u64,
    modified: u64,
    pack_pin: String,
    // Required fields invalidate a cache written before supervisor identity
    // became part of the key. Zero means no matching supervisor was seen.
    supervisor_pid: u32,
    supervisor_start: u64,
}

/// The side last asked, with the signals it was asked under.
#[derive(Serialize, Deserialize)]
struct Asked {
    key: Key,
    side: String,
}

fn cache_path(city: &Path) -> PathBuf {
    state::city_dir(city).join("benchmark").join("trigger.json")
}

/// The first `gc` on the `PATH` of `env`, resolved, with its size and
/// modification time. `None` where there is none, and the ask then fails as it
/// does for any missing program.
fn key(city: &Path, env: &Env) -> Option<Key> {
    let path = env.get(OsStr::new("PATH"))?;
    let found = std::env::split_paths(path)
        .map(|dir| dir.join("gc"))
        .find(|candidate| candidate.is_file())?;
    let resolved = found.canonicalize().ok()?;
    let meta = resolved.metadata().ok()?;
    let modified = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    let root = proc_root(env);
    let home = env
        .get(OsStr::new("GC_HOME"))
        .map(|home| home.to_string_lossy());
    let (supervisor_pid, supervisor_start) =
        ledger::supervisor_in(&root, home.as_deref()).unwrap_or((0, 0));
    Some(Key {
        gc: resolved.display().to_string(),
        size: meta.len(),
        modified,
        pack_pin: reading::pack_pin(city),
        supervisor_pid,
        supervisor_start,
    })
}

fn proc_root(env: &Env) -> PathBuf {
    env.get(OsStr::new("WEFORGE_BENCHMARK_PROC"))
        .map_or_else(|| PathBuf::from("/proc"), PathBuf::from)
}

/// The deploy side the city is on: reuse the last ask while the binary, pin and
/// supervisor identity are unchanged, otherwise ask and keep the new side.
/// A side that cannot be asked is an error and starts nothing. A cache that
/// cannot be read or kept costs one more ask, not a failure.
fn deploy_side(city: &Path, env: &Env) -> Result<String, String> {
    let key = key(city, env);
    let path = cache_path(city);
    if let Some(key) = &key
        && let Some(asked) = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Asked>(&bytes).ok())
        && asked.key == *key
    {
        return Ok(asked.side);
    }
    let root = proc_root(env);
    let side = reading::deploy_side(env, city, &root).map_err(|stop| match stop {
        crate::hand::Stop::Refused(message) | crate::hand::Stop::Failed(message) => {
            format!("the deploy side cannot be read: {message}")
        }
    })?;
    if let Some(key) = key {
        let asked = Asked {
            key,
            side: side.clone(),
        };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(&path, serde_json::to_vec(&asked).expect("asked serializes"));
    }
    Ok(side)
}

/// Start `weforge-benchmark reading --by order` in a session of its own and
/// return at once.
fn start(city: &Path, env: &Env) -> Result<(), String> {
    let mut command = Command::new("weforge-benchmark");
    command
        .args(["reading", "--by", "order", "--city"])
        .arg(city)
        .current_dir(city)
        .env_clear()
        .envs(env)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: `setsid` takes no argument and touches no memory, so it is safe
    // between fork and exec; it fails only where the child already leads a
    // group, which a fresh child does not.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    command
        .spawn()
        .map(drop)
        .map_err(|error| format!("cannot start the reading: {error}"))
}

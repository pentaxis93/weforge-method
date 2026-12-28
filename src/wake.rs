//! loop-in-city: tell the Mayor when work stops.
//!
//! Three orders watch the city, each with its own state in the pack's directory
//! for the city (`state::city_dir`), which no move of the pin changes: the
//! sweep of sessions and work every five minutes ([`sweep`]), the reader of
//! builds that ended ([`builds`]) and the doctor's checks ([`doctor`]).

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

mod builds;
mod doctor;
mod ledger;
mod lost;
mod prompt;
mod sweep;
mod turns;
mod wheel;

pub use lost::run as run_lost;
pub(crate) use lost::{age_words, as_listed, letters, mailboxes, successors, waits};
pub(crate) use prompt::{Kind, kind_of, pending};
pub use prompt::{Prompt, run as run_prompt};

use crate::ORDER_MAIL_SENDER;
pub(crate) use crate::city::City as Wake;
use crate::city::{Beads, CALL_BOUND, gc_line, text};
use crate::clock::Utc;
use crate::packet::config::sha256_hex;
use crate::standing;
use crate::state::{self, load, lock, save};
use crate::supervisor_api::{Readiness, city_ready, skip_for_start};

type Env = HashMap<OsString, OsString>;

/// The sweep's order gives it four minutes, which leaves this budget 30 seconds
/// for saving and exit.
const BUDGET: Duration = Duration::from_secs(210);
/// A read of a standing session's inbox, the watchdog's bound for the same read.
const INBOX_BOUND: Duration = Duration::from_secs(45);
/// A send and its nudge took 27.8 s on Babbie's store on 2026-11-12.
const MAIL_BOUND: Duration = Duration::from_secs(60);
const LOCK_WAIT: Duration = Duration::from_secs(30);
/// The names of the sessions the wake mails.
pub(crate) const MAYOR: &str = "mayor";
const LIAISON: &str = "liaison";

/// Which order is running.
pub enum Command {
    Closed,
    Sweep,
    Doctor,
}

/// The requested wake and the city it belongs to.
pub struct Args {
    pub command: Command,
    pub city: Option<PathBuf>,
    /// Only say, by the exit status, whether the order has work: the
    /// condition trigger's check.
    pub due: bool,
}

enum Fault {
    Refused(String),
    Failed(String),
}

impl From<String> for Fault {
    fn from(message: String) -> Self {
        Self::Failed(message)
    }
}

/// Run a wake: 0 handled or busy, 1 operational failure, 2 invalid arguments.
/// With `due`: 0 when the order has work, or when the check failed, so that a
/// failure shows in the order's run rather than silencing it; 1 when it has
/// none, or another wake holds the state.
pub fn run(args: Args, env: &Env) -> i32 {
    let due = args.due;
    let outcome = match due {
        true => check(args, env),
        false => wake(args, env).map(|()| true),
    };
    let (message, code) = match outcome {
        Ok(work) => return i32::from(!work),
        Err(Fault::Refused(message)) => (message, 2),
        Err(Fault::Failed(message)) => (message, 1),
    };
    eprintln!("wake: {message}");
    if due { 0 } else { code }
}

/// The finished-build reader's condition check, under its state lock.
fn check(args: Args, env: &Env) -> Result<bool, Fault> {
    let deadline = Instant::now() + builds::CHECK_BUDGET;
    let city = city_of(args.city, env)?;
    // While the city starts nothing is due, and the cursor stays where it is.
    if city_ready(&city, env) == Readiness::NotYet {
        return Ok(false);
    }
    // A run that holds the lock leaves what it leaves to the next check.
    let Some((path, _lock)) = take(&city, builds::FILE, builds::CHECK_LOCK_WAIT)? else {
        return Ok(false);
    };
    let wake = Wake {
        city: &city,
        env,
        deadline,
    };
    Ok(wake.builds_due(&path)?)
}

fn wake(args: Args, env: &Env) -> Result<(), Fault> {
    let (file, budget) = match args.command {
        Command::Closed => (builds::FILE, BUDGET),
        Command::Sweep => (sweep::FILE, BUDGET),
        Command::Doctor => (doctor::FILE, doctor::BUDGET),
    };
    let deadline = Instant::now() + budget;
    let city = city_of(args.city, env)?;
    if city_ready(&city, env) == Readiness::NotYet {
        return match skip_for_start("wake", env) {
            0 => Ok(()),
            _ => Err(Fault::Failed("cannot declare the skipped run".into())),
        };
    }
    let Some((path, _lock)) = take(&city, file, LOCK_WAIT)? else {
        println!("busy: another wake holds the state lock");
        return Ok(());
    };
    let wake = Wake {
        city: &city,
        env,
        deadline,
    };
    Ok(match args.command {
        Command::Closed => wake.builds(&path),
        Command::Sweep => wake.sweep(&path),
        Command::Doctor => wake.doctor(&path),
    }?)
}

/// An order's state file in the city, locked; none where another run holds it.
fn take(city: &Path, file: &str, wait: Duration) -> Result<Option<(PathBuf, File)>, String> {
    let dir = state::city_dir(city);
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let Some(lock) = lock(&dir.join(format!("{file}.lock")), wait)? else {
        return Ok(None);
    };
    state::adopt(city, file)
        .map_err(|error| format!("cannot take up the wake's earlier state: {error}"))?;
    Ok(Some((dir.join(file), lock)))
}

fn city_of(city: Option<PathBuf>, env: &Env) -> Result<PathBuf, Fault> {
    let city = city
        .filter(|path| !path.as_os_str().is_empty())
        .or_else(|| {
            env.get(OsStr::new("GC_CITY"))
                .filter(|city| !city.is_empty())
                .map(PathBuf::from)
        })
        .ok_or_else(|| Fault::Refused("set GC_CITY or pass --city".into()))?;
    // The same path is passed to gc after changing into the city directory.
    Ok(std::path::absolute(city).map_err(|error| format!("cannot resolve city path: {error}"))?)
}

/// The short digest of `identity` that a mail's key ends in.
fn digest(identity: &str) -> String {
    sha256_hex(identity.as_bytes())[..12].to_owned()
}

impl Wake<'_> {
    /// Mail `to`, notifying it, and return gc's reply.
    pub(crate) fn send(
        &self,
        to: &str,
        dedup: &str,
        subject: &str,
        body: &str,
    ) -> Result<Value, String> {
        self.post(to, dedup, subject, body, true)
    }

    /// Mail `to` once under `dedup`, with gc's nudge where `notify`.
    fn post(
        &self,
        to: &str,
        dedup: &str,
        subject: &str,
        body: &str,
        notify: bool,
    ) -> Result<Value, String> {
        let mut args = vec!["mail", "send", to];
        if notify {
            args.push("--notify");
        }
        args.extend([
            "--from",
            ORDER_MAIL_SENDER,
            "--dedup",
            dedup,
            "-s",
            subject,
            "-m",
            body,
            "--json",
        ]);
        let sent = self.mail_gc(&args)?;
        let sent: Value =
            serde_json::from_str(&sent).map_err(|_| "gc mail send did not return JSON")?;
        text(&sent, "id").ok_or("gc mail send returned no message ID")?;
        Ok(sent)
    }

    /// Nudge the Mayor for a sent mail that gc did not nudge for, unless the
    /// mail was a duplicate the Mayor has read.
    pub(crate) fn follow(&self, sent: &Value, label: &str) -> Result<(), String> {
        if sent["notified"] == true {
            return Ok(());
        }
        if sent["already_done"] == true && !self.unread(text(sent, "id").unwrap())? {
            return Ok(());
        }
        self.nudge(MAYOR, label)
    }

    pub(crate) fn nudge(&self, to: &str, label: &str) -> Result<(), String> {
        self.mail_gc(&["session", "nudge", to, &mail_nudge()])?;
        println!("nudged: {label}");
        Ok(())
    }

    /// Whether the Mayor's inbox, its unread mail, holds this message.
    fn unread(&self, id: &str) -> Result<bool, String> {
        let args = ["mail", "inbox", MAYOR, "--json"];
        let inbox: Value = serde_json::from_str(&self.gc_within(&args, INBOX_BOUND)?)
            .map_err(|_| "gc did not return JSON")?;
        let messages = &inbox["messages"];
        if inbox.get("messages").is_none() || !messages.is_array() && !messages.is_null() {
            return Err("gc mail inbox did not return messages".into());
        }
        Ok(messages
            .as_array()
            .into_iter()
            .flatten()
            .any(|message| text(message, "id") == Some(id)))
    }

    /// A gc call that sends mail or a nudge, under its own longer bound.
    fn mail_gc(&self, args: &[&str]) -> Result<String, String> {
        self.gc_within(args, MAIL_BOUND)
    }
}

/// The words of a nudge that follows a mail of the pack's.
fn mail_nudge() -> String {
    format!("You have mail from {ORDER_MAIL_SENDER}")
}

/// The seconds from the time at `name` to `now`, none where it is no time.
fn age_of(row: &Value, name: &str, now: Utc) -> Option<u64> {
    let at = Utc::parse(text(row, name)?).ok()?;
    Some(now.since(at).max(0) as u64)
}

/// A session row's `last_active`. Asleep rows have no live overlay and may carry
/// Go's zero time, which means no recorded activity and is older than any limit.
fn last_active(session: &Value) -> Option<Utc> {
    match text(session, "last_active")? {
        "0001-01-01T00:00:00Z" => Some(Utc(0)),
        at => Utc::parse(at).ok(),
    }
}

/// Whether an open mail bead is unread: reading it adds the label `read` and
/// leaves the bead open.
fn is_unread(row: &Value) -> bool {
    !row["labels"]
        .as_array()
        .is_some_and(|labels| labels.iter().any(|label| label == "read"))
}

/// The standing session a row is, by its alias or its template's last
/// dot-separated element, whatever its state.
pub(crate) fn standing_name(session: &Value) -> Option<&'static str> {
    let text = |field: &str| session.get(field).and_then(Value::as_str);
    standing::NAMES.into_iter().find(|name| {
        text("alias") == Some(name)
            || text("template").and_then(|template| template.rsplit('.').next()) == Some(name)
    })
}

/// Whether `bead` is assigned to `session`, by the session's ID, its session
/// name or its alias: a pool worker's work names its ID, a hand's its alias.
pub(crate) fn assigned_to(session: &Value, bead: &Value) -> bool {
    text(bead, "assignee").is_some_and(|assignee| {
        ["id", "session_name", "alias"]
            .into_iter()
            .any(|field| text(session, field) == Some(assignee))
    })
}

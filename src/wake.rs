//! loop-in-city: tell the Mayor when work stops.
//!
//! Three orders watch the city, each with its own state in the pack's directory
//! for the city (`state::city_dir`), which no move of the pin changes: the
//! sweep of sessions and work every five minutes ([`sweep`]), the reader of
//! builds that ended ([`builds`]) and the doctor's checks ([`doctor`]).

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde::de::DeserializeOwned;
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
pub use prompt::{Prompt, run as run_prompt};

use crate::ORDER_MAIL_SENDER;
use crate::capacity::pipeline::Stores;
use crate::clock::Utc;
use crate::process;
use crate::standing;
use crate::state;
use crate::supervisor_api::{Readiness, city_ready, skip_for_start};
use crate::workflow::{StoreRead, bd, rig_of};

type Env = HashMap<OsString, OsString>;

/// The sweep's order gives it four minutes, which leaves this budget 30 seconds
/// for saving and exit.
const BUDGET: Duration = Duration::from_secs(210);
const CALL_BOUND: Duration = Duration::from_secs(30);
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

/// The state kept at `path`, empty where none can be read.
fn load<S: DeserializeOwned + Default>(path: &Path) -> S {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Atomically replace the state at `path`, under the caller's lock.
fn save(path: &Path, state: &impl Serialize) -> Result<(), String> {
    let staged = path.with_extension("json.tmp");
    fs::write(
        &staged,
        serde_json::to_vec(state).expect("state serializes"),
    )
    .and_then(|()| fs::rename(&staged, path))
    .map_err(|error| format!("cannot save wake state: {error}"))
}

/// Keep the returned descriptor open for the entire read/mail/write operation.
pub(crate) fn lock(path: &Path, wait: Duration) -> Result<Option<File>, String> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|error| error.to_string())?;
    let deadline = Instant::now() + wait;
    loop {
        // SAFETY: file owns a live descriptor; flock only changes its lock.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(Some(file));
        }
        let error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::WouldBlock
            && error.kind() != std::io::ErrorKind::Interrupted
        {
            return Err(error.to_string());
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(50).min(left));
    }
}

/// The wake's reach to gc: its calls, and its mail and nudges. The patrol of
/// proposals and the benchmark's watch mail through the same path.
#[derive(Clone, Copy)]
pub(crate) struct Wake<'a> {
    pub(crate) city: &'a Path,
    pub(crate) env: &'a Env,
    pub(crate) deadline: Instant,
}

/// The open, in-progress and blocked beads of every scope, and apart from them
/// the deferred ones and those the store keeps as wisps, which count only as
/// work held and as blockers.
struct Beads {
    all: Vec<Value>,
    stores: Stores,
    /// Each scope's deferred beads, by its rig's name, none for the city's.
    deferred: Vec<(Option<String>, Vec<Value>)>,
    wisps: Vec<Value>,
}

impl Beads {
    /// Every scope's beads that are not closed, deferred ones among them.
    fn rows(&self) -> impl Iterator<Item = (Option<&str>, &Value)> {
        let deferred = self.deferred.iter();
        let deferred =
            deferred.flat_map(|(rig, beads)| beads.iter().map(|bead| (rig.as_deref(), bead)));
        self.stores.rows().chain(deferred)
    }
}

impl Wake<'_> {
    fn now(&self) -> Result<Utc, String> {
        Utc::now(self.env).map_err(|_| "cannot read the current UTC time".into())
    }

    fn rigs(&self) -> Result<Value, String> {
        let rigs = crate::rigs::listing_or(self.city, || self.json(&["rig", "list", "--json"]))?;
        match rigs["rigs"].is_array() {
            true => Ok(rigs),
            false => Err("gc rig list did not return rigs".into()),
        }
    }

    fn sessions(&self) -> Result<Vec<Value>, String> {
        self.json(&["session", "list", "--json"])?["sessions"]
            .as_array()
            .cloned()
            .ok_or_else(|| "gc session list did not return sessions".into())
    }

    fn list(&self, args: &[&str], what: &str) -> Result<Vec<Value>, String> {
        match self.json(args)? {
            Value::Array(rows) => Ok(rows),
            _ => Err(format!("gc bd list did not return {what}")),
        }
    }

    /// The open mail beads, of every recipient or of those `filter` names.
    fn messages(&self, filter: &[&str]) -> Result<Vec<Value>, String> {
        let mut args = vec![
            "bd", "list", "--json", "-n", "0", "--type", "message", "--status", "open",
        ];
        args.extend(filter);
        self.list(&args, "mail beads")
    }

    /// The records of the city's open sessions, as the store lists their beads.
    fn session_records(&self) -> Result<Vec<Value>, String> {
        self.list(
            &[
                "bd",
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--type",
                "session",
                "--status",
                "open",
            ],
            "session records",
        )
    }

    fn open_beads(&self, rigs: &Value) -> Result<Beads, String> {
        let listing = rigs["rigs"]
            .as_array()
            .ok_or("gc rig list did not return rigs")?;
        let mut beads = Beads {
            all: Vec::new(),
            stores: Stores {
                city: vec![],
                rigs: vec![],
            },
            deferred: Vec::new(),
            wisps: Vec::new(),
        };
        // The city's store is scanned once. The hq row in rig list names that
        // same store; each other rig is selected explicitly.
        for scope in
            std::iter::once(None).chain(listing.iter().filter(|r| r["hq"] != true).map(Some))
        {
            let name = scope
                .map(|rig| text(rig, "name").ok_or("rig has no name"))
                .transpose()?;
            let mut args = bd(name);
            args.extend([
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--exclude-type",
                "session,message",
                "--status",
                "open,in_progress,blocked,deferred",
            ]);
            let (held, rows): (Vec<_>, Vec<_>) = self
                .list(&args, "beads")?
                .into_iter()
                .partition(|bead| bead["ephemeral"] == true || bead["no_history"] == true);
            beads
                .wisps
                .extend(held.into_iter().filter(|bead| bead["status"] != "deferred"));
            let (deferred, rows): (Vec<_>, Vec<_>) = rows
                .into_iter()
                .partition(|bead| bead["status"] == "deferred");
            beads.deferred.push((name.map(str::to_owned), deferred));
            beads.all.extend(rows.iter().cloned());
            match name {
                Some(name) => beads.stores.rigs.push((name.to_owned(), rows)),
                None => beads.stores.city = rows,
            }
        }
        Ok(beads)
    }

    pub(crate) fn sweep_key(&self, case: &str, identity: &str) -> Result<String, String> {
        Ok(format!("weforge.wake.{case}.{}", self.digest(identity)?))
    }

    fn digest(&self, identity: &str) -> Result<String, String> {
        let digest = self.call("sha256sum", &[], Some(identity.as_bytes()), CALL_BOUND)?;
        let digest = digest.split_whitespace().next().unwrap_or("");
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("sha256sum did not return a SHA-256 digest".into());
        }
        Ok(digest[..12].to_owned())
    }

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

    /// Run a child within both its own bound and the remaining order budget.
    pub(crate) fn call(
        &self,
        program: &str,
        args: &[OsString],
        input: Option<&[u8]>,
        bound: Duration,
    ) -> Result<String, String> {
        Ok(self.output(program, args, input, &[], bound)?.stdout)
    }

    /// [`Self::call`], with the child's status and both its streams, where an
    /// exit with a status among `allowed` is no failure.
    pub(crate) fn output(
        &self,
        program: &str,
        args: &[OsString],
        input: Option<&[u8]>,
        allowed: &[i32],
        bound: Duration,
    ) -> Result<process::Output, String> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("the wake's time ran out".into());
        }
        process::run_bounded(
            OsStr::new(program),
            args,
            self.city,
            self.env,
            allowed,
            input,
            bound.min(left),
        )
        .map_err(|error| {
            // A reason is one line: gc's error, and not the warnings before it.
            match (program == "gc" && error.status > 0)
                .then(|| gc_line(&error.output))
                .flatten()
            {
                Some(line) => format!("gc exited {}: {line}", error.status),
                None => error.to_string(),
            }
        })
    }

    pub(crate) fn gc(&self, args: &[&str]) -> Result<String, String> {
        self.gc_within(args, CALL_BOUND)
    }

    /// A gc call that sends mail or a nudge, under its own longer bound.
    fn mail_gc(&self, args: &[&str]) -> Result<String, String> {
        self.gc_within(args, MAIL_BOUND)
    }

    fn gc_within(&self, args: &[&str], bound: Duration) -> Result<String, String> {
        let mut full = vec!["--city".into(), self.city.as_os_str().to_owned()];
        full.extend(args.iter().map(OsString::from));
        self.call("gc", &full, None, bound)
    }
}

impl StoreRead for Wake<'_> {
    fn json(&self, args: &[&str]) -> Result<Value, String> {
        // A store read goes to `bd` itself where the city's files name the
        // store; the rest, and any store they do not name, go through gc.
        let left = self.deadline.saturating_duration_since(Instant::now());
        if let Some(answer) =
            crate::rigs::bd_direct(self.city, self.env, args, CALL_BOUND.min(left))
        {
            return answer;
        }
        serde_json::from_str(&self.gc(args)?).map_err(|_| "gc did not return JSON".into())
    }

    fn show(&self, id: &str, rigs: &Value) -> Result<Value, String> {
        let mut args = bd(rig_of(id, rigs)?.0);
        args.extend(["show", id, "--json"]);
        let value = match self.json(&args)? {
            Value::Array(mut beads) if beads.len() == 1 => beads.remove(0),
            value @ Value::Object(_) => value,
            _ => return Err("gc bd show did not return one bead".into()),
        };
        if value["id"].as_str() != Some(id) {
            return Err("gc bd show returned a different bead".into());
        }
        Ok(value)
    }
}

/// The words of a nudge that follows a mail of the pack's.
fn mail_nudge() -> String {
    format!("You have mail from {ORDER_MAIL_SENDER}")
}

/// gc's own last line in `text`: gc writes its warnings before its error.
fn gc_line(text: &str) -> Option<&str> {
    text.lines()
        .map(str::trim)
        .rfind(|line| line.starts_with("gc ") || line.starts_with("gc:"))
}

fn text<'a>(value: &'a Value, name: &str) -> Option<&'a str> {
    value
        .get(name)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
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
fn standing_name(session: &Value) -> Option<&'static str> {
    let text = |field: &str| session.get(field).and_then(Value::as_str);
    standing::NAMES.into_iter().find(|name| {
        text("alias") == Some(name)
            || text("template").and_then(|template| template.rsplit('.').next()) == Some(name)
    })
}

/// Whether `bead` is assigned to `session`, by the session's ID, its session
/// name or its alias: a pool worker's work names its ID, a hand's its alias.
fn assigned_to(session: &Value, bead: &Value) -> bool {
    text(bead, "assignee").is_some_and(|assignee| {
        ["id", "session_name", "alias"]
            .into_iter()
            .any(|field| text(session, field) == Some(assignee))
    })
}

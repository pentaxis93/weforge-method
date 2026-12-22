//! loop-in-city: tell the Mayor when work stops, keeping a cursor per order.
//!
//! The state lives in the pack's own directory for the city, which no move of
//! the pin changes (`state::city_dir`).
//!
//! An order's first run starts at the event head. Later runs hold its state
//! lock while reading events and mailing, and save only through the last
//! successfully handled event. The dedup key survives a crash between a send and a save.
//!
//! A mail is handled once a nudge follows it. gc's `--notify` nudges only after
//! the mail is written, and a duplicate under `--dedup` is suppressed with no
//! nudge, so a send cut short leaves a mail that its retry cannot nudge. The
//! wake reads whether gc nudged and, where it did not, nudges apart from the
//! mail unless the Mayor has read it. The sweep sends its cases' mail without
//! `--notify` and nudges each recipient once after it (`Wake::send_due`).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::ops::ControlFlow;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

mod lost;
mod prompt;
mod wheel;

pub use lost::run as run_lost;
pub use prompt::{Prompt, run as run_prompt};

use crate::ORDER_MAIL_SENDER;
use crate::capacity::pipeline::{self, Owner, Reason, Stage, Stores};
use crate::capacity::{burn, card, readings, table};
use crate::channel::carrier;
use crate::charge::{self, Works, is_hand_alias};
use crate::clock::Utc;
use crate::close::HAND_PREFIX;
use crate::events;
use crate::outcome::{self, Outcome};
use crate::policy;
use crate::process::{self, Ended};
use crate::standing::{self, GRACE};
use crate::state;
use crate::supervisor_api::{Api, Readiness, city_ready, skip_for_start};
use crate::wait;
use crate::workflow::{self, StoreRead, bd, rig_of};
use crate::workspace::{self, Fill};

type Env = HashMap<OsString, OsString>;

// Part 1's order gives the sweep four minutes, which is what lets this budget
// stand at 210 seconds and leaves 30 for saving and exit. A run that may have to tell the Mayor that a case is
// unwatched reserves `MAIL_BOUND` of the budget for the tell from the cases
// after the core, so the whole run, tell and save included, stays inside it.
const BUDGET: Duration = Duration::from_secs(210);
const CALL_BOUND: Duration = Duration::from_secs(30);
/// A read of a standing session's inbox, the watchdog's bound for the same read.
const INBOX_BOUND: Duration = Duration::from_secs(45);
// A send and its nudge took 27.8 s on Babbie's store on 2026-11-12, and a
// nudge alone 14 to 18 s.
const MAIL_BOUND: Duration = Duration::from_secs(60);
/// The time a send and its nudge are given before another is begun in the
/// same case: what the measure above took, with a little to spare.
const SEND_ROOM: Duration = Duration::from_secs(30);
/// The time the sweep keeps for the nudges that follow its mails, past the
/// last mail it begins after a case's first: a nudge alone took 12 to 18 s on
/// Babbie at a load of 17 on 2026-11-28.
const NUDGE_ROOM: Duration = Duration::from_secs(30);
const LOCK_WAIT: Duration = Duration::from_secs(30);
/// The longest a run or a check reads the events after its cursor. gc's
/// stream replayed about nine hundred events a second on Babbie's city on
/// 2026-11-22, and began a gap of sixty thousand in four seconds.
const READ_BOUND: Duration = Duration::from_secs(20);
// A condition check has its order's check_timeout, thirty seconds: a gc call,
// a short wait for a run's lock, and the time to save.
const CHECK_BUDGET: Duration = Duration::from_secs(25);
const CHECK_LOCK_WAIT: Duration = Duration::from_secs(5);
/// gc's words for a nudge whose keys reached the pane of a session that was
/// never then seen to turn busy, which is what a stuck session does.
const UNCONFIRMED: &str = "delivered to tmux but not confirmed";
/// The least seconds between two mails of a case repeated every six hours.
const SIX_HOURS: u64 = 6 * 60 * 60;
/// How long a turn is owed before the sweep restarts the Mayor.
const RESTART_AFTER: u64 = 15 * 60;
/// How long after the controller started the boot's report waits, so that the
/// sessions the start brings have come up before they are counted as gone.
const BOOT_WAIT: u64 = 5 * 60;
/// The checks of `gc doctor` the boot's report reads: the store, the sessions
/// and the orders.
const BOOT_CHECKS: [&str; 3] = ["beads-store", "agent-sessions", "order-firing-current"];
/// The doctor order's run: a minute for `gc doctor` and the mail for what it
/// found, inside the order's three minutes with room to save and exit.
const DOCTOR_BUDGET: Duration = Duration::from_secs(150);
/// A run of `gc doctor` over several checks took 36 seconds on Babbie's city on
/// 2026-11-19, each check alone from 9 to 31.
const DOCTOR_BOUND: Duration = Duration::from_secs(60);
/// The checks of `gc doctor` that bear on the watch, which the doctor order
/// runs every 30 minutes. `order-outcome-healthy` is left to the watchdog's
/// orders condition, which reads the same events from the log's tail and
/// mails once for each streak of failures: run here too, one failing order
/// would be mailed twice, under two keys, for a check that reads the whole log.
const DOCTOR_CHECKS: [&str; 11] = [
    "controller",
    "supervisor-http-api",
    "agent-sessions",
    "zombie-sessions",
    "orphan-sessions",
    "startup-health-episodes",
    "order-firing-current",
    "beads-store",
    "events-log-size",
    "route-recovery-quarantine",
    "nudge-unconfirmed",
];
/// The doctor order's own check beside `gc doctor`'s: the finished-build wake's
/// cursor stands. The wake's condition check moves the cursor at every tick of
/// the controller, so a cursor that has not moved for this long, with events
/// after it, means the wake is not running.
const CURSOR_CHECK: &str = "wake-closed-cursor";
const CURSOR_STANDS_AFTER: u64 = 15 * 60;
/// The doctor order's second check of its own: the scratch share fills. It is
/// told at this share in use, in percent, so that its owners can trim it
/// before the host's own health check or a write fails.
const SCRATCH_CHECK: &str = "scratch-share";
const SCRATCH_TELL_AT: u64 = 70;
/// The names of the sessions the wake mails.
const MAYOR: &str = "mayor";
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

#[derive(Clone, Default, Deserialize, Serialize)]
struct State {
    last_seq: Option<u64>,
    /// When the event at `last_seq` was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_at: Option<String>,
    /// After the events log restarted below the cursor, the time of the last
    /// event handled before: an event recorded no later is not read again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    since: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    last_mail: HashMap<String, String>,
    /// The mail of `last_mail` a nudge followed; one missing folds no failure.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    nudged_mail: HashMap<String, String>,
    /// The failure each build's last mail reported, by root: the root's
    /// `closed_at`, or `open` for a failure beneath a root still open.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    failed: HashMap<String, String>,
    /// The charge's record of each hand's bead as the sweep last read it, by
    /// the bead's ID, with the count of comments it was read at. A state of
    /// the shape before a condition had one key is read for `owed` and the
    /// cursors alone: its episodes and the rest are dropped.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    charges: HashMap<String, Recorded>,
    /// Meters reading behind, by meter: when the reading began in its room, for
    /// the quiet limit.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    room: HashMap<String, Behind>,
    /// When a mail of a 6-hour case was last sent, by dedup key.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    last_sent: HashMap<String, String>,
    /// The IDs of the unread mail a nudge covered, by standing session's alias.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    owed: HashMap<String, Vec<String>>,
    /// Each standing session's activity apart from nudges, by its alias, which
    /// the watchdog reads too.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    activity: HashMap<String, standing::Activity>,
    /// The IDs of the mail the Mayor was restarted for, so that one mail costs
    /// the Mayor one restart; a mail no longer owed is forgotten.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    restarted: Vec<String>,
    /// How many runs in a row each case of the sweep was skipped; a case that
    /// completes is removed.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    skips: HashMap<String, u32>,
    /// When a run last completed its core cases, which the watchdog reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_complete: Option<String>,
    /// Where the pool's case stopped reading the event log's tail. A run that
    /// does not complete the case does not move it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    events: Option<events::Cursor>,
    /// The newest controller start the pool's case has read, as the event
    /// recorded it, for the boot's report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    started: Option<String>,
    /// The controller start the boot's report was last made for, as the
    /// event recorded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reported_start: Option<String>,
    /// The credit conditions the Mayor has been told, by the meter's ID and
    /// the condition: the gate latched on a 402, a spike in the spend, and a
    /// drift in the models. An entry is `true` once the condition's mail is
    /// sent, and `false` once a reading shows the condition cleared; a reading
    /// that is old or failed leaves it as it was.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    credit_told: BTreeMap<String, bool>,
    /// How many times each credit condition in `credit_told` has been told and
    /// then cleared, by the same key. A mail's identity carries it after the
    /// first, so that a condition that turns on again while the mail of its
    /// earlier turning on is still open is mailed under a key of its own.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    credit_turns: BTreeMap<String, u32>,
    /// The steps upstream reported stalled and the workers it reported
    /// stranded, by the event's subject, which each run after the one that
    /// read the event reports for as long as upstream has not cleared them:
    /// the step's bead in progress, the worker listed open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    stalled: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    stranded: Vec<String>,
    /// The held steps and workers, by the same subjects, that the last run
    /// found unattended: no running worker holds the work, and its claim's
    /// lease has run out. One the next run finds so again is told; a worker
    /// that a drain restarts, or that passes between its steps, is found so
    /// at one run at most.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    unattended_steps: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    unattended_workers: Vec<String>,
    /// The aliases of the sessions the sessions' case told of in this run, so
    /// that the hands' case, which runs after it, passes them by. It is no
    /// state across runs.
    #[serde(skip)]
    reported: HashSet<String>,
    /// The IDs of the sessions the prompts' case read waiting on a prompt in
    /// this run; `None` where it was skipped at any point, which the owed
    /// case's restart reads as no list. It is no state across runs.
    #[serde(skip)]
    waiting: Option<HashSet<String>>,
    /// The aliases of the hands that hold a bead and have no session, as the
    /// hands' case read them in this run; `None` where it was skipped, which
    /// the boot's case reads as no answer. It is no state across runs.
    #[serde(skip)]
    unsessioned: Option<Vec<String>>,
    /// The sessions the sessions' case found in quarantine or failing to
    /// start in this run, by alias and in words; `None` where it was skipped.
    /// It is no state across runs.
    #[serde(skip)]
    not_coming_back: Option<Vec<(String, &'static str)>>,
    /// The sessions told of in this run, by the sessions' case as not coming
    /// back and by the hands' as gone, not started or quiet, each by the ID or
    /// the alias its case has, so that the case of mail left passes them by. It
    /// outlasts a case that then fails, as its mail does, and is no state
    /// across runs.
    #[serde(skip)]
    told_here: HashSet<String>,
    /// The comments the case of mail left read in this run, which outlast its
    /// failure, so that a read that succeeded is not made again because a
    /// later one failed. It is no state across runs.
    #[serde(skip)]
    charges_read: HashMap<String, Recorded>,
    /// Every address each open session can receive mail at, from the records
    /// the sessions' case read in this run; `None` where it read none, which
    /// the mail's cases read as no answer. It is no state across runs.
    #[serde(skip)]
    mailboxes: Option<lost::Mailboxes>,
    /// The recipients the sweep mailed, or may have mailed, whose nudge after
    /// that mail has not been made, with the cases whose mail it was. A later
    /// run makes it, mail or none: the mail stays open, so no later run sends
    /// it again to nudge for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    unnudged: Vec<Unnudged>,
}

/// A nudge the sweep owes a recipient for its mail.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Unnudged {
    to: String,
    cases: Vec<String>,
}

impl Unnudged {
    /// Whether the nudge is owed for the mail of the cases of what is lost
    /// alone, so that it waits for their round.
    fn is_late(&self) -> bool {
        !self.cases.is_empty() && self.cases.iter().all(|case| LATE.contains(&case.as_str()))
    }
}

impl State {
    /// Owe `to` a nudge for `case`'s mail.
    fn owe_nudge(&mut self, to: &str, case: &str) {
        match self.unnudged.iter_mut().find(|owed| owed.to == to) {
            Some(owed) if owed.cases.iter().any(|held| held == case) => {}
            Some(owed) => owed.cases.push(case.to_owned()),
            None => self.unnudged.push(Unnudged {
                to: to.to_owned(),
                cases: vec![case.to_owned()],
            }),
        }
    }

    /// Whether to pass an event by: one at or before the cursor, or, after the
    /// log restarted, one recorded no later than the last event handled
    /// before, which the cursor then moves past.
    fn skip(&mut self, seq: u64, event: &Value) -> bool {
        if Some(seq) <= self.last_seq {
            return true;
        }
        let before = match (&self.since, text(event, "ts").and_then(instant)) {
            (Some(since), Some(at)) => instant(since).is_some_and(|since| at <= since),
            _ => false,
        };
        if before {
            self.handled(seq, event);
        }
        before
    }

    /// Move the cursor to a handled event.
    fn handled(&mut self, seq: u64, event: &Value) {
        self.last_seq = Some(seq);
        if let Some(at) = text(event, "ts") {
            self.last_at = Some(at.to_owned());
        }
    }
}

/// An event's time, as seconds and nanoseconds, for ordering.
fn instant(text: &str) -> Option<(u64, u32)> {
    let seconds = Utc::parse(text).ok()?.0;
    let fraction = text
        .split_once('.')
        .map(|(_, rest)| rest.trim_end_matches('Z'))
        .unwrap_or("");
    let digits = format!("{fraction:0<9}");
    Some((seconds, digits.get(..9)?.parse().ok()?))
}

/// What the sweep read of a hand's bead's comments: how many there were, and
/// the record each alias they name holds, whoever the bead is assigned to. The
/// record for the bead's assignee is chosen from them each run, so an
/// assignment that changes between two runs never takes another alias's
/// record. The comments are read again only when their count changes.
#[derive(Clone, Deserialize, Serialize)]
struct Recorded {
    comments: u64,
    /// Each alias a record is for, with `Works: alone` and the record's time
    /// in seconds, or none where the record cannot be read.
    #[serde(default)]
    records: Vec<(String, Option<(bool, u64)>)>,
}

impl Recorded {
    /// The record for `alias`, if the bead's comments held a readable one.
    fn record_for(&self, alias: &str) -> Option<(bool, u64)> {
        self.records
            .iter()
            .find(|(held, _)| held == alias)
            .and_then(|(_, record)| *record)
    }
}

#[derive(Clone, Deserialize, Serialize)]
struct Behind {
    start: String,
    /// The room it began in, as its case names it; a reading of the shape
    /// before rooms had one begins again.
    #[serde(default)]
    room: String,
}

/// What a meter that reads behind is told: the work that can use the room.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Room {
    /// A line is queued or idle, or an accepted fix batch waits: the Mayor's.
    Ready,
    /// Work exists and every line is held or parked: the Mayor's.
    Held,
    /// No line is queued, idle, held or parked: the liaison's.
    None,
    /// Room for design where a change is briefed, in its
    /// brainstorm, or in its plan with the plan not merged: the Mayor's call.
    /// Told by the case `room-design`, as is `DesignNone`.
    DesignWaiting,
    /// Room for design where no change waits for design: a new
    /// change is the operator's, so the liaison's.
    DesignNone,
}

impl Room {
    /// The case of the sweep that tells it, and the key's.
    fn case(self) -> &'static str {
        match self {
            Self::Ready => "room-ready",
            Self::Held => "room-held",
            Self::None => "room-none",
            Self::DesignWaiting | Self::DesignNone => "room-design",
        }
    }
}

/// The hand a mail tells of: its alias, the change it works on and the rig
/// that holds its bead.
struct Who<'a> {
    alias: &'a str,
    slug: &'a str,
    rig: &'a str,
}

#[derive(Clone, Copy)]
enum HandCase {
    NotStarted,
    Quiet,
    Gone,
    Uncharged,
}

impl HandCase {
    fn key(self) -> &'static str {
        match self {
            Self::NotStarted => "hand-not-started",
            Self::Quiet => "hand-quiet",
            Self::Gone => "hand-gone",
            Self::Uncharged => "hand-uncharged",
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::NotStarted => "has not started",
            Self::Quiet => "is quiet",
            Self::Gone => "is gone",
            Self::Uncharged => "has no charge's record the sweep can read",
        }
    }
}

/// A session that does not come back, by what Gas City records of it.
#[derive(Clone, Copy)]
enum SessionCase {
    Quarantined,
    Held,
    ProviderError,
    FailingToStart,
}

impl SessionCase {
    fn key(self) -> &'static str {
        match self {
            Self::Quarantined => "session-quarantined",
            Self::Held => "session-held",
            Self::ProviderError => "session-provider-error",
            Self::FailingToStart => "session-failing",
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::Quarantined => "is in quarantine after repeated deaths",
            Self::Held => "is held for a rate limit",
            Self::ProviderError => "is stopped on a provider's error that will not pass",
            Self::FailingToStart => "keeps failing to start",
        }
    }
}

/// The kinds of event the pool's case reads from the log's tail.
const STEP_STALLED: &str = "execution.step_stalled";
const SESSION_STRANDED: &str = "session.stranded";
const CONTROLLER_STARTED: &str = "controller.started";

/// A start that has failed this many times in a row is a start that keeps
/// failing.
const FAILING_START: u64 = 2;

/// What one run of the sweep reads once, for every case. A read that failed
/// keeps its reason, so that a case is skipped only for an input it needs.
struct Sweep {
    now: Utc,
    quiet: u64,
    rigs: Result<Value, String>,
    sessions: Result<Vec<Value>, String>,
    beads: Result<Beads, String>,
    /// The open mail of every recipient in the city.
    mail: Result<Vec<Value>, String>,
    /// The dedup keys of the mail open to the Mayor.
    open: Result<HashSet<String>, String>,
    /// The dedup keys of the mail open to the liaison.
    liaison_open: Result<HashSet<String>, String>,
    /// Each standing session's unread mail, in the shape of `gc mail inbox
    /// <name> --json`, from the same read as its open mail.
    unread: HashMap<&'static str, Result<Value, String>>,
    /// The case that is running, which the mail it finds is filed under.
    case: Cell<&'static str>,
    /// The mail the cases found to send, in the order they found it.
    due: RefCell<Vec<Due>>,
}

/// A mail a case of the sweep found to send. The cases only judge, and the
/// run sends what they found once every case has run
/// ([`Wake::send_due`]), so that no case's sends spend another's time.
struct Due {
    /// The case that found it, whose skip a mail that cannot go out is.
    case: &'static str,
    to: &'static str,
    key: String,
    every: Option<u64>,
    subject: String,
    body: String,
    label: String,
    /// What to record once the mail is sent or found already there.
    told: Option<Told>,
}

/// What a mail's send records once it is sent or found already there.
enum Told {
    /// The controller start a boot report is for.
    Start(String),
    /// A credit condition, by `credit_told`'s key.
    Credit(String),
}

impl Told {
    fn record(self, state: &mut State) {
        match self {
            Self::Start(start) => state.reported_start = Some(start),
            Self::Credit(key) => {
                state.credit_told.insert(key, true);
            }
        }
    }
}

/// The open, in-progress and blocked beads of every scope, and apart from
/// them the deferred ones, which only the case of the waits reads.
struct Beads {
    all: Vec<Value>,
    stores: Stores,
    /// Each scope's deferred beads, by its rig's name, none for the city's.
    deferred: Vec<(Option<String>, Vec<Value>)>,
    /// The open, in-progress and blocked beads of every scope that the store
    /// keeps as wisps, which only the case of mail left counts as work held,
    /// and the case of the waits as blockers.
    wisps: Vec<Value>,
}

/// A shared read a case needs, or the skip's reason where it failed.
fn need<'a, T>(read: &'a Result<T, String>, what: &str) -> Result<&'a T, String> {
    read.as_ref()
        .map_err(|reason| format!("{what} could not be read: {reason}"))
}

impl Sweep {
    fn rigs(&self) -> Result<&Value, String> {
        need(&self.rigs, "the rig list")
    }

    fn sessions(&self) -> Result<&[Value], String> {
        need(&self.sessions, "the session list").map(Vec::as_slice)
    }

    fn beads(&self) -> Result<&Beads, String> {
        need(&self.beads, "the open beads")
    }

    fn mail(&self) -> Result<&[Value], String> {
        need(&self.mail, "the open mail").map(Vec::as_slice)
    }

    /// The run for a case that mails: its time, the mail open to the Mayor,
    /// and the list its mail joins.
    fn run(&self) -> Result<Run<'_>, String> {
        self.run_for(MAYOR)
    }

    fn run_for(&self, to: &str) -> Result<Run<'_>, String> {
        let open = if to == LIAISON {
            need(&self.liaison_open, "the open mail to the liaison")?
        } else {
            need(&self.open, "the open mail")?
        };
        Ok(Run {
            now: self.now,
            open,
            due: Some((self.case.get(), &self.due)),
            gc_nudges: false,
        })
    }
}

/// What a case that mails needs of the sweep's reads.
struct Run<'a> {
    now: Utc,
    /// The dedup keys of the mail open to the recipient.
    open: &'a HashSet<String>,
    /// Where a sweep's case files the mail it finds, under its name; `None`
    /// where a mail is sent as it is found.
    due: Option<(&'static str, &'a RefCell<Vec<Due>>)>,
    /// Whether a mail sent as it is found goes with gc's nudge. The sweep's
    /// goes without it and the sweep nudges, so that it can record when.
    gc_nudges: bool,
}

/// A case of the sweep: given the shared reads, the state and a `Wake` whose
/// deadline is the case's own, it files the mail it finds and says whether it
/// filed any, or why it was skipped. A case that returns a reason leaves its
/// state as it was.
type Case = fn(&Wake<'_>, &Sweep, &mut State, &Path) -> Result<bool, String>;

/// The cases in order of urgency, so that a run short of time skips the least
/// urgent, each with the seconds its judging may take; their mail is sent
/// after every case, in the time the run has left. Their names are the
/// outcome's scopes and the keys of the wake's `skips`.
const CASES: [(&str, u64, Case); 17] = [
    ("prompts", 20, |wake, sweep, state, path| {
        wake.prompts(sweep, state, path)
    }),
    ("owed", 60, |wake, sweep, state, path| {
        wake.owed(sweep, state, path)
    }),
    ("sessions", 30, |wake, sweep, state, path| {
        wake.sessions(sweep, state, path)
    }),
    ("hands", 45, |wake, sweep, state, path| {
        wake.hands(sweep, state, path)
    }),
    (wheel::CASE, 75, wheel::sweep),
    ("pool", 20, |wake, sweep, state, path| {
        wake.pool(sweep, state, path)
    }),
    ("parks", 30, |wake, sweep, state, path| {
        wake.parks(sweep, state, path)
    }),
    ("checks", 20, |wake, sweep, state, path| {
        wake.checks(sweep, state, path)
    }),
    ("dated", 60, |wake, sweep, state, path| {
        wake.dated(sweep, state, path)
    }),
    ("item-due", 20, |wake, sweep, state, path| {
        wake.item_due(sweep, state, path)
    }),
    ("boot", 45, |wake, sweep, state, path| {
        wake.boot(sweep, state, path)
    }),
    ("meter", 20, |wake, sweep, state, path| {
        wake.meter(sweep, state, path)
    }),
    ("credit", 20, |wake, sweep, state, path| {
        wake.credit(sweep, state, path)
    }),
    ("room", 30, |wake, sweep, state, path| {
        wake.room(sweep, state, path)
    }),
    ("holder-owed", 20, |wake, sweep, state, path| {
        wake.holder_owed(sweep, state, path)
    }),
    ("letters", 10, |wake, sweep, state, path| {
        wake.letters(sweep, state, path)
    }),
    ("open-waits", 10, |wake, sweep, state, path| {
        wake.open_waits(sweep, state, path)
    }),
];

/// The cases that must complete for a run to count as complete.
const CORE: [&str; 4] = ["prompts", "owed", "sessions", "hands"];

/// The cases of what is lost. They run after every other case, and their mail,
/// their nudges and the notices of their skips go out after the others', so
/// that no other case waits on them or loses its time to them.
const LATE: [&str; 3] = ["holder-owed", "letters", "open-waits"];

/// The bound of one read of a hand's comments by the case of mail left, so
/// that one slow read leaves the case time for the other hands.
const CHARGE_BOUND: Duration = Duration::from_secs(8);

/// From this many runs in a row a skipped case is told to the Mayor.
const UNWATCHED_AFTER: u32 = 3;

/// A condition's mail.
struct Mail<'a> {
    /// The case, as the key and the output name it.
    case: &'a str,
    /// What the condition concerns: a session's alias, a check's name, a
    /// meter's ID. Never the time of a run or an episode, so that the key
    /// holds while the condition does; a date the bead itself carries, as a
    /// dated check's due date, is part of what it concerns.
    identity: &'a str,
    /// The least seconds between two sends, for a case repeated no oftener
    /// than that; every run where the condition holds, for none.
    every: Option<u64>,
    subject: &'a str,
    body: &'a str,
    label: &'a str,
}

/// The wake's reach to gc: its calls, and the mail and nudge to the Mayor. The
/// benchmark's watch tells a breach through the same sending path.
#[derive(Clone, Copy)]
pub(crate) struct Wake<'a> {
    pub(crate) city: &'a Path,
    pub(crate) env: &'a Env,
    pub(crate) deadline: Instant,
}

impl Wake<'_> {
    fn enabled_cases(&self) -> impl Iterator<Item = (&'static str, u64, Case)> {
        let wheel_configured = wheel::configured(self.env);
        CASES
            .into_iter()
            .filter(move |(name, ..)| *name != wheel::CASE || wheel_configured)
    }

    fn sweep(&self, state: &mut State, path: &Path) -> Result<(), String> {
        let now = Utc::now(self.env).map_err(|_| "cannot read the current UTC time")?;
        let from_file = crate::settings::load_or_report(self.city).wake.quiet;
        let quiet = quiet_limit(self.env, from_file.as_ref())?;
        let sweep = self.reads(now, quiet);
        state
            .skips
            .retain(|name, _| self.enabled_cases().any(|(enabled, ..)| enabled == name));
        state.last_sent.retain(|_, at| {
            Utc::parse(at).is_ok_and(|at| (now.since(at).max(0) as u64) < SIX_HOURS)
        });
        let mut mailed = false;
        let mut skipped: Vec<(String, String)> = Vec::new();
        // The cases of what is lost take the second round: they judge only once
        // the other cases' mail, nudges and skip notices have gone out.
        for late in [false, true] {
            let this_round = |name: &str| LATE.contains(&name) == late;
            // A case that is skipped once more is told to the Mayor, unless the
            // tell is already open. A round that may have to send one holds back
            // `MAIL_BOUND` of the budget from its cases after the core, and from
            // the mail found but for each core case's first, so the tell is not
            // skipped for the reason the case was (the run's time ran out) and
            // the whole run, tell and save included, stays inside the budget.
            // The core cases never give up time for it: Decision 8 keeps a skip
            // outside the core from stopping `last_complete`. The cost is a run
            // whose core uses the whole budget, which cannot tell; its counts
            // stand and the next run tries again. Two tells due in one round
            // share the one reservation, and the second may fail to stderr and
            // be retried.
            let tells = state.skips.iter().any(|(name, count)| {
                this_round(name)
                    && count.saturating_add(1) >= UNWATCHED_AFTER
                    && self
                        .sweep_key("case-unwatched", name)
                        .is_ok_and(|key| !sweep.open.as_ref().is_ok_and(|open| open.contains(&key)))
            });
            let reserved = Wake {
                deadline: if tells {
                    self.deadline
                        .checked_sub(MAIL_BOUND)
                        .unwrap_or_else(Instant::now)
                } else {
                    self.deadline
                },
                ..*self
            };
            for (name, seconds, case) in self.enabled_cases() {
                if !this_round(name) {
                    continue;
                }
                let cases = if CORE.contains(&name) {
                    self
                } else {
                    &reserved
                };
                sweep.case.set(name);
                match cases.case(Duration::from_secs(seconds), case, &sweep, state, path) {
                    Ok(_) => {}
                    Err(reason) => {
                        // A reason is one line: gc's own may run on.
                        let reason = reason.lines().next().unwrap_or_default().to_owned();
                        println!("skipped: {name}: {reason}");
                        *state.skips.entry(name.to_owned()).or_default() += 1;
                        skipped.push((name.to_owned(), reason));
                    }
                }
            }
            // The mail the cases found goes out once every case of the round
            // has judged, under the same deadlines as their reads. A case whose
            // mail could not go out is skipped, as one whose read failed is,
            // unless it is already.
            let due = sweep.due.take();
            if !late || !due.is_empty() || state.unnudged.iter().any(Unnudged::is_late) {
                let (sent, failed) = self.send_due(now, due, late, &reserved, state, path);
                mailed |= sent;
                for (name, reason) in failed {
                    if skipped.iter().any(|(skip, _)| skip == name) {
                        continue;
                    }
                    let reason = reason.lines().next().unwrap_or_default().to_owned();
                    println!("skipped: {name}: {reason}");
                    *state.skips.entry(name.to_owned()).or_default() += 1;
                    skipped.push((name.to_owned(), reason));
                }
            }
            // A case skipped run after run is a case no one watches, which only
            // the Mayor can mend. A mail that fails is retried at the next run,
            // for the count stands. The tell runs under the run's own deadline,
            // in the time the cases and their mail left it, and is sent as it
            // is found. An open-mail read that failed is not a skip: the send
            // is tried, and gc's own dedup suppresses a mail that is already
            // open.
            let empty = HashSet::new();
            let run = Run {
                now,
                open: sweep.open.as_ref().unwrap_or(&empty),
                due: None,
                gc_nudges: false,
            };
            for (name, _) in skipped.iter().filter(|(name, _)| this_round(name)) {
                let count = state.skips.get(name).copied().unwrap_or(0);
                if count < UNWATCHED_AFTER {
                    continue;
                }
                let body = format!(
                    "The {name} case of the sweep was skipped at {count} runs in a row, so it is not being watched.\nThe reason is on the skipped: {name} line of the sweep's last run."
                );
                let mail = Mail {
                    case: "case-unwatched",
                    identity: name,
                    every: None,
                    subject: &format!("wake: the {name} case is not being watched"),
                    body: &body,
                    label: &format!("case-unwatched {name}"),
                };
                match self.sweep_mail(&run, state, path, &mail) {
                    Ok(sent) => mailed |= sent,
                    Err(reason) => eprintln!("wake: case-unwatched {name}: {reason}"),
                }
            }
        }
        skipped.sort_by_key(|(name, _)| CASES.iter().position(|(case, ..)| case == name));
        // A case's count ends only once its mail, too, has gone out, so that
        // runs whose reads pass and whose mail fails count up to the tell.
        for (name, ..) in self.enabled_cases() {
            if !skipped.iter().any(|(skip, _)| skip == name) {
                state.skips.remove(name);
            }
        }
        if !CORE
            .iter()
            .any(|core| skipped.iter().any(|(name, _)| name == core))
        {
            state.last_complete = Some(now.to_string());
        }
        if skipped.is_empty() && !mailed {
            println!("quiet: nothing stopped");
        }
        if !skipped.is_empty() {
            let total = self.enabled_cases().count();
            let (outcome, reason) = if skipped.len() == total {
                (
                    Outcome::Skipped,
                    "every case of the sweep was skipped".to_owned(),
                )
            } else {
                (
                    Outcome::Partial,
                    format!(
                        "{} of {} cases of the sweep were skipped",
                        skipped.len(),
                        total
                    ),
                )
            };
            outcome::declare(self.env, outcome, &reason, &skipped)
                .map_err(|error| format!("cannot declare the sweep's outcome: {error}"))?;
        }
        Ok(())
    }

    /// Run one case within its own ceiling and the run's time. A case that
    /// has no time left when its turn comes, or whose read fails, is skipped
    /// and leaves the state as it was, except for the records of the mails and
    /// nudges it had already sent, which are facts that a rollback would only
    /// make the next run repeat, for the mailboxes it read and the sessions it
    /// told of, which are facts of this run that its later cases need, and for
    /// the comments the case of mail left read, which stand at their count.
    /// A case that judged and whose mail then fails
    /// keeps what it read (`send_due`). A save inside a case can reach the disk
    /// before the rollback; the run's final save is what writes the restored
    /// state, so the invariant holds at exit.
    fn case(
        &self,
        ceiling: Duration,
        case: Case,
        sweep: &Sweep,
        state: &mut State,
        path: &Path,
    ) -> Result<bool, String> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("the run's time ran out".into());
        }
        let scoped = Wake {
            deadline: Instant::now() + ceiling.min(left),
            ..*self
        };
        let before = state.clone();
        let result = case(&scoped, sweep, state, path);
        if result.is_err() {
            let sent = std::mem::take(&mut state.last_sent);
            let owed = std::mem::take(&mut state.owed);
            let activity = std::mem::take(&mut state.activity);
            let restarted = std::mem::take(&mut state.restarted);
            let mailboxes = state.mailboxes.take();
            let told_here = std::mem::take(&mut state.told_here);
            let charges_read = std::mem::take(&mut state.charges_read);
            *state = before;
            state.charges.extend(charges_read);
            state.last_sent = sent;
            state.owed = owed;
            state.activity = activity;
            state.restarted = restarted;
            state.mailboxes = mailboxes;
            state.told_here = told_here;
        }
        result
    }

    /// The reads every case shares, each made once under its own bound.
    fn reads(&self, now: Utc, quiet: u64) -> Sweep {
        let rigs = crate::rigs::listing_or(self.city, || self.json(&["rig", "list", "--json"]))
            .and_then(|rigs| match rigs["rigs"].is_array() {
                true => Ok(rigs),
                false => Err("gc rig list did not return rigs".to_owned()),
            });
        let sessions = self
            .json(&["session", "list", "--json"])
            .and_then(|sessions| {
                sessions["sessions"]
                    .as_array()
                    .cloned()
                    .ok_or_else(|| "gc session list did not return sessions".to_owned())
            });
        let beads = match &rigs {
            Ok(rigs) => self.open_beads(rigs),
            Err(reason) => Err(reason.clone()),
        };
        // The open mail of every recipient is read once. A condition whose key
        // is among its recipient's is not sent: gc suppresses the send then
        // too, but a send costs the run most of a minute where a read costs
        // little. The same read gives each standing session its unread mail,
        // which `gc mail inbox` took 7 to 28 s to list on Babbie under load,
        // where the store's own read took under a second.
        let mail = self.open_messages();
        let keys = |name| match &mail {
            Ok(mail) => Ok(keys_of(&addressed(mail, name))),
            Err(reason) => Err(reason.clone()),
        };
        let unread = |name| match &mail {
            Ok(mail) => Ok(unread_of(&addressed(mail, name))),
            Err(reason) => Err(reason.clone()),
        };
        let (open, liaison_open) = (keys(MAYOR), keys(LIAISON));
        let unread = standing::NAMES.map(|name| (name, unread(name))).into();
        Sweep {
            now,
            quiet,
            rigs,
            sessions,
            beads,
            mail,
            open,
            liaison_open,
            unread,
            case: Cell::new(""),
            due: RefCell::new(Vec::new()),
        }
    }

    /// The dedup keys of the mail open to `name`.
    fn open_mail(&self, name: &str) -> Result<HashSet<String>, String> {
        let mail = self.messages(&["--assignee", name])?;
        Ok(keys_of(&mail.iter().collect::<Vec<_>>()))
    }

    /// The open mail of every recipient, as the store lists its message beads.
    fn open_messages(&self) -> Result<Vec<Value>, String> {
        self.messages(&[])
    }

    fn messages(&self, filter: &[&str]) -> Result<Vec<Value>, String> {
        let mut args = vec![
            "bd", "list", "--json", "-n", "0", "--type", "message", "--status", "open",
        ];
        args.extend(filter);
        match self.json(&args)? {
            Value::Array(rows) => Ok(rows),
            _ => Err("gc bd list did not return mail beads".into()),
        }
    }

    /// The records of the city's open sessions, as the store lists their beads.
    fn session_records(&self) -> Result<Vec<Value>, String> {
        let records = self.json(&[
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
        ])?;
        match records {
            Value::Array(records) => Ok(records),
            _ => Err("gc bd list did not return session records".into()),
        }
    }

    fn open_beads(&self, rigs: &Value) -> Result<Beads, String> {
        let listing = rigs["rigs"]
            .as_array()
            .ok_or("gc rig list did not return rigs")?;
        let mut all = Vec::new();
        let mut deferred = Vec::new();
        let mut wisps = Vec::new();
        let mut stores = Stores {
            city: vec![],
            rigs: vec![],
        };
        // The city's store is scanned once. The hq row in rig list names that
        // same store; each other rig is selected explicitly.
        for scope in
            std::iter::once(None).chain(listing.iter().filter(|r| r["hq"] != true).map(Some))
        {
            let mut args = vec!["bd"];
            let name = scope
                .map(|rig| text(rig, "name").ok_or("rig has no name"))
                .transpose()?;
            if let Some(name) = name {
                args.extend(["--rig", name]);
            }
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
            let Value::Array(rows) = self.json(&args)? else {
                return Err("gc bd list did not return beads".into());
            };
            // The wisps come with the rest, so that a worker that holds only
            // one is seen at the cost of no call, and leave them here. Sessions
            // and mail are not asked for: no case judges one as work, and they
            // would be most of the wisps.
            let (held, rows): (Vec<_>, Vec<_>) = rows
                .into_iter()
                .partition(|bead| bead["ephemeral"] == true || bead["no_history"] == true);
            wisps.extend(held.into_iter().filter(|bead| bead["status"] != "deferred"));
            // The deferred beads come with the rest, so that they cost no
            // call, and leave them here, so that no case but the one of the
            // waits sees one.
            let (iced, rows): (Vec<_>, Vec<_>) = rows
                .into_iter()
                .partition(|bead| bead["status"] == "deferred");
            deferred.push((name.map(str::to_owned), iced));
            all.extend(rows.iter().cloned());
            match name {
                Some(name) => stores.rigs.push((name.to_owned(), rows)),
                None => stores.city = rows,
            }
        }
        Ok(Beads {
            all,
            stores,
            deferred,
            wisps,
        })
    }

    /// Tell the owner of each session that waits on a prompt, by Gas City's
    /// own list of them: the Mayor of one in a session that works alone (a
    /// hand whose record says so, a pool worker) and in the liaison's; the
    /// liaison of one in the Mayor's own session, in a hand a person works in
    /// and in an uncharged hand, the last two repeated no oftener than every
    /// six hours. The mail names the session and says a prompt waits; it holds
    /// none of the prompt's text. Its key holds the prompt's request ID, so a
    /// later prompt in the same session is mailed while the first's mail
    /// stands. A list that cannot be read, the API not answering among the
    /// reasons, skips this case alone.
    fn prompts(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let (rigs, sessions, beads) = (sweep.rigs()?, sweep.sessions()?, &sweep.beads()?.all);
        let run = sweep.run()?;
        let liaison_open = need(&sweep.liaison_open, "the open mail to the liaison")?;
        let api = Api::for_city(self.city, self.env).map_err(|error| error.to_string())?;
        let left = self.deadline.saturating_duration_since(Instant::now());
        let (status, body) = api
            .get(
                &format!("/v0/city/{}/pending", api.city()),
                CALL_BOUND.min(left),
            )
            .map_err(|error| error.to_string())?;
        if status != 200 {
            return Err(format!("the supervisor's pending list answered {status}"));
        }
        let list: Value =
            serde_json::from_str(&body).map_err(|_| "the pending list is not JSON".to_owned())?;
        let waiting = list["items"]
            .as_array()
            .ok_or("the pending list holds no items")?;
        let read = waiting
            .iter()
            .filter_map(|wait| text(wait, "session_id"))
            .map(str::to_owned)
            .collect();
        let mut mailed = false;
        for wait in waiting {
            let (Some(id), Some(request)) = (text(wait, "session_id"), text(wait, "request_id"))
            else {
                continue;
            };
            let Some(session) = sessions
                .iter()
                .find(|row| row["closed"] == false && text(row, "id") == Some(id))
            else {
                continue;
            };
            let Some(alias) = text(session, "alias") else {
                continue;
            };
            let kind = self.kind_of(alias, session, sessions, beads, rigs, state)?;
            let (to, every) = kind.owner();
            let open = if to == LIAISON {
                liaison_open
            } else {
                run.open
            };
            mailed |= self.mail_to(
                to,
                open,
                &run,
                state,
                path,
                &Mail {
                    case: "prompt",
                    identity: &format!("{alias}:{request}"),
                    every,
                    subject: &format!("wake: a prompt waits in {alias}"),
                    body: &format!(
                        "A prompt waits in session {alias}.\nRead gc --city {} weforge-method prompt list.",
                        api.city()
                    ),
                    label: &format!("prompt {alias}"),
                },
            )?;
        }
        // Kept only where the case ran to its end: a case skipped after it
        // read the list leaves none, and the owed case restarts no one.
        state.waiting = Some(read);
        Ok(mailed)
    }

    /// What the session `alias` is, by Decision 18's table, which says whom a
    /// prompt in it is told to and which `prompt list` shows: the standing
    /// sessions by their names; a hand by its beads' records of its charge (a
    /// hand with no bead, or with a record that cannot be read, is treated as
    /// a person's, as the hands' case does); any other session is a pool
    /// worker. The records read are kept in `state.charges`.
    fn kind_of(
        &self,
        alias: &str,
        session: &Value,
        sessions: &[Value],
        beads: &[Value],
        rigs: &Value,
        state: &mut State,
    ) -> Result<Kind, String> {
        match standing_name(session) {
            Some(LIAISON) => return Ok(Kind::Liaison),
            Some(_) => return Ok(Kind::Mayor),
            None if !is_hand_alias(alias) => return Ok(Kind::PoolWorker),
            None => {}
        }
        let mut kind = Kind::HandUncharged;
        for bead in beads {
            let Some(assignee) = text(bead, "assignee").filter(|alias| is_hand_alias(alias)) else {
                continue;
            };
            let held = hand_session(sessions, assignee).and_then(|row| text(row, "id"));
            if held.is_none() || held != text(session, "id") {
                continue;
            }
            let id = text(bead, "id").ok_or("a hand's bead has no ID")?;
            let read = self.recorded(bead, id, rigs, &state.charges)?;
            let record = read.record_for(assignee);
            state.charges.insert(id.to_owned(), read);
            match record {
                Some((true, _)) => kind = Kind::HandAlone,
                Some((false, _)) => return Ok(Kind::HandWithPerson),
                None => return Ok(Kind::HandUncharged),
            }
        }
        Ok(kind)
    }

    /// Tell the Mayor of each session that does not come back: one in
    /// quarantine, one held for a rate limit, one stopped on a provider's
    /// error that will not pass, and one whose start keeps failing. Gas City
    /// records each and announces none. The records are read here and not as
    /// shared reads, so that a slow read skips this case alone. A session told
    /// of is passed by the hands' case, which runs after this one.
    fn sessions(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let run = sweep.run()?;
        let records = self.session_records()?;
        state.mailboxes = Some(lost::mailboxes(&records));
        let episodes = self.json(&[
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--type",
            "startup-health-episode",
            "--status",
            "open",
        ])?;
        let episodes = episodes
            .as_array()
            .ok_or("gc bd list did not return start-failure records")?;
        let mut found: Vec<(SessionCase, &str)> = Vec::new();
        for record in &records {
            let metadata = &record["metadata"];
            let Some(alias) = text(metadata, "alias").or_else(|| text(metadata, "session_name"))
            else {
                continue;
            };
            let case = match text(metadata, "sleep_reason") {
                Some("quarantine" | "context-churn")
                    if text(metadata, "quarantined_until")
                        .and_then(|until| Utc::parse(until).ok())
                        .is_some_and(|until| until > run.now) =>
                {
                    SessionCase::Quarantined
                }
                Some("rate_limit") => SessionCase::Held,
                Some("provider-terminal-error") => SessionCase::ProviderError,
                _ => continue,
            };
            found.push((case, alias));
        }
        for episode in episodes {
            let metadata = &episode["metadata"];
            let failures = metadata["startup_health_consecutive"]
                .as_u64()
                .or_else(|| text(metadata, "startup_health_consecutive")?.parse().ok());
            if let (Some(failures), Some(alias)) =
                (failures, text(metadata, "startup_health_session_name"))
                && failures >= FAILING_START
            {
                found.push((SessionCase::FailingToStart, alias));
            }
        }
        let mut mailed = false;
        let mut told = HashSet::new();
        let mut not_coming_back = Vec::new();
        for (case, alias) in found {
            state.reported.insert(alias.to_owned());
            // One mail for a session and a case, whatever the records that show it.
            if !told.insert((case.key(), alias)) {
                continue;
            }
            let words = case.words();
            if matches!(case, SessionCase::Quarantined | SessionCase::FailingToStart) {
                not_coming_back.push((alias.to_owned(), words));
            }
            mailed |= self.sweep_mail(
                &run,
                state,
                path,
                &Mail {
                    case: case.key(),
                    identity: alias,
                    every: None,
                    subject: &format!("wake: session {alias} {words}"),
                    body: &format!(
                        "Session {alias} {words}, so it does not come back by itself.\nRead gc session peek {alias}."
                    ),
                    label: &format!("{} {alias}", case.key()),
                },
            )?;
            state.told_here.insert(alias.to_owned());
        }
        state.not_coming_back = Some(not_coming_back);
        Ok(mailed)
    }

    /// Tell the Mayor of a step Gas City reported stalled and of a worker it
    /// reported stranded, once the work is unattended at two runs in a row
    /// after the one that read the report. A step is held while its bead is in
    /// progress, and a worker while it is listed open; either is unattended
    /// where no running worker holds the work and the claim's lease has run
    /// out. Gas City reports a step stalled when its worker's pane has been
    /// quiet for 90 seconds, which a live worker waiting on a command can
    /// be, and drains that worker, which comes back on the same step; it
    /// reports a worker stranded when its runtime is not alive with work
    /// assigned, which a worker passing between its steps is for seconds. A
    /// gone worker, or one asleep with its lease run out, is unattended at
    /// both runs. The reports are the event log's tail after the cursor this
    /// case keeps, which a run that skips the case does not move. A first read
    /// starts at the log's end and reports nothing the log held, and notes
    /// the newest start of the controller for the boot's report.
    fn pool(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let run = sweep.run()?;
        let dir = self.city.join(".gc");
        // A city that has recorded no event has nothing stalled or stranded.
        if state.events.is_none() && !dir.join(events::LOG).exists() {
            return Ok(false);
        }
        let tail = events::read(
            &dir,
            state.events.as_ref(),
            &[STEP_STALLED, SESSION_STRANDED, CONTROLLER_STARTED],
        )
        .map_err(|error| format!("the event log could not be read: {error}"))?;
        let mut mailed = false;
        let stalled = std::mem::take(&mut state.stalled);
        let seen = std::mem::take(&mut state.unattended_steps);
        if !stalled.is_empty() {
            let (rigs, beads) = (sweep.rigs()?, &sweep.beads()?.all);
            let sessions = sweep.sessions()?;
            for id in &stalled {
                let Some(bead) = beads
                    .iter()
                    .find(|bead| text(bead, "id") == Some(id) && bead["status"] == "in_progress")
                else {
                    continue;
                };
                // Kept for the next run while the step stays in progress,
                // whether or not this run mailed it.
                state.stalled.push(id.clone());
                if attended(bead, sessions, sweep.now) {
                    continue;
                }
                state.unattended_steps.push(id.clone());
                if !seen.contains(id) {
                    continue;
                }
                let (store, rig) = rig_of(id, rigs)?;
                let slug = self.charge_slug(bead, rigs)?;
                let mut body = format!(
                    "A step is stalled in {rig}: no running worker holds it, and its claim's lease has run out.\nRead gc {} list",
                    bd(store).join(" ")
                );
                if let Some(slug) = &slug {
                    body.push_str(&format!(" --label {slug}"));
                }
                body.push('.');
                mailed |= self.sweep_mail(
                    &run,
                    state,
                    path,
                    &Mail {
                        case: "step-stalled",
                        identity: id,
                        every: None,
                        subject: &format!(
                            "{}: a step is stalled in {rig}",
                            slug.as_deref().unwrap_or("wake")
                        ),
                        body: &body,
                        label: &format!("step-stalled {rig}"),
                    },
                )?;
            }
        }
        let stranded = std::mem::take(&mut state.stranded);
        let seen = std::mem::take(&mut state.unattended_workers);
        if !stranded.is_empty() {
            let (sessions, beads) = (sweep.sessions()?, &sweep.beads()?.all);
            for subject in &stranded {
                let Some(session) = sessions.iter().find(|session| {
                    session["closed"] == false
                        && [text(session, "id"), text(session, "session_name")]
                            .contains(&Some(subject))
                }) else {
                    continue;
                };
                // Kept for the next run while the worker stays listed open,
                // whether or not this run mailed it.
                state.stranded.push(subject.clone());
                // Its work is every open or in-progress bead assigned to it,
                // as Gas City counts work stranded: a step it claimed, and a
                // continuation pinned to it before it claims it.
                let mut held = beads.iter().filter(|bead| {
                    matches!(bead["status"].as_str(), Some("open" | "in_progress"))
                        && assigned_to(session, bead)
                });
                // A worker that runs attends its work, and one whose every
                // bead has a current lease, or that holds none, has nothing
                // stranded.
                if runs(session) || held.all(|bead| lease_current(bead, sweep.now)) {
                    continue;
                }
                state.unattended_workers.push(subject.clone());
                if !seen.contains(subject) {
                    continue;
                }
                let name = text(session, "alias")
                    .or_else(|| text(session, "session_name"))
                    .unwrap_or("a pool worker");
                mailed |= self.sweep_mail(
                    &run,
                    state,
                    path,
                    &Mail {
                        case: "worker-stranded",
                        identity: subject,
                        every: None,
                        subject: &format!("wake: pool worker {name} is stranded"),
                        body: &format!(
                            "Pool worker {name} was stranded and has not come back: it does not run, and its work's lease has run out.\nRead gc session peek {name}."
                        ),
                        label: &format!("worker-stranded {name}"),
                    },
                )?;
            }
        }
        // What the log held before a first read is no news, but the newest
        // start of the controller among it is the boot's.
        for event in tail.earlier.iter().chain(&tail.events) {
            if event.kind == CONTROLLER_STARTED {
                state.started = Some(event.ts.clone());
            }
        }
        for event in &tail.events {
            let held = match event.kind.as_str() {
                STEP_STALLED => &mut state.stalled,
                SESSION_STRANDED => &mut state.stranded,
                _ => continue,
            };
            if !held.contains(&event.subject) {
                held.push(event.subject.clone());
            }
        }
        state.events = Some(tail.cursor);
        Ok(mailed)
    }

    /// Report a start of the controller to the Mayor, once. The first run that
    /// falls `BOOT_WAIT` after the newest start the pool's case has read, and
    /// whose start is not the one last reported, checks what a start can leave
    /// undone and mails the Mayor one report for it, clean or naming what
    /// failed: the Mayor and the liaison running, every hand's bead holding a
    /// session, no session in quarantine or failing to start, and `gc doctor`'s
    /// checks of the store, the sessions and the orders passing. The cases
    /// before it have read the hands and the sessions already, so it only reads
    /// their results; it is skipped, and the start kept for the next run, where
    /// either was skipped, as a report on a start it could not check would
    /// say it was clean. A start younger than the wait is reported at a later
    /// run, from the start the pool kept, with no new event.
    fn boot(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let Some(started) = state.started.clone() else {
            return Ok(false);
        };
        if state.reported_start.as_ref() == Some(&started) {
            return Ok(false);
        }
        let at = Utc::parse(&started)
            .map_err(|_| format!("the controller's start, {started}, is not a time"))?;
        if (sweep.now.since(at).max(0) as u64) < BOOT_WAIT {
            return Ok(false);
        }
        let run = sweep.run()?;
        let sessions = sweep.sessions()?;
        let unsessioned = state
            .unsessioned
            .clone()
            .ok_or("the hands' case did not complete, so the hands were not read")?;
        let not_coming_back = state
            .not_coming_back
            .clone()
            .ok_or("the sessions' case did not complete, so the sessions were not read")?;
        let mut failed = Vec::new();
        for name in standing::NAMES {
            if standing::running(sessions, name).is_none() {
                failed.push(format!("The {name} is not running."));
            }
        }
        for alias in &unsessioned {
            failed.push(format!("Hand {alias} holds a bead and has no session."));
        }
        for (alias, words) in &not_coming_back {
            failed.push(format!("Session {alias} {words}."));
        }
        let (failing, missing) = self.doctor_failures(&BOOT_CHECKS)?;
        // A check the doctor did not answer is a check not read, and a report
        // that left it out would say the start was clean.
        if !missing.is_empty() {
            return Err(missing.join("; "));
        }
        for name in failing {
            failed.push(format!("gc doctor's check {name} fails."));
        }
        let (subject, body) = if failed.is_empty() {
            (
                "wake: the city started, and the check after the start is clean".to_owned(),
                format!(
                    "The controller started at {started}, and the check after the start is clean: the Mayor and the liaison run, every hand's bead has a session, no session is in quarantine or failing to start, and gc doctor's checks of the store, the sessions and the orders pass."
                ),
            )
        } else {
            (
                format!(
                    "wake: the city started, and {} of its checks failed",
                    failed.len()
                ),
                format!(
                    "The controller started at {started}, and the check after the start found:\n{}",
                    failed.join("\n")
                ),
            )
        };
        // The start is reported once its mail is sent or found already
        // there; a report filed and not yet sent leaves it for the next run.
        let filed = self.mail_for_start(
            MAYOR,
            run.open,
            &run,
            state,
            path,
            &Mail {
                case: "boot",
                identity: &started,
                every: None,
                subject: &subject,
                body: &body,
                label: "boot",
            },
            Some(Told::Start(started.clone())),
        )?;
        if !filed {
            state.reported_start = Some(started);
        }
        Ok(filed)
    }

    /// The checks among `checks` that `gc doctor` reports as an error, and the
    /// faults of the checks it did not report on. A warning is not an error: it
    /// leaves the doctor's own verdict passing. A check asked for that has no
    /// result, or a result whose status is not `ok`, `warning` or `error`, was
    /// not read: that is a fault and does not hide the checks that have one, and a
    /// doctor whose answer cannot be read is a fault of the whole call, not a
    /// pass. Without `--fix` no check repairs anything.
    fn doctor_failures(&self, checks: &[&str]) -> Result<(Vec<String>, Vec<String>), String> {
        let list = checks.join(",");
        let args: Vec<OsString> = vec![
            "--city".into(),
            self.city.as_os_str().to_owned(),
            "doctor".into(),
            "--check".into(),
            list.into(),
            "--json".into(),
        ];
        // The doctor exits 1 where a check fails, and says which on its output.
        let answer = self.call_allowing("gc", &args, None, &[1], DOCTOR_BOUND)?;
        let answer: Value =
            serde_json::from_str(&answer).map_err(|_| "gc doctor did not return JSON")?;
        let results = answer["results"]
            .as_array()
            .ok_or("gc doctor did not return results")?;
        let (mut failing, mut missing) = (Vec::new(), Vec::new());
        for name in checks {
            match results
                .iter()
                .find(|result| text(result, "name") == Some(name))
            {
                None => missing.push(format!("gc doctor gave no result for {name}")),
                Some(result) => match text(result, "status") {
                    Some("error") => failing.push((*name).to_owned()),
                    Some("ok" | "warning") => {}
                    _ => missing.push(format!("gc doctor gave no readable status for {name}")),
                },
            }
        }
        Ok((failing, missing))
    }

    /// Run the doctor's checks and the finished-build wake's, and mail the
    /// Mayor for each that fails, with one key for each check, so that a
    /// check still failing at the next run is mailed again only when its mail
    /// is no longer open. A run that cannot read a check still mails the ones
    /// it could, and then fails.
    fn doctor(&self, state: &mut State, path: &Path) -> Result<(), String> {
        let now = Utc::now(self.env).map_err(|_| "cannot read the current UTC time")?;
        let open = self.open_mail(MAYOR)?;
        let run = Run {
            now,
            open: &open,
            due: None,
            gc_nudges: true,
        };
        let mut faults = Vec::new();
        let mut failing = Vec::new();
        match self.doctor_failures(&DOCTOR_CHECKS) {
            Ok((names, missing)) => {
                failing.extend(names.into_iter().map(|name| (name, None)));
                faults.extend(missing);
            }
            Err(reason) => faults.push(reason),
        }
        match self.cursor_stands(now) {
            Ok(Some((minutes, behind))) => failing.push((
                CURSOR_CHECK.to_owned(),
                Some(format!(
                    "The wake of finished builds has not moved its cursor for {minutes} minutes, and the event log holds {behind} events after it, so a build that stopped may go untold.\nRead the last runs of the wake-closed order."
                )),
            )),
            Ok(None) => {}
            Err(reason) => faults.push(reason),
        }
        match self.scratch_fills() {
            Ok(Some(words)) => failing.push((SCRATCH_CHECK.to_owned(), Some(words))),
            Ok(None) => {}
            Err(reason) => faults.push(format!("{SCRATCH_CHECK}: {reason}")),
        }
        let mut mailed = false;
        for (name, words) in &failing {
            let body = words.clone().unwrap_or_else(|| {
                format!(
                    "gc doctor reports its check {name} failing.\nRead gc doctor --check {name}."
                )
            });
            let mail = Mail {
                case: "doctor",
                identity: name,
                every: None,
                subject: &format!("wake: the doctor's check {name} fails"),
                body: &body,
                label: &format!("doctor {name}"),
            };
            match self.sweep_mail(&run, state, path, &mail) {
                Ok(sent) => mailed |= sent,
                Err(reason) => faults.push(format!("doctor {name}: {reason}")),
            }
        }
        if failing.is_empty() && faults.is_empty() {
            println!("quiet: the doctor's checks pass");
        } else if !mailed && faults.is_empty() {
            println!("held: every failing check's mail is open");
        }
        if faults.is_empty() {
            Ok(())
        } else {
            Err(faults.join("; "))
        }
    }

    /// What to tell the Mayor of the scratch share, where the environment
    /// configures a scratch directory and the share holding it is filling.
    fn scratch_fills(&self) -> Result<Option<String>, String> {
        let Some(dir) = workspace::scratch(self.env)? else {
            return Ok(None);
        };
        Ok(scratch_words(&dir, workspace::fill(&dir)?))
    }

    /// Whether the finished-build wake's cursor stands: it last moved more than
    /// `CURSOR_STANDS_AFTER` seconds ago and the log's head is above it, with
    /// the minutes it has stood and the events after it. The wake's condition
    /// check moves the cursor at every tick of the controller, past the events
    /// that end no build, so a cursor that stands is a wake that does not run.
    /// A wake that has not run yet has no cursor to stand.
    fn cursor_stands(&self, now: Utc) -> Result<Option<(u64, u64)>, String> {
        let file = state_file(&Command::Closed);
        let Some(cursor) = fs::read(state::city_dir(self.city).join(file))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<State>(&bytes).ok())
        else {
            return Ok(None);
        };
        let (Some(seq), Some(at)) = (
            cursor.last_seq,
            cursor.last_at.as_deref().and_then(|at| Utc::parse(at).ok()),
        ) else {
            return Ok(None);
        };
        let age = now.since(at).max(0) as u64;
        if age <= CURSOR_STANDS_AFTER {
            return Ok(None);
        }
        let head = self.head()?;
        // A head below the cursor is a log replaced since the cursor was
        // saved, not a wake behind.
        Ok(if head > seq {
            Some((age / 60, head - seq))
        } else {
            None
        })
    }

    /// Tell the Mayor of each hand that has not started, is quiet or is gone,
    /// and of each whose charge it cannot read, as a fault of the charging. A
    /// hand is found by the beads assigned to its alias, and each case is
    /// judged on each of them, by the record `charge::record` reads on that
    /// bead for its assignee. A bead whose proposal
    /// waits for its owner is no hand's bead, and a hand that holds only such
    /// beads is passed over by every case. A bead that waits on what the store
    /// records, an open bead that blocks it or its own blocked status, makes
    /// its hand waiting rather than quiet, and leaves the other cases as they
    /// are.
    fn hands(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let (rigs, sessions, beads) = (sweep.rigs()?, sweep.sessions()?, &sweep.beads()?.all);
        let run = sweep.run()?;
        let (now, quiet) = (sweep.now, sweep.quiet);
        // Every scope's open beads are listed, so a bead that blocks and is
        // missing from the list is closed.
        let open: HashSet<&str> = beads.iter().filter_map(|bead| text(bead, "id")).collect();
        // Each hand's beads, in the order the sweep reads them, and every
        // alias a bead is assigned to, waiting or not.
        let mut hands: Vec<(&str, Vec<&Value>)> = Vec::new();
        let mut assigned = HashSet::new();
        let mut cache = HashMap::new();
        for bead in beads {
            let Some(alias) = text(bead, "assignee").filter(|alias| is_hand_alias(alias)) else {
                continue;
            };
            assigned.insert(alias);
            let id = text(bead, "id").ok_or("a hand's bead has no ID")?;
            // A hand whose proposal waits for its owner holds nothing, and the
            // sweep reports it neither quiet nor gone. What the sweep read of
            // the bead outlasts the wait. The record's problems are the
            // patrol's to report.
            if wait::Record::parse(bead).0.waits() {
                if let Some(read) = state.charges.get(id) {
                    cache.insert(id.to_owned(), read.clone());
                }
                continue;
            }
            let read = self.recorded(bead, id, rigs, &state.charges)?;
            cache.insert(id.to_owned(), read);
            match hands.iter_mut().find(|(held, _)| *held == alias) {
                Some((_, held)) => held.push(bead),
                None => hands.push((alias, vec![bead])),
            }
        }
        let mut mailed = false;
        let mut told = HashSet::new();
        let mut unsessioned = Vec::new();
        for (alias, held) in &hands {
            let alias = *alias;
            let session = hand_session(sessions, alias);
            if session.is_none() {
                unsessioned.push(alias.to_owned());
            }
            // A session the sessions' case told of is told of there alone.
            if state.reported.contains(alias)
                || session
                    .and_then(|session| text(session, "alias"))
                    .is_some_and(|listed| state.reported.contains(listed))
            {
                continue;
            }
            let phase = session.map(|session| session_phase(text(session, "state")));
            // Each case is judged on each of the hand's beads, by the record
            // on that bead.
            for bead in held {
                let id = text(bead, "id").ok_or("a hand's bead has no ID")?;
                let record = cache.get(id).and_then(|read| read.record_for(alias));
                let claimed = matches!(text(bead, "status"), Some("in_progress" | "blocked"))
                    || text(bead, "started_at").is_some();
                let case = match (session, phase) {
                    // A starting session is neither gone nor unstarted.
                    (Some(_), Some(Phase::Starting)) => None,
                    (Some(session), Some(Phase::Live)) => {
                        // Gas City's Manager.EnrichInfo overlays last_active with
                        // the runtime's GetLastActivity for active sessions. Use
                        // that public signal, including activity during a command.
                        // Asleep rows have no live overlay and may carry Go's zero
                        // time: it means no recorded activity, older than the limit.
                        let active = last_active(session)
                            .ok_or("a hand session has no valid last_active time")?;
                        // Only a hand that works alone is quiet: a person's is
                        // never, and neither is one whose record cannot be read,
                        // nor one the prompts' case read waiting on a prompt at
                        // this run, which that case has told of, nor one whose
                        // bead waits on what the store records. Where the
                        // prompts' case read no list, a hand is judged by its
                        // activity.
                        let prompted = state.waiting.as_ref().is_some_and(|waiting| {
                            text(session, "id").is_some_and(|id| waiting.contains(id))
                        });
                        (record.is_some_and(|(alone, _)| alone)
                            && !prompted
                            && !waits_on_store(bead, &open)
                            && (now.since(active).max(0) as u64) > quiet)
                            .then_some(HandCase::Quiet)
                    }
                    (Some(_), Some(Phase::Stopped)) if claimed => Some(HandCase::Gone),
                    (Some(_), _) => None,
                    (None, _) if claimed => Some(HandCase::Gone),
                    (None, _) => record
                        .is_some_and(|(_, at)| (now.since(Utc(at)).max(0) as u64) > quiet)
                        .then_some(HandCase::NotStarted),
                };
                let rig = rig_of(id, rigs)?.1;
                let slug = self.charge_slug(bead, rigs)?;
                let slug = slug.as_deref().unwrap_or("wake");
                let faults = case
                    .into_iter()
                    .chain(record.is_none().then_some(HandCase::Uncharged));
                for case in faults {
                    // One mail for a hand's case, whatever the number of its
                    // beads that show it.
                    if told.insert((alias, case.key())) {
                        mailed |=
                            self.hand_mail(&run, state, path, case, Who { alias, slug, rig })?;
                    }
                    // An uncharged hand is a fault of its charging, and its
                    // mail is another.
                    if !matches!(case, HandCase::Uncharged)
                        && let Some(id) = session.and_then(|session| text(session, "id"))
                    {
                        state.told_here.insert(id.to_owned());
                    }
                }
            }
        }
        // A hand's session that holds no bead, and none that closed since the
        // session began, was started without its charge. A hand whose bead
        // closed waits for its own close after the merge, and is no fault. A
        // session holds a bead when an assignment resolves to it, by the
        // alias exactly or by the one session so listed; another session of
        // the same short name holds nothing by it.
        let holding: HashSet<&str> = assigned
            .iter()
            .filter_map(|alias| hand_session(sessions, alias))
            .filter_map(|session| text(session, "alias"))
            .collect();
        for session in sessions.iter().filter(|session| session["closed"] == false) {
            let Some(alias) = text(session, "alias").filter(|alias| is_hand_alias(alias)) else {
                continue;
            };
            let agent = text(session, "template").unwrap_or("");
            if !policy::is_hand_template(agent)
                || holding.contains(alias)
                || state.reported.contains(alias)
            {
                continue;
            }
            let created = text(session, "created_at")
                .and_then(|at| Utc::parse(at).ok())
                .ok_or("a hand session has no valid created_at time")?;
            let rig = alias.split_once('/').map(|(rig, _)| rig);
            let mut args = vec!["bd"];
            args.extend(rig.into_iter().flat_map(|rig| ["--rig", rig]));
            args.extend([
                "list",
                "--json",
                "-n",
                "0",
                "--status",
                "closed",
                "--assignee",
                alias,
                "--limit",
                "1",
            ]);
            let closed = self.json(&args)?;
            let closed = closed.as_array().ok_or("gc bd list did not return beads")?;
            if closed.iter().any(|bead| {
                text(bead, "closed_at")
                    .and_then(|at| Utc::parse(at).ok())
                    .is_none_or(|at| at >= created)
            }) {
                continue;
            }
            let label = rig.unwrap_or("the city");
            let who = Who {
                alias,
                slug: "wake",
                rig: label,
            };
            mailed |= self.hand_mail(&run, state, path, HandCase::Uncharged, who)?;
        }
        // What the case of mail left read of a wisp stands too.
        for id in sweep
            .beads()?
            .wisps
            .iter()
            .filter_map(|bead| text(bead, "id"))
        {
            if let Some(read) = state.charges.get(id) {
                cache.insert(id.to_owned(), read.clone());
            }
        }
        state.charges = cache;
        state.unsessioned = Some(unsessioned);
        Ok(mailed)
    }

    /// The records among a hand's bead's comments, as read at its count of
    /// comments: the cached ones while the count stands, and otherwise the
    /// comments read again. A bead with no comment has none and costs no
    /// read.
    fn recorded(
        &self,
        bead: &Value,
        id: &str,
        rigs: &Value,
        cached: &HashMap<String, Recorded>,
    ) -> Result<Recorded, String> {
        let count = bead["comment_count"].as_u64();
        if let (Some(count), Some(read)) = (count, cached.get(id))
            && read.comments == count
        {
            return Ok(read.clone());
        }
        let comments = if count == Some(0) {
            Value::Array(vec![])
        } else {
            let mut args = bd(rig_of(id, rigs)?.0);
            args.extend(["comments", id, "--json"]);
            self.json(&args)?
        };
        let comments = comments
            .as_array()
            .ok_or("gc bd comments did not return comments")?;
        Ok(Recorded {
            comments: count.unwrap_or(comments.len() as u64),
            records: charge::aliases(comments)
                .into_iter()
                .map(|alias| {
                    let record = charge::record(comments, &alias)
                        .map(|found| (found.works == Works::Alone, found.at.0));
                    (alias, record)
                })
                .collect(),
        })
    }

    /// Mail the Mayor of one case of a hand, once while its mail is open.
    fn hand_mail(
        &self,
        run: &Run,
        state: &mut State,
        path: &Path,
        case: HandCase,
        who: Who,
    ) -> Result<bool, String> {
        let Who { alias, slug, rig } = who;
        let words = case.words();
        let (subject, body) = if matches!(case, HandCase::Uncharged) {
            (
                format!("{slug}: a hand has no readable charge"),
                format!(
                    "Hand {alias} {words}, so the sweep treats it as a person's until it is put right.\nRead gc --city {} session peek {alias}.",
                    self.city.display()
                ),
            )
        } else {
            (
                format!("{slug}: a hand {words}"),
                format!(
                    "Hand {alias} {words}.\n{}Read gc --city {} session peek {alias}.",
                    if matches!(case, HandCase::Quiet) {
                        "If it waits on something the store can check, record that as a blocking dependency of its bead, or, for a time, mark the bead blocked and give it a due date, and the sweep reads it as waiting.\n"
                    } else {
                        ""
                    },
                    self.city.display()
                ),
            )
        };
        self.sweep_mail(
            run,
            state,
            path,
            &Mail {
                case: case.key(),
                identity: alias,
                every: None,
                subject: &subject,
                body: &body,
                label: &format!("{} {rig}", case.key()),
            },
        )
    }

    /// Tell the Mayor of each blocked step, unless its lane's own mail of the
    /// park is open.
    fn parks(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let (rigs, beads) = (sweep.rigs()?, &sweep.beads()?.all);
        let run = sweep.run()?;
        let mut mailed = false;
        for bead in beads.iter().filter(|b| {
            b["status"] == "blocked" && text(&b["metadata"], "gc.root_bead_id").is_some()
        }) {
            let id = text(bead, "id").ok_or("blocked step has no ID")?;
            let metadata = &bead["metadata"];
            let root = workflow::build_root(self, bead, rigs)?;
            let root_id = text(&root, "id").ok_or("blocked step's build has no ID")?;
            let workflow_id =
                text(metadata, "gc.root_bead_id").ok_or("blocked step has no workflow")?;
            let workflow = if workflow_id == root_id {
                root.clone()
            } else {
                self.show(workflow_id, rigs)?
            };
            let count = text(metadata, "weforge.park.count").unwrap_or("0");
            let resumed =
                text(&workflow["metadata"], "weforge.publish.resumed_at").unwrap_or("none");
            let keys = [
                format!("weforge.parked:{id}:{count}"),
                format!("weforge.publish.parked:{workflow_id}:{resumed}"),
                format!("weforge.build.drain_failed:{root_id}"),
            ];
            // The publish lane's own mail of the park is open: SendDeduped
            // stores mail.dedup_key on an open message bead, and marking it
            // read adds a label without closing it.
            if keys.iter().any(|key| run.open.contains(key)) {
                continue;
            }
            let (store, rig) = rig_of(id, rigs)?;
            let slug = workflow::slug(self, &root, rigs)?;
            let subject = format!(
                "{}: a step is blocked in {rig}",
                slug.as_deref().unwrap_or("wake")
            );
            let mut body = format!(
                "A step is blocked in {rig}.\nRead gc --city {} {} list",
                self.city.display(),
                bd(store).join(" ")
            );
            if let Some(slug) = slug {
                body.push_str(&format!(" --label {slug}"));
            }
            body.push('.');
            mailed |= self.sweep_mail(
                &run,
                state,
                path,
                &Mail {
                    case: "step-blocked",
                    identity: id,
                    every: None,
                    subject: &subject,
                    body: &body,
                    label: &format!("step-blocked {rig}"),
                },
            )?;
        }
        Ok(mailed)
    }

    /// Tell the Mayor of each check that is down. A city with no checks key is
    /// one with no case; a key the sweep cannot read, or a service that does
    /// not answer, is a skip, never a check that is up.
    fn checks(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let from_file = crate::settings::load_or_report(self.city).wake.checks_key;
        let Some(key_file) =
            crate::settings::integration(self.env, "WEFORGE_WAKE_CHECKS_KEY", from_file.as_ref())
        else {
            return Ok(false);
        };
        let run = sweep.run()?;
        let checks = carrier::read_checks(&key_file, self.env, self.deadline)?;
        let mut mailed = false;
        for check in checks {
            if check.status != "down"
                || matches!(check.name.as_str(), "city-healthy" | "mayor-escalation")
            {
                continue;
            }
            let body = format!("A check is down.\nCheck: {}.", check.name);
            mailed |= self.sweep_mail(
                &run,
                state,
                path,
                &Mail {
                    case: "check-down",
                    identity: &check.name,
                    every: Some(SIX_HOURS),
                    subject: "wake: a check is down",
                    body: &body,
                    label: "check-down the city",
                },
            )?;
        }
        Ok(mailed)
    }

    /// Tell the Mayor of each dated check whose due date has come: a bead of
    /// any scope, open or blocked, whose `due_at` is past. A check in
    /// progress is in someone's hands, and is passed over. The date is bd's
    /// own field, written by `--due`: nothing reads a date in a bead's prose,
    /// and a defer date only returns a bead to ready, where no one is called.
    /// A deferred bead is outside the sweep's read until it is open again.
    /// The key holds the date, so that a check given a new date is mailed
    /// again at it.
    ///
    /// Many checks may come due at once: the run sends their mail as it
    /// sends every case's, over runs where they are more than its time allows
    /// (`send_due`). A bead whose date or scope the sweep cannot read stops no
    /// other check, and skips the case after the rest are found, so that a
    /// shape of bd's it does not read is told and never passed over in
    /// silence.
    fn dated(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let (rigs, beads) = (sweep.rigs()?, &sweep.beads()?.all);
        let run = sweep.run()?;
        let mut mailed = false;
        let mut unreadable = 0;
        for bead in beads
            .iter()
            .filter(|b| matches!(b["status"].as_str(), Some("open" | "blocked")))
        {
            let Some(due) = text(bead, "due_at").filter(|due| !due.is_empty()) else {
                continue;
            };
            let Ok(at) = Utc::parse(due) else {
                unreadable += 1;
                continue;
            };
            if run.now < at {
                continue;
            }
            let Some(((store, rig), id)) =
                text(bead, "id").and_then(|id| Some((rig_of(id, rigs).ok()?, id)))
            else {
                unreadable += 1;
                continue;
            };
            let key = self.sweep_key("check-due", &format!("{id} {due}"))?;
            if run.open.contains(&key) {
                continue;
            }
            // Only a change's own record names its slug: a check's one label
            // may be any word.
            let slug = workflow::slug(self, bead, rigs)?;
            let subject = format!(
                "{}: a dated check came due",
                slug.as_deref().unwrap_or("wake")
            );
            let what = text(bead, "title")
                .filter(|title| !title.is_empty())
                .map(|title| format!(": {title}"))
                .unwrap_or_default();
            let body = format!(
                "A dated check in {rig} came due at {due}{what}.\nRead gc --city {} {} list --overdue.",
                self.city.display(),
                bd(store).join(" ")
            );
            mailed |= self.sweep_mail(
                &run,
                state,
                path,
                &Mail {
                    case: "check-due",
                    identity: &format!("{id} {due}"),
                    every: None,
                    subject: &subject,
                    body: &body,
                    label: &format!("check-due {rig}"),
                },
            )?;
        }
        if unreadable > 0 {
            return Err(format!(
                "{unreadable} dated bead(s) have a due date or ID the sweep cannot read"
            ));
        }
        Ok(mailed)
    }

    /// Call the liaison when an item's own due time comes, with the Mayor as
    /// fallback. A new due time gets its own key, as for a dated check.
    fn item_due(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        let Some(items) = crate::item::due(self.city, self.env, sweep.now, left)? else {
            return Ok(false);
        };
        if items.is_empty() {
            return Ok(false);
        }
        let to = if standing::running(sweep.sessions()?, LIAISON).is_some() {
            LIAISON
        } else {
            MAYOR
        };
        let run = sweep.run_for(to)?;
        let mut mailed = false;
        for crate::item::Due { id, title, due_at } in items {
            mailed |= self.mail_to(
                to,
                run.open,
                &run,
                state,
                path,
                &Mail {
                    case: "item-due",
                    identity: &format!("{id} {due_at}"),
                    every: None,
                    subject: "liaison: an item came due",
                    body: &format!(
                        "An item of the liaison's came due at {due_at}: {title}.\nRead gc weforge-method item list."
                    ),
                    label: "item-due",
                },
            )?;
        }
        Ok(mailed)
    }

    /// Tell the Mayor of each session that holds work, is in no turn and has
    /// left mail unread for fifteen minutes (`lost::holders`): nothing else
    /// tells of a wake that did not come. A hand a person works in is left
    /// out, since its mail waits for the person; a session the sessions' or the
    /// hands' case told of in this run is passed by, but for a hand with no
    /// readable charge, which is another fault. The case nudges and wakes no
    /// one.
    fn holder_owed(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let (rigs, sessions, beads) = (sweep.rigs()?, sweep.sessions()?, sweep.beads()?);
        let work: Vec<Value> = beads.all.iter().chain(&beads.wisps).cloned().collect();
        let (run, mail) = (sweep.run()?, sweep.mail()?);
        let mailboxes = state
            .mailboxes
            .clone()
            .ok_or("the sessions' case did not complete, so the mailboxes were not read")?;
        let mut mailed = false;
        let mut unread_charges = 0;
        let holders = lost::holders(sessions, &work, mail, &mailboxes, sweep.now);
        for holder in &holders.items {
            let session = holder.session;
            let id = text(session, "id").ok_or("a session has no ID")?;
            let alias = text(session, "alias");
            let told = [alias, text(session, "session_name")]
                .into_iter()
                .flatten()
                .chain([id])
                .any(|name| state.told_here.contains(name));
            if told {
                continue;
            }
            if alias.is_some_and(is_hand_alias) {
                match self.persons_hand(session, sessions, &work, rigs, state) {
                    Ok(true) => continue,
                    Ok(false) => {}
                    Err(_) => {
                        unread_charges += 1;
                        continue;
                    }
                }
            }
            // The change, where the row itself says it: a hand's alias ends in
            // its slug, and a build's bead may name it. No store is asked for a
            // name that only heads the mail, at every run while it stands.
            let slug = alias
                .filter(|alias| is_hand_alias(alias))
                .map(|alias| alias.split_once('/').map_or(alias, |(_, name)| name))
                .and_then(|name| name.strip_prefix(HAND_PREFIX))
                .or_else(|| text(&holder.bead?["metadata"], "weforge.publish.slug"));
            let rig = text(session, "rig").unwrap_or("the city");
            // A session with no alias is named by its rig and its role: its
            // other names hold its ID.
            let (who, look) = match alias {
                Some(alias) => (
                    format!("Session {alias}"),
                    format!(
                        "gc --city {city} mail inbox {alias} and gc --city {city} session peek {alias}",
                        city = self.city.display()
                    ),
                ),
                None => (
                    format!(
                        "A pool worker in {rig} ({})",
                        text(session, "template").unwrap_or("no template")
                    ),
                    format!("gc --city {} session list", self.city.display()),
                ),
            };
            mailed |= self.sweep_mail(
                &run,
                state,
                path,
                &Mail {
                    case: "holder-owed",
                    identity: &format!("{} {}", alias.unwrap_or(id), holder.oldest),
                    every: Some(SIX_HOURS),
                    subject: &format!(
                        "{}: a session in {rig} has left its mail",
                        slug.unwrap_or("wake")
                    ),
                    body: &format!(
                        "{who} holds work, is in no turn, and has left mail unread for {}.\nRead {look}.",
                        lost::age_words(holder.age)
                    ),
                    label: &format!("holder-owed {rig}"),
                },
            )?;
        }
        holders.whole()?;
        if unread_charges > 0 {
            return Err(format!(
                "the charge of {unread_charges} hand(s) that left mail could not be read"
            ));
        }
        Ok(mailed)
    }

    /// Whether a person works in the hand `session`: the record of its charge
    /// on any of its beads among `work` says so, whatever another bead lacks.
    /// The hands' case has read most records, so this asks the store only for
    /// those it passed by, each read under `CHARGE_BOUND`. A read that fails is
    /// the answer only where no other bead names a person.
    fn persons_hand(
        &self,
        session: &Value,
        sessions: &[Value],
        work: &[Value],
        rigs: &Value,
        state: &mut State,
    ) -> Result<bool, String> {
        let mut unread = None;
        for bead in work {
            let Some(assignee) = text(bead, "assignee").filter(|alias| is_hand_alias(alias)) else {
                continue;
            };
            let held = hand_session(sessions, assignee).and_then(|row| text(row, "id"));
            if held.is_none() || held != text(session, "id") {
                continue;
            }
            let id = text(bead, "id").ok_or("a hand's bead has no ID")?;
            let reader = Wake {
                deadline: self.deadline.min(Instant::now() + CHARGE_BOUND),
                ..*self
            };
            match reader.recorded(bead, id, rigs, &state.charges) {
                Ok(read) => {
                    let person = matches!(read.record_for(assignee), Some((false, _)));
                    state.charges_read.insert(id.to_owned(), read.clone());
                    state.charges.insert(id.to_owned(), read);
                    if person {
                        return Ok(true);
                    }
                }
                Err(reason) => unread = Some(reason),
            }
        }
        unread.map_or(Ok(false), Err)
    }

    /// Tell the Mayor that mail stands which no session will take, as one
    /// condition with a count (`lost::letters`). It clears only by the Mayor's
    /// act, so it comes back no oftener than every six hours.
    fn letters(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let run = sweep.run()?;
        let mailboxes = state
            .mailboxes
            .as_ref()
            .ok_or("the sessions' case did not complete, so the mailboxes were not read")?;
        let found = lost::letters(sweep.mail()?, mailboxes, sweep.now, sweep.quiet);
        let letters = &found.items;
        let Some(oldest) = letters.first() else {
            return found.whole().map(|()| false);
        };
        let recipients: HashSet<&str> = letters.iter().map(|letter| letter.to).collect();
        let mailed = self.sweep_mail(
            &run,
            state,
            path,
            &Mail {
                case: "letters",
                identity: "letters",
                every: Some(SIX_HOURS),
                subject: "wake: mail stands that no session will take",
                body: &format!(
                    "Unread mail stands at addresses no open session answers for: {}, to {} of them, the oldest {} old.\nRead gc --city {} weforge-method lost.",
                    letters.len(),
                    recipients.len(),
                    lost::age_words(oldest.age),
                    self.city.display()
                ),
                label: "letters",
            },
        )?;
        found.whole().map(|()| mailed)
    }

    /// Tell the Mayor that beads wait on nothing that can be checked, as one
    /// condition with a count (`lost::waits`), repeated as the letters are.
    fn open_waits(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let run = sweep.run()?;
        let found = lost::waits(sweep.beads()?, sweep.now, sweep.quiet);
        let waits = &found.items;
        let Some(oldest) = waits.first() else {
            return found.whole().map(|()| false);
        };
        let mut scopes: Vec<&str> = waits
            .iter()
            .map(|wait| wait.rig.unwrap_or("the city"))
            .collect();
        scopes.sort_unstable();
        scopes.dedup();
        let mailed = self.sweep_mail(
            &run,
            state,
            path,
            &Mail {
                case: "open-waits",
                identity: "open-waits",
                every: Some(SIX_HOURS),
                subject: "wake: work waits on nothing that can be checked",
                body: &format!(
                    "Beads that wait on nothing that can be checked: {}, in {}, the oldest for {}.\nRead gc --city {} weforge-method lost.",
                    waits.len(),
                    scopes.join(", "),
                    lost::age_words(oldest.age),
                    self.city.display()
                ),
                label: "open-waits",
            },
        )?;
        found.whole().map(|()| mailed)
    }

    /// Tell the Mayor of a meter that has stopped, at each run while it has: a
    /// meter whose newest reading is older than the table's stale limit (two
    /// hours), a provider whose reader fails (the readings' `Failure` record),
    /// or readings that cannot be read. A meter that has stopped is itself a
    /// stop, which until now showed only on the card. A city with no capacity
    /// table has no case; a table the sweep cannot read is a skip.
    fn meter(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        if !self.city.join("capacity.toml").exists() {
            return Ok(false);
        }
        let table = table::load(self.city)
            .map_err(|error| error.lines().next().unwrap_or_default().to_owned())?;
        let run = sweep.run()?;
        let readings = match readings::load(&table.dir(self.city)) {
            Ok(readings) => readings,
            Err(_) => {
                return self.mail_to(
                    MAYOR,
                    run.open,
                    &run,
                    state,
                    path,
                    &Mail {
                        case: "meter-stopped",
                        identity: "readings",
                        every: None,
                        subject: "wake: the capacity readings cannot be read",
                        body: &format!(
                            "The capacity readings cannot be read, so no meter can be told.\nRead gc --city {} weforge-method capacity.",
                            self.city.display()
                        ),
                        label: "meter-stopped readings",
                    },
                );
            }
        };
        // Each meter by its ID, with what has stopped it. A failing reader
        // stops every meter of its provider, so each is told by its own ID; a
        // provider with no observed meter is told by the provider's.
        let mut stopped: Vec<(String, String, String)> = Vec::new();
        for row in burn::rows(&table, &readings, sweep.now) {
            if let Some(failure) = &row.failure {
                stopped.push((
                    row.meter,
                    row.label,
                    format!(
                        "its reader fails ({}) since {}",
                        failure.kind, failure.since
                    ),
                ));
            } else if row.state == burn::State::Old {
                let at = row.as_of.map(|at| at.to_string()).unwrap_or_default();
                stopped.push((
                    row.meter,
                    row.label,
                    format!(
                        "its newest reading is from {at}, more than {} hours old",
                        table.stale_hours
                    ),
                ));
            }
        }
        let mut mailed = false;
        for (meter, label, why) in stopped {
            mailed |= self.mail_to(
                MAYOR,
                run.open,
                &run,
                state,
                path,
                &Mail {
                    case: "meter-stopped",
                    identity: &meter,
                    every: None,
                    subject: &format!("wake: {label} has stopped"),
                    body: &format!(
                        "{label} has stopped: {why}.\nRead gc --city {} weforge-method capacity.",
                        self.city.display()
                    ),
                    label: &format!("meter-stopped {label}"),
                },
            )?;
        }
        Ok(mailed)
    }

    /// Tell the Mayor, once for each turning on, of a credit pool's gate
    /// latched on a 402, of a spike in its spend, and of drift in its models.
    /// A condition is remembered as told (`credit_told`) once its mail is sent
    /// and marked cleared once a valid reading lacks it, so that a mail the
    /// Mayor has closed is not sent again while the condition holds, and a mail
    /// that could not be sent is sent at the next run. A condition that clears
    /// after being told, or whose send failed after gc wrote its mail, counts
    /// a turning (`credit_turns`) that the next mail's identity carries, so
    /// that a mail still open from the earlier turning on does not stand for
    /// the new one. A pool whose reading is old or whose
    /// reader fails is `meter`'s to tell, and its conditions stay as they were
    /// until a valid reading shows them cleared. One with no key yet, which is
    /// waiting on the operator and spends nothing, is told by neither, though
    /// its reading is a valid one and clears what it lacks. A city with no
    /// capacity table has no case.
    fn credit(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        if !self.city.join("capacity.toml").exists() {
            return Ok(false);
        }
        let table = table::load(self.city)
            .map_err(|error| error.lines().next().unwrap_or_default().to_owned())?;
        // Readings that cannot be read are `meter`'s to tell.
        let Ok(readings) = readings::load(&table.dir(self.city)) else {
            return Ok(false);
        };
        let run = sweep.run()?;
        let mut mailed = false;
        for row in burn::rows(&table, &readings, sweep.now) {
            let Some(credit) = &row.credit else {
                continue;
            };
            // A fresh reading and one that reads `unconfigured` are valid
            // readings; the second has no conditions to tell.
            let fresh = row.state == burn::State::Fresh;
            if !(fresh || row.state == burn::State::Unconfigured) || row.failure.is_some() {
                continue;
            }
            let label = &row.label;
            let mut conditions: Vec<(&str, String, String)> = Vec::new();
            // What the reading holds, whether or not it may be told: a reading
            // with no key mails nothing, but it still shows which conditions
            // stand, and only a condition it lacks is cleared.
            let standing = [
                ("exhausted-402", credit.basis == "exhausted-402"),
                ("spike", credit.burn_anomaly),
                ("drift", !credit.model_drift.is_empty()),
            ];
            if fresh && credit.basis == "exhausted-402" {
                conditions.push((
                    "exhausted-402",
                    format!("wake: {label} is exhausted (http 402)"),
                    format!(
                        "{label}'s gate is latched on a 402 and calls are refused. Resuming is the operator's decision; the prepared act is ~/acts/gemini-api-resume.sh.\nRead gc --city {} weforge-method capacity.",
                        self.city.display()
                    ),
                ));
            }
            if fresh && credit.burn_anomaly {
                let rate = credit.daily_rate_micros.map_or_else(
                    || "not yet estimated".to_owned(),
                    |rate| format!("${}/d", card::dollars(rate, true)),
                );
                conditions.push((
                    "spike",
                    format!("wake: {label} spend spiked"),
                    format!(
                        "{label} spent ${} in the last 24 hours, against a daily rate of {rate}.\nRead gc --city {} weforge-method capacity.",
                        card::dollars(credit.burn_24h_micros, true),
                        self.city.display()
                    ),
                ));
            }
            if fresh && !credit.model_drift.is_empty() {
                conditions.push((
                    "drift",
                    format!("wake: {label}'s models drifted"),
                    format!(
                        "{label}'s models drifted: {}.\nRead gc --city {} weforge-method capacity.",
                        credit.model_drift.join(", "),
                        self.city.display()
                    ),
                ));
            }
            // A valid reading that lacks a condition clears it, whether the
            // reading may be told or not. A condition that
            // was told and clears is a turning, and so is one whose send
            // failed after gc wrote the mail: that mail is open under the
            // identity the condition would be mailed under again.
            for condition in ["exhausted-402", "spike", "drift"] {
                if standing
                    .iter()
                    .all(|(held, holding)| *held != condition || !*holding)
                {
                    let told = format!("{}:{condition}", row.meter);
                    let was_told = state
                        .credit_told
                        .get_mut(&told)
                        .is_some_and(|entry| std::mem::replace(entry, false));
                    let turning = was_told
                        || run.open.contains(
                            &self.sweep_key("credit", &Self::credit_identity(state, &told))?,
                        );
                    if turning {
                        *state.credit_turns.entry(told).or_default() += 1;
                    }
                }
            }
            for (condition, subject, body) in conditions {
                let told = format!("{}:{condition}", row.meter);
                if state.credit_told.get(&told) == Some(&true) {
                    continue;
                }
                let identity = Self::credit_identity(state, &told);
                let filed = self.mail_for_start(
                    MAYOR,
                    run.open,
                    &run,
                    state,
                    path,
                    &Mail {
                        case: "credit",
                        identity: &identity,
                        every: None,
                        subject: &subject,
                        body: &body,
                        label: &format!("credit {label} {condition}"),
                    },
                    Some(Told::Credit(told.clone())),
                )?;
                if filed {
                    mailed = true;
                } else {
                    // Its mail is open already: it was told.
                    state.credit_told.insert(told, true);
                }
            }
        }
        Ok(mailed)
    }

    /// The identity of the mail for the credit condition `told`: the
    /// condition's own for its first turning on, and it with the turning for
    /// each later one.
    fn credit_identity(state: &State, told: &str) -> String {
        match state.credit_turns.get(told) {
            Some(turns) if *turns > 0 => format!("{told}#{turns}"),
            _ => told.to_owned(),
        }
    }

    /// Tell a meter that reads behind, for longer than the quiet limit, to
    /// whoever can use the room, by the spec's table: the Mayor at each run
    /// while a line is queued or idle or an accepted fix batch waits, the
    /// Mayor every 6 hours while every line is held or parked, and the liaison
    /// every 6 hours while no line is queued, idle, held or parked. Nothing
    /// else opens the Mayor's turn then: with nothing running, no close is due.
    /// The word is worked by the table's bands of pace from the meter's
    /// recorded readings, as of its last run, with the day's rate drawn
    /// across an hour at least, where the card reads the meter now and draws
    /// it across twelve at least; a
    /// line is ready as the card shows it queued or idle, neither held nor
    /// parked. A line in the stage `merge` waits for its owner, whom no one in
    /// the city can hurry, and counts in none of the rows. The reading's start
    /// is kept for the room it was told in, so that the gap between a part's
    /// merge and the next part's sling, which the merge's own mail covers, and a
    /// word flickering at its band's edge mail nothing. It ends when the meter
    /// reads otherwise, and begins again when the room changes. A city with no
    /// capacity table has no case; one the sweep cannot read is a skip and
    /// changes nothing. A design meter that reads behind can prompt a wake
    /// when the enclosing allowance has points to spare.
    /// The Mayor is told at each run where a change waits for its brainstorm
    /// or its plan, and the liaison every 6 hours where none does. It runs last,
    /// so that its reads never spend the time an owed turn needs.
    fn room(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let behind = self.room_meters(sweep)?;
        state
            .room
            .retain(|meter, _| behind.iter().any(|(row, _)| &row.meter == meter));
        if behind.is_empty() {
            return Ok(false);
        }
        let run = sweep.run()?;
        let mut mailed = false;
        for (row, room) in behind {
            let reading = state
                .room
                .entry(row.meter.clone())
                .or_insert_with(|| Behind {
                    start: run.now.to_string(),
                    room: room.case().into(),
                });
            if reading.room != room.case() {
                *reading = Behind {
                    start: run.now.to_string(),
                    room: room.case().into(),
                };
            }
            let held = Utc::parse(&reading.start)
                .map(|start| run.now.since(start).max(0) as u64 > sweep.quiet)
                .unwrap_or(true);
            if !held {
                continue;
            }
            let label = &row.label;
            let capacity = match &row.within {
                Some(allowance) => format!(
                    "{} has room for design through {label}",
                    burn::label(allowance)
                ),
                None => format!("{label} reads behind"),
            };
            let (to, open, every, body) = match room {
                Room::Ready => (
                    MAYOR,
                    run.open,
                    None,
                    format!(
                        "{capacity}, and the queue holds ready work.\nRead gc --city {} weforge-method capacity.",
                        self.city.display()
                    ),
                ),
                Room::Held => {
                    let operators = operator_holds(&sweep.beads()?.stores);
                    let operators = if operators.is_empty() {
                        String::new()
                    } else {
                        format!(
                            "\nHeld by the operator, not yours to lift: {}.\nA hold of the operator's stays until the operator lifts it through the liaison.",
                            operators.join(", ")
                        )
                    };
                    (
                        MAYOR,
                        run.open,
                        Some(SIX_HOURS),
                        format!(
                            "{capacity}, and every line is held or parked.{operators}\nRead gc --city {} weforge-method capacity.",
                            self.city.display()
                        ),
                    )
                }
                Room::None => (
                    LIAISON,
                    need(&sweep.liaison_open, "the open mail to the liaison")?,
                    Some(SIX_HOURS),
                    format!(
                        "{capacity}, and no line is queued, held or parked.\nOnly new work can use the room.\nRead gc --city {} weforge-method capacity.",
                        self.city.display()
                    ),
                ),
                Room::DesignWaiting => (
                    MAYOR,
                    run.open,
                    None,
                    format!(
                        "{capacity}, and a change waits for its brainstorm or its plan.\nOpening its design phase is yours.\nRead gc --city {} weforge-method capacity.",
                        self.city.display()
                    ),
                ),
                Room::DesignNone => (
                    LIAISON,
                    need(&sweep.liaison_open, "the open mail to the liaison")?,
                    Some(SIX_HOURS),
                    format!(
                        "{capacity}, and no change waits for its brainstorm or its plan.\nA new change could use that room.\nRead gc --city {} weforge-method capacity.",
                        self.city.display()
                    ),
                ),
            };
            mailed |= self.mail_to(
                to,
                open,
                &run,
                state,
                path,
                &Mail {
                    case: room.case(),
                    identity: &row.meter,
                    every,
                    subject: &format!("wake: {capacity}"),
                    body: &body,
                    label: &format!("{} {label}", room.case()),
                },
            )?;
        }
        Ok(mailed)
    }

    /// The readings that qualify for a room wake, with the work that could
    /// use their room.
    fn room_meters(&self, sweep: &Sweep) -> Result<Vec<(burn::Row, Room)>, String> {
        if !self.city.join("capacity.toml").exists() {
            return Ok(vec![]);
        }
        let now = sweep.now;
        // A parse error spans lines; its first names the file and the place.
        let table = table::load(self.city)
            .map_err(|error| error.lines().next().unwrap_or_default().to_owned())?;
        let readings = readings::load(&table.dir(self.city))
            .map_err(|_| "cannot read the capacity readings")?;
        let rows = burn::rows(&table, &readings, now);
        // A design meter spends from the meter it sits within. Its own pace
        // can justify a wake only while that meter has room in its current
        // window. A downward correction can project less than it already used.
        let room_limit = table.target.min(100);
        let parents_with_room: HashSet<_> = rows
            .iter()
            .filter(|row| row.resets_at.is_some_and(|reset| reset > now))
            .filter(|row| row.percent.is_some_and(|percent| percent < room_limit))
            .filter(|row| {
                row.projection
                    .is_some_and(|projection| projection < i64::from(room_limit))
            })
            .map(|row| row.meter.clone())
            .collect();
        // A provider the table holds no model of is a meter the card shows
        // alone: no route reaches it, so its room is not the city's to fill.
        let (design, behind): (Vec<_>, Vec<_>) = rows
            .into_iter()
            .filter(|row| row.word.as_deref() == Some("behind"))
            .filter(|row| table.has_models(table::provider_of(&row.meter)))
            .filter(|row| {
                row.within.as_ref().is_none_or(|parent| {
                    row.purpose.as_deref() == Some("design") && parents_with_room.contains(parent)
                })
            })
            .partition(|row| row.within.is_some());
        if behind.is_empty() && design.is_empty() {
            return Ok(vec![]);
        }
        // The design case names the enclosing allowance. Ordinary room cases
        // describe the build queue.
        let mut result = Vec::new();
        if !behind.is_empty() {
            let room = self.room_now(sweep)?;
            result.extend(behind.into_iter().map(|row| (row, room)));
        }
        if !design.is_empty() {
            let room = self.room_design(sweep)?;
            result.extend(design.into_iter().map(|row| (row, room)));
        }
        Ok(result)
    }

    /// Room for design is the Mayor's where a change waits
    /// for its brainstorm or its plan and no hold or park keeps it, the
    /// liaison's where none does.
    fn room_design(&self, sweep: &Sweep) -> Result<Room, String> {
        let stores = &sweep.beads()?.stores;
        let held = held_slugs(stores);
        // The design stages need no build resolved.
        let pipeline = pipeline::pipeline(stores, &|_| Ok(None));
        let waiting = pipeline.lines.iter().any(|line| {
            // Briefed or in brainstorm, or in its plan with the plan not merged;
            // a plan phase not yet begun reads as queued, waiting for its plan.
            (matches!(line.stage, Stage::Briefed | Stage::Brainstorm)
                || (line.stage == Stage::Queued && line.note == Some("waits for its plan"))
                || (line.stage == Stage::Plan
                    && !line
                        .wait
                        .as_ref()
                        .is_some_and(|wait| wait.notes.contains(&"merged"))))
                && !held.contains(line.slug.as_str())
                && !pipeline.parked.contains(&line.slug)
        });
        Ok(if waiting {
            Room::DesignWaiting
        } else {
            Room::DesignNone
        })
    }

    /// The room a behind meter is told in, by what the queue holds.
    fn room_now(&self, sweep: &Sweep) -> Result<Room, String> {
        let (stores, rigs) = (&sweep.beads()?.stores, sweep.rigs()?);
        // An accepted fix batch is ready work whatever the lines are.
        if !pipeline::fix_batches_ready(stores).is_empty() {
            return Ok(Room::Ready);
        }
        // A hold is recorded on the line's epic; the card reads a hold or a
        // park only for a line in build or deploy, so a queued line's are read
        // here.
        let held = held_slugs(stores);
        let queued = |pipeline: &pipeline::Pipeline| {
            pipeline.lines.iter().any(|line| {
                line.stage == Stage::Queued
                    && !held.contains(line.slug.as_str())
                    && !pipeline.parked.contains(&line.slug)
            })
        };
        // A queued line's stage needs no build resolved, so the builds are
        // read only when no queued line settles it.
        if queued(&pipeline::pipeline(stores, &|_| Ok(None))) {
            return Ok(Room::Ready);
        }
        let pipeline = pipeline::pipeline(stores, &|bead| {
            let root = workflow::build_root(self, bead, rigs)?;
            workflow::slug(self, &root, rigs)
        });
        if !pipeline.unreadable.is_empty() {
            return Err(pipeline.unreadable.join("; "));
        }
        if pipeline
            .lines
            .iter()
            .any(|line| line.reason == Some(Reason::Idle))
        {
            return Ok(Room::Ready);
        }
        // A queued line that is held or parked is a hold the card does not show.
        let held_line = |line: &pipeline::Line| {
            matches!(line.reason, Some(Reason::Held(_) | Reason::Parked))
                || (line.stage == Stage::Queued
                    && (held.contains(line.slug.as_str()) || pipeline.parked.contains(&line.slug)))
        };
        Ok(if pipeline.lines.iter().any(held_line) {
            Room::Held
        } else {
            Room::None
        })
    }

    /// Open the turn a standing session is owed, by the ladder of the spec's "A
    /// Mayor that is itself stuck". A mail that arrives while its recipient is
    /// in a turn is queued by Gas City and may wait long after the turn ends, so
    /// a turn is owed for the unread mail from others that came after the
    /// session's last activity (`standing::owed`): the session was shown any
    /// earlier mail at its prompts. At 2 minutes owed the sweep nudges an idle
    /// standing session once for a mail. At 15 minutes it restarts the Mayor, once
    /// for the oldest owed mail, unless the Mayor is attached, waits on a prompt
    /// or the prompts' case did not run to its end at this run, for a restart
    /// would end what a person or a prompt is holding open.
    /// A nudge can stay queued if a fresh session never takes its first
    /// turn. At the same limit, tell the Mayor of a still idle liaison.
    /// Its conversation belongs to the operator, so leave it running.
    /// Leave a busy session for the next run to avoid queuing another nudge.
    /// A failed turn records nothing for that session and leaves the other
    /// sessions to run.
    fn owed(&self, sweep: &Sweep, state: &mut State, path: &Path) -> Result<bool, String> {
        let sessions = sweep.sessions()?;
        let mut failed = Vec::new();
        let mut mailed = false;
        for name in standing::NAMES {
            let Some(session) = standing::running(sessions, name) else {
                continue;
            };
            let activity = state.activity.entry(name.to_owned()).or_default();
            activity.see(session);
            let idle = last_active(session)
                .map(|at| activity.since(session, at, sweep.now))
                .is_some_and(|at| sweep.now.since(at).max(0) as u64 > GRACE);
            if !idle {
                continue;
            }
            let turn = sweep
                .unread
                .get(name)
                .ok_or_else(|| format!("{name}'s mail was not read"))
                .and_then(|inbox| need(inbox, "its open mail"))
                .and_then(|inbox| self.owed_turn(state, path, sweep, name, session, inbox));
            match turn {
                Ok(sent) => mailed |= sent,
                Err(reason) => failed.push(format!("the owed turn of {name}: {reason}")),
            }
        }
        if failed.is_empty() {
            Ok(mailed)
        } else {
            Err(failed.join("; "))
        }
    }

    fn owed_turn(
        &self,
        state: &mut State,
        path: &Path,
        sweep: &Sweep,
        name: &str,
        session: &Value,
        inbox: &Value,
    ) -> Result<bool, String> {
        let activity = state.activity.entry(name.to_owned()).or_default();
        let owed = standing::owed(session, inbox, activity, sweep.now)?;
        let ids = owed.as_ref().map_or(&[][..], |owed| &owed.ids[..]);
        // A mail no longer owed is read, gone or seen, and is forgotten.
        let covered = state.owed.entry(name.to_owned()).or_default();
        covered.retain(|id| ids.contains(id));
        if name == MAYOR {
            state.restarted.retain(|id| ids.contains(id));
        }
        let stalled = name == LIAISON
            && owed
                .as_ref()
                .is_some_and(|mail| mail.age >= RESTART_AFTER && covered.contains(&mail.oldest_id));
        if let Some(owed) = &owed {
            let fresh = owed
                .ids
                .iter()
                .zip(&owed.ages)
                .filter(|(id, age)| **age > GRACE && !covered.contains(id))
                .map(|(id, _)| id.clone())
                .collect::<Vec<_>>();
            if !fresh.is_empty() {
                let count = fresh.len();
                let words = format!("You have {count} unread mail. Read it with gc mail inbox.");
                self.sweep_nudge(state, path, name, &words)?;
                state.owed.entry(name.to_owned()).or_default().extend(fresh);
                println!("nudged: {name}: {count} unread mail");
            }
        }
        if state.owed.get(name).is_some_and(Vec::is_empty) {
            state.owed.remove(name);
        }
        let result = match &owed {
            Some(owed) if name == MAYOR => self.restart_mayor(state, session, owed).map(|()| false),
            Some(owed) if stalled => sweep.run().and_then(|run| {
                self.sweep_mail(
                    &run,
                    state,
                    path,
                    &Mail {
                        case: "liaison-stuck",
                        identity: &owed.oldest_id,
                        every: Some(SIX_HOURS),
                        subject: "wake: the liaison has not taken its turn",
                        body: concat!(
                            "The liaison still owes a turn after a nudge and 15 minutes ",
                            "of unread mail. Check its pane and whether it took a first ",
                            "turn after restart.",
                        ),
                        label: "liaison stuck",
                    },
                )
            }),
            _ => Ok(false),
        };
        save_state(path, state)?;
        result
    }

    /// Restart the Mayor for a turn owed `RESTART_AFTER` seconds, once for the
    /// oldest owed mail, at a Mayor that nobody holds: not attached, and not
    /// waiting on a prompt, as the prompts' case read it at this run.
    fn restart_mayor(
        &self,
        state: &mut State,
        session: &Value,
        owed: &standing::Owed,
    ) -> Result<(), String> {
        if owed.age < RESTART_AFTER || state.restarted.contains(&owed.oldest_id) {
            return Ok(());
        }
        let held = session["attached"] == true
            || state
                .waiting
                .as_ref()
                .is_none_or(|waiting| text(session, "id").is_none_or(|id| waiting.contains(id)));
        if held {
            return Ok(());
        }
        self.gc(&["session", "reset", MAYOR])?;
        state.restarted.push(owed.oldest_id.clone());
        println!("restarted: {MAYOR}: a turn owed {} minutes", owed.age / 60);
        Ok(())
    }

    /// The change a charged bead belongs to, by its workflow or its one label.
    fn charge_slug(&self, bead: &Value, rigs: &Value) -> Result<Option<String>, String> {
        Ok(workflow::slug(self, bead, rigs)?.or_else(|| {
            let labels = bead["labels"]
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .filter(|label| !label.is_empty() && !label.starts_with("member:"))
                .collect::<Vec<_>>();
            match labels[..] {
                [slug] => Some(slug.to_owned()),
                _ => None,
            }
        }))
    }

    fn sweep_key(&self, case: &str, identity: &str) -> Result<String, String> {
        let digest = self.sweep_digest(identity)?;
        Ok(format!("weforge.wake.{case}.{digest}"))
    }

    fn sweep_digest(&self, identity: &str) -> Result<String, String> {
        let digest = self.call("sha256sum", &[], Some(identity.as_bytes()), CALL_BOUND)?;
        let digest = digest.split_whitespace().next().unwrap_or("");
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("sha256sum did not return a SHA-256 digest".into());
        }
        Ok(digest[..12].to_owned())
    }

    /// Mail a condition that holds at this run, and say whether a mail was
    /// sent. The key is the case and the identity of what it concerns, with no
    /// time in it, so that a mail still open holds it: the condition is not
    /// sent while one is, and gc suppresses a send that races it. A 6-hour case
    /// is also not sent within six hours of its last send. A send gc suppressed
    /// or nudged for is followed by no nudge of ours.
    fn sweep_mail(
        &self,
        run: &Run,
        state: &mut State,
        path: &Path,
        mail: &Mail,
    ) -> Result<bool, String> {
        self.mail_to(MAYOR, run.open, run, state, path, mail)
    }

    /// `sweep_mail` to `to`, whose open mail is `open`.
    fn mail_to(
        &self,
        to: &'static str,
        open: &HashSet<String>,
        run: &Run,
        state: &mut State,
        path: &Path,
        mail: &Mail,
    ) -> Result<bool, String> {
        self.mail_for_start(to, open, run, state, path, mail, None)
    }

    /// `mail_to`, where the mail is the boot's report of `start`, which is
    /// recorded as reported once the mail is sent or found already there. A
    /// sweep's case files the mail for the run to send after every case
    /// ([`Self::send_due`]) and says whether it filed one; any other caller's
    /// mail is sent here.
    #[allow(clippy::too_many_arguments)]
    fn mail_for_start(
        &self,
        to: &'static str,
        open: &HashSet<String>,
        run: &Run,
        state: &mut State,
        path: &Path,
        mail: &Mail,
        told: Option<Told>,
    ) -> Result<bool, String> {
        let key = self.sweep_key(mail.case, mail.identity)?;
        if open.contains(&key) {
            return Ok(false);
        }
        if let Some(every) = mail.every
            && state.last_sent.get(&key).is_some_and(|at| {
                Utc::parse(at).is_ok_and(|at| (run.now.since(at).max(0) as u64) < every)
            })
        {
            return Ok(false);
        }
        if let Some((case, due)) = run.due {
            let mut due = due.borrow_mut();
            if due.iter().any(|filed| filed.key == key) {
                return Ok(false);
            }
            due.push(Due {
                case,
                to,
                key,
                every: mail.every,
                subject: mail.subject.to_owned(),
                body: mail.body.to_owned(),
                label: mail.label.to_owned(),
                told,
            });
            return Ok(true);
        }
        let sent = if run.gc_nudges {
            self.send(to, &key, mail.subject, mail.body)?
        } else {
            self.send_quietly(to, &key, mail.subject, mail.body)?
        };
        if let Some(told) = told {
            told.record(state);
        }
        if sent["already_done"] == true {
            return Ok(false);
        }
        if mail.every.is_some() {
            state.last_sent.insert(key, run.now.to_string());
            save_state(path, state)?;
        }
        println!("mailed: {}", mail.label);
        if sent["notified"] != true {
            if run.gc_nudges {
                self.nudge(to, mail.label)?;
            } else {
                self.sweep_nudge(state, path, to, &mail_nudge())?;
                println!("nudged: {}", mail.label);
            }
        }
        Ok(true)
    }

    /// Nudge the standing session `to`, recording in the state when, so that the
    /// echo of the keys is not read as a turn of its own
    /// ([`standing::Activity`]). A nudge gc typed and never saw the session
    /// take is made: nudging again at every run would help no session, and the
    /// ladder goes on from it.
    fn sweep_nudge(
        &self,
        state: &mut State,
        path: &Path,
        to: &str,
        words: &str,
    ) -> Result<(), String> {
        let now = || Utc::now(self.env).map_err(|_| "cannot read the current UTC time");
        let from = now()?;
        state
            .activity
            .entry(to.to_owned())
            .or_default()
            .nudging(from, Utc(from.0 + MAIL_BOUND.as_secs()));
        // A record that cannot be saved keeps no nudge back.
        if let Err(reason) = save_state(path, state) {
            eprintln!("wake: cannot save the sweep's state before its nudge: {reason}");
        }
        let made = self.mail_gc(&["session", "nudge", to, words]);
        let ended = now()?;
        state
            .activity
            .entry(to.to_owned())
            .or_default()
            .nudged(ended);
        match made {
            Err(reason) if !reason.contains(UNCONFIRMED) => Err(reason),
            _ => Ok(()),
        }
    }

    /// Send the mail the sweep's cases found, and nudge each recipient once
    /// after its mail, and say whether any was sent and which cases' mail
    /// could not go out, with why.
    ///
    /// A send can take most of a half minute under load and its nudge as
    /// long again, so the mail is sent without gc's nudge and each recipient
    /// is nudged once for all of it: a mail counts as handled once that nudge
    /// follows it. A nudge is owed in the state from the send, failed or not,
    /// since gc may write a mail before it fails, and one not made is made at
    /// the next run. Every case's first mail goes before any case's second, in the
    /// cases' order, so that a backlog in one case holds back no other. The
    /// sends keep `NUDGE_ROOM` for each recipient's nudge: a case's first mail
    /// is sent within that while a send's room is left before it, and in the
    /// whole time left otherwise, so that each case's mail moves at every run;
    /// a later one is begun only while a send's room is left before the
    /// nudges' and is sent within it. The rest is left to the next run, which
    /// passes over the mail already open, so that a backlog is mailed over
    /// runs and is never a skip. A case whose first mail cannot be begun, or
    /// whose mail or nudge fails, is skipped, and a failed mail is sent again
    /// with the same key at the next run; what the case read stands, as it is
    /// true and its mail is retried by its key. The core cases' first mails,
    /// and the nudges that follow them, are sent under the run's deadline and
    /// the rest under `reserved`, as the cases' reads are. A round that is not
    /// `late` leaves the nudges owed for the late cases' mail alone, and keeps
    /// no time for them.
    fn send_due(
        &self,
        now: Utc,
        due: Vec<Due>,
        late: bool,
        reserved: &Wake,
        state: &mut State,
        path: &Path,
    ) -> (bool, Vec<(&'static str, String)>) {
        let mut firsts = Vec::new();
        let mut rest = Vec::new();
        for mail in due {
            if firsts.iter().any(|first: &Due| first.case == mail.case) {
                rest.push(mail);
            } else {
                firsts.push(mail);
            }
        }
        let firsts_count = firsts.len();
        let recipients = firsts
            .iter()
            .chain(&rest)
            .map(|mail| mail.to)
            .chain(
                state
                    .unnudged
                    .iter()
                    .filter(|owed| late || !owed.is_late())
                    .map(|owed| owed.to.as_str()),
            )
            .collect::<HashSet<_>>()
            .len() as u32;
        let nudges = NUDGE_ROOM * recipients;
        let mut failed: Vec<(&'static str, String)> = Vec::new();
        let mut left_over: Vec<(&'static str, u32)> = Vec::new();
        let mut mailed = false;
        for (at, mail) in firsts.into_iter().chain(rest).enumerate() {
            if failed.iter().any(|(case, _)| *case == mail.case) {
                continue;
            }
            let first = at < firsts_count;
            let core = first && CORE.contains(&mail.case);
            let wake = if core { self } else { reserved };
            let now_at = Instant::now();
            let left = wake.deadline.saturating_duration_since(now_at);
            let before_nudges = left.saturating_sub(nudges);
            if left.is_zero() && first {
                failed.push((mail.case, "the run's time ran out before its mail".into()));
                continue;
            }
            if left.is_zero() || !first && before_nudges < SEND_ROOM {
                match left_over.iter_mut().find(|(case, _)| *case == mail.case) {
                    Some((_, count)) => *count += 1,
                    None => left_over.push((mail.case, 1)),
                }
                continue;
            }
            let sender = Wake {
                deadline: if before_nudges >= SEND_ROOM {
                    now_at + before_nudges
                } else {
                    wake.deadline
                },
                ..*wake
            };
            let sent = sender.send_quietly(mail.to, &mail.key, &mail.subject, &mail.body);
            // A send that failed may have written the mail before it failed,
            // as gc writes before it answers, and the mail's key then holds
            // it back from every later run: the nudge is owed either way, and
            // saved at once, so that an end before the run's save keeps it.
            if !sent.as_ref().is_ok_and(|sent| sent["already_done"] == true) {
                state.owe_nudge(mail.to, mail.case);
            }
            let sent = match sent {
                Ok(sent) => sent,
                Err(reason) => {
                    failed.push((mail.case, reason));
                    if let Err(reason) = save_state(path, state) {
                        eprintln!("wake: cannot save the sweep's state after its mail: {reason}");
                    }
                    continue;
                }
            };
            if let Some(told) = mail.told {
                told.record(state);
            }
            if sent["already_done"] != true {
                if mail.every.is_some() {
                    state.last_sent.insert(mail.key.clone(), now.to_string());
                }
                println!("mailed: {}", mail.label);
                mailed = true;
            }
            if let Err(reason) = save_state(path, state) {
                eprintln!("wake: cannot save the sweep's state after its mail: {reason}");
            }
        }
        for (case, count) in left_over {
            println!("{case}: {count} mail(s) left to the next run");
        }
        // Each nudge owed, this run's and earlier runs', each within its own
        // share of the time, so that one does not spend the next's. One that
        // follows a core case's mail runs under the run's deadline.
        // Those under `reserved`, whose deadline comes first, go first. A nudge
        // owed with no mail behind it, where a send failed before gc wrote
        // anything, costs a needless turn of the recipient's and nothing more.
        let mut owed = state
            .unnudged
            .iter()
            .filter(|owed| late || !owed.is_late())
            .map(|owed| {
                let cases = owed
                    .cases
                    .iter()
                    .filter_map(|case| self.enabled_cases().find(|(name, ..)| name == case))
                    .map(|(name, ..)| name)
                    .collect::<Vec<_>>();
                let core = cases.iter().any(|case| CORE.contains(case));
                (owed.to.clone(), cases, core)
            })
            .collect::<Vec<_>>();
        owed.sort_by_key(|(_, _, core)| *core);
        let count = owed.len() as u32;
        for (at, (to, cases, core)) in owed.into_iter().enumerate() {
            let wake = if core { self } else { reserved };
            let after = NUDGE_ROOM * (count - 1 - at as u32);
            let nudger = Wake {
                deadline: wake
                    .deadline
                    .checked_sub(after)
                    .unwrap_or_else(Instant::now),
                ..*wake
            };
            match nudger.sweep_nudge(state, path, &to, &mail_nudge()) {
                Ok(()) => {
                    println!("nudged: {to}");
                    state.unnudged.retain(|held| held.to != to);
                }
                Err(reason) => {
                    for case in cases {
                        if !failed.iter().any(|(failed, _)| *failed == case) {
                            failed.push((case, format!("the nudge to {to}: {reason}")));
                        }
                    }
                }
            }
        }
        if let Err(reason) = save_state(path, state) {
            eprintln!("wake: cannot save the sweep's state after its mail: {reason}");
        }
        (mailed, failed)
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

    /// Mail `to` without gc's nudge, which the caller makes, and return gc's
    /// reply.
    fn send_quietly(
        &self,
        to: &str,
        dedup: &str,
        subject: &str,
        body: &str,
    ) -> Result<Value, String> {
        self.post(to, dedup, subject, body, false)
    }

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
    fn follow(&self, sent: &Value, label: &str) -> Result<(), String> {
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
        let inbox = self.inbox("mayor")?;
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

    fn closed(&self, state: &mut State) -> Result<(), String> {
        let Some(after) = state.last_seq else {
            let seq = self.head()?;
            state.last_seq = Some(seq);
            state.last_at = Some(self.now()?);
            println!("seeded: bead.closed at {seq}");
            return Ok(());
        };
        let head = self.head()?;
        // A head below the cursor is a log replaced by hand, which the check
        // reads again from its start.
        let read = match head > after {
            true => self.read_after(after, head, |_| false)?,
            false => Read::default(),
        };
        let mut rigs = None;
        let mut incident = false;
        for event in &read.events {
            let seq = event["seq"].as_u64().expect("read events have a seq");
            if state.skip(seq, event) {
                continue;
            }
            if let Some((bead, merged)) = closed_of(event) {
                let listing = match &rigs {
                    Some(listing) => listing,
                    None => rigs.insert(crate::rigs::listing_or(self.city, || {
                        self.json(&["rig", "list", "--json"])
                    })?),
                };
                incident |= self.closed_incident(bead, seq, merged, listing, state)?;
            }
            state.handled(seq, event);
        }
        read.finish(after)?;
        if let Some(through) = state.last_seq.filter(|through| *through < head) {
            println!("behind: read through {through}, the head is {head}");
        }
        if !incident {
            println!("quiet: nothing stopped");
        }
        Ok(())
    }

    /// Whether the order has anything to do, for its condition trigger. The
    /// cursor moves past the events that end no build, so that the run, and
    /// the next check, read only from the first that may. A cursor far behind
    /// the head moves by what each check can read, until it catches up.
    fn due(&self, command: &Command, state: &mut State) -> Result<bool, String> {
        let Some(after) = state.last_seq else {
            // A first run seeds the cursor.
            return Ok(true);
        };
        if let Command::Sweep = command {
            return Ok(true);
        }
        let head = self.head()?;
        if head < after {
            // Gas City keeps sequence numbers across its own rotations, and
            // past every archive it keeps. A head below the cursor means the
            // log was replaced by hand: what it holds now is read from its
            // start, but for any event recorded no later than the last one
            // handled. gc reads after a sequence number above zero only, so
            // the log's first event is lost.
            state.since = state.last_at.clone().or(state.since.take());
            state.last_seq = Some(1);
            return Ok(true);
        }
        if head == after {
            return Ok(false);
        }
        let read = self.read_after(after, head, |event| closed_of(event).is_some())?;
        for event in &read.events {
            let seq = event["seq"].as_u64().expect("read events have a seq");
            if state.skip(seq, event) {
                continue;
            }
            if closed_of(event).is_some() {
                return Ok(true);
            }
            state.handled(seq, event);
        }
        read.finish(after)?;
        Ok(false)
    }

    /// The event head: the sequence number of the newest event.
    fn head(&self) -> Result<u64, String> {
        self.gc(&["events", "--seq"])?
            .trim()
            .parse::<u64>()
            .map_err(|_| "events --seq did not return a sequence number".into())
    }

    /// Read the events after `after`, of every kind, in order, until one
    /// reaches `head`, `stop` takes one, or the read's bound passes.
    ///
    /// gc's `--watch` lists the events after a sequence number from the head
    /// down, a page at a time, and prints none until it reaches the number:
    /// its cost grows with the gap, so a cursor further behind than one bound
    /// can read was never read again. gc's stream replays from the cursor up,
    /// so a read cut short by its bound still moves the cursor over what it
    /// read, and the next read goes on from there.
    fn read_after(
        &self,
        after: u64,
        head: u64,
        stop: impl Fn(&Value) -> bool,
    ) -> Result<Read, String> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("the wake's time ran out".into());
        }
        let bound = READ_BOUND.min(left);
        let mut args = vec!["--city".into(), self.city.as_os_str().to_owned()];
        let after_text = after.to_string();
        args.extend(
            ["events", "--follow", "--after", after_text.as_str()]
                .iter()
                .map(OsString::from),
        );
        let mut read = Read::default();
        let lines = process::run_lines(
            OsStr::new("gc"),
            &args,
            self.city,
            self.env,
            bound,
            |line| {
                if line.trim().is_empty() {
                    return ControlFlow::Continue(());
                }
                let event = serde_json::from_str::<Value>(line)
                    .ok()
                    .filter(|event| event["seq"].as_u64().is_some());
                let Some(event) = event else {
                    read.fault = Some("gc wrote a line that is not an event".into());
                    return ControlFlow::Break(());
                };
                let seq = event["seq"].as_u64().unwrap_or_default();
                let through = read.through().unwrap_or(after);
                if seq <= through {
                    return ControlFlow::Continue(());
                }
                // gc's stream leaves out an event the server cannot encode,
                // which no read of gc's can give. Waiting for it would stop
                // the cursor for good; the order's output names it instead.
                if seq > through + 1 {
                    let missing = match seq - through {
                        2 => format!("{}", through + 1),
                        _ => format!("{} to {}", through + 1, seq - 1),
                    };
                    println!("gap: gc's stream has no event {missing}");
                }
                let done = seq >= head || stop(&event);
                read.events.push(event);
                match done {
                    true => ControlFlow::Break(()),
                    false => ControlFlow::Continue(()),
                }
            },
        )
        .map_err(|error| error.to_string())?;
        if read.fault.is_none() {
            read.fault = match lines.ended {
                Ended::Stopped | Ended::Exited(0) => None,
                Ended::TimedOut if !read.events.is_empty() => {
                    // What was read stands; a stream that broke on the way
                    // says why, and the next read goes on.
                    let reason = gc_reason(&lines.stderr);
                    if reason != NO_REASON {
                        println!("cut short: {reason}");
                    }
                    None
                }
                Ended::TimedOut => Some(format!(
                    "no event arrived within {}s: {}",
                    bound.as_secs(),
                    gc_reason(&lines.stderr)
                )),
                Ended::Exited(code) => {
                    Some(format!("gc exited {code}: {}", gc_reason(&lines.stderr)))
                }
            };
        }
        Ok(read)
    }

    /// The time now, as an event's time is written.
    fn now(&self) -> Result<String, String> {
        Ok(Utc::now(self.env)
            .map_err(|_| "cannot read the current UTC time")?
            .to_string())
    }

    fn closed_incident(
        &self,
        bead: &Value,
        seq: u64,
        merged: bool,
        rigs: &Value,
        state: &mut State,
    ) -> Result<bool, String> {
        let root = match text(&bead["metadata"], "weforge.publish.caller_root") {
            Some(caller) if merged => {
                // The helper's merge is the build's when the build's root has
                // closed failed; while it is open, its own close reports it.
                let build = self.show(caller, rigs)?;
                if build["status"] != "closed" || build["metadata"]["gc.outcome"] != "fail" {
                    return Ok(false);
                }
                build
            }
            _ if merged => bead.clone(),
            _ => workflow::build_root(self, bead, rigs)?,
        };
        let id = text(&root, "id").ok_or("build root has no ID")?;
        let (store, rig) = rig_of(id, rigs)?;
        let case = if merged { "merged" } else { "failed" };
        let label = format!("build-{case} {rig}");
        let failure = (!merged).then(|| failure_of(&root));
        if let Some(failure) = &failure {
            // One failure of a build is one incident, whatever closes beneath
            // its root and whenever the Mayor reads its mail: a failure under
            // a root already mailed for that close folds into that mail. A
            // root closed again is a new failure. Beneath a root still open,
            // and at the close that follows, a failure folds only while the
            // mail is unread, for the build may have gone on since.
            let reported = failure.as_str() != OPEN && state.failed.get(id) == Some(failure);
            let last = state.last_mail.get(id).cloned();
            let nudged = last.is_some() && state.nudged_mail.get(id) == last.as_ref();
            // A failure folds into its mail, and the mail is nudged where no
            // nudge followed it and it is unread. An unread mail of an earlier
            // failure of the build takes a later one too.
            let fold = match &last {
                Some(_) if nudged && reported => Some(false),
                Some(last) if reported => Some(self.unread(last)?),
                Some(last) => self.unread(last)?.then_some(!nudged),
                None => reported.then_some(false),
            };
            if let Some(nudge) = fold {
                if nudge {
                    self.nudge(MAYOR, &label)?;
                    let last = last.unwrap();
                    state.nudged_mail.insert(id.to_owned(), last);
                } else {
                    println!("folded: {label}");
                }
                state.failed.insert(id.to_owned(), failure.clone());
                return Ok(true);
            }
        }
        let slug = workflow::slug(self, &root, rigs)?;
        let subject = format!(
            "{}: a build {case} in {rig}",
            slug.as_deref().unwrap_or("wake")
        );
        let mut body = format!(
            "A build {case} in {rig}.\nRead gc --city {} {} list",
            self.city.display(),
            bd(store).join(" ")
        );
        if let Some(slug) = slug {
            body.push_str(&format!(" --label {slug}"));
        }
        body.push('.');
        let incident = format!("{id}:{case}:{seq}");
        let digest = self.call("sha256sum", &[], Some(incident.as_bytes()), CALL_BOUND)?;
        let digest = digest.split_whitespace().next().unwrap_or("");
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("sha256sum did not return a SHA-256 digest".into());
        }
        let dedup = format!("weforge.wake.closed.{}", &digest[..12]);
        let sent = self.send(MAYOR, &dedup, &subject, &body)?;
        let message = text(&sent, "id").unwrap().to_owned();
        state.last_mail.insert(id.to_owned(), message.clone());
        if let Some(failure) = failure {
            state.failed.insert(id.to_owned(), failure);
        }
        println!("mailed: {label}");
        self.follow(&sent, &label)?;
        state.nudged_mail.insert(id.to_owned(), message);
        Ok(true)
    }

    /// Run a child within both its own bound and the remaining order budget.
    fn call(
        &self,
        program: &str,
        args: &[OsString],
        input: Option<&[u8]>,
        bound: Duration,
    ) -> Result<String, String> {
        self.call_allowing(program, args, input, &[], bound)
    }

    /// [`Self::call`], where the child's exit with a status among `allowed` is
    /// no failure.
    fn call_allowing(
        &self,
        program: &str,
        args: &[OsString],
        input: Option<&[u8]>,
        allowed: &[i32],
        bound: Duration,
    ) -> Result<String, String> {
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
        .map(|output| output.stdout)
        .map_err(|error| match gc_error(program, &error) {
            Some(line) => format!("gc exited {}: {line}", error.status),
            None => error.to_string(),
        })
    }

    /// A standing session's unread mail, under the inbox's longer bound.
    fn inbox(&self, name: &str) -> Result<Value, String> {
        let args = ["mail", "inbox", name, "--json"];
        serde_json::from_str(&self.gc_within(&args, INBOX_BOUND)?)
            .map_err(|_| "gc did not return JSON".into())
    }

    fn gc(&self, args: &[&str]) -> Result<String, String> {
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
        let value = self.json(&args)?;
        let value = match value {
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

/// What a read of the events after a cursor gave: the events, in order, and
/// why it could not read on, where it could not.
#[derive(Default)]
struct Read {
    events: Vec<Value>,
    fault: Option<String>,
}

impl Read {
    /// The last event read.
    fn through(&self) -> Option<u64> {
        self.events.last().and_then(|event| event["seq"].as_u64())
    }

    /// The read's failure, once the events it did read are handled.
    fn finish(&self, after: u64) -> Result<(), String> {
        match &self.fault {
            None => Ok(()),
            Some(fault) => Err(format!(
                "cannot read the events after {}: {fault}",
                self.through().unwrap_or(after)
            )),
        }
    }
}

/// gc's own word for why it failed: the last line of its standard error that
/// is gc's, as its configuration's warnings come first.
fn gc_reason(stderr: &str) -> String {
    gc_line(stderr).unwrap_or(NO_REASON).to_owned()
}

/// gc's own last line in `text`: gc writes its warnings before its error.
fn gc_line(text: &str) -> Option<&str> {
    text.lines()
        .map(str::trim)
        .rfind(|line| line.starts_with("gc ") || line.starts_with("gc:"))
}

const NO_REASON: &str = "gc gave no reason";

/// The error line of a gc that exited with a failing status, where it wrote
/// one, so that a reason, which is one line, is gc's error and not a warning.
fn gc_error<'a>(program: &str, error: &'a process::CommandError) -> Option<&'a str> {
    (program == "gc" && error.status > 0)
        .then(|| gc_line(&error.output))
        .flatten()
}

/// A `bead.closed` event's bead, and whether it may end a build, by
/// [`closed_case`]: `None` for any other event.
fn closed_of(event: &Value) -> Option<(&Value, bool)> {
    if event["type"] != "bead.closed" {
        return None;
    }
    let payload = event.get("payload")?;
    let bead = payload.get("bead").unwrap_or(payload);
    closed_case(bead).map(|merged| (bead, merged))
}

/// Whether a closed bead may end a build: `Some(true)` a merge, `Some(false)`
/// a failure, `None` neither.
///
/// A build merges when its root closes in success. A publish helper's root is
/// a build end too, when it merges after its build's root closed failed on a
/// park: that build's root never closes again, so the helper's close is the
/// only word of it.
fn closed_case(bead: &Value) -> Option<bool> {
    let metadata = &bead["metadata"];
    let merged = metadata["gc.outcome"] == "pass"
        && metadata["gc.kind"] == "workflow"
        && ["gc.root_bead_id", "gc.drain_control_id"]
            .iter()
            .all(|key| metadata.get(key).is_none());
    let failed = metadata["gc.outcome"] == "fail"
        && metadata.get("gc.attempt").is_none()
        && (metadata["gc.kind"] == "workflow" || metadata.get("gc.root_bead_id").is_some());
    (merged || failed).then_some(merged)
}

/// A failure beneath a root that is still open.
const OPEN: &str = "open";

/// Which failure of a build a failed close belongs to: its root's close, named
/// by the root's `closed_at`, or `open` while the root has not closed.
fn failure_of(root: &Value) -> String {
    if root["status"] != "closed" {
        return OPEN.into();
    }
    text(root, "closed_at").unwrap_or("closed").to_owned()
}

/// The sweep's quiet limit in seconds: `WEFORGE_WAKE_QUIET`, `<n>m` or `<n>s`,
/// or else the city's setting `from_file`, or else fifteen minutes. A variable
/// that is set, though empty, is read and refused.
fn quiet_limit(env: &Env, from_file: Option<&crate::settings::Span>) -> Result<u64, String> {
    const SHAPE: &str = "WEFORGE_WAKE_QUIET must be <n>m or <n>s";
    let from_file = from_file.map(crate::settings::Span::variable);
    let quiet = env
        .get(OsStr::new("WEFORGE_WAKE_QUIET"))
        .or(from_file.as_ref())
        .map(|value| value.to_str().ok_or("WEFORGE_WAKE_QUIET is not text"))
        .transpose()?
        .unwrap_or("15m");
    let (digits, multiplier) = match (quiet.strip_suffix('m'), quiet.strip_suffix('s')) {
        (Some(digits), _) => (digits, 60),
        (_, Some(digits)) => (digits, 1),
        _ => return Err(SHAPE.into()),
    };
    digits
        .parse::<u64>()
        .ok()
        .filter(|_| digits.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|n| n.checked_mul(multiplier))
        .ok_or_else(|| SHAPE.into())
}

/// The open mail among `mail` that is addressed to `name`.
fn addressed<'a>(mail: &'a [Value], name: &str) -> Vec<&'a Value> {
    mail.iter()
        .filter(|row| text(row, "assignee") == Some(name))
        .collect()
}

/// Whether an open mail bead is unread: reading it adds the label `read` and
/// leaves the bead open.
fn is_unread(row: &Value) -> bool {
    !row["labels"]
        .as_array()
        .is_some_and(|labels| labels.iter().any(|label| label == "read"))
}

/// The dedup keys among open mail beads.
fn keys_of(rows: &[&Value]) -> HashSet<String> {
    rows.iter()
        .filter_map(|message| text(&message["metadata"], "mail.dedup_key"))
        .map(str::to_owned)
        .collect()
}

/// The unread mail among a session's open mail beads, in the shape of `gc
/// mail inbox <name> --json`: Gas City's inbox is the open message beads
/// assigned to the session that carry no `read` label, each from the sender
/// its metadata names. Marking a mail read adds the label and leaves the bead
/// open.
fn unread_of(rows: &[&Value]) -> Value {
    let messages = rows
        .iter()
        .filter(|row| is_unread(row))
        .map(|row| {
            serde_json::json!({
                "id": row["id"],
                "from": row["metadata"]["from"],
                "created_at": row["created_at"],
                "read": false,
            })
        })
        .collect::<Vec<_>>();
    serde_json::json!({ "messages": messages })
}

/// The slugs of the lines whose epic carries a capacity hold.
fn held_slugs(stores: &Stores) -> HashSet<&str> {
    holds(stores).into_iter().map(|(slug, _)| slug).collect()
}

/// The slugs of the lines whose hold is the operator's, by what its reason
/// opens with, in order. The Mayor lifts its own holds and brings these to
/// the liaison.
fn operator_holds(stores: &Stores) -> Vec<&str> {
    let mut slugs: Vec<_> = holds(stores)
        .into_iter()
        .filter(|(_, reason)| Owner::of(reason).0 == Some(Owner::Operator))
        .map(|(slug, _)| slug)
        .collect();
    slugs.sort_unstable();
    slugs
}

/// The lines whose epic carries a capacity hold, each with its reason.
fn holds(stores: &Stores) -> Vec<(&str, &str)> {
    stores
        .city
        .iter()
        .filter(|epic| epic["issue_type"] == "epic")
        .filter_map(|epic| {
            let reason = text(&epic["metadata"], "weforge.capacity.hold")?;
            let mut slugs = epic["labels"]
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .filter(|label| !label.is_empty() && !label.contains(':'));
            let slug = slugs.next()?;
            slugs.next().is_none().then_some((slug, reason))
        })
        .collect()
}

fn text<'a>(value: &'a Value, name: &str) -> Option<&'a str> {
    value
        .get(name)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
}

/// A session row's `last_active`. Asleep rows have no live overlay and may carry
/// Go's zero time, which means no recorded activity and is older than any limit.
fn last_active(session: &Value) -> Option<Utc> {
    let at = text(session, "last_active")?;
    if at == "0001-01-01T00:00:00Z" {
        Some(Utc(0))
    } else {
        Utc::parse(at).ok()
    }
}

/// Where a hand's session is in its life, by the state Gas City lists.
#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Reserved or being created: not started yet, and so not gone. A state
    /// the wake does not know is read so too, for a hand is never called gone
    /// on a state that may mean it lives.
    Starting,
    /// Running, or dormant with its conversation kept.
    Live,
    /// Stopped: suspended, drained, archived, quarantined or failed.
    Stopped,
}

/// What a session that waits on a prompt is, which says whom the prompt is
/// told to (Decision 18's table) and what `prompt list` calls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Mayor,
    Liaison,
    /// A hand whose charge's record says it works alone.
    HandAlone,
    /// A hand whose charge's record says a person works in it.
    HandWithPerson,
    /// A hand with no bead, or whose record cannot be read.
    HandUncharged,
    PoolWorker,
}

impl Kind {
    /// The name `prompt list` prints.
    fn name(self) -> &'static str {
        match self {
            Kind::Mayor => "mayor",
            Kind::Liaison => "liaison",
            Kind::HandAlone => "hand-alone",
            Kind::HandWithPerson => "hand-with-person",
            Kind::HandUncharged => "hand-uncharged",
            Kind::PoolWorker => "pool-worker",
        }
    }

    /// Whom a prompt in such a session is told to, and the least seconds
    /// between two mails of it where it is repeated: the Mayor for a session
    /// that works alone (a pool worker, a hand whose record says so) and for
    /// the liaison's; the liaison for the Mayor's own and for a hand a person
    /// works in or that has no readable record, whose prompt only the operator
    /// answers and so comes back no oftener than every six hours.
    fn owner(self) -> (&'static str, Option<u64>) {
        match self {
            Kind::Liaison | Kind::HandAlone | Kind::PoolWorker => (MAYOR, None),
            Kind::Mayor => (LIAISON, None),
            Kind::HandWithPerson | Kind::HandUncharged => (LIAISON, Some(SIX_HOURS)),
        }
    }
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

/// Whether a hand's bead waits on what the store records: its own status is
/// blocked, or a bead among `open` blocks it. `gc bd list` gives each edge from
/// the bead it lists; an external reference is never among `open`.
fn waits_on_store(bead: &Value, open: &HashSet<&str>) -> bool {
    bead["status"] == "blocked" || blocked_by(bead, open)
}

/// Whether a bead among `open` blocks `bead`.
fn blocked_by(bead: &Value, open: &HashSet<&str>) -> bool {
    bead["dependencies"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|edge| {
            edge["type"] == "blocks"
                && (edge.get("issue_id").is_none() || edge["issue_id"] == bead["id"])
                && text(edge, "depends_on_id").is_some_and(|on| open.contains(on))
        })
}

fn session_phase(state: Option<&str>) -> Phase {
    match state {
        Some("active" | "awake" | "asleep") => Phase::Live,
        Some(
            "suspended" | "draining" | "drained" | "archived" | "quarantined" | "failed-create"
            | "closed",
        ) => Phase::Stopped,
        _ => Phase::Starting,
    }
}

/// Whether a session runs now: Gas City lists it active or awake, or in a
/// state the wake does not know, which may mean it lives. One asleep or
/// stopped does not run.
fn runs(session: &Value) -> bool {
    let state = text(session, "state");
    match session_phase(state) {
        Phase::Starting => true,
        Phase::Live => state != Some("asleep"),
        Phase::Stopped => false,
    }
}

/// Whether `bead` is assigned to `session`, by the session's ID, its
/// session name or its alias: a pool worker's work names its ID, a hand's its
/// alias.
fn assigned_to(session: &Value, bead: &Value) -> bool {
    text(bead, "assignee").is_some_and(|assignee| {
        ["id", "session_name", "alias"]
            .into_iter()
            .any(|field| text(session, field) == Some(assignee))
    })
}

/// Whether the claim on `bead` has a lease that has not run out at `now`. A
/// bead with no lease, or one that cannot be read, has none current.
fn lease_current(bead: &Value, now: Utc) -> bool {
    text(bead, "lease_expires_at")
        .and_then(|at| Utc::parse(at).ok())
        .is_some_and(|at| at.since(now) > 0)
}

/// Whether a step in progress is attended: its claim's lease is current, or
/// an open session that runs holds it.
fn attended(bead: &Value, sessions: &[Value], now: Utc) -> bool {
    lease_current(bead, now)
        || sessions.iter().any(|session| {
            session["closed"] == false && assigned_to(session, bead) && runs(session)
        })
}

/// The open session a charge names. A rig's hand is listed under its rig's
/// prefix, `<rig>/<name>`; a charge recorded without it names the one open
/// session so listed, when no session has the charge's alias exactly.
fn hand_session<'a>(sessions: &'a [Value], alias: &str) -> Option<&'a Value> {
    let open = || sessions.iter().filter(|s| s["closed"] == false);
    if let Some(exact) = open().find(|s| text(s, "alias") == Some(alias)) {
        return Some(exact);
    }
    if alias.contains('/') {
        return None;
    }
    let mut prefixed = open().filter(|s| {
        text(s, "alias")
            .and_then(|listed| listed.split_once('/'))
            .is_some_and(|(_, name)| name == alias)
    });
    match (prefixed.next(), prefixed.next()) {
        (Some(only), None) => Some(only),
        _ => None,
    }
}

/// Run a wake: 0 handled or busy, 1 operational failure, 2 invalid arguments.
/// With `due`: 0 when the order has work, or when the check failed, so that a
/// failure shows in the order's run rather than silencing it; 1 when it has
/// none, or another wake holds the state.
pub fn run(args: Args, env: &Env) -> i32 {
    if args.due {
        return match check(args, env) {
            Ok(true) => 0,
            Ok(false) => 1,
            Err(Fault::Refused(message) | Fault::Failed(message)) => {
                eprintln!("wake: {message}");
                0
            }
        };
    }
    match wake(args, env) {
        Ok(()) => 0,
        Err(Fault::Refused(message)) => {
            eprintln!("wake: {message}");
            2
        }
        Err(Fault::Failed(message)) => {
            eprintln!("wake: {message}");
            1
        }
    }
}

/// The condition check: whether the order has work, under the state lock.
fn check(args: Args, env: &Env) -> Result<bool, Fault> {
    let deadline = Instant::now() + CHECK_BUDGET;
    let city = city_of(args.city, env)?;
    // While the city starts nothing is due, and the cursor stays where it is.
    if city_ready(&city, env) == Readiness::NotYet {
        return Ok(false);
    }
    let file = state_file(&args.command);
    let dir = state::city_dir(&city);
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let Some(_lock) = lock(&dir.join(format!("{file}.lock")), CHECK_LOCK_WAIT)? else {
        // A run holds it; whatever it leaves, the next check reads.
        return Ok(false);
    };
    state::adopt(&city, file)
        .map_err(|error| format!("cannot take up the wake's earlier state: {error}"))?;
    let path = dir.join(file);
    let mut state = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<State>(&bytes).ok())
        .unwrap_or_default();
    let before = (state.last_seq, state.since.clone());
    let wake = Wake {
        city: &city,
        env,
        deadline,
    };
    let due = wake.due(&args.command, &mut state);
    if (state.last_seq, state.since.clone()) != before {
        save_state(&path, &state)?;
    }
    Ok(due?)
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

fn state_file(command: &Command) -> &'static str {
    match command {
        Command::Closed => "wake-closed.json",
        Command::Sweep => "wake-sweep.json",
        Command::Doctor => "wake-doctor.json",
    }
}

fn wake(args: Args, env: &Env) -> Result<(), Fault> {
    let deadline = Instant::now()
        + match args.command {
            Command::Doctor => DOCTOR_BUDGET,
            _ => BUDGET,
        };
    let city = city_of(args.city, env)?;
    if city_ready(&city, env) == Readiness::NotYet {
        return match skip_for_start("wake", env) {
            0 => Ok(()),
            _ => Err(Fault::Failed("cannot declare the skipped run".into())),
        };
    }
    let dir = state::city_dir(&city);
    let file = state_file(&args.command);
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let path = dir.join(file);
    let Some(_lock) = lock(&dir.join(format!("{file}.lock")), LOCK_WAIT)? else {
        println!("busy: another wake holds the state lock");
        return Ok(());
    };
    state::adopt(&city, file)
        .map_err(|error| format!("cannot take up the wake's earlier state: {error}"))?;
    // The lock remains alive until after the rename, including on a send failure.
    let mut state = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<State>(&bytes).ok())
        .unwrap_or_default();
    let wake = Wake {
        city: &city,
        env,
        deadline,
    };
    let result = match args.command {
        Command::Closed => wake.closed(&mut state),
        Command::Sweep => wake.sweep(&mut state, &path),
        Command::Doctor => wake.doctor(&mut state, &path),
    };
    if (state.last_seq.is_some() || matches!(args.command, Command::Sweep))
        && let Err(message) = save_state(&path, &state)
    {
        if let Err(reason) = &result {
            eprintln!("wake: {reason}");
        }
        return Err(Fault::Failed(message));
    }
    result.map_err(Fault::Failed)
}

/// The words of a nudge that follows a mail of the pack's.
fn mail_nudge() -> String {
    format!("You have mail from {ORDER_MAIL_SENDER}")
}

/// Atomically replace state under the caller's lock, including pending episodes.
fn save_state(path: &Path, state: &State) -> Result<(), String> {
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

/// The mail's words for a scratch share at `dir` filled as `fill`, or none
/// below [`SCRATCH_TELL_AT`] percent.
fn scratch_words(dir: &Path, fill: Fill) -> Option<String> {
    let percent = fill.percent();
    if percent < SCRATCH_TELL_AT {
        return None;
    }
    let gib = |bytes: u64| bytes as f64 / f64::from(1u32 << 30);
    Some(format!(
        "The scratch share at {dir} is {percent} percent full: {used:.1} GiB in use, {free:.1} GiB free. Writes there fail when it is full.\nFind its largest holders with du -sh {dir}/*, ask the owner of each live one to trim it, and run gc weforge-method close sweep, which removes what a closed change keeps there.",
        dir = dir.display(),
        used = gib(fill.used),
        free = gib(fill.available),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_alert_read_still_saves_the_liaisons_turn_before_the_sweep_ends() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let wake = Wake {
            city: dir.path(),
            env: &Env::new(),
            deadline: Instant::now() + Duration::from_secs(5),
        };
        let sweep = Sweep {
            now: Utc::parse("2026-11-11T06:00:00Z").unwrap(),
            quiet: 900,
            rigs: Ok(Value::Null),
            sessions: Ok(vec![]),
            beads: Err("unused".into()),
            mail: Err("unused".into()),
            open: Err("Mayor inbox unavailable".into()),
            liaison_open: Ok(HashSet::new()),
            unread: HashMap::new(),
            case: Cell::new("owed"),
            due: RefCell::new(vec![]),
        };
        // One of two nudged messages was read. Even if the alert cannot
        // be filed, persist which mail the liaison still owes a turn.
        let mut state = State::default();
        state
            .owed
            .insert(LIAISON.into(), vec!["read".into(), "due".into()]);
        save_state(&path, &state).unwrap();
        let session = serde_json::json!({"alias":LIAISON,"last_active":"0001-01-01T00:00:00Z"});
        let inbox = serde_json::json!({"messages":[
            {"id":"due","from":MAYOR,"created_at":"2026-11-11T05:30:00Z"}
        ]});
        let error = wake
            .owed_turn(&mut state, &path, &sweep, LIAISON, &session, &inbox)
            .unwrap_err();
        assert!(error.contains("Mayor inbox unavailable"), "{error}");
        let saved: State = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(saved.owed[LIAISON], ["due"]);
    }

    #[test]
    fn the_share_is_told_from_seventy_percent() {
        let dir = Path::new("/scratch");
        let gib = 1u64 << 30;
        assert_eq!(
            scratch_words(
                dir,
                Fill {
                    used: 17 * gib,
                    available: 8 * gib
                }
            ),
            None
        );
        let words = scratch_words(
            dir,
            Fill {
                used: 18 * gib,
                available: 7 * gib,
            },
        )
        .unwrap();
        assert!(
            words.starts_with(
                "The scratch share at /scratch is 72 percent full: 18.0 GiB in use, 7.0 GiB free."
            ),
            "{words}"
        );
        assert!(words.contains("du -sh /scratch/*"), "{words}");
        assert!(words.contains("gc weforge-method close sweep"), "{words}");
    }
}

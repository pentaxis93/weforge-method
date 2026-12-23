//! The watchdog: the pack order that reaches the operator when the Mayor
//! cannot act, and reaches the Mayor when an order keeps failing, since a
//! failing order cannot report its own failure.
//!
//! Each run evaluates the city's conditions in order, prints one line for
//! each, and pings the dead-man's check: success when every condition holds,
//! `/fail` with the failed conditions' reasons when one does not. A condition
//! the watchdog cannot evaluate has failed; it raises no error of its own to
//! the operator. The check's URL is a secret, read from the file
//! `WEFORGE_WATCHDOG_CITY_PING`, or else the settings file, names, by the
//! channel's carrier, and never printed.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use regex::Regex;
use serde_json::{Map, Value};

use crate::ORDER_MAIL_SENDER;
use crate::channel::carrier::{self, Carrier, Healthchecks, read_ping_file};
use crate::channel::message::{Proposal, Rendering, render_reminder};
use crate::channel::store::{Bead, Comment, Store, StoreError};
use crate::channel::{
    self, ACKNOWLEDGED_AT, CLOSED_BY, DEADLINE, DELIVERED_BY, PASSED_MAILED_AT, PINGED_AT,
    REMIND_AT, REMINDED_AT, REPORTED_THROUGH, SENT_AT, WAITS,
};
use crate::clock::{self, Utc};
use crate::events::{self, Cursor};
use crate::process::{CommandError, Output, run_bounded};
use crate::settings::{self, Settings, Span};
use crate::supervisor_api::{Readiness, city_ready, skip_for_start};

/// The variable that names the file holding the dead-man's ping URL.
pub const PING_VARIABLE: &str = "WEFORGE_WATCHDOG_CITY_PING";

/// What the run may take, within the order's four-minute timeout.
const BUDGET: Duration = Duration::from_secs(210);
/// What the conditions leave of the budget for the dead-man's ping: one full
/// `curl` attempt (`--max-time 30`).
const PING_RESERVE: Duration = Duration::from_secs(30);
/// The least a store, `gc` or carrier call is started with: one that would be
/// killed a moment after it started is not run.
const CALL_FLOOR: Duration = Duration::from_secs(5);
/// How long one `gc` command that reads a session, mail or an order may take.
const READ_BOUND: Duration = Duration::from_secs(45);
/// How long the store may take to answer.
const STORE_BOUND: Duration = Duration::from_secs(60);

/// A message to the Mayor unread for longer than this fails the Mayor's
/// condition.
const MAIL_LIMIT_SECS: i64 = 60 * 60;
/// A turn owed to the Mayor for longer than this fails the Mayor's condition:
/// the sweep nudged at 2 minutes and restarted it at 15, and it has taken no
/// turn since.
const OWED_LIMIT_SECS: i64 = 30 * 60;

/// The variable that sets how long the sweep may go without a completed run
/// before condition 4 fails: a duration in `<n>m`. The Mayor may lower it once
/// a week of the sweep's runs is on record.
pub const SWEEP_LIMIT_VARIABLE: &str = "WEFORGE_WATCHDOG_SWEEP_LIMIT";
const DEFAULT_SWEEP_LIMIT_SECS: i64 = 60 * 60;
/// The file in which the wake's sweep keeps its state, and the field of it that
/// holds when a run last completed its core cases.
const SWEEP_STATE_FILE: &str = "wake-sweep.json";
const SWEEP_LAST_COMPLETE: &str = "last_complete";

/// The variable that sets how long a running liaison has to take a proposal
/// before the watchdog delivers it: a duration in `<n>s`, `<n>m` or `<n>h`.
pub const LIAISON_BOUND_VARIABLE: &str = "WEFORGE_WATCHDOG_LIAISON_BOUND";
/// The bound when the variable is unset, and when it cannot be read.
const DEFAULT_LIAISON_BOUND_SECS: i64 = 15 * 60;

/// A proposal that waits is reminded of this often.
const WAITING_REMINDER_SECS: i64 = 72 * 60 * 60;

/// How far before the last run the scan of closed escalations starts, and
/// how far back it reaches when there was no last run.
const SCAN_OVERLAP_SECS: u64 = 10 * 60;
const SCAN_REACH_SECS: u64 = 7 * 24 * 60 * 60;

/// What condition 5 says when its count of an order's runs cannot be kept.
const ORDERS_UNKEPT: &str = "the watchdog keeps no state to count an order's runs";

/// What condition 4 says when the time of its first run, from which it waits
/// for the sweep's first completed run, cannot be kept.
const SWEEP_UNKEPT: &str =
    "the watchdog keeps no state to wait for the sweep's first completed run";

/// An order whose last runs all failed, this many or more, is mailed to the
/// Mayor: upstream's threshold, which counts two in a row as a plausible
/// transient (`gc doctor`'s `order-outcome-healthy`).
const STREAK: u64 = 3;
/// A failure this soon after a controller start, or sooner, is not counted:
/// upstream's grace for exec orders dispatched before the pack is staged.
const START_GRACE_SECS: i64 = 10 * 60;
/// A streak whose last failure is older than this is dropped: its order has
/// recorded no outcome since, as one renamed or removed while it failed. A
/// weekly order that fails every week still keeps its streak.
const STREAK_REACH_SECS: i64 = 30 * 24 * 60 * 60;
/// The order the dead-man's check watches: its own failures are left to it.
const OWN_ORDER: &str = "watchdog";
const ORDER_COMPLETED: &str = "order.completed";
const ORDER_FAILED: &str = "order.failed";
const CONTROLLER_STARTED: &str = "controller.started";

const STATE_FILE: &str = "watchdog.json";
const MAYOR_DOWN_SINCE: &str = "mayor_down_since";
const LAST_RUN: &str = "last_run";
const LAST_LINES: &str = "last_lines";
const FIRST_RUN: &str = "first_run";
const ORDERS: &str = "orders";

const RAN_OUT: &str = "not evaluated: the run's time ran out";

type Env = HashMap<OsString, OsString>;

/// What a condition found.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Verdict {
    /// It holds, with a note when there is something to say.
    Held(Option<String>),
    /// It fails, for these reasons, the first first.
    Failed(Vec<String>),
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Verdict::Held(None) => f.write_str("held"),
            Verdict::Held(Some(note)) => write!(f, "held: {note}"),
            Verdict::Failed(reasons) => write!(f, "failed: {}", reasons.join("; ")),
        }
    }
}

/// Why a `gc` command gave no answer.
enum Fault {
    /// The run's time was spent before the command could start.
    RanOut,
    Command(CommandError),
}

/// The city, the clock and the run's budget: what a condition reads with.
struct Watch<'a> {
    city: &'a Path,
    env: &'a Env,
    now: Utc,
    deadline: Instant,
    /// The city's settings file.
    settings: &'a Settings,
}

impl Watch<'_> {
    /// What is left of the time the conditions may take.
    fn left(&self) -> Duration {
        self.deadline.saturating_duration_since(Instant::now())
    }

    /// `gc --city <city> <args>`, within `bound` and what is left of the run.
    fn gc(&self, args: &[&str], bound: Duration) -> Result<Output, Fault> {
        let left = self.left();
        if left < CALL_FLOOR {
            return Err(Fault::RanOut);
        }
        let mut full: Vec<OsString> = vec!["--city".into(), self.city.as_os_str().to_owned()];
        full.extend(args.iter().map(OsString::from));
        run_bounded(
            OsStr::new("gc"),
            &full,
            self.city,
            self.env,
            &[],
            None,
            bound.min(left),
        )
        .map_err(Fault::Command)
    }

    /// [`Watch::gc`] for a command that answers JSON.
    fn gc_json(&self, args: &[&str]) -> Result<Value, String> {
        let command = format!("gc {}", args.join(" "));
        let output = self.gc(args, READ_BOUND).map_err(|fault| match fault {
            Fault::RanOut => RAN_OUT.to_string(),
            Fault::Command(error) => describe(&command, &error),
        })?;
        serde_json::from_str(&output.stdout).map_err(|_| format!("`{command}` did not answer JSON"))
    }
}

/// A command's failure in one line that names it.
fn describe(command: &str, error: &CommandError) -> String {
    let said = first_line(&error.output);
    if said.is_empty() {
        format!("`{command}` exited {}", error.status)
    } else {
        format!("`{command}`: {said}")
    }
}

fn first_line(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
}

/// What the watchdog keeps between runs: an object in `watchdog.json` in the
/// pack's own directory for the city, which no move of the pin changes; fields
/// this run does not know are kept. Where the state cannot be kept (a file
/// that cannot be written) a run cannot wait for a second sighting, and
/// [`run`] does not ask it to.
struct State {
    path: PathBuf,
    fields: Map<String, Value>,
}

impl State {
    fn load(city: &Path) -> State {
        // A copy an earlier pin's directory holds is taken up once; one that
        // cannot be is a state lost, as a file that cannot be read is.
        if let Err(error) = crate::state::adopt(city, STATE_FILE) {
            eprintln!("the watchdog's earlier state was not taken up: {error}");
        }
        let path = crate::state::city_dir(city).join(STATE_FILE);
        let fields = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|value| match value {
                Value::Object(fields) => Some(fields),
                _ => None,
            })
            .unwrap_or_default();
        State { path, fields }
    }

    /// When the last run that attended every escalation began.
    fn last_run(&self) -> Option<Utc> {
        self.fields
            .get(LAST_RUN)
            .and_then(Value::as_str)
            .and_then(|text| Utc::parse(text).ok())
    }

    /// Write the state; on failure, why, and the failure is printed to
    /// standard error.
    fn save(&self) -> Result<(), String> {
        let path = &self.path;
        let write = || -> std::io::Result<()> {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            let staged = path.with_extension("json.new");
            fs::write(&staged, Value::Object(self.fields.clone()).to_string())?;
            fs::rename(&staged, path)
        };
        write().map_err(|error| {
            let why = format!("the state file {} was not written: {error}", path.display());
            eprintln!("{why}");
            why
        })
    }
}

/// Run the watchdog in `env` and return the exit status: 0 when the
/// dead-man's ping was taken, 1 when it was not or could not be sent, 2 when
/// there is no city.
pub fn run(env: &Env) -> i32 {
    let started = Instant::now();
    let Some(city) = env
        .get(OsStr::new("GC_CITY"))
        .filter(|city| !city.is_empty())
        .map(PathBuf::from)
    else {
        eprintln!("no city: give --city or set GC_CITY");
        return 2;
    };
    if city_ready(&city, env) == Readiness::NotYet {
        return skip_for_start("watchdog", env);
    }
    let now = match clock::now(env) {
        Ok(now) => now,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    let settings = settings::load_or_report(&city);
    let watch = Watch {
        city: &city,
        env,
        now,
        deadline: started + BUDGET - PING_RESERVE,
        settings: &settings,
    };
    let mut state = State::load(&city);

    // Conditions 1 and 3 both read the open escalations; they are read once.
    let beads = Store::new(&city, env).within(watch.deadline, CALL_FLOOR);
    let open = beads.open_escalations();
    // Conditions 1 and 3 both read the sessions; they are read once. A read
    // that failed is no liaison.
    let sessions = sessions(&watch);
    let liaison = sessions
        .as_ref()
        .is_ok_and(|rows| crate::standing::running(rows, "liaison").is_some());
    let (mayor, first_seen) = mayor(&watch, &mut state, &open, &sessions);
    let store_answers = store(&watch);
    let escalations = escalations(&watch, &state, &beads, &open, liaison);
    // The scan of closed escalations starts from the last run that attended
    // them all, so that one it could not read is read again.
    if escalations == Verdict::Held(None) {
        state.fields.insert(LAST_RUN.into(), now.to_string().into());
    }
    let (sweep, waiting) = sweep(&watch, &mut state);
    let (orders, counted) = orders(&watch, &mut state);
    let mut conditions = [
        ("1", "The Mayor", mayor),
        ("2", "The store", store_answers),
        ("3", "The escalations", escalations),
        ("4", "The sweep", sweep),
        ("5", "The orders", orders),
    ];
    let lines: Vec<String> = conditions
        .iter()
        .map(|(number, name, verdict)| format!("{number}. {name}: {verdict}"))
        .collect();
    state.fields.insert(
        LAST_LINES.into(),
        serde_json::json!({"at": now.to_string(), "lines": lines}),
    );
    // Save the diagnostics before the ping. A first sighting is a wait only
    // when it was kept; if saving fails, report that failure instead.
    // Condition 5 counts an order's runs across runs: a count it cannot keep
    // would start again at the log's end each time and never reach a streak.
    if let Err(why) = state.save() {
        // A grace for the sweep is a wait only when its first run was kept:
        // else each run starts it again, and a sweep that never completes is
        // never seen to.
        if waiting {
            let sweep = &mut conditions[3].2;
            *sweep = Verdict::Failed(vec![format!("{SWEEP_UNKEPT} ({why})")]);
        }
        if let Some(down) = first_seen {
            let mayor = &mut conditions[0].2;
            *mayor = unkept(mayor.clone(), &down, &why);
        }
        if counted {
            let orders = &mut conditions[4].2;
            let mut reasons = vec![format!("{ORDERS_UNKEPT} ({why})")];
            if let Verdict::Failed(others) = orders.clone() {
                reasons.extend(others);
            }
            *orders = Verdict::Failed(reasons);
        }
    }
    let mut failures: Vec<&str> = Vec::new();
    for (number, name, verdict) in &conditions {
        println!("{number}. {name}: {verdict}");
        if let Verdict::Failed(reasons) = verdict {
            failures.extend(reasons.iter().map(String::as_str));
        }
    }

    let file = settings::integration(env, PING_VARIABLE, settings.watchdog.city_ping.as_ref());
    ping(env, file, &failures, started + BUDGET)
}

/// What the sweep's state says of the activity of the standing session `name`
/// apart from nudges, which is nothing where it says nothing.
fn activity(watch: &Watch, name: &str) -> crate::standing::Activity {
    let path = crate::state::city_dir(watch.city).join(SWEEP_STATE_FILE);
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|mut state| serde_json::from_value(state["activity"][name].take()).ok())
        .unwrap_or_default()
}

/// Condition 1 when the Mayor's session was found down for the first time and
/// the state could not be kept: it cannot wait a run for a second sighting, so
/// it fails at once, the Mayor's state first.
fn unkept(mayor: Verdict, down: &str, why: &str) -> Verdict {
    let mut reasons = vec![format!(
        "{down}, and the watchdog keeps no state to wait a run ({why})"
    )];
    if let Verdict::Failed(others) = mayor {
        reasons.extend(others);
    }
    Verdict::Failed(reasons)
}

/// The dead-man's ping: success when nothing failed, else `/fail` with the
/// reasons, one on each line.
fn ping(env: &Env, file: Option<PathBuf>, failures: &[&str], deadline: Instant) -> i32 {
    // A city that names no dead-man's check has none to ping, and no fault.
    let Some(file) = file else {
        return 0;
    };
    let check = Healthchecks {
        ping_file: file,
        env: env.clone(),
        pause: carrier::PAUSE,
        deadline: Some((deadline, Duration::ZERO)),
    };
    let sent = if failures.is_empty() {
        check.up()
    } else {
        check.down(&failures.join("\n"))
    };
    match sent {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("the dead-man's {error}");
            1
        }
    }
}

/// Condition 1: the Mayor's session is active, no mail to the Mayor from
/// another sender has waited past an hour, and no proposal that passed has
/// stayed open past an hour since the Mayor was told. With the verdict, the
/// Mayor's state when this run is the first to find it down: [`run`] fails the
/// condition on it at once when the state cannot be kept.
fn mayor(
    watch: &Watch,
    state: &mut State,
    open: &Result<Vec<Bead>, StoreError>,
    sessions: &Result<Vec<Value>, String>,
) -> (Verdict, Option<String>) {
    let mut reasons = Vec::new();
    let mut note = None;
    let mut first_seen = None;
    match sessions.as_deref().map(session).map_err(String::as_str) {
        Ok(None) => {
            state.fields.remove(MAYOR_DOWN_SINCE);
        }
        Ok(Some(down)) => {
            if state.fields.contains_key(MAYOR_DOWN_SINCE) {
                reasons.push(down);
            } else {
                state
                    .fields
                    .insert(MAYOR_DOWN_SINCE.into(), watch.now.to_string().into());
                note = Some(format!("{down} (first seen)"));
                first_seen = Some(down);
            }
        }
        Err(reason) => reasons.push(reason.to_string()),
    }
    match inbox(watch) {
        Ok(inbox) => {
            let counted = unread(watch, &inbox);
            let readable = counted.is_ok();
            match counted {
                Ok(0) => {}
                Ok(1) => reasons.push("1 message to the Mayor unread past 60 minutes".into()),
                Ok(count) => reasons.push(format!(
                    "{count} messages to the Mayor unread past 60 minutes"
                )),
                Err(reason) => reasons.push(reason),
            }
            // A turn owed is the sign of a stuck Mayor, which the sweep nudged
            // and restarted before this. A Mayor that does not run is already
            // told above.
            let row = sessions
                .as_deref()
                .ok()
                .and_then(|rows| crate::standing::running(rows, "mayor"));
            if let Some(row) = row.filter(|_| readable) {
                match crate::standing::owed(row, &inbox, &activity(watch, "mayor"), watch.now) {
                    Ok(Some(owed)) if owed.age as i64 > OWED_LIMIT_SECS => reasons.push(format!(
                        "a mail to the Mayor has been owed a turn for {} minutes",
                        owed.age / 60
                    )),
                    Ok(_) => {}
                    Err(reason) => reasons.push(reason),
                }
            }
        }
        Err(reason) => reasons.push(reason),
    }
    match open {
        Ok(beads) => {
            for bead in beads {
                if let Some(mailed) = bead.meta_time(PASSED_MAILED_AT) {
                    let ago = watch.now.since(mailed);
                    if ago > MAIL_LIMIT_SECS {
                        reasons.push(format!(
                            "a proposal for {} passed {} minutes ago and is still open",
                            slug_of(bead),
                            ago / 60
                        ));
                    }
                }
            }
        }
        Err(StoreError::OutOfTime) => reasons.push(RAN_OUT.into()),
        Err(_) => reasons.push("the open escalations could not be read".into()),
    }
    reasons.dedup();
    let verdict = if reasons.is_empty() {
        Verdict::Held(note)
    } else {
        Verdict::Failed(reasons)
    };
    (verdict, first_seen)
}

/// The rows of `gc session list --json`.
fn sessions(watch: &Watch) -> Result<Vec<Value>, String> {
    let listing = watch.gc_json(&["session", "list", "--json"])?;
    listed(&listing, "sessions")
        .map(<[Value]>::to_vec)
        .ok_or_else(|| "`gc session list --json` listed no sessions".into())
}

/// The list a field of gc's JSON holds. gc may print an empty list as `[]` or
/// as `null`, as 1.5.2 prints an empty inbox's messages; both are empty.
/// `None` when the field is missing or holds something else, which is a fault
/// of gc.
fn listed<'a>(value: &'a Value, field: &str) -> Option<&'a [Value]> {
    match value.get(field)? {
        Value::Array(list) => Some(list),
        Value::Null => Some(&[]),
        _ => None,
    }
}

/// Whether the Mayor's session is down: `None` when it is active, else what
/// stands in its place.
fn session(sessions: &[Value]) -> Option<String> {
    // By the alias first: a session another agent's template names is the
    // Mayor's only where none holds the alias.
    let mut mayors: Vec<&Value> = sessions
        .iter()
        .filter(|session| session["alias"] == "mayor")
        .collect();
    if mayors.is_empty() {
        mayors = sessions
            .iter()
            .filter(|session| {
                session["template"]
                    .as_str()
                    .is_some_and(crate::standing::is_mayor_template)
            })
            .collect();
    }
    if mayors
        .iter()
        .any(|session| session["state"] == "active" && session["closed"] != true)
    {
        return None;
    }
    // A session still open is the Mayor's present state; a closed one is all
    // there is when no other is listed.
    let present = mayors
        .iter()
        .find(|session| session["closed"] != true)
        .or(mayors.first());
    Some(match present {
        Some(session) => format!(
            "the Mayor's session is {}",
            session["state"].as_str().unwrap_or("in a state not named")
        ),
        None => "the Mayor's session is not listed".into(),
    })
}

/// The Mayor's inbox, read once for the two rules that read it.
fn inbox(watch: &Watch) -> Result<Value, String> {
    watch.gc_json(&["mail", "inbox", "mayor", "--json"])
}

/// How many messages to the Mayor from another sender have waited more than
/// an hour. The Mayor's own handoff mail is read by its next session, not by
/// a turn.
fn unread(watch: &Watch, inbox: &Value) -> Result<usize, String> {
    let messages =
        listed(inbox, "messages").ok_or("`gc mail inbox mayor --json` listed no messages")?;
    let mut waiting = 0;
    for message in messages {
        if message["from"] == "mayor" {
            continue;
        }
        let created = message["created_at"]
            .as_str()
            .and_then(|text| Utc::parse(text).ok())
            .ok_or("a message to the Mayor has no readable created_at")?;
        if watch.now.since(created) > MAIL_LIMIT_SECS {
            waiting += 1;
        }
    }
    Ok(waiting)
}

/// Condition 3: every escalation bead is attended. The operator's answers are
/// reported to the Mayor once, a proposal no one has delivered or answered is
/// delivered (at once where no liaison runs, else past the bound), the
/// operator is reminded and a proposal that passed is mailed to the Mayor,
/// and the escalation check is kept up while no proposal is open. A bead that
/// cannot be attended fails the condition by its slug and the step, and the
/// other beads are still attended. When the run's time runs out the condition
/// stops, and fails as not evaluated; that is the run's failure, not a bead's.
fn escalations(
    watch: &Watch,
    state: &State,
    store: &Store,
    open: &Result<Vec<Bead>, StoreError>,
    liaison_running: bool,
) -> Verdict {
    let mut reasons = Vec::new();
    let mut ran_out = false;
    let from_file = watch.settings.watchdog.liaison_bound.as_ref();
    let bound = match liaison_bound(watch.env, from_file.map(Span::variable)) {
        Ok(bound) => bound,
        Err(reason) => {
            reasons.push(reason);
            DEFAULT_LIAISON_BOUND_SECS
        }
    };
    let liaison = Liaison {
        running: liaison_running,
        bound,
    };
    let carrier = match escalation_check(watch) {
        Ok(carrier) => carrier,
        Err(reason) => {
            reasons.push(reason);
            None
        }
    };
    let since = state
        .last_run()
        .map(|last| Utc(last.0.saturating_sub(SCAN_OVERLAP_SECS)))
        .unwrap_or_else(|| Utc(watch.now.0.saturating_sub(SCAN_REACH_SECS)));
    let open = match open {
        Ok(open) => Some(open.as_slice()),
        Err(StoreError::OutOfTime) => {
            ran_out = true;
            None
        }
        Err(error) => {
            reasons.push(format!(
                "the open escalations: {}",
                first_line(&error.to_string())
            ));
            None
        }
    };
    let closed = match store.closed_escalations_since(since) {
        Ok(closed) => closed,
        Err(StoreError::OutOfTime) => {
            ran_out = true;
            Vec::new()
        }
        Err(error) => {
            reasons.push(format!(
                "the closed escalations: {}",
                first_line(&error.to_string())
            ));
            Vec::new()
        }
    };

    let count = open.map_or(0, <[Bead]>::len);
    for bead in open.into_iter().flatten().chain(&closed) {
        if ran_out || watch.left() < CALL_FLOOR {
            ran_out = true;
            break;
        }
        let attended = attend(watch, store, carrier.as_ref(), bead, count, &liaison);
        reasons.extend(attended.reasons);
        ran_out = attended.ran_out;
    }

    // Between proposals the escalation check stays up and quiet.
    if !ran_out
        && let (Some(open), Some(carrier)) = (open, &carrier)
        && open.is_empty()
        && let Err(error) = carrier.clear()
    {
        let error = error.to_string();
        if out_of_time(&error) {
            ran_out = true;
        } else {
            reasons.push(format!("the escalation check: {error}"));
        }
    }

    if ran_out {
        reasons.push(RAN_OUT.into());
    }
    reasons.dedup();
    if reasons.is_empty() {
        Verdict::Held(None)
    } else {
        Verdict::Failed(reasons)
    }
}

/// Whether a failure's words say that the run's time was spent.
fn out_of_time(why: &str) -> bool {
    why.contains(channel::RAN_OUT)
}

/// What the watchdog knows of the liaison when it attends a proposal.
struct Liaison {
    /// A liaison runs, as `crate::standing::running` reads it.
    running: bool,
    /// How old a proposal may be, in seconds, before the watchdog delivers it
    /// with a liaison running.
    bound: i64,
}

/// The bound, from `WEFORGE_WATCHDOG_LIAISON_BOUND`: `<n>s`, `<n>m` or `<n>h`,
/// else from the settings file, fifteen minutes when it is unset or empty. A value that is none of these
/// fails with the reason naming the variable; the caller then keeps the
/// default.
fn liaison_bound(env: &Env, from_file: Option<OsString>) -> Result<i64, String> {
    let Some(value) = settings::integration(env, LIAISON_BOUND_VARIABLE, from_file.as_ref()) else {
        return Ok(DEFAULT_LIAISON_BOUND_SECS);
    };
    let unreadable = || {
        format!(
            "{LIAISON_BOUND_VARIABLE} is not a duration in <n>s, <n>m or <n>h: the bound is {} minutes",
            DEFAULT_LIAISON_BOUND_SECS / 60
        )
    };
    let text = value.to_str().ok_or_else(unreadable)?;
    // The unit is the last character; it is ASCII when it is a unit at all, so
    // slicing off one byte is safe once it matched.
    let scale: i64 = match text.chars().next_back() {
        Some('s') => 1,
        Some('m') => 60,
        Some('h') => 3600,
        _ => return Err(unreadable()),
    };
    let digits = &text[..text.len() - 1];
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(unreadable());
    }
    digits
        .parse::<i64>()
        .ok()
        .and_then(|count| count.checked_mul(scale))
        .ok_or_else(unreadable)
}

/// Whether the watchdog delivers an open proposal that no one has delivered:
/// not when the operator or the liaison has commented since it was sent, the
/// second of the send included; else
/// at once when no liaison runs, and when one runs once the proposal is as old
/// as the bound. A proposal of no readable `sent_at` has no age, so a running
/// liaison keeps it.
fn due(bead: &Bead, comments: &[Comment], liaison: &Liaison, now: Utc) -> bool {
    let sent = bead.meta_time(SENT_AT);
    let after = sent.unwrap_or(Utc(0));
    if comments
        .iter()
        .any(|comment| is_operator(comment) && comment.created_at >= after)
    {
        return false;
    }
    !liaison.running || sent.is_some_and(|sent| now.since(sent) >= liaison.bound)
}

/// The escalation check, none where the city names no file for it; an error
/// when the file that holds its URL cannot be read. Its pings keep to the
/// conditions' time.
fn escalation_check(watch: &Watch) -> Result<Option<Healthchecks>, String> {
    let env = watch.env;
    let from_file = watch.settings.channel.escalation_ping.as_ref();
    let Some(file) = settings::integration(env, channel::PING_VARIABLE, from_file) else {
        return Ok(None);
    };
    read_ping_file(&file).map_err(|error| error.to_string())?;
    Ok(Some(Healthchecks {
        ping_file: file,
        env: env.clone(),
        pause: carrier::PAUSE,
        deadline: Some((watch.deadline, CALL_FLOOR)),
    }))
}

/// One escalation bead: report the operator's answers, deliver a proposal no
/// one has delivered or answered when it is `due`, then keep the clock of an
/// open one. Each step that
/// fails is a reason, by slug, unless it failed because the run's time ran
/// out: then the bead is not attended further. `open` counts the open
/// proposals.
fn attend(
    watch: &Watch,
    store: &Store,
    carrier: Option<&Healthchecks>,
    bead: &Bead,
    open: usize,
    liaison: &Liaison,
) -> Attended {
    let slug = slug_of(bead);
    let mut reasons = Vec::new();
    let mut ran_out = false;
    let mut fail = |step: &str, why: &str| {
        if out_of_time(why) {
            ran_out = true;
            return;
        }
        // The bead's ID is for store commands, not for what is pinged.
        let why = why.replace(&bead.id, "the bead");
        reasons.push(format!("{slug}: {step}: {}", first_line(&why)));
    };
    let comments = match store.comments(&bead.id) {
        Ok(comments) => Some(comments),
        Err(error) => {
            fail("reading the comments", &error.to_string());
            None
        }
    };
    if let Some(comments) = &comments
        && let Err((step, why)) = report(watch, store, bead, &slug, comments)
    {
        fail(step, &why);
    }
    if let Some(carrier) = carrier
        && let Some(comments) = &comments
        && bead.status != "closed"
        && !bead.metadata.contains_key(PINGED_AT)
        && due(bead, comments, liaison, watch.now)
    {
        // The reads above can take a while, in which the button or `escalate`
        // may have delivered: read the bead again, and send only when it
        // still holds no `pinged_at`.
        let undelivered = match store.open_escalations() {
            Ok(open) => open
                .iter()
                .any(|held| held.id == bead.id && !held.metadata.contains_key(PINGED_AT)),
            Err(error) => {
                fail("reading the bead again", &error.to_string());
                false
            }
        };
        let line = watch.settings.autonomy.proposal_deadline.as_ref();
        if undelivered && let Some(text) = channel::text_to_send(bead, line, open, watch.city) {
            match carrier.send(&text) {
                Ok(()) => {
                    if let Err(error) = store.set_metadata(
                        &bead.id,
                        &[
                            (PINGED_AT, &watch.now.to_string()),
                            (DELIVERED_BY, "watchdog"),
                        ],
                    ) {
                        fail("recording the delivery", &error.to_string());
                    }
                }
                Err(error) => fail("delivering the proposal", &error.to_string()),
            }
        }
    }
    if bead.status != "closed"
        && let Some(comments) = &comments
        && let Err((step, why)) = run_clock(watch, store, carrier, bead, &slug, comments, open)
    {
        fail(step, &why);
    }
    Attended { reasons, ran_out }
}

/// What came of attending one bead.
struct Attended {
    /// Why steps failed, by slug.
    reasons: Vec<String>,
    /// A step could not start because the run's time was spent.
    ran_out: bool,
}

/// The change the bead is about: the label that is not `escalation`.
fn slug_of(bead: &Bead) -> String {
    bead.labels
        .iter()
        .find(|label| label.as_str() != "escalation")
        .cloned()
        .unwrap_or_else(|| "an escalation".into())
}

/// What was done to a proposal: a comment with its author, or the close.
struct Event {
    at: Utc,
    kind: String,
    text: String,
}

/// Mail the Mayor the answers on the bead newer than the last reported, once,
/// and record the newest. An answer is a comment whose author is neither
/// `mayor` nor an order, reported with its author because the operator and
/// the liaison both answer, or the close of a bead whose `closed_by` is not
/// `mayor`. On failure the step and why.
fn report(
    watch: &Watch,
    store: &Store,
    bead: &Bead,
    slug: &str,
    comments: &[Comment],
) -> Result<(), (&'static str, String)> {
    let reported = bead.meta_time(REPORTED_THROUGH);
    let sent = bead.meta_time(SENT_AT).unwrap_or(Utc(0));
    let after = reported.unwrap_or(sent);
    // Times are whole seconds: while nothing is reported, a comment in the
    // second the proposal was sent is news.
    let news = |at: Utc| reported.map_or(at >= sent, |through| at > through);
    let mut events: Vec<Event> = comments
        .iter()
        .filter(|comment| is_operator(comment) && news(comment.created_at))
        .map(|comment| Event {
            at: comment.created_at,
            kind: format!("comment by {}", comment.author),
            text: comment.text.clone(),
        })
        .collect();
    if bead.status == "closed"
        && bead.meta_text(CLOSED_BY).as_deref() != Some("mayor")
        && let Some(closed) = bead.closed_at.filter(|closed| *closed > after)
    {
        events.push(Event {
            at: closed,
            kind: "closed".into(),
            text: bead
                .close_reason
                .clone()
                .unwrap_or_else(|| "no reason given".into()),
        });
    }
    events.sort_by_key(|event| event.at);
    let Some(newest) = events.last().map(|event| event.at) else {
        return Ok(());
    };

    let first = bead
        .title
        .strip_prefix(&format!("Proposal: {slug}: "))
        .unwrap_or(&bead.title);
    let subject = format!("weforge-watchdog: {slug}: the proposal was answered");
    let mut body = format!("The proposal of {slug} was answered: {first}\n\n");
    for event in &events {
        body.push_str(&format!("{} {}: {}\n", event.at, event.kind, event.text));
    }
    body.push_str(&format!(
        "\nTo find it: gc bd --city {} list --label escalation --label {slug}\n(add --all if it is closed)\n",
        watch.city.display()
    ));
    let key = format!("weforge-watchdog:{}:report:{newest}", bead.id);
    mail_mayor(watch, &subject, &body, &key)?;
    store
        .set_metadata(&bead.id, &[(REPORTED_THROUGH, &newest.to_string())])
        .map_err(|error| ("recording the report", error.to_string()))
}

/// A comment answers the proposal when its author is neither the Mayor nor an
/// order. The author is the operator or the liaison, and the report names it.
fn is_operator(comment: &Comment) -> bool {
    comment.author != "mayor" && !comment.author.starts_with("order:")
}

/// `gc mail send mayor --notify --from controller`, deduplicated by `key`. On
/// failure the step and why, in words that hold neither the body nor what `gc`
/// echoed unless it could not run.
fn mail_mayor(
    watch: &Watch,
    subject: &str,
    body: &str,
    key: &str,
) -> Result<(), (&'static str, String)> {
    watch
        .gc(
            &[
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
            ],
            READ_BOUND,
        )
        .map(|_| ())
        .map_err(|fault| {
            (
                "mailing the Mayor",
                match fault {
                    Fault::RanOut => RAN_OUT.to_string(),
                    Fault::Command(error) if error.status == -1 => {
                        format!("gc mail send: {}", first_line(&error.output))
                    }
                    Fault::Command(error) => format!("gc mail send exited {}", error.status),
                },
            )
        })
}

/// Whether the operator has spoken since the Mayor last looked: a comment
/// newer than `acknowledged_at`, or no older than `sent_at` when nothing was
/// acknowledged. While it holds, the operator is neither reminded nor passed
/// over.
///
/// Times are whole seconds, so a comment in the second of the acknowledgement
/// may have come before it or after. It holds until the run that reports it
/// has ended (`bead` is as that run found it), and no longer: held for as long
/// as the two are equal, an acknowledgement written in the reply's own second
/// would never let the proposal go on.
fn held(bead: &Bead, comments: &[Comment]) -> bool {
    let mut theirs = comments.iter().filter(|comment| is_operator(comment));
    let Some(seen) = bead.meta_time(ACKNOWLEDGED_AT) else {
        let sent = bead.meta_time(SENT_AT).unwrap_or(Utc(0));
        return theirs.any(|comment| comment.created_at >= sent);
    };
    let reported = bead.meta_time(REPORTED_THROUGH);
    theirs.any(|comment| {
        let at = comment.created_at;
        at > seen || (at == seen && reported < Some(at))
    })
}

/// The clock of an open proposal: nothing while it is held; for one that
/// waits, as every one does where the city sets no `proposal_deadline`, a
/// reminder every 72 hours; for the rest, one reminder from
/// `remind_at` and, when the deadline has passed, one mail to the Mayor that
/// it passed.
fn run_clock(
    watch: &Watch,
    store: &Store,
    carrier: Option<&Healthchecks>,
    bead: &Bead,
    slug: &str,
    comments: &[Comment],
    open: usize,
) -> Result<(), (&'static str, String)> {
    let proposal: Proposal = channel::recorded(bead)
        .ok_or(("reading the proposal", "it has no readable proposal".into()))?;
    if held(bead, comments) {
        return Ok(());
    }
    // Silence passes a proposal only by the city's line, whatever an earlier
    // send recorded on the bead.
    let line = watch.settings.autonomy.proposal_deadline.as_ref();
    let waits = line.is_none() || bead.meta_bool(WAITS).unwrap_or(proposal.waits);
    let proposal = match line {
        Some(_) => proposal,
        None => proposal
            .under(None)
            .map_err(|invalid| ("reading the proposal", invalid.to_string()))?,
    };
    let deadline = bead.meta_time(DEADLINE);
    if waits {
        let since = bead
            .meta_time(REMINDED_AT)
            .or_else(|| bead.meta_time(SENT_AT))
            .ok_or(("reading the time it was sent", "it has none".into()))?;
        if watch.now.since(since) >= WAITING_REMINDER_SECS {
            // A deadline kept from before the line was taken out is named.
            let kept = deadline.filter(|_| proposal.unclocked);
            remind(watch, store, carrier, bead, &proposal, kept, open, 0)?;
        }
        return Ok(());
    }
    let deadline = deadline.ok_or(("reading the deadline", "it has none".into()))?;
    if deadline <= watch.now {
        if !bead.metadata.contains_key(PASSED_MAILED_AT) {
            pass(watch, store, bead, slug, &proposal, deadline)?;
        }
        return Ok(());
    }
    if bead.meta_time(REMIND_AT).is_some_and(|at| at <= watch.now)
        && !bead.metadata.contains_key(REMINDED_AT)
    {
        let left = u64::try_from(deadline.since(watch.now)).unwrap_or(0);
        remind(
            watch,
            store,
            carrier,
            bead,
            &proposal,
            Some(deadline),
            open,
            left,
        )?;
    }
    Ok(())
}

/// Send the reminder to the escalation check and mark it.
#[allow(clippy::too_many_arguments)]
fn remind(
    watch: &Watch,
    store: &Store,
    carrier: Option<&Healthchecks>,
    bead: &Bead,
    proposal: &Proposal,
    deadline: Option<Utc>,
    open: usize,
    left_secs: u64,
) -> Result<(), (&'static str, String)> {
    // Without the check's file the condition has failed already.
    let Some(carrier) = carrier else {
        return Ok(());
    };
    let text = render_reminder(
        proposal,
        &Rendering {
            deadline,
            open,
            city: watch.city,
        },
        left_secs,
    );
    carrier
        .send(&text)
        .map_err(|error| ("sending the reminder", error.to_string()))?;
    store
        .set_metadata(&bead.id, &[(REMINDED_AT, &watch.now.to_string())])
        .map_err(|error| ("recording the reminder", error.to_string()))
}

/// Mail the Mayor that silence made the proposal consent, once, and mark it.
fn pass(
    watch: &Watch,
    store: &Store,
    bead: &Bead,
    slug: &str,
    proposal: &Proposal,
    deadline: Utc,
) -> Result<(), (&'static str, String)> {
    let first = proposal.proposal.lines().next().unwrap_or("").trim();
    let subject = format!("weforge-watchdog: {slug}: the proposal passed by lazy consensus");
    let body = format!(
        "The proposal of {slug} passed by lazy consensus: {first}\n\nSilence became consent at {deadline}.\n\nTo find it: gc bd --city {} list --label escalation --label {slug}\n",
        watch.city.display()
    );
    let key = format!("weforge-watchdog:{}:passed", bead.id);
    mail_mayor(watch, &subject, &body, &key)?;
    store
        .set_metadata(&bead.id, &[(PASSED_MAILED_AT, &watch.now.to_string())])
        .map_err(|error| ("recording the pass", error.to_string()))
}

/// Condition 2: the city's store answers within a minute.
fn store(watch: &Watch) -> Verdict {
    // The probe waits for the store's minute, or for what is left of the run.
    let bound = STORE_BOUND.min(watch.left());
    let answered = watch.gc(&["bd", "list", "-n", "1"], bound);
    match answered {
        Ok(_) => Verdict::Held(None),
        Err(Fault::RanOut) => Verdict::Failed(vec![RAN_OUT.into()]),
        Err(Fault::Command(error)) if error.status == -1 && error.output.contains("timed out") => {
            Verdict::Failed(vec![format!(
                "the city's store did not answer within {} seconds",
                bound.as_secs()
            )])
        }
        Err(Fault::Command(error)) => {
            let said = first_line(&error.output);
            Verdict::Failed(vec![if said.is_empty() {
                format!("`gc bd list -n 1` exited {}", error.status)
            } else {
                said.to_string()
            }])
        }
    }
}

/// Condition 4: the sweep has completed a run of its core cases within the
/// limit, 60 minutes unless `WEFORGE_WATCHDOG_SWEEP_LIMIT` sets it. The sweep
/// keeps when it last did in its own state, which the watchdog reads and never
/// writes. Where the sweep has recorded none, the condition waits for the
/// limit to pass from the watchdog's first run, kept in its own state, and
/// fails then: a first run, or a state the sweep has not yet written, is no
/// failure of the sweep, but a sweep that never completes is.
///
/// With the verdict it says whether the verdict is a wait that rests on the
/// first run's time, which this run put in `state` and the caller must keep:
/// where the sweep's record of a completed run settles the condition, the
/// state's keeping is no part of it.
fn sweep(watch: &Watch, state: &mut State) -> (Verdict, bool) {
    let limit = match sweep_limit(watch.env) {
        Ok(limit) => limit,
        Err(reason) => return (Verdict::Failed(vec![reason]), false),
    };
    let mut set = false;
    let first = match state.fields.get(FIRST_RUN).and_then(Value::as_str) {
        Some(text) => Utc::parse(text).unwrap_or(watch.now),
        None => {
            state
                .fields
                .insert(FIRST_RUN.into(), watch.now.to_string().into());
            set = true;
            watch.now
        }
    };
    let last = crate::state::city_dir(watch.city).join(SWEEP_STATE_FILE);
    let complete = fs::read_to_string(&last)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| {
            value
                .get(SWEEP_LAST_COMPLETE)
                .and_then(Value::as_str)
                .and_then(|text| Utc::parse(text).ok())
        });
    match complete {
        Some(at) => {
            let ago = watch.now.since(at);
            let verdict = if ago > limit {
                Verdict::Failed(vec![format!(
                    "the sweep has completed no run of its core cases for {}",
                    span(ago)
                )])
            } else {
                Verdict::Held(None)
            };
            (verdict, false)
        }
        None => {
            let ago = watch.now.since(first);
            if ago > limit {
                let reason = format!(
                    "the sweep has recorded no completed run, and the watchdog began {} ago",
                    span(ago)
                );
                (Verdict::Failed(vec![reason]), false)
            } else {
                let wait = Verdict::Held(Some("no completed run of the sweep yet".into()));
                (wait, set)
            }
        }
    }
}

/// The limit of condition 4, from `WEFORGE_WATCHDOG_SWEEP_LIMIT`: `<n>m`, 60
/// minutes when it is unset or empty. A value that is not that fails the
/// condition with a reason naming the variable, so that a limit set wrongly is
/// seen at the next run and not silently the default.
fn sweep_limit(env: &Env) -> Result<i64, String> {
    let Some(value) = env
        .get(OsStr::new(SWEEP_LIMIT_VARIABLE))
        .filter(|value| !value.is_empty())
    else {
        return Ok(DEFAULT_SWEEP_LIMIT_SECS);
    };
    value
        .to_str()
        .and_then(|text| text.strip_suffix('m'))
        .filter(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|digits| digits.parse::<i64>().ok())
        .and_then(|minutes| minutes.checked_mul(60))
        .ok_or_else(|| format!("{SWEEP_LIMIT_VARIABLE} is not a duration in <n>m"))
}

/// What condition 5 keeps between runs, under `orders` in the state: where
/// the read of the event log stopped, the controller's last start before it,
/// and the streak of each order whose last counted run failed. Times are kept
/// in the form [`Utc`] prints.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
struct Orders {
    cursor: Option<Cursor>,
    started: Option<String>,
    streaks: std::collections::BTreeMap<String, Streak>,
}

/// An order's failures since its last run that completed.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Streak {
    /// The first failure counted.
    since: String,
    /// The last.
    last: String,
    runs: u64,
    /// What the last failure's event said.
    message: String,
    /// The Mayor was mailed of this streak.
    mailed: bool,
}

/// Condition 5: no order other than the watchdog fails unreported. The
/// event log's tail gives each run's outcome, as Gas City records it: an
/// `order.completed` ends the order's streak, quietly, and an `order.failed`
/// adds to it unless it came within ten minutes after a controller start.
/// An order whose streak reaches three is mailed to the Mayor once, with what
/// its last failure said. The condition fails only when the log cannot be
/// read or a mail cannot be sent; the mail is then sent by the next run. A
/// streak that ends before the watchdog's next run is not mailed: the order
/// works again. With the verdict, whether the condition counted runs, and so
/// needs its state kept.
fn orders(watch: &Watch, state: &mut State) -> (Verdict, bool) {
    let dir = watch.city.join(".gc");
    let mut kept: Orders = state
        .fields
        .get(ORDERS)
        .cloned()
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default();
    // A city that has recorded no event has run no order.
    if kept.cursor.is_none() && !dir.join(events::LOG).exists() {
        return (Verdict::Held(None), false);
    }
    if watch.left() < CALL_FLOOR {
        return (Verdict::Failed(vec![RAN_OUT.into()]), false);
    }
    let read = events::read(
        &dir,
        kept.cursor.as_ref(),
        &[ORDER_COMPLETED, ORDER_FAILED, CONTROLLER_STARTED],
    )
    .and_then(|tail| {
        // Events were lost and the read starts again at the log's head: a
        // streak counted before the gap may have ended in it.
        if tail.gap {
            kept.streaks.clear();
        }
        // A first read starts at the log's end. Of what the log held, only the
        // last start counts: a failure after it may still be in its grace.
        let earlier = tail
            .earlier
            .iter()
            .filter(|event| event.kind == CONTROLLER_STARTED);
        for event in earlier.chain(&tail.events) {
            kept.take(event)?;
        }
        kept.cursor = Some(tail.cursor);
        Ok(())
    });
    if let Err(error) = read {
        return (
            Verdict::Failed(vec![format!("the event log: {error}")]),
            false,
        );
    }

    kept.streaks.retain(|_, streak| {
        Utc::parse(&streak.last).is_ok_and(|last| watch.now.since(last) <= STREAK_REACH_SECS)
    });
    let mut reasons = Vec::new();
    let mut ids = None;
    for (subject, streak) in &mut kept.streaks {
        if streak.runs < STREAK || streak.mailed {
            continue;
        }
        let ids = ids.get_or_insert_with(|| store_ids(watch));
        match mail_streak(watch, subject, streak, ids.as_ref()) {
            Ok(()) => streak.mailed = true,
            Err((_, why)) if why == RAN_OUT => reasons.push(RAN_OUT.to_string()),
            Err((step, why)) => reasons.push(format!("{}: {step}: {why}", shown(subject))),
        }
    }
    let failing: Vec<String> = kept
        .streaks
        .iter()
        .filter(|(_, streak)| streak.runs >= STREAK)
        .map(|(subject, streak)| {
            format!(
                "{} has failed its last {} runs",
                shown(subject),
                streak.runs
            )
        })
        .collect();
    state.fields.insert(
        ORDERS.into(),
        serde_json::to_value(&kept).expect("the orders' state is JSON"),
    );
    reasons.dedup();
    let verdict = if !reasons.is_empty() {
        Verdict::Failed(reasons)
    } else if failing.is_empty() {
        Verdict::Held(None)
    } else {
        Verdict::Held(Some(failing.join("; ")))
    };
    (verdict, true)
}

/// The pattern of the city's store IDs, from its rigs' prefixes: read from the
/// city's files, else from `gc rig list`. `None` when neither answers, and the
/// mail then loses only an ID that follows the word `bead`.
fn store_ids(watch: &Watch) -> Option<Regex> {
    let listing =
        crate::rigs::listing_or(watch.city, || watch.gc_json(&["rig", "list", "--json"])).ok()?;
    let prefixes: Vec<String> = listing["rigs"]
        .as_array()?
        .iter()
        .filter_map(|rig| rig["prefix"].as_str())
        .filter(|prefix| !prefix.trim().is_empty())
        .map(regex::escape)
        .collect();
    if prefixes.is_empty() {
        return None;
    }
    Regex::new(&format!(
        r"\b(?:{})-(?:wisp-)?[a-z0-9]+(?:\.[0-9]+)*\b",
        prefixes.join("|")
    ))
    .ok()
}

impl Orders {
    /// Take one event, in sequence order. An event of no readable time fails
    /// the read: a log whose form changed is told, never skipped.
    fn take(&mut self, event: &events::Event) -> Result<(), String> {
        let at = Utc::parse(&event.ts)
            .map_err(|error| format!("the event of seq {}: {error}", event.seq))?;
        match event.kind.as_str() {
            CONTROLLER_STARTED => self.started = Some(at.to_string()),
            ORDER_COMPLETED => {
                self.streaks.remove(&event.subject);
            }
            ORDER_FAILED if event.subject != OWN_ORDER => {
                let started = self
                    .started
                    .as_deref()
                    .and_then(|text| Utc::parse(text).ok());
                if started.is_some_and(|start| at >= start && at.since(start) <= START_GRACE_SECS) {
                    return Ok(());
                }
                let streak = self
                    .streaks
                    .entry(event.subject.clone())
                    .or_insert_with(|| Streak {
                        since: at.to_string(),
                        last: String::new(),
                        runs: 0,
                        message: String::new(),
                        mailed: false,
                    });
                streak.runs += 1;
                streak.last = at.to_string();
                streak.message = event.message.clone();
            }
            _ => {}
        }
        Ok(())
    }
}

/// An order's scoped name as Gas City records it, `<name>` or
/// `<name>:rig:<rig>`, split.
fn scoped(subject: &str) -> (&str, Option<&str>) {
    match subject.split_once(":rig:") {
        Some((name, rig)) => (name, Some(rig)),
        None => (subject, None),
    }
}

/// An order's name as a reader says it.
fn shown(subject: &str) -> String {
    match scoped(subject) {
        (name, Some(rig)) => format!("{name} of the rig {rig}"),
        (name, None) => name.to_string(),
    }
}

/// Mail the Mayor that the order of `subject` is failing, once for the streak:
/// the key names the order and the streak's first failure.
fn mail_streak(
    watch: &Watch,
    subject: &str,
    streak: &Streak,
    ids: Option<&Regex>,
) -> Result<(), (&'static str, String)> {
    let order = shown(subject);
    let (name, rig) = scoped(subject);
    let city = watch.city.display();
    let since = Utc::parse(&streak.since).unwrap_or(watch.now);
    let said = match said(&streak.message, ids) {
        text if text.is_empty() => "Its last failure gave no output.".to_string(),
        text => format!("Its last failure said:\n{text}"),
    };
    let history = match rig {
        Some(rig) => format!("{name} --rig {rig}"),
        None => name.to_string(),
    };
    let body = format!(
        "The order {order} has failed every run for {}, since {}: {} runs, the last at {}.\n\n{said}\n\nIts runs: gc --city {city} order history {history}\nEach failure is an {ORDER_FAILED} event in {city}/.gc/{}.\n",
        span(watch.now.since(since)),
        streak.since,
        streak.runs,
        streak.last,
        events::LOG,
    );
    let mail_subject = format!("weforge-watchdog: the order {order} is failing");
    let key = format!("weforge-watchdog:order:{subject}:{}", streak.since);
    mail_mayor(watch, &mail_subject, &body, &key)
}

/// What a failure's event said, less what hid it: the config warnings Gas
/// City 1.5.1 prints before every command's own output; and less the IDs of
/// store beads, which the mail does not name: each that `ids` matches, and
/// any that follows the word `bead`.
fn said(message: &str, ids: Option<&Regex>) -> String {
    let warning = Regex::new(r#"named_session "[^"]*": mode "[^"]*" with wake_mode .*$"#)
        .expect("the warning's pattern");
    let bead = Regex::new(r"\bbead [a-z0-9]+(?:-[a-z0-9]+)+").expect("the bead's pattern");
    let lines: Vec<String> = message
        .lines()
        .map(|line| warning.replace(line, "").trim_end().to_string())
        .filter(|line| !line.trim().is_empty())
        .collect();
    let joined = lines.join("\n");
    let text = bead.replace_all(&joined, "bead");
    match ids {
        Some(ids) => ids.replace_all(&text, "a bead").into_owned(),
        None => text.into_owned(),
    }
}

/// A span of seconds in the largest whole unit that reads well: minutes under
/// an hour, hours under two days, and days.
fn span(secs: i64) -> String {
    let count = |n: i64, unit: &str| {
        if n == 1 {
            format!("1 {unit}")
        } else {
            format!("{n} {unit}s")
        }
    };
    match secs {
        ..60 => "under a minute".to_string(),
        60..3600 => count(secs / 60, "minute"),
        3600..172_800 => count(secs / 3600, "hour"),
        _ => count(secs / 86_400, "day"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_failure_said_loses_the_warnings_and_store_ids() {
        let message = "order timeout of 5m0s exceeded: context deadline exceeded: named_session \"mayor\": mode \"always\" with wake_mode \"fresh\" on template \"mayor\" starts a fresh provider session after every drain; use only for a deliberate restart-per-cycle actor\n\nexec tracking bead wf-wisp-abcde label failed: dolt down";
        assert_eq!(
            said(message, None),
            "order timeout of 5m0s exceeded: context deadline exceeded:\nexec tracking bead label failed: dolt down"
        );
        let ids = Regex::new(r"\b(?:wf|wm)-(?:wisp-)?[a-z0-9]+(?:\.[0-9]+)*\b").unwrap();
        assert_eq!(
            said(
                "closing wf-wisp-abcde failed; wm-abcde.2 is \"wm-fghij\"",
                Some(&ids)
            ),
            "closing a bead failed; a bead is \"a bead\""
        );
    }

    #[test]
    fn a_span_reads_in_its_largest_whole_unit() {
        assert_eq!(span(30), "under a minute");
        assert_eq!(span(60), "1 minute");
        assert_eq!(span(3599), "59 minutes");
        assert_eq!(span(3600), "1 hour");
        assert_eq!(span(36 * 3600 + 59), "36 hours");
        assert_eq!(span(3 * 86_400), "3 days");
    }

    #[test]
    fn a_rig_order_is_named_with_its_rig() {
        assert_eq!(shown("wake-closed"), "wake-closed");
        assert_eq!(
            shown("gate-sweep:rig:weforge-method"),
            "gate-sweep of the rig weforge-method"
        );
    }
}

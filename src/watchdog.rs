//! The watchdog: the pack order that reaches the operator when the Mayor
//! cannot act.
//!
//! Each run evaluates the city's conditions in order, prints one line for
//! each, and pings the dead-man's check: success when every condition holds,
//! `/fail` with the failed conditions' reasons when one does not. A condition
//! the watchdog cannot evaluate has failed; it raises no error of its own to
//! the operator. The check's URL is a secret, read from the file
//! `WEFORGE_WATCHDOG_CITY_PING` names by the channel's carrier, and never
//! printed.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Map, Value};

use crate::channel::carrier::{self, Carrier, Healthchecks, read_ping_file};
use crate::channel::store::{Bead, Store};
use crate::channel::{self, CLOSED_BY, PINGED_AT, REPORTED_THROUGH, SENT_AT};
use crate::clock::{self, Utc};
use crate::process::{CommandError, Output, run_bounded};

/// The variable that names the file holding the dead-man's ping URL.
pub const PING_VARIABLE: &str = "WEFORGE_WATCHDOG_CITY_PING";

/// What the run may take, within the order's two-minute timeout.
const BUDGET: Duration = Duration::from_secs(100);
/// How long one `gc` command that reads a session, mail or an order may take.
const READ_BOUND: Duration = Duration::from_secs(20);
/// How long the store may take to answer.
const STORE_BOUND: Duration = Duration::from_secs(60);

/// A message to the Mayor unread for longer than this fails the Mayor's
/// condition.
const MAIL_LIMIT_SECS: i64 = 60 * 60;
/// The bridge's last run older than this fails its condition.
const BRIDGE_LIMIT_SECS: i64 = 30 * 60;

/// How far before the last run the scan of closed escalations starts, and
/// how far back it reaches when there was no last run.
const SCAN_OVERLAP_SECS: u64 = 10 * 60;
const SCAN_REACH_SECS: u64 = 7 * 24 * 60 * 60;

const STATE_FILE: &str = "watchdog.json";
const MAYOR_DOWN_SINCE: &str = "mayor_down_since";
const LAST_RUN: &str = "last_run";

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
}

impl Watch<'_> {
    /// `gc --city <city> <args>`, within `bound` and what is left of the run.
    fn gc(&self, args: &[&str], bound: Duration) -> Result<Output, Fault> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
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
/// pack's state directory. The directory's name changes at a pin move, so
/// whatever is lost with it is lost harmlessly; fields this run does not know
/// are kept.
struct State {
    path: Option<PathBuf>,
    fields: Map<String, Value>,
}

impl State {
    fn load(env: &Env) -> State {
        let path = env
            .get(OsStr::new("GC_PACK_STATE_DIR"))
            .filter(|dir| !dir.is_empty())
            .map(|dir| Path::new(dir).join(STATE_FILE));
        let fields = path
            .as_ref()
            .and_then(|path| fs::read_to_string(path).ok())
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

    fn save(&self) {
        let Some(path) = &self.path else { return };
        let write = || -> std::io::Result<()> {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            let staged = path.with_extension("json.new");
            fs::write(&staged, Value::Object(self.fields.clone()).to_string())?;
            fs::rename(&staged, path)
        };
        if let Err(error) = write() {
            eprintln!("the state file {} was not written: {error}", path.display());
        }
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
    let now = match clock::now(env) {
        Ok(now) => now,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    let watch = Watch {
        city: &city,
        env,
        now,
        deadline: started + BUDGET,
    };
    let mut state = State::load(env);

    let mayor = mayor(&watch, &mut state);
    let store_answers = store(&watch);
    let escalations = escalations(&watch, &state);
    // The scan of closed escalations starts from the last run that attended
    // them all, so that one it could not read is read again.
    if escalations == Verdict::Held(None) {
        state.fields.insert(LAST_RUN.into(), now.to_string().into());
    }
    let conditions = [
        ("1", "The Mayor", mayor),
        ("2", "The store", store_answers),
        ("3", "The escalations", escalations),
        ("4", "The bridge", bridge(&watch)),
    ];
    let mut failures: Vec<&str> = Vec::new();
    for (number, name, verdict) in &conditions {
        println!("{number}. {name}: {verdict}");
        if let Verdict::Failed(reasons) = verdict {
            failures.extend(reasons.iter().map(String::as_str));
        }
    }
    state.save();

    ping(env, &failures)
}

/// The dead-man's ping: success when nothing failed, else `/fail` with the
/// reasons, one on each line.
fn ping(env: &Env, failures: &[&str]) -> i32 {
    let Some(file) = env
        .get(OsStr::new(PING_VARIABLE))
        .filter(|file| !file.is_empty())
    else {
        eprintln!("{PING_VARIABLE} is not set: it names the dead-man's ping file");
        return 1;
    };
    let check = Healthchecks {
        ping_file: PathBuf::from(file),
        env: env.clone(),
        pause: carrier::PAUSE,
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

/// Condition 1: the Mayor's session is active, and no mail to the Mayor from
/// another sender has waited past an hour.
fn mayor(watch: &Watch, state: &mut State) -> Verdict {
    let mut reasons = Vec::new();
    let mut note = None;
    match session(watch) {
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
            }
        }
        Err(reason) => reasons.push(reason),
    }
    match unread(watch) {
        Ok(0) => {}
        Ok(1) => reasons.push("1 message to the Mayor unread past 60 minutes".into()),
        Ok(count) => reasons.push(format!(
            "{count} messages to the Mayor unread past 60 minutes"
        )),
        Err(reason) => reasons.push(reason),
    }
    reasons.dedup();
    if reasons.is_empty() {
        Verdict::Held(note)
    } else {
        Verdict::Failed(reasons)
    }
}

/// Whether the Mayor's session is down: `None` when it is active, else what
/// stands in its place.
fn session(watch: &Watch) -> Result<Option<String>, String> {
    let listing = watch.gc_json(&["session", "list", "--json"])?;
    let sessions = listing["sessions"]
        .as_array()
        .ok_or("`gc session list --json` listed no sessions")?;
    let mayors: Vec<&Value> = sessions
        .iter()
        .filter(|session| session["template"] == "mayor")
        .collect();
    if mayors
        .iter()
        .any(|session| session["state"] == "active" && session["closed"] != true)
    {
        return Ok(None);
    }
    // A session still open is the Mayor's present state; a closed one is all
    // there is when no other is listed.
    let present = mayors
        .iter()
        .find(|session| session["closed"] != true)
        .or(mayors.first());
    Ok(Some(match present {
        Some(session) => format!(
            "the Mayor's session is {}",
            session["state"].as_str().unwrap_or("in a state not named")
        ),
        None => "the Mayor's session is not listed".into(),
    }))
}

/// How many messages to the Mayor from another sender have waited more than
/// an hour. The Mayor's own handoff mail is read by its next session, not by
/// a turn.
fn unread(watch: &Watch) -> Result<usize, String> {
    let inbox = watch.gc_json(&["mail", "inbox", "mayor", "--json"])?;
    let messages = inbox["messages"]
        .as_array()
        .ok_or("`gc mail inbox mayor --json` listed no messages")?;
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

/// Condition 3, the first half of the lifecycle's clock: every escalation bead
/// is attended. The operator's answers are reported to the Mayor once, a
/// proposal whose ping failed is delivered, and the escalation check is kept
/// up while no proposal is open. A bead that cannot be attended fails the
/// condition by its slug and the step, and the other beads are still
/// attended.
fn escalations(watch: &Watch, state: &State) -> Verdict {
    let mut reasons = Vec::new();
    let store = Store::new(watch.city, watch.env);
    let carrier = match escalation_check(watch.env) {
        Ok(carrier) => Some(carrier),
        Err(reason) => {
            reasons.push(reason);
            None
        }
    };
    let since = state
        .last_run()
        .map(|last| Utc(last.0.saturating_sub(SCAN_OVERLAP_SECS)))
        .unwrap_or_else(|| Utc(watch.now.0.saturating_sub(SCAN_REACH_SECS)));
    let open = match store.open_escalations() {
        Ok(open) => Some(open),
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
        Err(error) => {
            reasons.push(format!(
                "the closed escalations: {}",
                first_line(&error.to_string())
            ));
            Vec::new()
        }
    };

    for bead in open.iter().flatten().chain(&closed) {
        if watch.deadline <= Instant::now() {
            reasons.push(RAN_OUT.into());
            break;
        }
        reasons.extend(attend(watch, &store, carrier.as_ref(), bead));
    }

    // Between proposals the escalation check stays up and quiet.
    if let (Some(open), Some(carrier)) = (&open, &carrier)
        && open.is_empty()
        && let Err(error) = carrier.clear()
    {
        reasons.push(format!("the escalation check: {error}"));
    }

    reasons.dedup();
    if reasons.is_empty() {
        Verdict::Held(None)
    } else {
        Verdict::Failed(reasons)
    }
}

/// The escalation check, when the file that holds its URL can be read.
fn escalation_check(env: &Env) -> Result<Healthchecks, String> {
    let file = env
        .get(OsStr::new(channel::PING_VARIABLE))
        .filter(|file| !file.is_empty())
        .ok_or_else(|| {
            format!(
                "{} is not set: it names the escalation check's ping file",
                channel::PING_VARIABLE
            )
        })?;
    read_ping_file(Path::new(file)).map_err(|error| error.to_string())?;
    Ok(Healthchecks {
        ping_file: PathBuf::from(file),
        env: env.clone(),
        pause: carrier::PAUSE,
    })
}

/// One escalation bead: report the operator's answers, then deliver the
/// proposal if its ping failed. Each step that fails is a reason, by slug.
fn attend(
    watch: &Watch,
    store: &Store,
    carrier: Option<&Healthchecks>,
    bead: &Bead,
) -> Vec<String> {
    let slug = slug_of(bead);
    let mut reasons = Vec::new();
    let mut fail = |step: &str, why: &str| {
        // The bead's ID is for store commands, not for what is pinged.
        let why = why.replace(&bead.id, "the bead");
        reasons.push(format!("{slug}: {step}: {}", first_line(&why)));
    };
    if let Err((step, why)) = report(watch, store, bead, &slug) {
        fail(step, &why);
    }
    if let Some(carrier) = carrier
        && bead.status != "closed"
        && !bead.metadata.contains_key(PINGED_AT)
    {
        match carrier.send(&bead.description) {
            Ok(()) => {
                if let Err(error) =
                    store.set_metadata(&bead.id, &[(PINGED_AT, &watch.now.to_string())])
                {
                    fail("recording the delivery", &error.to_string());
                }
            }
            Err(error) => fail("delivering the proposal", &error.to_string()),
        }
    }
    reasons
}

/// The change the bead is about: the label that is not `escalation`.
fn slug_of(bead: &Bead) -> String {
    bead.labels
        .iter()
        .find(|label| label.as_str() != "escalation")
        .cloned()
        .unwrap_or_else(|| "an escalation".into())
}

/// What the operator did to a proposal.
struct Event {
    at: Utc,
    kind: &'static str,
    text: String,
}

/// Mail the Mayor the operator's events on the bead newer than the last
/// reported, once, and record the newest. An event is the operator's when
/// its comment's author is neither `mayor` nor an order, or when the bead was
/// closed and `closed_by` is not `mayor`. On failure the step and why.
fn report(
    watch: &Watch,
    store: &Store,
    bead: &Bead,
    slug: &str,
) -> Result<(), (&'static str, String)> {
    let after = bead
        .meta_time(REPORTED_THROUGH)
        .or_else(|| bead.meta_time(SENT_AT))
        .unwrap_or(Utc(0));
    let comments = store
        .comments(&bead.id)
        .map_err(|error| ("reading the comments", error.to_string()))?;
    let mut events: Vec<Event> = comments
        .into_iter()
        .filter(|comment| {
            comment.author != "mayor"
                && !comment.author.starts_with("order:")
                && comment.created_at > after
        })
        .map(|comment| Event {
            at: comment.created_at,
            kind: "comment",
            text: comment.text,
        })
        .collect();
    if bead.status == "closed"
        && bead.meta_text(CLOSED_BY).as_deref() != Some("mayor")
        && let Some(closed) = bead.closed_at.filter(|closed| *closed > after)
    {
        events.push(Event {
            at: closed,
            kind: "closed",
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
    let subject = format!("weforge-watchdog: {slug}: the operator answered the proposal");
    let mut body = format!("The operator answered the proposal of {slug}: {first}\n\n");
    for event in &events {
        body.push_str(&format!("{} {}: {}\n", event.at, event.kind, event.text));
    }
    body.push_str(&format!(
        "\nTo find it: gc bd --city {} list --label escalation --label {slug}\n(add --all if it is closed)\n",
        watch.city.display()
    ));
    let key = format!("weforge-watchdog:{}:report:{newest}", bead.id);
    watch
        .gc(
            &[
                "mail", "send", "mayor", "--notify", "-s", &subject, "-m", &body, "--dedup", &key,
            ],
            READ_BOUND,
        )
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
        })?;
    store
        .set_metadata(&bead.id, &[(REPORTED_THROUGH, &newest.to_string())])
        .map_err(|error| ("recording the report", error.to_string()))
}

/// Condition 2: the city's store answers within a minute.
fn store(watch: &Watch) -> Verdict {
    let answered = watch.gc(&["bd", "list", "-n", "1"], STORE_BOUND);
    match answered {
        Ok(_) => Verdict::Held(None),
        Err(Fault::RanOut) => Verdict::Failed(vec![RAN_OUT.into()]),
        Err(Fault::Command(error)) if error.status == -1 && error.output.contains("timed out") => {
            Verdict::Failed(vec![
                "the city's store did not answer within 60 seconds".into(),
            ])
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

/// Condition 4: the bridge, when it is enabled, ran within half an hour.
fn bridge(watch: &Watch) -> Verdict {
    let failed = |reason: String| Verdict::Failed(vec![reason]);
    let orders = match watch.gc_json(&["order", "list", "--json"]) {
        Ok(orders) => orders,
        Err(reason) => return failed(reason),
    };
    let Some(orders) = orders["orders"].as_array() else {
        return failed("`gc order list --json` listed no orders".into());
    };
    let enabled = orders
        .iter()
        .any(|order| order["name"] == "bridge" && order["enabled"] == true);
    if !enabled {
        return Verdict::Held(None);
    }
    let history = match watch.gc_json(&["order", "history", "bridge", "--json", "--limit", "1"]) {
        Ok(history) => history,
        Err(reason) => return failed(reason),
    };
    let Some(entries) = history["entries"].as_array() else {
        return failed("`gc order history bridge --json` listed no entries".into());
    };
    let Some(entry) = entries.first() else {
        return failed("no bridge run is recorded".into());
    };
    let Some(executed) = entry["executed"]
        .as_str()
        .and_then(|text| Utc::parse(text).ok())
    else {
        return failed("the bridge's last run has no readable executed time".into());
    };
    let ago = watch.now.since(executed);
    if ago > BRIDGE_LIMIT_SECS {
        failed(format!("the bridge last ran {} minutes ago", ago / 60))
    } else {
        Verdict::Held(None)
    }
}

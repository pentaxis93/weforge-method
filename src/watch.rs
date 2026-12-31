//! The watcher: it wakes the Mayor or the liaison when something needs them,
//! and while it is live it keeps the clock of the proposals.
//!
//! A run reads each input once, keeps the clock, judges each case on what was
//! read, saves the letters it will send, sends them and writes the record the
//! alarm reads. A case that cannot be judged is skipped alone, and what it told
//! stays told.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::charge::Recorded;
use crate::city::{self, Beads, City};
use crate::clock::Utc;
use crate::events::{self, Cursor};
use crate::outcome::{self, Outcome};
use crate::settings::Settings;
use crate::standing::{LIAISON, MAYOR};
use crate::state::{self, kept, lock, save};
use crate::supervisor_api::{Readiness, city_ready, skip_for_start};

pub(crate) mod builds;
mod codex;
mod due;
mod guards;
mod harness;
mod letters;
mod proposals;
pub(crate) mod sessions;
pub(crate) mod work;

type Env = HashMap<OsString, OsString>;

const STATE: &str = "watch.json";
/// What stands as unjudged while a letter cannot be sent.
const LETTERS: &str = "letters";
const RECORD: &str = "watch-record.json";
/// A run has 150 seconds, of which the last 40 are kept for the letters and the
/// record.
const RUN: Duration = Duration::from_secs(150);
const JUDGING: Duration = Duration::from_secs(110);
/// A case that has not been judged for this long is told to the Mayor, and the
/// other projects' messages, which come and go, to the liaison after an hour.
const UNJUDGED: u64 = 15 * 60;
const UNHEARD: u64 = 60 * 60;
const EVENTS: [&str; 6] = [
    "bead.closed",
    "order.completed",
    "order.failed",
    "order.skipped",
    "controller.started",
    "session.woke",
];

pub enum Command {
    Run,
    List {
        json: bool,
    },
    /// The start hook: what is remembered for the session that starts.
    Session,
}

/// Run the watcher: 0 done or busy, 1 a failure, 2 no city named.
pub fn run(command: Command, city: Option<PathBuf>, env: &Env) -> i32 {
    let Some(city) = city::named(city, env) else {
        // A start hook outside a city has nothing to say.
        if matches!(command, Command::Session) {
            return 0;
        }
        eprintln!("watch: set GC_CITY or pass --city");
        return 2;
    };
    let done = match command {
        Command::Run => order(&city, env),
        Command::List { json } => letters::list(&city, env, json),
        Command::Session => letters::session(&city, env),
    };
    match done {
        Ok(()) => 0,
        Err(reason) => {
            eprintln!("watch: {reason}");
            1
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    /// Where the event log was read to, and when the newest event read was
    /// recorded.
    cursor: Option<Cursor>,
    event_at: Option<String>,
    /// The time from which closes were lost to a gap in the log, until the
    /// stores have been asked for them.
    gap: Option<String>,
    useful_at: Option<String>,
    /// Whether the last run sent its letters.
    live: bool,
    /// What was told and is remembered, by its key, which opens with its case.
    told: BTreeMap<String, Told>,
    /// Since when each thing that counts only once it has stood a while has
    /// been found.
    since: BTreeMap<String, u64>,
    /// The lists that held something when last read.
    held: BTreeSet<String>,
    unjudged: BTreeMap<String, Blind>,
    pending: BTreeMap<String, letters::Letter>,
    /// The closes read from the log that are still to be judged.
    closed: Vec<work::Closed>,
    orders: BTreeMap<String, guards::Streak>,
    /// When the controller last started.
    started: u64,
    charges: HashMap<String, Recorded>,
    /// The proposals' ping file from the last settings that could be read.
    ping: Option<PathBuf>,
    /// When the proposals were last all read and attended.
    proposals_at: Option<String>,
    // What the standing list shows beside what was told.
    sessions: Vec<sessions::Seen>,
    lost: Vec<guards::Unanswered>,
}

#[derive(Serialize, Deserialize)]
struct Told {
    to: String,
    line: String,
    /// The beads it concerns, which the standing list gives and no letter does.
    #[serde(default)]
    ids: Vec<String>,
    /// When it was told; of a build's end, when it ended.
    at: u64,
    /// Forgotten at the first run that neither finds nor keeps it, where any
    /// other thing is at the second such run in a row.
    held: bool,
    #[serde(default)]
    misses: u8,
    /// The piece a build that ended concerns: its change's slug.
    #[serde(default)]
    piece: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Blind {
    since: u64,
    why: String,
}

/// What a run reads once, for every case.
struct Reads {
    now: Utc,
    log: Result<(), String>,
    /// The rows of `gc session list`: which sessions there are, and whether
    /// each runs.
    sessions: Result<Vec<Value>, String>,
    /// The sessions' own beads, which also say why one cannot start.
    records: Result<Vec<Value>, String>,
    rigs: Result<Value, String>,
    /// Of [`Beads`], `all` and `stores` hold the open, claimed and blocked, the
    /// second by scope; `rows()` adds the deferred; `wisps` stand apart.
    beads: Result<Beads, String>,
    /// Read where the beads were.
    proposals: Result<Vec<proposals::Proposed>, String>,
    mail: Result<Vec<Value>, String>,
    harness: Result<harness::Harness, String>,
    settings: Result<Settings, String>,
}

/// Why a case was not judged.
enum Miss {
    /// A read it needs failed, which is told of under the read's own name.
    Read,
    Why(String),
}

impl From<String> for Miss {
    fn from(why: String) -> Self {
        Miss::Why(why)
    }
}

fn need<T>(read: &Result<T, String>) -> Result<&T, Miss> {
    read.as_ref().map_err(|_| Miss::Read)
}

/// What a run's cases find. Every key opens with its case's word in [`CASES`]
/// and a colon, by which what an unjudged case told is kept.
struct Out {
    now: u64,
    /// Each thing found, by its key, in the order found.
    found: Vec<(String, Told)>,
    /// Keys kept though their thing was not found anew.
    kept: BTreeSet<String>,
    before: BTreeMap<String, u64>,
    since: BTreeMap<String, u64>,
    /// The sessions, their names and their beads already told of as stopped,
    /// so that one stop is one notice.
    stopped: HashSet<String>,
    /// The IDs of the sessions that wait on a prompt, once they are read.
    waiting: Option<HashSet<String>>,
}

impl Out {
    fn new(before: BTreeMap<String, u64>, now: Utc) -> Out {
        Out {
            now: now.0,
            found: Vec::new(),
            kept: BTreeSet::new(),
            before,
            since: BTreeMap::new(),
            stopped: HashSet::new(),
            waiting: None,
        }
    }

    /// Tell `to` of something that stands: it is forgotten once two runs in a
    /// row have missed it.
    fn tell(&mut self, key: String, to: &'static str, line: String) -> &mut Told {
        let told = Told {
            to: to.into(),
            line,
            ids: Vec::new(),
            at: self.now,
            held: false,
            misses: 0,
            piece: None,
        };
        &mut self.found.push_mut((key, told)).1
    }

    fn keep(&mut self, key: &str) {
        self.kept.insert(key.to_owned());
    }

    /// Since when `key` has been found, run after run.
    fn since(&mut self, key: &str) -> u64 {
        let first = *self.before.get(key).unwrap_or(&self.now);
        self.since.insert(key.to_owned(), first);
        first
    }

    /// Whether `key` was found at an earlier run too.
    fn again(&mut self, key: &str) -> bool {
        self.since(key) < self.now
    }
}

impl Told {
    /// Remember it until its case keeps it no longer.
    fn held(&mut self) -> &mut Self {
        self.held = true;
        self
    }

    fn bead(&mut self, id: &str) -> &mut Self {
        self.ids.push(id.to_owned());
        self
    }
}

type Case = fn(&City<'_>, &Reads, &mut State, &mut Out) -> Result<(), Miss>;

/// The cases, each a row of the design's table and named as it is there, with
/// the word that opens the keys of what it finds. Their order is the order of a
/// letter's lines, and for a stop, which of them tells it.
const CASES: [(&str, Case); 22] = [
    ("cannot", sessions::a_session_cannot_start),
    ("lost", sessions::a_piece_lost_its_session),
    ("prompt", sessions::a_prompt_waits),
    ("stopped", sessions::a_session_stopped),
    ("uncharged", sessions::a_hand_cannot_be_read),
    ("on-liaison", sessions::a_hand_waits_on_the_liaison),
    ("build", work::a_build_ended),
    ("blocked", work::a_step_is_blocked),
    ("start", work::work_can_start),
    ("idle", work::nothing_starts),
    ("unlisted", work::work_no_list_shows),
    ("date", due::a_date_came),
    ("item", due::an_items_date_came),
    ("answered", proposals::the_operator_answered),
    ("passed", proposals::a_proposal_passed),
    ("other", due::another_project_wrote),
    ("check", guards::a_check_is_down),
    ("disk", guards::a_disk_fills),
    ("order", guards::an_order_keeps_failing),
    ("public", guards::a_public_output_is_overdue),
    ("controller", guards::the_controller_is_slow),
    ("mail", guards::mail_no_session_will_take),
];

fn order(city: &Path, env: &Env) -> Result<(), String> {
    if city_ready(city, env) == Readiness::NotYet {
        return match skip_for_start("watch", env) {
            0 => Ok(()),
            _ => Err("cannot declare the skipped run".into()),
        };
    }
    let dir = state::city_dir(city);
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let Some(_lock) = lock(&dir.join("watch.lock"), Duration::ZERO)? else {
        println!("busy: another run holds the lock");
        return outcome::declare(env, Outcome::Skipped, "another run holds the lock", &[])
            .map_err(|error| format!("cannot declare the skipped run: {error}"));
    };
    let start = Instant::now();
    let judge = City {
        city,
        env,
        deadline: start + JUDGING,
    };
    let now = judge.now()?;
    let path = dir.join(STATE);
    let mut state: State = kept(&path)?;
    let mut reads = Reads::take(&judge, now, &mut state);
    let (live, attended) = proposals::attend(&judge, &mut reads, &mut state);
    if reads.proposals.is_ok() && attended.is_ok() {
        state.proposals_at = Some(now.to_string());
    }
    let (new, read_all) = judge_all(&judge, &reads, attended, &mut state);
    let send = City {
        deadline: start + RUN,
        ..judge
    };
    letters::post(live, &mut state, new, now.0);
    // Saved before anything is sent: a run that stops here sends at the next.
    save(&path, &state)?;
    let sent = letters::deliver(&send, &mut state, &path);
    // No letter can say that none goes out: the record does, for the alarm.
    blind(
        &mut state,
        now.0,
        LETTERS,
        sent.as_ref().err().map(String::as_str),
    );
    if read_all && state.gap.is_none() && sent.is_ok() {
        state.useful_at = Some(send.now()?.to_string());
    }
    save(&path, &state)?;
    record(&dir.join(RECORD), &state)?;
    sent
}

/// Judge every case and settle what is told: the new lines for each reader, and
/// whether each of the reads that a run is useful by succeeded and the
/// proposals were `attended`.
fn judge_all(
    city: &City<'_>,
    reads: &Reads,
    attended: Result<(), String>,
    state: &mut State,
) -> (letters::Lines, bool) {
    let now = reads.now.0;
    let mut out = Out::new(std::mem::take(&mut state.since), reads.now);
    let mut judged = BTreeSet::from(["unjudged"]);
    let faults = reads.faults(attended.err());
    for (name, fault) in &faults {
        blind(state, now, name, fault.as_deref());
    }
    blind(
        state,
        now,
        "settings",
        reads.settings.as_ref().err().map(String::as_str),
    );
    for (name, case) in CASES {
        match case(city, reads, state, &mut out) {
            Ok(()) => {
                judged.insert(name);
                blind(state, now, name, None);
            }
            Err(Miss::Read) => {}
            Err(Miss::Why(why)) => blind(state, now, name, Some(&why)),
        }
    }
    for (name, Blind { since, .. }) in &state.unjudged {
        // A letter saying that none goes out could only arrive once one does.
        if name == LETTERS {
            continue;
        }
        let (to, after) = match name.as_str() {
            "other" => (LIAISON, UNHEARD),
            _ => (MAYOR, UNJUDGED),
        };
        if now.saturating_sub(*since) >= after {
            // The reason may hold a store ID, so the letter leaves it to the list.
            let line = format!(
                "The watcher cannot judge its case {name:?}; gc weforge-method watch says why."
            );
            out.tell(format!("unjudged:{name}"), to, line).held();
        }
    }
    let new = settle(state, out, &judged);
    (new, faults.iter().all(|(_, fault)| fault.is_none()))
}

/// Note why the case `name` could not be judged or carried out, or that it
/// could.
fn blind(state: &mut State, now: u64, name: &str, why: Option<&str>) {
    let Some(why) = why else {
        state.unjudged.remove(name);
        return;
    };
    // A reason is one line: gc's own may run on.
    let why = why.lines().next().unwrap_or_default().to_owned();
    println!("unjudged: {name}: {why}");
    let entry = state.unjudged.entry(name.to_owned());
    entry
        .or_insert(Blind {
            since: now,
            why: String::new(),
        })
        .why = why;
}

/// Remember what was found, forget what is over, and give each reader's new
/// lines. Nothing is forgotten of a case that was not judged, and what it had
/// found before it failed is told all the same.
fn settle(state: &mut State, out: Out, judged: &BTreeSet<&str>) -> letters::Lines {
    let mut new = letters::Lines::default();
    let mut found = BTreeSet::new();
    for (key, thing) in out.found {
        found.insert(key.clone());
        match state.told.get_mut(&key) {
            // The words stay as first told; the beads may have changed.
            Some(told) => (told.misses, told.ids) = (0, thing.ids),
            None => {
                new.entry(thing.to.clone())
                    .or_default()
                    .push(thing.line.clone());
                state.told.insert(key, thing);
            }
        }
    }
    let case = |key: &str| key.split_once(':').map_or("", |(case, _)| case).to_owned();
    state.told.retain(|key, told| {
        if found.contains(key) || out.kept.contains(key) {
            told.misses = 0;
            return true;
        }
        if !judged.contains(case(key).as_str()) {
            return true;
        }
        told.misses += 1;
        !told.held && told.misses < 2
    });
    // A case that was not judged neither finds anew nor forgets.
    let unjudged = out.before.into_iter();
    state
        .since
        .extend(unjudged.filter(|(key, _)| !judged.contains(case(key).as_str())));
    state.since.extend(out.since);
    new
}

impl Reads {
    /// Read the log, the sessions, the beads, the mail and the harness's files,
    /// one after another.
    fn take(city: &City<'_>, now: Utc, state: &mut State) -> Reads {
        let log = take_events(city, state);
        let harness = harness::read(city.env);
        let mut sessions = city.sessions().and_then(|rows| {
            believed(state, "sessions", rows.is_empty())?;
            Ok(rows)
        });
        // Gas City calls every session asleep when it cannot reach tmux, so a
        // process that runs overrules that word, for a piece that lost its
        // session and for whether the liaison runs.
        if let (Ok(rows), Ok(harness)) = (&mut sessions, &harness) {
            for row in rows {
                let name = row["session_name"].as_str();
                let process = name.and_then(|name| harness.get(name));
                if row["state"] == "asleep" && process.is_some_and(|process| process.alive) {
                    row["state"] = "active".into();
                }
            }
        }
        let records = city.session_records().and_then(|rows| {
            believed(state, "session records", rows.is_empty())?;
            Ok(rows)
        });
        let rigs = city.rigs();
        let beads = match &rigs {
            Ok(rigs) => city.open_beads(rigs).and_then(|beads| {
                // A scope holds something where any of its beads is listed,
                // a deferred one among them.
                let held: HashSet<Option<&str>> = beads.rows().map(|(rig, _)| rig).collect();
                believed(state, "beads of the city", !held.contains(&None))?;
                for (rig, _) in &beads.stores.rigs {
                    let name = format!("beads of {rig}");
                    believed(state, &name, !held.contains(&Some(rig.as_str())))?;
                }
                Ok(beads)
            }),
            Err(reason) => Err(reason.clone()),
        };
        let proposals = match &beads {
            Ok(beads) => proposals::read(city, beads, state, now),
            Err(reason) => Err(reason.clone()),
        };
        let mail = city.messages(&[]).and_then(|rows| {
            believed(state, "mail", rows.is_empty())?;
            Ok(rows)
        });
        Reads {
            now,
            log,
            sessions,
            records,
            rigs,
            beads,
            proposals,
            mail,
            harness,
            settings: crate::settings::load(city.city).map_err(|error| error.to_string()),
        }
    }

    /// What a run is useful by, each with why it failed, where it did: the
    /// reads, and the proposals, which failed where `attended` says so.
    fn faults(&self, attended: Option<String>) -> [(&'static str, Option<String>); 5] {
        let why = |read: Option<&String>| read.cloned();
        // Unread beads are told of once, under their own name.
        let proposals = self
            .beads
            .is_ok()
            .then(|| why(self.proposals.as_ref().err()).or(attended))
            .flatten();
        [
            ("event log", why(self.log.as_ref().err())),
            (
                "session list",
                why(self.sessions.as_ref().err().or(self.records.as_ref().err())),
            ),
            ("open beads", why(self.beads.as_ref().err())),
            ("open mail", why(self.mail.as_ref().err())),
            ("proposals", proposals),
        ]
    }
}

/// A list that held something when last read and is empty now is taken as
/// unread, and is believed when the next run finds it empty too.
fn believed(state: &mut State, name: &str, empty: bool) -> Result<(), String> {
    if !empty {
        state.held.insert(name.to_owned());
    } else if state.held.remove(name) {
        return Err(format!("the {name} came back empty"));
    }
    Ok(())
}

/// Take what the log holds since the last run into the state, so that the
/// cursor may move past it.
fn take_events(city: &City<'_>, state: &mut State) -> Result<(), String> {
    let tail = events::read(&city.city.join(".gc"), state.cursor.as_ref(), &EVENTS)?;
    // Events were lost: the log was turned over and its archive is gone too.
    if tail.gap {
        // What closed meanwhile is asked of the stores. No run of an order can
        // be counted across the hole, nor the time with no session started.
        state.gap = state.gap.take().or_else(|| state.event_at.clone());
        state.orders.clear();
        state.since.remove("idle:");
    }
    state.cursor = Some(tail.cursor);
    state.event_at = tail.at.or(state.event_at.take());
    // On a first read the log's older events are no news, but the grace after a
    // controller's start runs from the last of them.
    let starts = tail.earlier.into_iter();
    let starts = starts.filter(|event| event.kind == "controller.started");
    for event in starts.chain(tail.events) {
        match event.kind.as_str() {
            "bead.closed" => state.closed.extend(work::Closed::of(&event.payload)),
            "controller.started" => {
                state.started = Utc::parse(&event.ts).map_or(state.started, |at| at.0);
            }
            "session.woke" => work::woke(state, &event.subject),
            _ => guards::order_ran(state, &event),
        }
    }
    Ok(())
}

/// Write the record the alarm reads, by a rename. The alarm sends its `why` off
/// the host, so no path, ID or output of a command stands there.
fn record(path: &Path, state: &State) -> Result<(), String> {
    let unjudged: Vec<Value> = state
        .unjudged
        .iter()
        .map(|(case, blind)| {
            let why = match case.as_str() {
                LETTERS => "the watcher's letters cannot be sent".to_owned(),
                _ => format!("the case {case:?} cannot be judged"),
            };
            json!({"case": case, "since": Utc(blind.since).to_string(), "why": why})
        })
        .collect();
    let mut record = json!({ "unjudged": unjudged });
    for (field, at) in [
        ("useful_at", &state.useful_at),
        ("event_at", &state.event_at),
    ] {
        // Gas City writes its own times with a fraction and an offset.
        if let Some(Ok(at)) = at.as_deref().map(Utc::parse) {
            record[field] = at.to_string().into();
        }
    }
    save(path, &record)
}

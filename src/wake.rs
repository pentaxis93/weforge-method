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
//! mail unless the Mayor has read it.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ORDER_MAIL_SENDER;
use crate::capacity::pipeline::{self, Reason, Stage, Stores};
use crate::capacity::{burn, readings, table};
use crate::channel::carrier;
use crate::clock::Utc;
use crate::process;
use crate::standing;
use crate::state;
use crate::workflow::{self, StoreRead, rig_of};

type Env = HashMap<OsString, OsString>;

// Leave time for saving and exiting before the order's two-minute timeout.
const BUDGET: Duration = Duration::from_secs(100);
const CALL_BOUND: Duration = Duration::from_secs(20);
// A send and its nudge took 27.8 s on Babbie's store on 2026-11-12, and a
// nudge alone 14 to 18 s.
const MAIL_BOUND: Duration = Duration::from_secs(60);
const LOCK_WAIT: Duration = Duration::from_secs(30);
// A condition check has its order's check_timeout, thirty seconds: a gc call,
// a short wait for a run's lock, and the time to save.
const CHECK_BUDGET: Duration = Duration::from_secs(25);
const CHECK_LOCK_WAIT: Duration = Duration::from_secs(5);
/// How long a standing session must have been idle, and a mail unread, before
/// the sweep opens the turn the mail is owed.
const GRACE: u64 = 120;

/// Which order is running.
pub enum Command {
    Closed,
    Crashed,
    Sweep,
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

#[derive(Default, Deserialize, Serialize)]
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
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    hands: HashMap<String, Hand>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    blocked: HashMap<String, Blocked>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    checks: HashMap<String, Episode>,
    /// Meters reading behind while the queue holds ready work, by meter.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    room: HashMap<String, Episode>,
    /// Charged beads whose charge time the sweep cannot read, by bead ID.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    unreadable: HashMap<String, Episode>,
    /// The IDs of the unread mail a nudge covered, by standing session's alias.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    owed: HashMap<String, Vec<String>>,
}

impl State {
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

#[derive(Deserialize, Serialize)]
struct Blocked {
    fingerprint: String,
    episode: Episode,
}

#[derive(Default, Deserialize, Serialize)]
struct Hand {
    charge: String,
    seen: bool,
    episode: Option<Episode>,
}

#[derive(Deserialize, Serialize)]
struct Episode {
    start: String,
    mailed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hand_case: Option<HandCase>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
enum HandCase {
    #[serde(rename = "hand-not-started")]
    NotStarted,
    #[serde(rename = "hand-quiet")]
    Quiet,
    #[serde(rename = "hand-gone")]
    Gone,
}

impl HandCase {
    const ALL: [Self; 3] = [Self::NotStarted, Self::Quiet, Self::Gone];

    fn key(self) -> &'static str {
        match self {
            Self::NotStarted => "hand-not-started",
            Self::Quiet => "hand-quiet",
            Self::Gone => "hand-gone",
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::NotStarted => "has not started",
            Self::Quiet => "is quiet",
            Self::Gone => "is gone",
        }
    }
}

struct Wake<'a> {
    city: &'a Path,
    env: &'a Env,
    deadline: Instant,
}

impl Wake<'_> {
    fn sweep(&self, state: &mut State, path: &Path) -> Result<(), String> {
        let now = Utc::now(self.env).map_err(|_| "cannot read the current UTC time")?;
        let quiet = self
            .env
            .get(OsStr::new("WEFORGE_WAKE_QUIET"))
            .map(|value| value.to_str().ok_or("WEFORGE_WAKE_QUIET is not text"))
            .transpose()?
            .unwrap_or("15m");
        let (digits, multiplier) = if let Some(digits) = quiet.strip_suffix('m') {
            (digits, 60)
        } else if let Some(digits) = quiet.strip_suffix('s') {
            (digits, 1)
        } else {
            return Err("WEFORGE_WAKE_QUIET must be <n>m or <n>s".into());
        };
        let quiet = digits
            .parse::<u64>()
            .ok()
            .filter(|_| digits.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|n| n.checked_mul(multiplier))
            .ok_or("WEFORGE_WAKE_QUIET must be <n>m or <n>s")?;
        let rigs = crate::rigs::listing_or(self.city, || self.json(&["rig", "list", "--json"]))?;
        let listing = rigs["rigs"]
            .as_array()
            .ok_or("gc rig list did not return rigs")?;
        let sessions = self.json(&["session", "list", "--json"])?;
        let sessions = sessions["sessions"]
            .as_array()
            .ok_or("gc session list did not return sessions")?;
        let mut beads = Vec::new();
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
                "--status",
                "open,in_progress,blocked",
            ]);
            let values = self.json(&args)?;
            let rows = values
                .as_array()
                .ok_or("gc bd list did not return beads")?
                .clone();
            beads.extend(rows.iter().cloned());
            match name {
                Some(name) => stores.rigs.push((name.to_owned(), rows)),
                None => stores.city = rows,
            }
        }
        let mut charged = HashSet::new();
        let mut unreadable = HashSet::new();
        let mut mailed = false;
        for bead in &beads {
            let metadata = &bead["metadata"];
            let Some(alias) = text(metadata, "weforge.charge.hand") else {
                continue;
            };
            if !charged.insert(alias.to_owned()) {
                continue;
            }
            let Some((charge, at)) = text(metadata, "weforge.charge.at")
                .and_then(|charge| Some((charge, Utc::parse(charge).ok()?)))
            else {
                // One charge the sweep cannot read stops no other report. Its
                // hand's state stands, and the Mayor hears of it once, without
                // the value, which may be any text.
                let id = text(bead, "id").ok_or("charged bead has no ID")?;
                unreadable.insert(id.to_owned());
                let episode = state
                    .unreadable
                    .entry(id.to_owned())
                    .or_insert_with(|| Episode {
                        start: now.to_string(),
                        mailed: false,
                        hand_case: None,
                    });
                if !episode.mailed {
                    let start = episode.start.clone();
                    let slug = self.charge_slug(bead, &rigs)?;
                    let (store, rig) = rig_of(id, &rigs)?;
                    let subject = format!(
                        "{}: a charge time is malformed",
                        slug.as_deref().unwrap_or("wake")
                    );
                    let body = format!(
                        "The charge of hand {alias} has no weforge.charge.at the wake reads, so the sweep skips it. Record it as date -u +%Y-%m-%dT%H:%M:%SZ writes it.\nRead gc --city {} bd --rig {store} list --metadata-field weforge.charge.hand={alias}.",
                        self.city.display()
                    );
                    save_state(path, state)?;
                    self.sweep_mail(
                        "charge-malformed",
                        id,
                        &start,
                        &subject,
                        &body,
                        &format!("charge-malformed {rig}"),
                    )?;
                    state.unreadable.get_mut(id).unwrap().mailed = true;
                    mailed = true;
                }
                continue;
            };
            let hand = state.hands.entry(alias.to_owned()).or_default();
            if hand.charge != charge {
                *hand = Hand {
                    charge: charge.to_owned(),
                    ..Hand::default()
                };
            }
            let session = hand_session(sessions, alias);
            let phase = session.map(|session| session_phase(text(session, "state")));
            let case = if let Some((session, phase)) = session.zip(phase)
                && phase != Phase::Starting
            {
                hand.seen = true;
                if phase == Phase::Stopped {
                    Some(HandCase::Gone)
                } else {
                    // Gas City's Manager.EnrichInfo overlays last_active with
                    // the runtime's GetLastActivity for active sessions. Use
                    // that public signal, including activity during a command.
                    // Asleep rows have no live overlay and may carry Go's zero
                    // time: it means no recorded activity, older than the limit.
                    let active = last_active(session)
                        .ok_or("a hand session has no valid last_active time")?;
                    if (now.since(active).max(0) as u64) > quiet {
                        Some(HandCase::Quiet)
                    } else {
                        hand.episode = None;
                        None
                    }
                }
            } else if phase == Some(Phase::Starting) && hand.seen {
                // A hand once seen whose session is starting again, as when
                // Gas City wakes it, is neither gone nor unstarted.
                None
            } else if hand.seen {
                Some(HandCase::Gone)
            } else if (now.since(at).max(0) as u64) > quiet {
                Some(HandCase::NotStarted)
            } else {
                None
            };
            if let Some(case) = case {
                let episode = hand.episode.get_or_insert_with(|| Episode {
                    start: if matches!(case, HandCase::NotStarted) {
                        charge.to_owned()
                    } else {
                        now.to_string()
                    },
                    mailed: false,
                    hand_case: Some(case),
                });
                if !episode.mailed {
                    if episode.hand_case.is_none() {
                        // Older pending state has no case. The mail store is
                        // the only record of a delivery before its flag saved.
                        if self.hand_mail_exists(alias, &episode.start)? {
                            episode.mailed = true;
                            continue;
                        }
                        episode.hand_case = Some(case);
                    }
                    let case = episode.hand_case.unwrap();
                    let words = case.words();
                    let case = case.key();
                    let slug = self.charge_slug(bead, &rigs)?;
                    let subject = format!("{}: a hand {words}", slug.as_deref().unwrap_or("wake"));
                    let body = format!(
                        "Hand {alias} {words}.\nRead gc --city {} session peek {alias}.",
                        self.city.display()
                    );
                    let start = episode.start.clone();
                    let label = format!(
                        "{case} {}",
                        rig_of(text(bead, "id").ok_or("charged bead has no ID")?, &rigs)?.1
                    );
                    // Persist the pending identity while holding the state lock.
                    // A delivered mail can then be retried with the same key if
                    // the process stops before saving its mailed flag.
                    save_state(path, state)?;
                    self.sweep_mail(case, alias, &start, &subject, &body, &label)?;
                    state
                        .hands
                        .get_mut(alias)
                        .unwrap()
                        .episode
                        .as_mut()
                        .unwrap()
                        .mailed = true;
                    mailed = true;
                }
            }
        }
        state.hands.retain(|alias, _| charged.contains(alias));
        state.unreadable.retain(|id, _| unreadable.contains(id));
        let blocked = beads
            .iter()
            .filter(|b| {
                b["status"] == "blocked" && text(&b["metadata"], "gc.root_bead_id").is_some()
            })
            .collect::<Vec<_>>();
        let messages = if blocked.is_empty() {
            Value::Array(vec![])
        } else {
            self.json(&[
                "bd",
                "list",
                "--json",
                "-n",
                "0",
                "--type",
                "message",
                "--status",
                "open",
                "--assignee",
                "mayor",
            ])?
        };
        let messages = messages
            .as_array()
            .ok_or("gc bd list did not return mail beads")?;
        let mut parked = HashSet::new();
        for bead in blocked {
            let id = text(bead, "id").ok_or("blocked step has no ID")?;
            parked.insert(id.to_owned());
            let metadata = &bead["metadata"];
            let root = workflow::build_root(self, bead, &rigs)?;
            let root_id = text(&root, "id").ok_or("blocked step's build has no ID")?;
            let workflow_id =
                text(metadata, "gc.root_bead_id").ok_or("blocked step has no workflow")?;
            let workflow = if workflow_id == root_id {
                root.clone()
            } else {
                self.show(workflow_id, &rigs)?
            };
            let count = text(metadata, "weforge.park.count").unwrap_or("0");
            let resumed =
                text(&workflow["metadata"], "weforge.publish.resumed_at").unwrap_or("none");
            let fingerprint = format!("{workflow_id}:{count}:{resumed}");
            let entry = state
                .blocked
                .entry(id.to_owned())
                .or_insert_with(|| Blocked {
                    fingerprint: fingerprint.clone(),
                    episode: Episode {
                        start: now.to_string(),
                        mailed: false,
                        hand_case: None,
                    },
                });
            if entry.fingerprint != fingerprint {
                *entry = Blocked {
                    fingerprint,
                    episode: Episode {
                        start: now.to_string(),
                        mailed: false,
                        hand_case: None,
                    },
                };
            }
            let keys = [
                format!("weforge.parked:{id}:{count}"),
                format!("weforge.publish.parked:{workflow_id}:{resumed}"),
                format!("weforge.build.drain_failed:{root_id}"),
            ];
            // SendDeduped stores mail.dedup_key on an open message bead.
            // Marking read adds a label; it does not close the message.
            let lane_mailed = messages.iter().any(|m| {
                text(&m["metadata"], "mail.dedup_key")
                    .is_some_and(|key| keys.iter().any(|candidate| candidate == key))
            });
            if !entry.episode.mailed && !lane_mailed {
                let (store, rig) = rig_of(id, &rigs)?;
                let slug = workflow::slug(self, &root, &rigs)?;
                let subject = format!(
                    "{}: a step is blocked in {rig}",
                    slug.as_deref().unwrap_or("wake")
                );
                let mut body = format!(
                    "A step is blocked in {rig}.\nRead gc --city {} bd --rig {store} list",
                    self.city.display()
                );
                if let Some(slug) = slug {
                    body.push_str(&format!(" --label {slug}"));
                }
                body.push('.');
                let start = entry.episode.start.clone();
                save_state(path, state)?;
                self.sweep_mail(
                    "step-blocked",
                    id,
                    &start,
                    &subject,
                    &body,
                    &format!("step-blocked {rig}"),
                )?;
                state.blocked.get_mut(id).unwrap().episode.mailed = true;
                mailed = true;
            }
        }
        state.blocked.retain(|id, _| parked.contains(id));
        if let Some(key_file) = self.env.get(OsStr::new("WEFORGE_WAKE_CHECKS_KEY")) {
            match carrier::read_checks(Path::new(key_file), self.env, self.deadline) {
                Ok(checks) => {
                    let mut down = HashSet::new();
                    for check in checks {
                        if check.status != "down"
                            || matches!(check.name.as_str(), "city-healthy" | "mayor-escalation")
                        {
                            continue;
                        }
                        down.insert(check.name.clone());
                        let episode =
                            state
                                .checks
                                .entry(check.name.clone())
                                .or_insert_with(|| Episode {
                                    start: now.to_string(),
                                    mailed: false,
                                    hand_case: None,
                                });
                        if !episode.mailed {
                            let body = format!("A check is down.\nCheck: {}.", check.name);
                            let start = episode.start.clone();
                            save_state(path, state)?;
                            self.sweep_mail(
                                "check-down",
                                &check.name,
                                &start,
                                "wake: a check is down",
                                &body,
                                "check-down the city",
                            )?;
                            state.checks.get_mut(&check.name).unwrap().mailed = true;
                            mailed = true;
                        }
                    }
                    state.checks.retain(|name, _| down.contains(name));
                }
                Err(reason) => eprintln!("wake: {reason}"),
            }
        }
        self.owed_turns(state, path, now, sessions);
        mailed |= self.room(state, path, now, quiet, &stores, &rigs)?;
        if !mailed {
            println!("quiet: nothing stopped");
        }
        Ok(())
    }

    /// Wake the Mayor once per episode in which a meter reads behind while the
    /// queue holds ready work. Nothing else opens its turn then: with nothing
    /// running, no close or crash is due. The word is the card's, worked from
    /// the meter's recorded readings; ready work is a line the card shows
    /// queued or idle, neither held nor parked. An episode mails once it has
    /// held past the quiet limit, so that the gap between a part's merge and
    /// the next part's sling, which the merge's own mail covers, and a word
    /// flickering at its band's edge mail nothing. It ends when the meter
    /// reads otherwise or nothing is ready. A city with no capacity table has
    /// no case; one the sweep cannot read is one line of output and changes no
    /// episode. It runs last, so that its reads never spend the time an owed
    /// turn needs.
    fn room(
        &self,
        state: &mut State,
        path: &Path,
        now: Utc,
        quiet: u64,
        stores: &Stores,
        rigs: &Value,
    ) -> Result<bool, String> {
        let behind = match self.room_meters(now, stores, rigs) {
            Ok(behind) => behind,
            Err(reason) => {
                eprintln!("wake: room: {reason}");
                return Ok(false);
            }
        };
        state
            .room
            .retain(|meter, _| behind.iter().any(|(id, _)| id == meter));
        let mut mailed = false;
        for (meter, label) in behind {
            let episode = state.room.entry(meter.clone()).or_insert_with(|| Episode {
                start: now.to_string(),
                mailed: false,
                hand_case: None,
            });
            let held = Utc::parse(&episode.start)
                .map(|start| now.since(start).max(0) as u64 > quiet)
                .unwrap_or(true);
            if episode.mailed || !held {
                continue;
            }
            let start = episode.start.clone();
            let body = format!(
                "{label} reads behind, and the queue holds ready work.\nRead gc --city {} weforge-method capacity.",
                self.city.display()
            );
            save_state(path, state)?;
            self.sweep_mail(
                "meter-behind",
                &meter,
                &start,
                &format!("wake: {label} reads behind"),
                &body,
                &format!("meter-behind {label}"),
            )?;
            state.room.get_mut(&meter).unwrap().mailed = true;
            mailed = true;
        }
        Ok(mailed)
    }

    /// The meters, by ID and the card's label, that read behind while the
    /// queue holds ready work; none when nothing is ready.
    fn room_meters(
        &self,
        now: Utc,
        stores: &Stores,
        rigs: &Value,
    ) -> Result<Vec<(String, String)>, String> {
        if !self.city.join("capacity.toml").exists() {
            return Ok(vec![]);
        }
        // A parse error spans lines; its first names the file and the place.
        let table = table::load(self.city)
            .map_err(|error| error.lines().next().unwrap_or_default().to_owned())?;
        let readings = readings::load(&table.dir(self.city))
            .map_err(|_| "cannot read the capacity readings")?;
        let behind: Vec<_> = burn::rows(&table, &readings, now)
            .into_iter()
            .filter(|row| row.word.as_deref() == Some("behind"))
            .map(|row| (row.meter, row.label))
            .collect();
        if behind.is_empty() {
            return Ok(behind);
        }
        // A hold is recorded on the line's epic; the card reads it only for a
        // line in build or deploy, so a queued line's is read here.
        let held: HashSet<&str> = stores
            .city
            .iter()
            .filter(|epic| epic["issue_type"] == "epic")
            .filter(|epic| text(&epic["metadata"], "weforge.capacity.hold").is_some())
            .filter_map(|epic| {
                let mut slugs = epic["labels"]
                    .as_array()?
                    .iter()
                    .filter_map(Value::as_str)
                    .filter(|label| !label.is_empty() && !label.contains(':'));
                let slug = slugs.next()?;
                slugs.next().is_none().then_some(slug)
            })
            .collect();
        let queued = |pipeline: &pipeline::Pipeline| {
            pipeline
                .lines
                .iter()
                .any(|line| line.stage == Stage::Queued && !held.contains(line.slug.as_str()))
        };
        // A queued line's stage needs no build resolved, so the builds are
        // read only when no queued line settles it.
        if queued(&pipeline::pipeline(stores, &|_| Ok(None))) {
            return Ok(behind);
        }
        let pipeline = pipeline::pipeline(stores, &|bead| {
            let root = workflow::build_root(self, bead, rigs)?;
            workflow::slug(self, &root, rigs)
        });
        if !pipeline.unreadable.is_empty() {
            return Err(pipeline.unreadable.join("; "));
        }
        let ready = pipeline
            .lines
            .iter()
            .any(|line| line.reason == Some(Reason::Idle));
        Ok(if ready { behind } else { vec![] })
    }

    /// Open the turn a standing session is owed. A mail that arrives while its
    /// recipient is in a turn is queued by Gas City and may wait long after the
    /// turn ends, so the sweep nudges an idle standing session once for the
    /// unread mail from others that has waited past the grace. A busy session is
    /// left for the next run, so that nothing is queued behind its turn. A failure
    /// is one line of output, records nothing, and stops no other session's case.
    fn owed_turns(&self, state: &mut State, path: &Path, now: Utc, sessions: &[Value]) {
        for name in standing::NAMES {
            let Some(session) = standing::running(sessions, name) else {
                continue;
            };
            let idle = last_active(session).is_some_and(|at| now.since(at).max(0) as u64 > GRACE);
            if !idle {
                continue;
            }
            if let Err(reason) = self.owed_turn(state, path, now, name) {
                eprintln!("wake: the owed turn of {name}: {reason}");
            }
        }
    }

    fn owed_turn(
        &self,
        state: &mut State,
        path: &Path,
        now: Utc,
        name: &str,
    ) -> Result<(), String> {
        let inbox = self.json(&["mail", "inbox", name, "--json"])?;
        let messages = &inbox["messages"];
        if inbox.get("messages").is_none() || !messages.is_array() && !messages.is_null() {
            return Err("gc mail inbox did not return messages".into());
        }
        let unread = messages
            .as_array()
            .into_iter()
            .flatten()
            .filter(|message| message["read"] != true)
            .collect::<Vec<_>>();
        // A mail no longer listed unread is read or gone, and is forgotten.
        let covered = state.owed.entry(name.to_owned()).or_default();
        covered.retain(|id| unread.iter().any(|message| text(message, "id") == Some(id)));
        // Mail from the session itself is never counted: the liaison's note to
        // its next start stands unread.
        let fresh = unread
            .iter()
            .filter(|message| text(message, "from").is_some_and(|from| from != name))
            .filter(|message| {
                text(message, "created_at")
                    .and_then(|at| Utc::parse(at).ok())
                    .is_some_and(|at| now.since(at).max(0) as u64 > GRACE)
            })
            .filter_map(|message| text(message, "id"))
            .filter(|id| !covered.iter().any(|seen| seen == id))
            .collect::<Vec<_>>();
        if !fresh.is_empty() {
            let count = fresh.len();
            let words = format!("You have {count} unread mail. Read it with gc mail inbox.");
            let ids = fresh.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
            self.mail_gc(&["session", "nudge", name, &words])?;
            state.owed.entry(name.to_owned()).or_default().extend(ids);
            println!("nudged: {name}: {count} unread mail");
        }
        if state.owed.get(name).is_some_and(Vec::is_empty) {
            state.owed.remove(name);
        }
        save_state(path, state)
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

    fn hand_mail_exists(&self, alias: &str, start: &str) -> Result<bool, String> {
        let digest = self.sweep_digest(alias, start)?;
        let keys = HandCase::ALL.map(|case| format!("weforge.wake.{}.{digest}", case.key()));
        let messages = self.json(&[
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--type",
            "message",
            "--status",
            "open",
            "--assignee",
            "mayor",
        ])?;
        let messages = messages
            .as_array()
            .ok_or("gc bd list did not return mail beads")?;
        Ok(messages.iter().any(|message| {
            text(&message["metadata"], "mail.dedup_key")
                .is_some_and(|key| keys.iter().any(|candidate| candidate == key))
        }))
    }

    fn sweep_digest(&self, identity: &str, start: &str) -> Result<String, String> {
        let incident = format!("{identity}:{start}");
        let digest = self.call("sha256sum", &[], Some(incident.as_bytes()), CALL_BOUND)?;
        let digest = digest.split_whitespace().next().unwrap_or("");
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("sha256sum did not return a SHA-256 digest".into());
        }
        Ok(digest[..12].to_owned())
    }

    fn sweep_mail(
        &self,
        case: &str,
        identity: &str,
        start: &str,
        subject: &str,
        body: &str,
        label: &str,
    ) -> Result<(), String> {
        let digest = self.sweep_digest(identity, start)?;
        let sent = self.send(&format!("weforge.wake.{case}.{digest}"), subject, body)?;
        println!("mailed: {label}");
        self.follow(&sent, label)
    }

    /// Mail the Mayor, notifying it, and return gc's reply.
    fn send(&self, dedup: &str, subject: &str, body: &str) -> Result<Value, String> {
        let sent = self.mail_gc(&[
            "mail",
            "send",
            "mayor",
            "--notify",
            "--from",
            ORDER_MAIL_SENDER,
            "--dedup",
            dedup,
            "-s",
            subject,
            "-m",
            body,
            "--json",
        ])?;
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
        self.nudge(label)
    }

    fn nudge(&self, label: &str) -> Result<(), String> {
        let text = format!("You have mail from {ORDER_MAIL_SENDER}");
        self.mail_gc(&["session", "nudge", "mayor", &text])?;
        println!("nudged: {label}");
        Ok(())
    }

    /// Whether the Mayor's inbox, its unread mail, holds this message.
    fn unread(&self, id: &str) -> Result<bool, String> {
        let inbox = self.json(&["mail", "inbox", "mayor", "--json"])?;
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
            let head = self.gc(&["events", "--seq"])?;
            let seq = head
                .trim()
                .parse::<u64>()
                .map_err(|_| "events --seq did not return a sequence number")?;
            state.last_seq = Some(seq);
            state.last_at = Some(self.now()?);
            println!("seeded: bead.closed at {seq}");
            return Ok(());
        };
        let events = self.gc(&[
            "events",
            "--watch",
            "--type",
            "bead.closed",
            "--after",
            &after.to_string(),
            "--timeout",
            "5s",
        ])?;
        let mut rigs = None;
        let mut incident = false;
        for line in events.lines().filter(|line| !line.trim().is_empty()) {
            let event: Value =
                serde_json::from_str(line).map_err(|_| "bead.closed event is not JSON")?;
            let seq = event["seq"]
                .as_u64()
                .ok_or("bead.closed event has no sequence number")?;
            if state.skip(seq, &event) {
                continue;
            }
            let payload = event
                .get("payload")
                .ok_or("bead.closed event has no payload")?;
            let bead = payload.get("bead").unwrap_or(payload);
            if let Some(merged) = closed_case(bead) {
                let listing = match &rigs {
                    Some(listing) => listing,
                    None => rigs.insert(crate::rigs::listing_or(self.city, || {
                        self.json(&["rig", "list", "--json"])
                    })?),
                };
                incident |= self.closed_incident(bead, seq, merged, listing, state)?;
            }
            state.handled(seq, &event);
        }
        if !incident {
            println!("quiet: nothing stopped");
        }
        Ok(())
    }

    /// Whether the order has anything to do, for its condition trigger. The
    /// cursor moves past the closes that end no build, so that the run, and
    /// the next check, read only from the first that may.
    fn due(&self, command: &Command, state: &mut State) -> Result<bool, String> {
        let Some(after) = state.last_seq else {
            // A first run seeds the cursor.
            return Ok(true);
        };
        let kind = match command {
            Command::Closed => "bead.closed",
            Command::Crashed => "session.crashed",
            Command::Sweep => return Ok(true),
        };
        // The head is read before the events, so that the cursor moves only
        // to a place every event before it was read from.
        let head = self.gc(&["events", "--seq"])?;
        let head = head
            .trim()
            .parse::<u64>()
            .map_err(|_| "events --seq did not return a sequence number")?;
        let events = self.gc(&[
            "events",
            "--watch",
            "--type",
            kind,
            "--after",
            &after.to_string(),
            "--timeout",
            "1s",
        ])?;
        for line in events.lines().filter(|line| !line.trim().is_empty()) {
            let event: Value =
                serde_json::from_str(line).map_err(|_| format!("{kind} event is not JSON"))?;
            let seq = event["seq"]
                .as_u64()
                .ok_or_else(|| format!("{kind} event has no sequence number"))?;
            if state.skip(seq, &event) {
                continue;
            }
            let payload = event.get("payload").unwrap_or(&Value::Null);
            let bead = payload.get("bead").unwrap_or(payload);
            if matches!(command, Command::Crashed) || closed_case(bead).is_some() {
                return Ok(true);
            }
            state.handled(seq, &event);
        }
        if events.trim().is_empty() {
            if head < after {
                // Gas City keeps sequence numbers across its own rotations,
                // and past every archive it keeps. A head below the cursor
                // means the log was replaced by hand: what it holds now is
                // read from its start, but for any event recorded no later
                // than the last one handled. gc reads after a sequence
                // number above zero only, so the log's first event is lost.
                state.since = state.last_at.clone().or(state.since.take());
                state.last_seq = Some(1);
                return Ok(true);
            }
            // Nothing of the kind follows the cursor up to the head: the next
            // check reads from there, so that its read stays short.
            if head > after {
                state.last_seq = Some(head);
                state.last_at = Some(self.now()?);
            }
        }
        Ok(false)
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
        let (store_rig, rig) = rig_of(id, rigs)?;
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
                    self.nudge(&label)?;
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
            "A build {case} in {rig}.\nRead gc --city {} bd --rig {store_rig} list",
            self.city.display()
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
        let sent = self.send(&dedup, &subject, &body)?;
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
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("the wake's time ran out".into());
        }
        process::run_bounded(
            OsStr::new(program),
            args,
            self.city,
            self.env,
            &[],
            input,
            bound.min(left),
        )
        .map(|output| output.stdout)
        .map_err(|error| error.to_string())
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

    fn crashed(&self, state: &mut State) -> Result<(), String> {
        let Some(after) = state.last_seq else {
            let head = self.gc(&["events", "--seq"])?;
            let seq = head
                .trim()
                .parse::<u64>()
                .map_err(|_| "events --seq did not return a sequence number")?;
            state.last_seq = Some(seq);
            state.last_at = Some(self.now()?);
            println!("seeded: session.crashed at {seq}");
            return Ok(());
        };
        let events = self.gc(&[
            "events",
            "--watch",
            "--type",
            "session.crashed",
            "--after",
            &after.to_string(),
            "--timeout",
            "5s",
        ])?;
        let mut mailed = false;
        for line in events.lines().filter(|line| !line.trim().is_empty()) {
            let event: Value =
                serde_json::from_str(line).map_err(|_| "session.crashed event is not JSON")?;
            let seq = event["seq"]
                .as_u64()
                .ok_or("session.crashed event has no sequence number")?;
            if state.skip(seq, &event) {
                continue;
            }
            let name = field(&event, "subject")?;
            let payload = event
                .get("payload")
                .ok_or("session.crashed event has no payload")?;
            let payload = payload.get("bead").unwrap_or(payload);
            let session = field(payload, "session_id")?;
            let template = field(payload, "template")?;
            let rig = template
                .split_once('/')
                .map(|(rig, _)| rig)
                .unwrap_or("the city");
            // Input on stdin keeps the session ID out of every command's arguments.
            let incident = format!("{session}:{seq}");
            let digest = self.call("sha256sum", &[], Some(incident.as_bytes()), CALL_BOUND)?;
            let digest = digest.split_whitespace().next().unwrap_or("");
            if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err("sha256sum did not return a SHA-256 digest".into());
            }
            let dedup = format!("weforge.wake.crashed.{}", &digest[..12]);
            let subject = format!("wake: a session crashed in {rig}");
            let body = format!(
                "{name} crashed.\nRead gc --city {} session list; Gas City restarts a pool's worker and returns its claim.",
                self.city.display()
            );
            let sent = self.send(&dedup, &subject, &body)?;
            let label = format!("session-crashed {rig}");
            println!("mailed: {label}");
            self.follow(&sent, &label)?;
            state.handled(seq, &event);
            mailed = true;
        }
        if !mailed {
            println!("quiet: nothing stopped");
        }
        Ok(())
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
        let (rig, _) = rig_of(id, rigs)?;
        let value = self.json(&["bd", "--rig", rig, "show", id, "--json"])?;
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

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a str, String> {
    value
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("session.crashed event has no {name}"))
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
        Command::Crashed => "wake-crashed.json",
        Command::Closed => "wake-closed.json",
        Command::Sweep => "wake-sweep.json",
    }
}

fn wake(args: Args, env: &Env) -> Result<(), Fault> {
    let deadline = Instant::now() + BUDGET;
    let city = city_of(args.city, env)?;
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
        Command::Crashed => wake.crashed(&mut state),
        Command::Sweep => wake.sweep(&mut state, &path),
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
fn lock(path: &Path, wait: Duration) -> Result<Option<File>, String> {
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

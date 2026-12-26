//! The sweep: one pass over sessions and work every five minutes. Each case
//! judges the same reads and says what holds; one letter to each reader then
//! carries what is new ([`super::ledger`]).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ledger::{Kept, Ledger, Notice, Says, post};
use super::turns::Turns;
use super::{
    Beads, Env, LIAISON, MAIL_BOUND, MAYOR, Wake, assigned_to, last_active, load, lost, prompt,
    save, standing_name, text, turns, wheel,
};
use crate::capacity::pipeline::labels;
use crate::capacity::queue::{self, Rows};
use crate::capacity::{burn, readings, table};
use crate::channel::carrier;
use crate::charge::{self, Phase, Works, hand_session, is_hand_alias, session_phase};
use crate::clock::Utc;
use crate::close::{HAND_PREFIX, text_or_number};
use crate::outcome::{self, Outcome};
use crate::policy;
use crate::standing;
use crate::supervisor_api::Api;
use crate::wait;
use crate::workflow::{self, StoreRead, bd, rig_of};

pub(super) const FILE: &str = "wake-sweep.json";
/// A hand quiet this long is told of even while a command it started runs, so
/// that a command that hangs hides nothing. The longest check seen on the city's
/// host on 2026-12-24 had run under three hours.
const HELD_BY_COMMAND: u64 = 4 * 60 * 60;
/// A start that has failed this many times in a row is a start that keeps
/// failing.
const FAILING_START: u64 = 2;
/// From this many runs in a row a skipped case is told to the Mayor.
const UNWATCHED_AFTER: u32 = 3;
/// The cases that must be judged for a run to count as complete, which the
/// watchdog asks for.
const CORE: [&str; 4] = ["prompt", "session", "hand", "turn"];

type Case = fn(&Wake<'_>, &Reads, &mut Out, &Path) -> Result<(), String>;

/// The cases in order of urgency, which is the order of a letter's lines. The
/// owed turn is second so that a slow case never costs it the run's time. A
/// case's name opens the key of everything it finds.
const CASES: [(&str, Case); 13] = [
    ("prompt", prompts),
    ("turn", turns::turns),
    ("session", sessions),
    ("hand", hands),
    ("work", work),
    ("park", parks),
    ("dated", dated),
    ("item", items),
    ("check", checks),
    ("wheel", wheel::sweep),
    ("credit", credit),
    ("freed", freed),
    ("lost", lost_work),
];

#[derive(Default, Serialize, Deserialize)]
pub(super) struct State {
    #[serde(flatten)]
    pub(super) ledger: Ledger,
    #[serde(flatten)]
    pub(super) turns: Turns,
    /// The charge's record of each hand's bead as last read, by the bead's ID.
    #[serde(default)]
    charges: HashMap<String, Recorded>,
    /// The unattended work the last run saw: it is told of when the next sees it
    /// too, since a worker passing between its steps is unattended for seconds.
    #[serde(default)]
    unattended: BTreeSet<String>,
    /// How many runs in a row each case was skipped.
    #[serde(default)]
    skips: BTreeMap<String, u32>,
    /// When a run last judged its core cases and sent its mail.
    #[serde(default)]
    last_complete: Option<String>,
}

impl Kept for State {
    fn ledger(&mut self) -> &mut Ledger {
        &mut self.ledger
    }
}

/// What one run reads once, for every case. A read that failed keeps its reason,
/// so that a case is skipped only for an input it needs.
pub(super) struct Reads {
    pub(super) now: Utc,
    pub(super) quiet: u64,
    pub(super) rigs: Result<Value, String>,
    pub(super) sessions: Result<Vec<Value>, String>,
    pub(super) beads: Result<Beads, String>,
    /// The open mail of every recipient in the city.
    pub(super) mail: Result<Vec<Value>, String>,
    /// The records of the open sessions.
    pub(super) records: Result<Vec<Value>, String>,
}

/// A shared read a case needs, or the skip's reason where it failed.
fn need<'a, T>(read: &'a Result<T, String>, what: &str) -> Result<&'a T, String> {
    read.as_ref()
        .map_err(|reason| format!("{what} could not be read: {reason}"))
}

impl Reads {
    fn rigs(&self) -> Result<&Value, String> {
        need(&self.rigs, "the rig list")
    }

    pub(super) fn sessions(&self) -> Result<&[Value], String> {
        need(&self.sessions, "the session list").map(Vec::as_slice)
    }

    fn beads(&self) -> Result<&Beads, String> {
        need(&self.beads, "the open beads")
    }

    pub(super) fn mail(&self) -> Result<&[Value], String> {
        need(&self.mail, "the open mail").map(Vec::as_slice)
    }

    fn records(&self) -> Result<&[Value], String> {
        need(&self.records, "the session records").map(Vec::as_slice)
    }
}

/// What a run has found so far.
pub(super) struct Out<'a> {
    pub(super) state: &'a mut State,
    pub(super) notices: Vec<Notice>,
    /// The IDs of the sessions that wait on a prompt; none where the list could
    /// not be read.
    pub(super) waiting: Option<HashSet<String>>,
    /// The sessions told of as stopped, by each name a case knows them by, so
    /// that no later case tells of one again.
    stopped: HashSet<String>,
}

impl<'a> Out<'a> {
    pub(super) fn new(state: &'a mut State) -> Self {
        Self {
            state,
            notices: Vec::new(),
            waiting: None,
            stopped: HashSet::new(),
        }
    }

    pub(super) fn tell_to(&mut self, key: String, says: Says) {
        self.notices.push(Notice {
            key,
            says: Some(says),
        });
    }

    /// Tell the Mayor of `key`.
    pub(super) fn tell(&mut self, key: String, subject: String, line: String, next: String) {
        self.tell_to(
            key,
            Says {
                to: MAYOR.into(),
                subject,
                line,
                next,
            },
        );
    }

    /// Keep what was told of `key`, which this run could not judge anew.
    fn hold(&mut self, key: String) {
        self.notices.push(Notice { key, says: None });
    }

    /// Whether `key` was told of already, and if so keep it: what a case asks
    /// before a read that only words a line.
    fn told(&mut self, key: &str) -> bool {
        let told = self.state.ledger.holds(key);
        if told {
            self.hold(key.to_owned());
        }
        told
    }
}

impl Wake<'_> {
    pub(super) fn sweep(&self, path: &Path) -> Result<(), String> {
        let mut state: State = load(path);
        let reads = self.reads()?;
        // The cases leave the letters their time.
        let judge = Wake {
            deadline: self
                .deadline
                .checked_sub(MAIL_BOUND)
                .unwrap_or_else(Instant::now),
            ..*self
        };
        let mut out = Out::new(&mut state);
        let mut skipped: Vec<(String, String)> = Vec::new();
        for (name, case) in CASES {
            if let Err(reason) = case(&judge, &reads, &mut out, path) {
                // A reason is one line: gc's own may run on.
                let reason = reason.lines().next().unwrap_or_default().to_owned();
                println!("skipped: {name}: {reason}");
                skipped.push((name.to_owned(), reason));
            }
        }
        let skip = |name: &str| skipped.iter().any(|(skip, _)| skip == name);
        for (name, _) in CASES {
            if !skip(name) {
                out.state.skips.remove(name);
                continue;
            }
            let count = out.state.skips.entry(name.to_owned()).or_default();
            *count += 1;
            if *count >= UNWATCHED_AFTER {
                out.tell(
                    format!("unwatched:{name}"),
                    format!("wake: the {name} case is not being watched"),
                    format!(
                        "The {name} case of the sweep has been skipped {UNWATCHED_AFTER} runs in a row, so it is not being watched."
                    ),
                    format!("The sweep's last run says why on its skipped: {name} line."),
                );
            }
        }
        let notices = std::mem::take(&mut out.notices);
        state
            .ledger
            .take("sweep", reads.now, notices, |case| !skip(case));
        let posted = post(self, &mut state, path);
        if posted.is_ok() && !CORE.iter().any(|core| skip(core)) {
            state.last_complete = Some(reads.now.to_string());
        }
        save(path, &state)?;
        if !skipped.is_empty() {
            let outcome = match skipped.len() == CASES.len() {
                true => (Outcome::Skipped, "every case of the sweep was skipped"),
                false => (Outcome::Partial, "cases of the sweep were skipped"),
            };
            outcome::declare(self.env, outcome.0, outcome.1, &skipped)
                .map_err(|error| format!("cannot declare the sweep's outcome: {error}"))?;
        }
        posted
    }

    /// The reads every case shares, each made once under its own bound.
    fn reads(&self) -> Result<Reads, String> {
        let now = self.now()?;
        let from_file = crate::settings::load_or_report(self.city).wake.quiet;
        let quiet = quiet_limit(self.env, from_file.as_ref())?;
        let rigs = self.rigs();
        let beads = match &rigs {
            Ok(rigs) => self.open_beads(rigs),
            Err(reason) => Err(reason.clone()),
        };
        Ok(Reads {
            now,
            quiet,
            rigs,
            sessions: self.sessions(),
            beads,
            mail: self.messages(&[]),
            records: self.session_records(),
        })
    }
}

/// The sweep's quiet limit in seconds: `WEFORGE_WAKE_QUIET`, `<n>m` or `<n>s`,
/// or else the city's setting `from_file`, or else fifteen minutes. A variable
/// that is set, though empty, is read and refused.
pub(super) fn quiet_limit(
    env: &Env,
    from_file: Option<&crate::settings::Span>,
) -> Result<u64, String> {
    const SHAPE: &str = "WEFORGE_WAKE_QUIET must be <n>m or <n>s";
    let Some(quiet) = env.get(OsStr::new("WEFORGE_WAKE_QUIET")) else {
        return Ok(from_file.map_or(15 * 60, |span| span.secs));
    };
    let quiet = quiet.to_str().ok_or("WEFORGE_WAKE_QUIET is not text")?;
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

/// Each session that waits on a prompt, by Gas City's own list of them, told to
/// whoever owns a prompt there ([`prompt::Kind`]). The line names the session and
/// holds none of the prompt's text.
fn prompts(wake: &Wake<'_>, reads: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    let (rigs, sessions, beads) = (reads.rigs()?, reads.sessions()?, &reads.beads()?.all);
    let api = Api::for_city(wake.city, wake.env).map_err(|error| error.to_string())?;
    let waiting = prompt::pending(&api, wake)?;
    for wait in &waiting {
        let (Some(id), Some(request)) = (text(wait, "session_id"), text(wait, "request_id")) else {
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
        let kind = prompt::kind_of(wake, session, sessions, beads, rigs, &mut out.state.charges)?;
        out.tell_to(
            format!("prompt:{alias}:{request}"),
            Says {
                to: kind.owner().into(),
                subject: format!("wake: a prompt waits in {alias}"),
                line: format!("A prompt waits in session {alias}."),
                next: format!("Read gc --city {} weforge-method prompt list.", api.city()),
            },
        );
    }
    out.waiting = Some(
        waiting
            .iter()
            .filter_map(|wait| text(wait, "session_id"))
            .map(str::to_owned)
            .collect(),
    );
    Ok(())
}

/// Each session that does not come back: in quarantine, held for a rate limit,
/// stopped on a provider's error that will not pass, or failing to start. Gas
/// City records each and announces none.
fn sessions(wake: &Wake<'_>, reads: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    // Each with what a letter may call it: none where it has no alias, for the
    // name Gas City makes for such a session holds a store ID; and with its
    // record.
    let mut found: Vec<(&str, Option<&str>, &Value, &str, &str)> = Vec::new();
    for record in reads.records()? {
        let metadata = &record["metadata"];
        let Some(alias) = text(metadata, "alias").or_else(|| text(metadata, "session_name")) else {
            continue;
        };
        let quarantined = || {
            text(metadata, "quarantined_until")
                .and_then(|until| Utc::parse(until).ok())
                .is_some_and(|until| until > reads.now)
        };
        let (case, words) = match text(metadata, "sleep_reason") {
            Some("quarantine" | "context-churn") if quarantined() => {
                ("quarantined", "is in quarantine after repeated deaths")
            }
            Some("rate_limit") => ("held", "is held for a rate limit"),
            Some("provider-terminal-error") => (
                "provider-error",
                "is stopped on a provider's error that will not pass",
            ),
            _ => continue,
        };
        found.push((alias, text(metadata, "alias"), record, case, words));
    }
    let episodes = wake.list(
        &[
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--type",
            "startup-health-episode",
            "--status",
            "open",
        ],
        "start-failure records",
    )?;
    for episode in &episodes {
        let metadata = &episode["metadata"];
        let failures = metadata["startup_health_consecutive"]
            .as_u64()
            .or_else(|| text(metadata, "startup_health_consecutive")?.parse().ok());
        if let Some(name) = text(metadata, "startup_health_session_name")
            && failures.is_some_and(|failures| failures >= FAILING_START)
        {
            // An episode gives the session's name alone, which may hold a store
            // ID: the session's record says what a letter may call it.
            let record = reads
                .records()?
                .iter()
                .find(|record| text(&record["metadata"], "session_name") == Some(name));
            let record = record.unwrap_or(&Value::Null);
            let called = text(&record["metadata"], "alias");
            found.push((name, called, record, "failing", "keeps failing to start"));
        }
    }
    for (name, called, record, case, words) in found {
        let metadata = &record["metadata"];
        out.stopped.insert(name.to_owned());
        out.stopped.extend(
            [
                text(record, "id"),
                text(metadata, "alias"),
                text(metadata, "session_name"),
            ]
            .into_iter()
            .flatten()
            .map(str::to_owned),
        );
        let (who, read) = match called {
            Some(called) => (format!("session {called}"), "session peek <alias>"),
            None => (
                match text(metadata, "template") {
                    Some(template) => format!("a session of {template} with no alias on record"),
                    None => "a session with no alias on record".into(),
                },
                "session list",
            ),
        };
        let line = format!("{who} {words}, so it does not come back by itself.");
        out.tell(
            format!("session:{name}:{case}"),
            format!("wake: {who} {words}"),
            capitalized(&line),
            format!("Read gc --city {} {read}.", wake.city.display()),
        );
    }
    Ok(())
}

/// `line` with its first letter a capital.
fn capitalized(line: &str) -> String {
    let mut rest = line.chars();
    let first = rest.next().into_iter().flat_map(char::to_uppercase);
    first.chain(rest).collect()
}

/// What the sweep read of a hand's bead's comments: how many there were, and the
/// record each alias they name holds, whoever the bead is assigned to. The
/// record for the assignee is chosen each run, so an assignment that changes
/// never takes another alias's record. The comments are read again only when
/// their count changes.
#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Recorded {
    comments: u64,
    /// Each alias a record is for, with `Works: alone` and the record's time in
    /// seconds, or none where the record cannot be read.
    #[serde(default)]
    records: Vec<(String, Option<(bool, u64)>)>,
}

/// The record `bead` holds for `alias`, read at its count of comments and kept
/// in `charges`: whether it works alone, and when it was written.
pub(super) fn recorded(
    wake: &Wake<'_>,
    bead: &Value,
    alias: &str,
    rigs: &Value,
    charges: &mut HashMap<String, Recorded>,
) -> Result<Option<(bool, u64)>, String> {
    let id = text(bead, "id").ok_or("a hand's bead has no ID")?;
    let count = bead["comment_count"].as_u64();
    if !charges
        .get(id)
        .is_some_and(|read| Some(read.comments) == count)
    {
        let comments = if count == Some(0) {
            Vec::new()
        } else {
            let mut args = bd(rig_of(id, rigs)?.0);
            args.extend(["comments", id, "--json"]);
            wake.list(&args, "comments")?
        };
        let read = Recorded {
            comments: count.unwrap_or(comments.len() as u64),
            records: charge::aliases(&comments)
                .into_iter()
                .map(|alias| {
                    let record = charge::record(&comments, &alias)
                        .map(|found| (found.works == Works::Alone, found.at.0));
                    (alias, record)
                })
                .collect(),
        };
        charges.insert(id.to_owned(), read);
    }
    let records = charges[id].records.iter();
    Ok(records
        .filter(|(held, _)| held == alias)
        .find_map(|(_, record)| *record))
}

/// The IDs of the sessions that run a command they started: a process that
/// leads a process group apart from its parent's, where both name the session.
/// A harness puts each command it runs in such a group, and keeps its own
/// helpers in its own.
fn commanding(env: &Env) -> HashSet<String> {
    let proc = env
        .get(OsStr::new("WEFORGE_WAKE_PROC"))
        .map_or_else(|| PathBuf::from("/proc"), PathBuf::from);
    let processes: HashMap<u32, (u32, u32)> = fs::read_dir(&proc)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let pid = entry.ok()?.file_name().to_str()?.parse().ok()?;
            let stat = fs::read_to_string(proc.join(format!("{pid}/stat"))).ok()?;
            // The name, in parentheses, may hold anything; the fields follow it.
            let mut fields = stat.rsplit_once(')')?.1.split_whitespace().skip(1);
            let parent = fields.next()?.parse().ok()?;
            Some((pid, (parent, fields.next()?.parse().ok()?)))
        })
        .collect();
    let session = |pid: u32| {
        let environ = fs::read(proc.join(format!("{pid}/environ"))).ok()?;
        environ
            .split(|byte| *byte == 0)
            .find_map(|entry| entry.strip_prefix(b"GC_SESSION_ID="))
            .map(|id| String::from_utf8_lossy(id).into_owned())
    };
    processes
        .iter()
        .filter(|(_, (parent, group))| {
            processes
                .get(parent)
                .is_some_and(|(_, parents)| parents != group)
        })
        .filter_map(|(pid, (parent, _))| {
            session(*pid).filter(|id| session(*parent).as_ref() == Some(id))
        })
        .collect()
}

/// The change a charged bead belongs to, by its workflow or its one label.
fn charge_slug(wake: &Wake<'_>, bead: &Value, rigs: &Value) -> Result<Option<String>, String> {
    Ok(workflow::slug(wake, bead, rigs)?.or_else(|| {
        let mut labels = bead["labels"]
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .filter(|label| !label.is_empty() && !label.starts_with("member:"));
        let only = labels.next()?;
        labels.next().is_none().then(|| only.to_owned())
    }))
}

/// One thing to tell of a hand.
struct OfHand<'a> {
    case: &'static str,
    words: String,
    alias: &'a str,
}

impl OfHand<'_> {
    fn key(&self) -> String {
        format!("hand:{}:{}", self.case, self.alias)
    }

    fn tell(&self, wake: &Wake<'_>, out: &mut Out, slug: &str) {
        let Self { words, alias, .. } = self;
        let verb = if self.case == "waited" {
            "session wake"
        } else {
            "session peek"
        };
        out.tell(
            self.key(),
            format!("{slug}: a hand {words}"),
            format!("{slug}: hand {alias} {words}."),
            format!("Run gc --city {} {verb} <alias>.", wake.city.display()),
        );
    }
}

/// Whether `told` holds the hand a bead assigns to `alias`, listed as
/// `listed`. With no session listed, a name without its rig is also the hand a
/// rig lists under it.
fn holds_hand(told: &HashSet<String>, alias: &str, listed: Option<&str>) -> bool {
    if told.contains(alias) {
        return true;
    }
    match listed {
        Some(listed) => told.contains(listed),
        None => {
            !alias.contains('/')
                && told
                    .iter()
                    .any(|name| name.split_once('/').is_some_and(|(_, rest)| rest == alias))
        }
    }
}

/// Each hand that is quiet, has no running session or can be woken, and each
/// whose charge cannot be read, as a fault of the charging. A hand is found by
/// the beads assigned to its alias, and judged on each by the record there. A
/// bead that says whom its hand waits on is no hand's bead.
fn hands(wake: &Wake<'_>, reads: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    let (rigs, sessions, beads) = (reads.rigs()?, reads.sessions()?, reads.beads()?);
    let now = reads.now;
    let running = commanding(wake.env);
    let rows = Rows::new(beads.rows(), false, now);
    let open: HashSet<&str> = beads
        .rows()
        .map(|(_, bead)| bead)
        .chain(&beads.wisps)
        .filter_map(|bead| text(bead, "id"))
        .collect();
    out.state.charges.retain(|id, _| open.contains(id.as_str()));
    // What was told of before this case, of which it says nothing more.
    let before = out.stopped.clone();
    // Each session some bead's assignment names, waiting or not.
    let mut holding = HashSet::new();
    for bead in beads.rows().map(|(_, bead)| bead) {
        let Some(alias) = text(bead, "assignee").filter(|alias| is_hand_alias(alias)) else {
            continue;
        };
        let session = hand_session(sessions, alias);
        let listed = session.and_then(|session| text(session, "alias"));
        holding.extend(listed);
        let told = holds_hand(&before, alias, listed);
        if let Some(on) = wait::waits_on(bead) {
            // Nobody else notices a hand that waits on its owner with no
            // session, as one may after the city starts.
            if on == wait::On::Owner && session.is_none() && !told {
                out.tell(
                    format!("hand:owner:{alias}"),
                    format!("wake: hand {alias} waits on its owner with no session"),
                    format!("Hand {alias} waits on its owner and has no session."),
                    "Start such a hand again with --no-attach, which restores Remote Control."
                        .into(),
                );
            }
            continue;
        }
        let record = recorded(wake, bead, alias, rigs, &mut out.state.charges)?;
        // Told of as stopped, it is told of no second stop.
        let stopped = holds_hand(&out.stopped, alias, listed);
        // Taken up: in progress or blocked, or started and not set aside.
        let claimed = match text(bead, "status") {
            Some("in_progress" | "blocked") => true,
            Some("deferred") => false,
            _ => text(bead, "started_at").is_some(),
        };
        let limit = |at: u64| now.since(Utc(at)).max(0) as u64 > reads.quiet;
        let waiting = matches!(text(bead, "status"), Some("blocked" | "deferred"))
            || !rows.waits(bead).is_empty();
        let found: Option<(&str, String)> = match session {
            _ if stopped => None,
            None => (!waiting && (claimed || record.is_some_and(|(_, at)| limit(at))))
                .then(|| ("gone", "has no running session".into())),
            Some(session) => match session_phase(text(session, "state")) {
                // A starting session is neither gone nor unstarted.
                Phase::Starting => None,
                Phase::Live => {
                    // Gas City's last_active is the runtime's last activity,
                    // the output of a command among it.
                    let active =
                        last_active(session).ok_or("a hand session has no valid last_active")?;
                    let id = text(session, "id").ok_or("a session has no ID")?;
                    let idle = now.since(active).max(0) as u64;
                    let commanding = running.contains(id);
                    // Only a hand that works alone is quiet: a person's is
                    // never, nor one whose record cannot be read, one that
                    // waits on a prompt or on what the store records, or one
                    // whose command runs.
                    (record.is_some_and(|(alone, _)| alone)
                        && !out
                            .waiting
                            .as_ref()
                            .is_some_and(|waiting| waiting.contains(id))
                        && !waiting
                        && idle > reads.quiet
                        && (!commanding || idle > HELD_BY_COMMAND))
                        .then(|| match commanding {
                            true => (
                                "quiet",
                                // The words are kept as first told, so
                                // they name the bound and no age.
                                format!(
                                    "has waited over {} on a command it started",
                                    lost::age_words(HELD_BY_COMMAND)
                                ),
                            ),
                            false => ("quiet", "is quiet".into()),
                        })
                }
                Phase::Stopped if !claimed => None,
                Phase::Stopped => {
                    // A suspended hand whose beads name what it waits for is
                    // not gone: it can be woken once nothing of that is left.
                    let named: Vec<&Value> = beads
                        .all
                        .iter()
                        .filter(|held| text(held, "assignee") == Some(alias))
                        .filter(|held| wait::waits_on(held).is_none())
                        .filter(|held| {
                            !queue::named(held).is_empty() || text(held, "due_at").is_some()
                        })
                        .collect();
                    if session["state"] != "suspended" || named.is_empty() {
                        Some(("gone", "has no running session".into()))
                    } else {
                        named
                            .iter()
                            .all(|held| rows.waits(held).is_empty())
                            .then(|| ("waited", "can be woken: its wait is over".into()))
                    }
                }
            },
        };
        let uncharged = (record.is_none() && !told).then(|| {
            (
                "uncharged",
                "has no charge's record the sweep can read".into(),
            )
        });
        for (case, words) in found.into_iter().chain(uncharged) {
            let of = OfHand { case, words, alias };
            // An uncharged hand is a fault of its charging, not a stop.
            if case != "uncharged" {
                out.stopped.extend(listed.map(str::to_owned));
                out.stopped.insert(alias.to_owned());
            }
            if out.told(&of.key()) {
                continue;
            }
            let slug = charge_slug(wake, bead, rigs)?;
            of.tell(wake, out, slug.as_deref().unwrap_or("wake"));
        }
    }
    // A hand's session that holds no bead, and none that closed since it began,
    // was started without its charge. A hand whose bead closed waits for its own
    // close after the merge.
    for session in sessions.iter().filter(|session| session["closed"] == false) {
        let Some(alias) = text(session, "alias").filter(|alias| is_hand_alias(alias)) else {
            continue;
        };
        if !policy::is_hand_template(text(session, "template").unwrap_or(""))
            || holding.contains(alias)
            || out.stopped.contains(alias)
        {
            continue;
        }
        let created = text(session, "created_at")
            .and_then(|at| Utc::parse(at).ok())
            .ok_or("a hand session has no valid created_at time")?;
        let mut args = bd(alias.split_once('/').map(|(rig, _)| rig));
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
        let closed = wake.list(&args, "beads")?;
        if closed.iter().any(|bead| {
            text(bead, "closed_at")
                .and_then(|at| Utc::parse(at).ok())
                .is_none_or(|at| at >= created)
        }) {
            continue;
        }
        let words = "has no charge's record the sweep can read".into();
        let case = "uncharged";
        OfHand { case, words, alias }.tell(wake, out, "wake");
    }
    Ok(())
}

/// Pool work that nobody attends: a bead held by an open session that does not
/// run, or a step in progress that no running session holds, once the claim's
/// lease has run out, at two runs in a row.
fn work(wake: &Wake<'_>, reads: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    let (rigs, sessions, beads) = (reads.rigs()?, reads.sessions()?, reads.beads()?);
    let mut unattended = BTreeSet::new();
    for bead in beads.all.iter().chain(&beads.wisps) {
        let Some(assignee) = text(bead, "assignee") else {
            continue;
        };
        let status = text(bead, "status");
        if is_hand_alias(assignee)
            || standing::NAMES.contains(&assignee)
            || !matches!(status, Some("open" | "in_progress"))
        {
            continue;
        }
        let session = sessions.iter().find(|session| assigned_to(session, bead));
        let runs = |session: &Value| {
            let state = text(session, "state");
            session["closed"] == false
                && match session_phase(state) {
                    Phase::Starting => true,
                    Phase::Live => state != Some("asleep"),
                    Phase::Stopped => false,
                }
        };
        let leased = text(bead, "lease_expires_at")
            .and_then(|at| Utc::parse(at).ok())
            .is_some_and(|at| at > reads.now);
        if leased
            || session.is_some_and(|session| standing_name(session).is_some() || runs(session))
        {
            continue;
        }
        let id = text(bead, "id").ok_or("a bead has no ID")?;
        let alias = session.and_then(|session| text(session, "alias"));
        let (key, step) = match session.filter(|session| session["closed"] == false) {
            // A worker's work is all that names it, a continuation pinned to it
            // before it claims it among them.
            Some(session) => {
                let name = alias.or_else(|| text(session, "session_name"));
                let name = name.unwrap_or("a pool worker");
                (format!("work:worker:{name}"), None)
            }
            None if status == Some("in_progress")
                && text(&bead["metadata"], "gc.root_bead_id").is_some() =>
            {
                (format!("work:step:{id}"), Some(id))
            }
            _ => continue,
        };
        unattended.insert(key.clone());
        let names = [
            Some(assignee),
            alias,
            session.and_then(|session| text(session, "session_name")),
            session.and_then(|session| text(session, "id")),
        ];
        let stopped = names
            .into_iter()
            .flatten()
            .any(|name| out.stopped.contains(name));
        if stopped || !out.state.unattended.contains(&key) || out.told(&key) {
            continue;
        }
        let Some(id) = step else {
            let (who, read) = match alias {
                Some(alias) => (format!("pool worker {alias}"), "session peek <alias>"),
                None => ("a pool worker with no alias".into(), "session list"),
            };
            let line =
                format!("{who} holds work, does not run, and its claim's lease has run out.");
            out.tell(
                key.clone(),
                format!("wake: {who} is stranded"),
                capitalized(&line),
                format!("Read gc --city {} {read}.", wake.city.display()),
            );
            continue;
        };
        let (store, rig) = rig_of(id, rigs)?;
        let slug = charge_slug(wake, bead, rigs)?;
        out.tell(
            key,
            format!("{}: a step is stalled in {rig}", slug.as_deref().unwrap_or("wake")),
            format!(
                "{}: a step is stalled in {rig}: no running worker holds it, and its claim's lease has run out.",
                slug.as_deref().unwrap_or("wake")
            ),
            listing(wake, store, slug.as_deref()),
        );
    }
    out.state.unattended = unattended;
    Ok(())
}

/// Where the Mayor reads a rig's beads of one change.
pub(super) fn listing(wake: &Wake<'_>, store: Option<&str>, slug: Option<&str>) -> String {
    let label = slug
        .map(|slug| format!(" --label {slug}"))
        .unwrap_or_default();
    format!(
        "Read gc --city {} {} list{label}.",
        wake.city.display(),
        bd(store).join(" ")
    )
}

/// Each blocked step, unless its lane's own mail of the park is open.
fn parks(wake: &Wake<'_>, reads: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    let (rigs, beads) = (reads.rigs()?, &reads.beads()?.all);
    let open: HashSet<&str> = reads
        .mail()?
        .iter()
        .filter(|mail| text(mail, "assignee") == Some(MAYOR))
        .filter_map(|mail| text(&mail["metadata"], "mail.dedup_key"))
        .collect();
    for bead in beads.iter().filter(|bead| bead["status"] == "blocked") {
        let metadata = &bead["metadata"];
        let Some(workflow_id) = text(metadata, "gc.root_bead_id") else {
            continue;
        };
        let id = text(bead, "id").ok_or("blocked step has no ID")?;
        let count = text_or_number(&metadata["weforge.park.count"]).unwrap_or_else(|| "0".into());
        let key = format!("park:{id}:{count}");
        if out.told(&key) {
            continue;
        }
        let root = workflow::build_root(wake, bead, rigs)?;
        let root_id = text(&root, "id").ok_or("blocked step's build has no ID")?;
        let workflow = match workflow_id == root_id {
            true => root.clone(),
            false => wake.show(workflow_id, rigs)?,
        };
        let resumed = text(&workflow["metadata"], "weforge.publish.resumed_at").unwrap_or("none");
        // The publish lane's own mail of the park is open: marking it read
        // adds a label without closing it.
        let lanes = [
            format!("weforge.parked:{id}:{count}"),
            format!("weforge.publish.parked:{workflow_id}:{resumed}"),
            format!("weforge.build.drain_failed:{root_id}"),
        ];
        if lanes.iter().any(|lane| open.contains(lane.as_str())) {
            continue;
        }
        let (store, rig) = rig_of(id, rigs)?;
        let slug = workflow::slug(wake, &root, rigs)?;
        let words = format!(
            "{}: a step is blocked in {rig}",
            slug.as_deref().unwrap_or("wake")
        );
        out.tell(
            key,
            words.clone(),
            format!("{words}."),
            listing(wake, store, slug.as_deref()),
        );
    }
    Ok(())
}

/// Each dated check and proposal whose due date has come: a bead of any scope,
/// open or blocked, whose `due_at` is past, and an escalation in progress too,
/// for its proposal is still open and its due date is when it lapses. A check in
/// progress is in someone's hands. The key holds the date, so that a bead given
/// a new date is told of again at it. A date or scope the sweep cannot read
/// hides no other check.
fn dated(wake: &Wake<'_>, reads: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    let (rigs, beads) = (reads.rigs()?, &reads.beads()?.all);
    let mut unreadable = 0;
    for bead in beads {
        let proposal = labels(bead).any(|label| label == "escalation");
        match bead["status"].as_str() {
            Some("open" | "blocked") => {}
            Some("in_progress") if proposal => {}
            _ => continue,
        }
        let Some(due) = text(bead, "due_at") else {
            continue;
        };
        let Ok(at) = Utc::parse(due) else {
            unreadable += 1;
            continue;
        };
        if reads.now < at {
            continue;
        }
        let Some(((store, rig), id)) =
            text(bead, "id").and_then(|id| Some((rig_of(id, rigs).ok()?, id)))
        else {
            unreadable += 1;
            continue;
        };
        let key = format!("dated:{id} {due}");
        if out.told(&key) {
            continue;
        }
        // A change's own record names its slug, and a proposal's one label
        // beside `escalation`; a check's one label may be any word.
        let recorded = workflow::slug(wake, bead, rigs)?;
        let mut others = labels(bead).filter(|label| *label != "escalation");
        let labelled = others
            .next()
            .filter(|_| proposal && others.next().is_none());
        let slug = recorded.as_deref().or(labelled).unwrap_or("wake");
        let what = text(bead, "title")
            .map(|title| format!(": {title}"))
            .unwrap_or_default();
        let kind = if proposal { "proposal" } else { "dated check" };
        let read = format!(
            "Read gc --city {} {} list --overdue.",
            wake.city.display(),
            bd(store).join(" ")
        );
        out.tell(
            key,
            format!("{slug}: a {kind} came due"),
            format!("{slug}: a {kind} in {rig} came due at {due}{what}."),
            match proposal {
                true => format!("Close it as lapsed with what was lost, or replace it. {read}"),
                false => read,
            },
        );
    }
    match unreadable {
        0 => Ok(()),
        n => Err(format!(
            "{n} dated bead(s) have a due date or ID the sweep cannot read"
        )),
    }
}

/// Each item of the liaison's whose own due time has come, told to the liaison,
/// or to the Mayor where none runs.
fn items(wake: &Wake<'_>, reads: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    let left = wake.deadline.saturating_duration_since(Instant::now());
    let Some(items) = crate::item::due(wake.city, wake.env, reads.now, left)? else {
        return Ok(());
    };
    if items.is_empty() {
        return Ok(());
    }
    let to = match standing::running(reads.sessions()?, LIAISON) {
        Some(_) => LIAISON,
        None => MAYOR,
    };
    for crate::item::Due { id, title, due_at } in items {
        out.tell_to(
            format!("item:{id} {due_at}"),
            Says {
                to: to.into(),
                subject: "liaison: an item came due".into(),
                line: format!("An item of the liaison's came due at {due_at}: {title}."),
                next: "Read gc weforge-method item list.".into(),
            },
        );
    }
    Ok(())
}

/// Each check that is down, told once until it is read up again. A city with no
/// checks key has no case; a key or a service that does not answer is a skip,
/// never a check that is up.
fn checks(wake: &Wake<'_>, _: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    let from_file = crate::settings::load_or_report(wake.city).wake.checks_key;
    let Some(key_file) =
        crate::settings::integration(wake.env, "WEFORGE_WAKE_CHECKS_KEY", from_file.as_ref())
    else {
        return Ok(());
    };
    for check in carrier::read_checks(&key_file, wake.env, wake.deadline)? {
        // The watchdog drives these two.
        if check.status != "down"
            || matches!(check.name.as_str(), "city-healthy" | "mayor-escalation")
        {
            continue;
        }
        let words = format!("a check is down: {}", check.name);
        out.tell(
            format!("check:{}", check.name),
            format!("wake: {words}"),
            format!("Healthchecks says {words}."),
            String::new(),
        );
    }
    Ok(())
}

/// A credit pool's gate latched on a 402, told once for each turning on. A
/// reading that is old or failed leaves what was told as it was. A city with no
/// capacity table has no case.
fn credit(wake: &Wake<'_>, reads: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    if !wake.city.join("capacity.toml").exists() {
        return Ok(());
    }
    let first_line = |error: String| error.lines().next().unwrap_or_default().to_owned();
    let table = table::load(wake.city).map_err(first_line)?;
    let readings = readings::load(&table.dir(wake.city))
        .map_err(|_| "the capacity readings cannot be read")?;
    for row in burn::rows(&table, &readings, reads.now) {
        let Some(credit) = &row.credit else {
            continue;
        };
        let key = format!("credit:{}", row.meter);
        if row.state == burn::State::Old || row.failure.is_some() {
            out.hold(key);
        } else if credit.basis == "exhausted-402" {
            let label = &row.label;
            out.tell(
                key,
                format!("wake: {label} is exhausted (http 402)"),
                format!(
                    "{label}'s gate is latched on a 402 and calls are refused. Resuming is the operator's decision: they buy prepaid credit, then remove the gate's latch."
                ),
                format!(
                    "Read gc --city {} weforge-method capacity.",
                    wake.city.display()
                ),
            );
        }
    }
    Ok(())
}

/// Each piece of work whose last wait is met and that nobody has. The mail is
/// public and names features and rigs alone.
fn freed(wake: &Wake<'_>, reads: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    let rows = Rows::new(reads.beads()?.rows(), false, reads.now);
    // One whose place cannot be read for now is not told of anew.
    for key in out.state.ledger.told_under("freed:") {
        if rows.unplaced(key.trim_start_matches("freed:")) {
            out.hold(key);
        }
    }
    for piece in rows.queue().pieces.iter().filter(|piece| piece.waited) {
        let feature = piece.feature.unwrap_or("work of no one feature");
        let rig = piece.rig.unwrap_or("the city");
        out.tell(
            format!("freed:{}", piece.bead),
            "wake: work can start".into(),
            format!("The last wait of {feature} in {rig} is met, and nobody has it."),
            format!(
                "Read gc --city {} weforge-method capacity.",
                wake.city.display()
            ),
        );
    }
    Ok(())
}

/// What is lost ([`lost`]): each session that holds work and has left its mail,
/// and counts of the mail no session takes and the beads that wait on nothing.
/// Each of the three is judged whether or not another could be.
fn lost_work(wake: &Wake<'_>, reads: &Reads, out: &mut Out, _: &Path) -> Result<(), String> {
    let left = left_mail(wake, reads, out);
    let next = format!(
        "Read gc --city {} weforge-method lost.",
        wake.city.display()
    );
    let count = |out: &mut Out, key: &str, subject: &str, line: String| {
        out.tell(key.to_owned(), subject.into(), line, next.clone());
    };
    let letters = reads.mail().and_then(|mail| {
        let mailboxes = lost::mailboxes(reads.records()?);
        let letters = lost::letters(mail, &mailboxes, reads.now, reads.quiet);
        if let Some(oldest) = letters.items.first() {
            let recipients: HashSet<&str> = letters.items.iter().map(|letter| letter.to).collect();
            let line = format!(
                "Unread mail stands at addresses no open session answers for: {}, to {} of them, the oldest {} old.",
                letters.items.len(),
                recipients.len(),
                lost::age_words(oldest.age)
            );
            let subject = "wake: mail stands that no session will take";
            count(out, "lost:letters", subject, line);
        }
        letters.whole()
    });
    let waits = reads.beads().and_then(|beads| {
        let rows = Rows::new(beads.rows(), false, reads.now);
        let waits = lost::waits(beads, reads.now, reads.quiet, &rows);
        if let Some(oldest) = waits.items.first() {
            let scopes: BTreeSet<&str> = waits
                .items
                .iter()
                .map(|wait| wait.rig.unwrap_or("the city"))
                .collect();
            let line = format!(
                "Beads that wait on nothing that can be checked: {}, in {}, the oldest for {}.",
                waits.items.len(),
                scopes.into_iter().collect::<Vec<_>>().join(", "),
                lost::age_words(oldest.age)
            );
            count(out, "lost:waits", "wake: work waits on nothing", line);
        }
        waits.whole()
    });
    left.and(letters).and(waits)
}

/// Each session that holds work and has left its mail.
fn left_mail(wake: &Wake<'_>, reads: &Reads, out: &mut Out) -> Result<(), String> {
    let (rigs, sessions, beads) = (reads.rigs()?, reads.sessions()?, reads.beads()?);
    let mail = reads.mail()?;
    let mailboxes = lost::mailboxes(reads.records()?);
    let work: Vec<Value> = beads.all.iter().chain(&beads.wisps).cloned().collect();
    let holders = lost::holders(sessions, &work, mail, &mailboxes, reads.now);
    let mut unread_charges = 0;
    for holder in &holders.items {
        let session = holder.session;
        let id = text(session, "id").ok_or("a session has no ID")?;
        let alias = text(session, "alias");
        let names = [alias, text(session, "session_name"), Some(id)];
        if names
            .into_iter()
            .flatten()
            .any(|name| out.stopped.contains(name))
        {
            continue;
        }
        if alias.is_some_and(is_hand_alias) {
            match prompt::kind_of(wake, session, sessions, &work, rigs, &mut out.state.charges) {
                Ok(prompt::Kind::HandWithPerson) => continue,
                Ok(_) => {}
                Err(_) => {
                    unread_charges += 1;
                    continue;
                }
            }
        }
        // The change, where the row itself says it: a hand's alias ends in its
        // slug, and a build's bead may name it.
        let slug = alias
            .filter(|alias| is_hand_alias(alias))
            .map(|alias| alias.split_once('/').map_or(alias, |(_, name)| name))
            .and_then(|name| name.strip_prefix(HAND_PREFIX))
            .or_else(|| text(&holder.bead?["metadata"], "weforge.publish.slug"))
            .unwrap_or("wake");
        let rig = text(session, "rig").unwrap_or("the city");
        let city = wake.city.display();
        // A session with no alias is named by its rig and its role: its other
        // names hold its ID.
        let (who, next) = match alias {
            Some(alias) => (
                format!("Session {alias}"),
                format!(
                    "Read gc --city {city} mail inbox <alias> and gc --city {city} session peek <alias>."
                ),
            ),
            None => (
                format!(
                    "A pool worker in {rig} ({})",
                    text(session, "template").unwrap_or("no template")
                ),
                format!("Read gc --city {city} session list."),
            ),
        };
        out.tell(
            format!("lost:{} {}", alias.unwrap_or(id), holder.oldest),
            format!("{slug}: a session in {rig} has left its mail"),
            format!(
                "{who} holds work, is in no turn, and has left mail unread for {}.",
                lost::age_words(holder.age)
            ),
            next,
        );
    }
    holders.whole()?;
    match unread_charges {
        0 => Ok(()),
        n => Err(format!(
            "the charge of {n} hand(s) that left mail could not be read"
        )),
    }
}

//! The sessions that need someone: one that cannot start, a piece that lost
//! its session, a session that stopped, a prompt that waits and a hand that
//! cannot be read or waits long on the liaison.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::harness::Status;
use super::{LIAISON, MAYOR, Miss, Out, Reads, State, believed, need, work::place};
use crate::capacity::pipeline::{change_slug, text};
use crate::capacity::queue::Rows;
use crate::charge::{Phase, hand_session, is_hand_alias, recorded, session_phase};
use crate::city::{Beads, City};
use crate::clock::Utc;
use crate::policy;
use crate::supervisor_api::Api;
use crate::wait;
use crate::wake::{Kind, assigned_to, kind_of, pending_whole, standing_name};
use crate::workflow::{self, bd};

/// A start that has failed this many times in a row is a start that keeps
/// failing.
const FAILING_START: u64 = 2;
/// A session that holds work and has been idle this long has stopped, and so
/// may one that has been in one turn or command this long.
const IDLE: u64 = 15 * 60;
const UNBROKEN: u64 = 12 * 60 * 60;
/// A hand that has waited on the liaison this long is a sign that the liaison
/// is stuck.
const ON_LIAISON: u64 = 2 * 60 * 60;

/// A session's state, as the standing list shows it.
#[derive(Serialize, Deserialize)]
pub(super) struct Seen {
    pub(super) alias: String,
    pub(super) state: String,
    pub(super) since: Option<u64>,
}

/// A session that does not come back by itself.
pub(crate) struct Stuck<'a> {
    pub(crate) name: &'a str,
    /// What a letter may call it: none where it has no alias, for the name Gas
    /// City makes for such a session holds a store ID.
    pub(crate) alias: Option<&'a str>,
    pub(crate) record: &'a Value,
    pub(crate) case: &'static str,
    pub(crate) words: &'static str,
}

/// Each session of `records` in quarantine, held for a rate limit or stopped on
/// a provider's error that will not pass, and each of `episodes` that keeps
/// failing to start. Gas City records each and announces none.
pub(crate) fn stuck<'a>(records: &'a [Value], episodes: &'a [Value], now: Utc) -> Vec<Stuck<'a>> {
    let mut found = Vec::new();
    for record in records {
        let metadata = &record["metadata"];
        let Some(name) = text(metadata, "alias").or_else(|| text(metadata, "session_name")) else {
            continue;
        };
        let quarantined = || {
            text(metadata, "quarantined_until")
                .and_then(|until| Utc::parse(until).ok())
                .is_some_and(|until| until > now)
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
        found.push(Stuck {
            name,
            alias: text(metadata, "alias"),
            record,
            case,
            words,
        });
    }
    for episode in episodes {
        let metadata = &episode["metadata"];
        let failures = metadata["startup_health_consecutive"]
            .as_u64()
            .or_else(|| text(metadata, "startup_health_consecutive")?.parse().ok());
        if let Some(name) = text(metadata, "startup_health_session_name")
            && failures.is_some_and(|failures| failures >= FAILING_START)
        {
            // An episode gives the session's name alone, which may hold a store
            // ID: the session's record says what a letter may call it.
            let record = records
                .iter()
                .find(|record| text(&record["metadata"], "session_name") == Some(name));
            let record = record.unwrap_or(&Value::Null);
            found.push(Stuck {
                name,
                alias: text(&record["metadata"], "alias"),
                record,
                case: "failing",
                words: "keeps failing to start",
            });
        }
    }
    found
}

/// Whether a bead assigned to `alias` closed at or after `since`, as one does
/// whose hand waits for its own close after the merge.
pub(crate) fn closed_since(city: &City<'_>, alias: &str, since: Utc) -> Result<bool, String> {
    let mut args = bd(alias.split_once('/').map(|(rig, _)| rig));
    args.extend(["list", "--json", "-n", "0", "--status", "closed"]);
    args.extend(["--assignee", alias, "--limit", "1"]);
    let closed = city.list(&args, "beads")?;
    Ok(closed.iter().any(|bead| {
        text(bead, "closed_at")
            .and_then(|at| Utc::parse(at).ok())
            .is_none_or(|at| at >= since)
    }))
}

/// The work each assignee holds, but the standing sessions' and a person's.
fn holdings(beads: &Beads) -> BTreeMap<&str, Vec<(Option<&str>, &Value)>> {
    let mut held: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let wisps = beads.wisps.iter().map(|bead| (None, bead));
    for (rig, bead) in beads.stores.rows().chain(wisps) {
        if let Some(assignee) = text(bead, "assignee")
            && !crate::standing::NAMES.contains(&assignee)
            && assignee != "human"
        {
            held.entry(assignee).or_default().push((rig, bead));
        }
    }
    held
}

/// What `held` waits for and has not got, in words that name no bead by its ID:
/// none where nothing outside what it holds is waited for.
fn unmet(rows: &Rows, beads: &Beads, held: &[(Option<&str>, &Value)]) -> Option<String> {
    let on = held.iter().find_map(|(_, bead)| wait::waits_on(bead));
    if let Some(on) = on {
        return Some(match on {
            wait::On::Owner => "waits on its owner".into(),
            wait::On::Liaison => "waits on the liaison".into(),
        });
    }
    let own: HashSet<&str> = held
        .iter()
        .filter_map(|(_, bead)| text(bead, "id"))
        .collect();
    let other = held
        .iter()
        .flat_map(|(_, bead)| rows.waits(bead))
        .find(|wait| !own.contains(wait.as_str()));
    let blocked = held.iter().any(|(_, bead)| bead["status"] == "blocked");
    let Some(other) = other else {
        return blocked.then(|| "is blocked".into());
    };
    if Utc::parse(&other).is_ok() {
        return Some(format!("waits for {other}"));
    }
    let slug = beads
        .all
        .iter()
        .find(|bead| text(bead, "id") == Some(&other))
        .and_then(change_slug);
    Some(format!("waits for {}", slug.unwrap_or("another piece")))
}

/// What a line calls the holder of work: its alias, or its rig and its change.
fn holder(
    city: &City<'_>,
    rigs: &Value,
    assignee: &str,
    alias: Option<&str>,
    held: &[(Option<&str>, &Value)],
) -> Result<String, String> {
    if is_hand_alias(assignee) {
        return Ok(format!("Hand {assignee}"));
    }
    if let Some(alias) = alias {
        return Ok(format!("Pool worker {alias}"));
    }
    let Some((rig, bead)) = held.first() else {
        return Ok("A pool worker".into());
    };
    let slug = workflow::slug(city, bead, rigs)?;
    let of = slug.map(|slug| format!(" of {slug}")).unwrap_or_default();
    Ok(format!("The pool worker on work{of} in {}", place(*rig)))
}

fn names(session: &Value) -> impl Iterator<Item = String> {
    ["id", "alias", "session_name"]
        .into_iter()
        .filter_map(|field| text(session, field).map(str::to_owned))
}

pub(super) fn a_session_cannot_start(
    city: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let records = need(&reads.records)?;
    let episodes = city.episodes()?;
    for stuck in stuck(records, &episodes, reads.now) {
        let metadata = &stuck.record["metadata"];
        let known: Vec<String> = [
            Some(stuck.name),
            text(stuck.record, "id"),
            text(metadata, "alias"),
            text(metadata, "session_name"),
        ]
        .into_iter()
        .flatten()
        .map(str::to_owned)
        .collect();
        let who = match (stuck.alias, text(metadata, "template")) {
            (Some(alias), _) => format!("Session {alias}"),
            (None, Some(template)) => format!("A session of {template} with no alias on record"),
            (None, None) => "A session with no alias on record".into(),
        };
        let words = stuck.words;
        let line = format!("{who} {words}, so it does not come back by itself.");
        let found = out.tell(format!("cannot:{}:{}", stuck.name, stuck.case), MAYOR, line);
        if let Ok(beads) = &reads.beads {
            let held = beads.stores.rows().map(|(_, bead)| bead).filter(|bead| {
                text(bead, "assignee").is_some_and(|assignee| known.iter().any(|n| n == assignee))
            });
            for id in held.filter_map(|bead| text(bead, "id")) {
                found.bead(id);
            }
        }
        out.stopped.extend(known);
    }
    Ok(())
}

/// A piece whose session is closed, not in the list or dead at two runs, told
/// once with what it waits for; and one whose session was suspended, when
/// nothing is left to wait for. Gas City brings a pool worker back by itself,
/// so its piece is told of only once its claim's lease has run out too.
pub(super) fn a_piece_lost_its_session(
    city: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let (sessions, beads, rigs) = (
        need(&reads.sessions)?,
        need(&reads.beads)?,
        need(&reads.rigs)?,
    );
    let harness = reads.harness.as_ref().ok();
    let rows = Rows::new(beads.rows(), false, reads.now);
    for (assignee, mut held) in holdings(beads) {
        let hand = is_hand_alias(assignee);
        let session = match hand {
            true => hand_session(sessions, assignee),
            false => sessions
                .iter()
                .find(|session| held.iter().any(|(_, bead)| assigned_to(session, bead))),
        };
        if out.stopped.contains(assignee)
            || session.is_some_and(|session| standing_name(session).is_some())
        {
            continue;
        }
        let leased = held.iter().any(|(_, bead)| {
            text(bead, "lease_expires_at")
                .and_then(|at| Utc::parse(at).ok())
                .is_some_and(|at| at > reads.now)
        });
        // With no session on record, only a workflow's step is surely a pool's:
        // a person may have claimed any other bead.
        if !hand && session.is_none() {
            held.retain(|(_, bead)| text(&bead["metadata"], "gc.root_bead_id").is_some());
        }
        // A pool's piece is one a session claimed.
        if !hand && (leased || !held.iter().any(|(_, bead)| bead["status"] == "in_progress")) {
            continue;
        }
        let kept = session.map(|session| text(session, "state"));
        let process = session.and_then(|session| harness?.get(text(session, "session_name")?));
        // Only the harness's file shows a process that died: without it, a
        // death already told is not forgotten.
        if session.is_some() && process.is_none() {
            out.keep(&format!("lost:{assignee}"));
        }
        let dead = process.is_some_and(|process| !process.alive);
        // A suspended session is set down on purpose: it is not gone, though its
        // process be.
        let stopped = kept.is_some_and(|state| session_phase(state) == Phase::Stopped);
        let gone = session.is_none_or(|session| session["closed"] != false)
            || kept != Some(Some("suspended")) && (dead || stopped);
        // Gas City calls every session asleep when it cannot reach tmux, so a
        // process that runs overrules its listing.
        let asleep = matches!(kept, Some(Some("suspended" | "asleep")))
            && !process.is_some_and(|process| process.alive);
        if !gone && !asleep {
            continue;
        }
        let waits = unmet(&rows, beads, &held);
        out.stopped.insert(assignee.to_owned());
        out.stopped.extend(session.into_iter().flat_map(names));
        let key = match gone {
            true => format!("lost:{assignee}"),
            false if waits.is_none() => format!("lost:{assignee}:woken"),
            false => continue,
        };
        if (gone || !hand) && !out.again(&key) && !state.told.contains_key(&key) {
            continue;
        }
        let who = holder(
            city,
            rigs,
            assignee,
            session.and_then(|s| text(s, "alias")),
            &held,
        )?;
        let line = match gone {
            true => {
                let waits = waits.unwrap_or_else(|| "names no wait".into());
                format!("{who} has lost its session, and {waits}.")
            }
            false => format!("{who} can be woken: nothing it waits for is left."),
        };
        let found = out.tell(key, MAYOR, line);
        for (_, bead) in &held {
            found.bead(text(bead, "id").unwrap_or_default());
        }
    }
    // With the harness unread, a death seen once must be there to see again.
    // `stopped` records why its files were not read.
    reads.harness.as_ref().map_err(|_| Miss::Read)?;
    Ok(())
}

/// Each session that waits on a prompt, told to whoever owns a prompt there
/// ([`Kind::owner`]). The line names the session and holds none of the
/// prompt's text.
pub(super) fn a_prompt_waits(
    city: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let (sessions, beads, rigs) = (
        need(&reads.sessions)?,
        need(&reads.beads)?,
        need(&reads.rigs)?,
    );
    let api = Api::for_city(city.city, city.env).map_err(|error| error.to_string())?;
    let (waits, whole) = pending_whole(&api, city)?;
    // An empty list the supervisor could not fill says nothing of whether it is.
    if whole || !waits.is_empty() {
        believed(state, "pending prompts", waits.is_empty())?;
    }
    // A wait that names no session or no request may be anyone's: the list is
    // then as good as unread.
    let waits = waits
        .iter()
        .map(|wait| Some((text(wait, "session_id")?, text(wait, "request_id")?)))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| "a waiting prompt names no session or no request".to_owned())?;
    let ids = waits.iter().map(|(id, _)| (*id).to_owned());
    out.waiting = whole.then(|| ids.collect());
    for (id, request) in waits {
        let listed = sessions
            .iter()
            .find(|row| row["closed"] == false && text(row, "id") == Some(id));
        let Some((session, alias)) = listed.and_then(|row| Some((row, text(row, "alias")?))) else {
            continue;
        };
        let kind = kind_of(
            city,
            session,
            sessions,
            &beads.all,
            rigs,
            &mut state.charges,
        )?;
        let to = match kind.owner() {
            LIAISON => LIAISON,
            _ => MAYOR,
        };
        let line = format!("A prompt waits in session {alias}.");
        out.tell(format!("prompt:{alias}:{request}"), to, line);
    }
    match whole {
        true => Ok(()),
        false => Err("the supervisor could not ask every session for a prompt"
            .to_owned()
            .into()),
    }
}

/// Each session that holds work, waits for nothing the store records and has
/// been idle for fifteen minutes, or in one turn or command for twelve hours.
pub(super) fn a_session_stopped(
    city: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let (sessions, beads, rigs) = (
        need(&reads.sessions)?,
        need(&reads.beads)?,
        need(&reads.rigs)?,
    );
    let harness = reads.harness.as_ref().map_err(Clone::clone)?;
    let rows = Rows::new(beads.rows(), false, reads.now);
    state.sessions.clear();
    for session in sessions.iter().filter(|row| row["closed"] == false) {
        let Some(alias) = text(session, "alias") else {
            continue;
        };
        let status = text(session, "session_name")
            .and_then(|name| harness.get(name))
            .filter(|process| process.alive)
            .and_then(|process| process.status);
        state.sessions.push(Seen {
            alias: alias.to_owned(),
            state: status.map_or("unknown", |(status, _)| status.word()).into(),
            since: status.map(|(_, since)| since),
        });
        let held: Vec<(Option<&str>, &Value)> = beads
            .stores
            .rows()
            .filter(|(_, bead)| assigned_to(session, bead))
            .collect();
        if standing_name(session).is_some() || held.is_empty() || out.stopped.contains(alias) {
            continue;
        }
        let long = format!("stopped:long:{alias}:");
        let idle = format!("stopped:{alias}");
        let Some((status, since)) = status else {
            // Unknown is never stopped, and what was told of it stays.
            let told = state.told.keys().filter(|key| key.starts_with(&long));
            told.for_each(|key| out.keep(key));
            out.keep(&idle);
            continue;
        };
        let age = reads.now.0.saturating_sub(since);
        let free = unmet(&rows, beads, &held).is_none();
        let (key, words) = match status {
            Status::Idle => {
                let id = text(session, "id").unwrap_or_default();
                if age < IDLE || !free {
                    continue;
                }
                let Some(waiting) = &out.waiting else {
                    out.keep(&idle);
                    continue;
                };
                if waiting.contains(id) {
                    continue;
                }
                // A hand a person works in rests while the person does.
                let kind = kind_of(
                    city,
                    session,
                    sessions,
                    &beads.all,
                    rigs,
                    &mut state.charges,
                )?;
                if !matches!(kind, Kind::HandAlone | Kind::PoolWorker) {
                    continue;
                }
                (idle, "holds work and has been idle for over 15 minutes")
            }
            Status::Busy | Status::Shell => {
                // One state is told of once, whatever waits come and go.
                let key = format!("{long}{since}");
                if state.told.contains_key(&key) {
                    out.keep(&key);
                    continue;
                }
                if age < UNBROKEN || !free {
                    continue;
                }
                let words =
                    "has been in one turn or command for 12 hours; it may well be a long test";
                (key, words)
            }
        };
        let line = format!("Session {alias} {words}.");
        let found = out.tell(key, MAYOR, line);
        if status != Status::Idle {
            found.held();
        }
        for (_, bead) in &held {
            found.bead(text(bead, "id").unwrap_or_default());
        }
        out.stopped.extend(names(session));
    }
    Ok(())
}

pub(super) fn a_hand_cannot_be_read(
    city: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let (sessions, beads, rigs) = (
        need(&reads.sessions)?,
        need(&reads.beads)?,
        need(&reads.rigs)?,
    );
    let open: HashSet<&str> = beads
        .rows()
        .filter_map(|(_, bead)| text(bead, "id"))
        .collect();
    state.charges.retain(|id, _| open.contains(id.as_str()));
    let uncharged = |out: &mut Out, alias: &str| {
        let line = format!("Hand {alias} has no charge's record that can be read.");
        out.tell(format!("uncharged:{alias}"), MAYOR, line);
    };
    let mut holding = HashSet::new();
    for (alias, bead) in hands_work(beads) {
        let listed = hand_session(sessions, alias).and_then(|session| text(session, "alias"));
        holding.extend(listed);
        if recorded(city, bead, alias, rigs, &mut state.charges)?.is_none() {
            uncharged(out, alias);
        }
    }
    // A hand's session that holds no bead, and none that closed since it began,
    // was started without its charge.
    for session in sessions.iter().filter(|session| session["closed"] == false) {
        let Some(alias) = text(session, "alias").filter(|alias| is_hand_alias(alias)) else {
            continue;
        };
        if !policy::is_hand_template(text(session, "template").unwrap_or(""))
            || holding.contains(alias)
        {
            continue;
        }
        let created = text(session, "created_at")
            .and_then(|at| Utc::parse(at).ok())
            .ok_or_else(|| "a hand session has no valid created_at time".to_owned())?;
        if !closed_since(city, alias, created)? {
            uncharged(out, alias);
        }
    }
    Ok(())
}

/// Each hand that has waited on the liaison for two hours, with or without a
/// session.
pub(super) fn a_hand_waits_on_the_liaison(
    _: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    for (alias, bead) in hands_work(need(&reads.beads)?) {
        if wait::waits_on(bead) != Some(wait::On::Liaison) {
            continue;
        }
        let key = format!("on-liaison:{alias}");
        if reads.now.0.saturating_sub(out.since(&key)) >= ON_LIAISON {
            let line = format!("Hand {alias} has waited on the liaison for 2 hours.");
            let id = text(bead, "id").unwrap_or_default();
            out.tell(key, MAYOR, line).bead(id);
        }
    }
    Ok(())
}

fn hands_work(beads: &Beads) -> impl Iterator<Item = (&str, &Value)> {
    beads.rows().filter_map(|(_, bead)| {
        let alias = text(bead, "assignee").filter(|alias| is_hand_alias(alias))?;
        Some((alias, bead))
    })
}

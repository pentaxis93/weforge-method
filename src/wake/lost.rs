//! What is lost: the mail no session takes and the waits that name nothing,
//! and `gc weforge-method lost`, which lists both, with what strands a change.
//!
//! The judgments are functions of the rows the sweep has read, so that the
//! sweep's cases, which tell the Mayor a count, and the command, which lists
//! each item, cannot disagree. Nothing here nudges, forwards, archives or
//! changes anything: the Mayor acts on what it reads.
//!
//! The command takes no lock, reads and writes no state of the wake, and mails
//! no one.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::time::Instant;

use serde_json::{Value, json};

use super::{
    BUDGET, Beads, Env, Fault, GRACE, Phase, RESTART_AFTER, Wake, assigned_to, blocked_by, city_of,
    is_hand_alias, is_unread, last_active, quiet_limit, session_phase, standing_name, text,
};
use crate::capacity::queue::{self, Facts, Finding, Known, Rows};
use crate::capacity::{card, pipeline};
use crate::channel;
use crate::clock::Utc;
use crate::wait::Record;
use crate::workflow::{StoreRead, rig_of};

/// The person's address, whose mail is read at the person's pace and is never
/// told of.
const PERSON: &str = "human";

/// The types of bead that are not work: Gas City's own
/// (`RequiredCustomTypes` in its `internal/doctor/checks_custom_types.go`).
const NOT_WORK: [&str; 14] = [
    "agent",
    "convergence",
    "convoy",
    "event",
    "gate",
    "merge-request",
    "message",
    "molecule",
    "rig",
    "role",
    "session",
    "spec",
    "startup-health-episode",
    "step",
];

/// Each open session's addresses, by the session's ID.
pub(super) type Mailboxes = HashMap<String, Vec<String>>;

/// Every address each session of `records`, the store's open session beads,
/// can receive mail at: its ID, its alias, its runtime name and every alias it
/// has had, as Gas City's `MailboxAddressesIncludingRuntimeName` gives them.
pub(super) fn mailboxes(records: &[Value]) -> Mailboxes {
    records
        .iter()
        .filter_map(|record| {
            let id = text(record, "id")?;
            let metadata = &record["metadata"];
            let mut addresses = vec![id.to_owned()];
            let named = ["alias", "session_name"]
                .into_iter()
                .filter_map(|key| text(metadata, key));
            let earlier = text(metadata, "alias_history")
                .into_iter()
                .flat_map(|history| history.split(','));
            for address in named.chain(earlier).map(str::trim) {
                if !address.is_empty() && !addresses.iter().any(|held| held == address) {
                    addresses.push(address.to_owned());
                }
            }
            Some((id.to_owned(), addresses))
        })
        .collect()
}

/// What a judgment found, and how many rows it could not judge, which hide
/// none of the rest.
#[derive(Debug)]
pub(super) struct Found<T> {
    pub(super) items: Vec<T>,
    pub(super) unreadable: usize,
}

impl<T> Found<T> {
    fn new() -> Self {
        Self {
            items: Vec::new(),
            unreadable: 0,
        }
    }

    /// The fault of the rows it could not judge, for the caller to end on once
    /// it has told of the rest.
    pub(super) fn whole(&self) -> Result<(), String> {
        match self.unreadable {
            0 => Ok(()),
            n => Err(format!("{n} row(s) have no ID or time that can be read")),
        }
    }
}

/// A mail no session will take.
#[derive(Debug, PartialEq)]
pub(super) struct Letter<'a> {
    pub(super) id: &'a str,
    pub(super) to: &'a str,
    pub(super) from: Option<&'a str>,
    /// Its age in seconds.
    pub(super) age: u64,
}

/// The unread mail of `mail`, the city's open mail, older than `limit` seconds
/// at an address none of `mailboxes` holds, but the person's, oldest first.
pub(super) fn letters<'a>(
    mail: &'a [Value],
    mailboxes: &Mailboxes,
    now: Utc,
    limit: u64,
) -> Found<Letter<'a>> {
    let taken: HashSet<&str> = mailboxes.values().flatten().map(String::as_str).collect();
    let mut found = Found::new();
    for row in mail.iter().filter(|row| is_unread(row)) {
        // A mail addressed to no one is one no session will take.
        let to = text(row, "assignee").unwrap_or("-");
        if to == PERSON || taken.contains(to) {
            continue;
        }
        let (Some(id), Some(age)) = (text(row, "id"), age_of(row, "created_at", now)) else {
            found.unreadable += 1;
            continue;
        };
        if age > limit {
            found.items.push(Letter {
                id,
                to,
                from: text(&row["metadata"], "from"),
                age,
            });
        }
    }
    found
        .items
        .sort_by_key(|letter| std::cmp::Reverse(letter.age));
    found
}

/// A session that holds work and has left its mail.
#[derive(Debug)]
pub(super) struct Holder<'a> {
    pub(super) session: &'a Value,
    /// The first bead assigned to it; none for a hand that holds none.
    pub(super) bead: Option<&'a Value>,
    /// Its oldest unread mail, and that mail's age in seconds.
    pub(super) oldest: &'a str,
    pub(super) age: u64,
}

/// Each open session that is a hand, or is assigned one of `beads`, is not in
/// a turn, and holds unread mail at least `RESTART_AFTER` seconds old. The
/// Mayor and the liaison, whose turns the owed case opens, are left out. A
/// mail counts by its own age, whatever the session has done since: its
/// activity does not show that it saw the mail. Every sender counts, the
/// session itself among them.
pub(super) fn holders<'a>(
    sessions: &'a [Value],
    beads: &'a [Value],
    mail: &'a [Value],
    mailboxes: &Mailboxes,
    now: Utc,
) -> Found<Holder<'a>> {
    let mut found = Found::new();
    for session in sessions.iter().filter(|row| row["closed"] == false) {
        if standing_name(session).is_some() {
            continue;
        }
        // A mail addressed to a session is no work it holds.
        let bead = beads
            .iter()
            .find(|bead| bead["issue_type"] != "message" && assigned_to(session, bead));
        if bead.is_none() && !text(session, "alias").is_some_and(is_hand_alias) {
            continue;
        }
        match between_turns(session, now) {
            Some(true) => {}
            Some(false) => continue,
            None => {
                found.unreadable += 1;
                continue;
            }
        }
        let Some(addresses) = text(session, "id").and_then(|id| mailboxes.get(id)) else {
            continue;
        };
        let mut oldest: Option<(&str, u64)> = None;
        for row in mail.iter().filter(|row| is_unread(row)) {
            if !text(row, "assignee").is_some_and(|to| addresses.iter().any(|held| held == to)) {
                continue;
            }
            let (Some(id), Some(age)) = (text(row, "id"), age_of(row, "created_at", now)) else {
                found.unreadable += 1;
                continue;
            };
            if oldest.is_none_or(|(_, held)| age > held) {
                oldest = Some((id, age));
            }
        }
        if let Some((oldest, age)) = oldest.filter(|(_, age)| *age >= RESTART_AFTER) {
            found.items.push(Holder {
                session,
                bead,
                oldest,
                age,
            });
        }
    }
    found
}

/// Whether a session is in no turn: asleep or suspended, or live with no
/// activity for the owed turn's grace. Gas City's `last_active` covers a
/// command the session runs, and is its zero time for one that has done
/// nothing. `None` for a live session whose activity cannot be read.
fn between_turns(session: &Value, now: Utc) -> Option<bool> {
    let state = text(session, "state");
    if matches!(state, Some("asleep" | "suspended")) {
        return Some(true);
    }
    if session_phase(state) != Phase::Live {
        return Some(false);
    }
    last_active(session).map(|at| now.since(at).max(0) as u64 > GRACE)
}

/// Why a wait names nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    /// `blocked`, with nothing named that blocks it.
    Blocked,
    /// `deferred`, with no date that returns it.
    Deferred,
    /// In progress, and held by no one.
    Unheld,
}

impl Class {
    fn name(self) -> &'static str {
        match self {
            Self::Blocked => "blocked",
            Self::Deferred => "deferred",
            Self::Unheld => "unheld",
        }
    }
}

/// A bead whose wait names nothing that can be checked.
#[derive(Debug, PartialEq)]
pub(super) struct Wait<'a> {
    /// The rig that holds it; none for the city.
    pub(super) rig: Option<&'a str>,
    pub(super) id: &'a str,
    pub(super) status: &'a str,
    /// The change it belongs to, where its one label with no colon says so.
    pub(super) slug: Option<&'a str>,
    /// The seconds since its last update.
    pub(super) age: u64,
    pub(super) class: Class,
}

/// The beads of every scope that wait on nothing a reader watches, last
/// updated more than `limit` seconds ago, oldest first. A bead that is open
/// waits to be taken up, which is the queue's. `pending` says whether a bead
/// names in `weforge.wait.for` one that can still be met.
pub(super) fn waits<'a>(
    beads: &'a Beads,
    now: Utc,
    limit: u64,
    pending: &dyn Fn(&Value) -> bool,
) -> Found<Wait<'a>> {
    let live: HashSet<&str> = beads
        .all
        .iter()
        .chain(beads.deferred.iter().flat_map(|(_, rows)| rows))
        .chain(&beads.wisps)
        .filter_map(|bead| text(bead, "id"))
        .collect();
    let rigs = beads.stores.rigs.iter();
    let scopes = std::iter::once((None, &beads.stores.city))
        .chain(rigs.map(|(name, rows)| (Some(name.as_str()), rows)))
        .chain(
            beads
                .deferred
                .iter()
                .map(|(rig, rows)| (rig.as_deref(), rows)),
        );
    let mut found = Found::new();
    for (rig, rows) in scopes {
        for bead in rows {
            let Some(class) = class_of(bead) else {
                continue;
            };
            if names_its_wait(bead, rig.is_none(), &live) || pending(bead) {
                continue;
            }
            let (Some(id), Some(age)) = (text(bead, "id"), age_of(bead, "updated_at", now)) else {
                found.unreadable += 1;
                continue;
            };
            if age > limit {
                found.items.push(Wait {
                    rig,
                    id,
                    status: text(bead, "status").unwrap_or_default(),
                    slug: slug_of(bead),
                    age,
                    class,
                });
            }
        }
    }
    found.items.sort_by_key(|wait| std::cmp::Reverse(wait.age));
    found
}

/// The class a bead's wait would be in, if it named nothing. A phase bead in
/// progress has its parts' state and an epic its children's, so neither is
/// unheld.
fn class_of(bead: &Value) -> Option<Class> {
    if text(bead, "issue_type").is_some_and(|kind| NOT_WORK.contains(&kind)) {
        return None;
    }
    match text(bead, "status")? {
        "blocked" => Some(Class::Blocked),
        "deferred" => Some(Class::Deferred),
        "in_progress" => (text(bead, "assignee").is_none()
            && bead["issue_type"] != "epic"
            && !labels(bead).any(|label| label.starts_with("phase:")))
        .then_some(Class::Unheld),
        _ => None,
    }
}

/// Whether a bead names what it waits on in a form that a reader which exists
/// watches, by the value and not by the key's presence, apart from the entries
/// of `weforge.wait.for`, which `waits` asks of its caller:
///
/// - a bead of `live` that blocks it, whose own state is read;
/// - a workflow's root or step, which the pool and the parks cases read;
/// - on a deferred bead, the date at which bd returns it to open; nothing else
///   returns a deferred bead;
/// - on a bead in another status, the wait's record, where a hand's wait names
///   one only on a held bead, since the sweep reads it from a hand's beads; in
///   the city's scope an
///   escalation with its proposal, which the watchdog attends; and on a
///   blocked bead a due date, which the dated case reads.
fn names_its_wait(bead: &Value, in_city: bool, live: &HashSet<&str>) -> bool {
    let metadata = &bead["metadata"];
    let dated = |key: &str| text(bead, key).is_some_and(|at| Utc::parse(at).is_ok());
    if blocked_by(bead, live)
        || metadata["gc.kind"] == "workflow"
        || text(metadata, "gc.root_bead_id").is_some()
    {
        return true;
    }
    if bead["status"] == "deferred" {
        return dated("defer_until");
    }
    let escalation = in_city
        && labels(bead).any(|label| label == "escalation")
        && text(metadata, channel::PROPOSAL)
            .is_some_and(|held| serde_json::from_str::<channel::message::Proposal>(held).is_ok());
    let record = Record::parse(bead).0;
    let held = text(bead, "assignee").is_some();
    escalation
        || record.proposal.is_some()
        || record.on.is_some() && held
        || bead["status"] == "blocked" && dated("due_at")
}

fn labels(bead: &Value) -> impl Iterator<Item = &str> {
    bead["labels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

/// The one label with no colon, which names a change.
fn slug_of(bead: &Value) -> Option<&str> {
    let mut plain = labels(bead).filter(|label| !label.is_empty() && !label.contains(':'));
    let slug = plain.next()?;
    plain.next().is_none().then_some(slug)
}

/// The seconds from the time at `key` to `now`, none where it is no time.
fn age_of(row: &Value, key: &str, now: Utc) -> Option<u64> {
    let at = Utc::parse(text(row, key)?).ok()?;
    Some(now.since(at).max(0) as u64)
}

/// An age as the mail and the listing give it, in its largest whole unit.
pub(super) fn age_words(seconds: u64) -> String {
    match seconds {
        0..3_600 => format!("{}m", seconds / 60),
        3_600..86_400 => format!("{}h", seconds / 3_600),
        _ => format!("{}d", seconds / 86_400),
    }
}

/// The sweep's order, and the variable that sets its quiet limit.
const ORDER: &str = "wake-sweep";
const QUIET: &str = "WEFORGE_WAKE_QUIET";

/// Run `lost`: 0 done, 1 a read failed, 2 invalid arguments.
pub fn run(json: bool, city: Option<PathBuf>, env: &Env) -> i32 {
    let outcome = city_of(city, env).and_then(|city| {
        let wake = Wake {
            city: &city,
            env,
            deadline: Instant::now() + BUDGET,
        };
        list(&wake, json)
    });
    match outcome {
        Ok(()) => 0,
        Err(Fault::Refused(message)) => {
            eprintln!("lost: {message}");
            2
        }
        Err(Fault::Failed(message)) => {
            eprintln!("lost: {message}");
            1
        }
    }
}

fn list(wake: &Wake<'_>, as_json: bool) -> Result<(), Fault> {
    let now = Utc::now(wake.env).map_err(|_| "cannot read the current UTC time".to_owned())?;
    let limit = limit_of(wake)?;
    let rigs = crate::rigs::listing_or(wake.city, || wake.json(&["rig", "list", "--json"]))?;
    let beads = wake.open_beads(&rigs)?;
    let mail = wake.open_messages()?;
    let records = wake.session_records()?;
    let found = letters(&mail, &mailboxes(&records), now, limit);
    // The queue is read as the card reads it, closed beads among the rows, so
    // that it needs nothing the sweep remembers.
    let (stores, unreadable) = pipeline::read(wake.city, wake.env);
    let sessions = wake
        .json(&["session", "list", "--json"])
        .ok()
        .and_then(|listing| listing["sessions"].as_array().cloned());
    let (known, since) = (Known::default(), BTreeMap::new());
    let facts = Facts {
        stores: &stores,
        closed: true,
        unreadable: &unreadable,
        sessions: sessions.as_deref(),
        known: &known,
        since: &since,
        quiet: limit,
        now,
    };
    let rows = Rows::new(&facts);
    let read = queue::read(&facts);
    let waiting = waits(&beads, now, limit, &|bead| rows.pending(bead));
    // What could not be judged fails the command once the rest is printed.
    let mut whole = found.whole().and(waiting.whole());
    if !unreadable.is_empty() {
        whole = whole.and(Err(format!(
            "cannot read the beads of {}",
            unreadable.join(", ")
        )));
    }
    if sessions.is_none() {
        whole = whole.and(Err("cannot read the sessions".into()));
    }
    let (letters, waits) = (found.items, waiting.items);
    let successors = successors(wake, &letters, &records, &rigs);
    if as_json {
        let letters: Vec<Value> = letters
            .iter()
            .map(|letter| {
                json!({"id": letter.id, "to": letter.to, "from": letter.from,
                    "age_seconds": letter.age, "now": successors.get(letter.to)})
            })
            .collect();
        let waits: Vec<Value> = waits
            .iter()
            .map(|wait| {
                json!({"scope": wait.rig.unwrap_or("city"), "id": wait.id,
                    "status": wait.status, "age_seconds": wait.age, "slug": wait.slug,
                    "class": wait.class.name()})
            })
            .collect();
        let changes: Vec<Value> = read
            .findings
            .iter()
            .map(|finding| {
                let parts: Vec<String> = finding.parts.iter().map(card::part_name).collect();
                json!({"slug": finding.slug, "epic": finding.epic,
                    "class": finding.class.name(), "parts": parts,
                    "remedy": finding.class.remedy()})
            })
            .collect();
        let changed: HashSet<&str> = read.changes.iter().map(|c| c.epic.as_str()).collect();
        let epics: Vec<Value> = rows
            .open_epics()
            .map(|id| {
                let place = if changed.contains(id) {
                    "change"
                } else {
                    "outside"
                };
                json!({"id": id, "place": place})
            })
            .collect();
        println!(
            "{}",
            json!({"letters": letters, "waits": waits, "changes": changes, "epics": epics})
        );
        return Ok(whole?);
    }
    if letters.is_empty() && waits.is_empty() && read.findings.is_empty() && whole.is_ok() {
        println!("nothing is lost");
    }
    for letter in &letters {
        let successor = successors
            .get(letter.to)
            .map(|alias| format!("  now {alias}"))
            .unwrap_or_default();
        println!(
            "letter  {}  to {}  from {}  {}{successor}",
            letter.id,
            letter.to,
            letter.from.unwrap_or("-"),
            age_words(letter.age)
        );
    }
    for wait in &waits {
        println!(
            "wait    {}  {}  {}  {}  {}  {}",
            wait.rig.unwrap_or("city"),
            wait.id,
            wait.status,
            age_words(wait.age),
            wait.slug.unwrap_or("-"),
            wait.class.name()
        );
    }
    for finding in &read.findings {
        println!("{}", change_line(finding));
    }
    Ok(whole?)
}

/// What strands a change, as a line: by its slug, or by its epic's ID where it
/// has none to be read, since the listing is for the Mayor's eyes on the host.
fn change_line(finding: &Finding) -> String {
    let parts = if finding.parts.is_empty() {
        "-".to_owned()
    } else {
        card::part_names(&finding.parts)
    };
    format!(
        "feature  {}  {}  {parts}  {}",
        finding.slug.as_deref().unwrap_or(&finding.epic),
        finding.class.name(),
        finding.class.remedy()
    )
}

/// The sweep's own quiet limit: what `city.toml` gives the sweep's order, which
/// no caller's environment carries, or what this environment sets, or what the
/// city's `weforge.toml` sets, or the sweep's default. As Gas City applies them, each override of the city's order
/// that sets it replaces the one before; one for a rig's order is another's.
fn limit_of(wake: &Wake<'_>) -> Result<u64, String> {
    let city = std::fs::read_to_string(wake.city.join("city.toml"))
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok())
        .unwrap_or_default();
    let set = city
        .get("orders")
        .and_then(|orders| orders.get("overrides")?.as_array())
        .into_iter()
        .flatten()
        .filter(|order| order.get("name").and_then(toml::Value::as_str) == Some(ORDER))
        .filter(|order| {
            matches!(
                order.get("rig").map(toml::Value::as_str),
                None | Some(Some("" | "*"))
            )
        })
        .filter_map(|order| order.get("env")?.get(QUIET)?.as_str())
        .next_back();
    let mut env = wake.env.clone();
    if let Some(set) = set {
        env.insert(QUIET.into(), set.into());
    }
    let from_file = crate::settings::load_or_report(wake.city).wake.quiet;
    quiet_limit(&env, from_file.as_ref())
}

/// For each letter addressed to a closed session's ID, the alias that session
/// had, where one of `records`, the open sessions, holds the alias now. The closed sessions are
/// read in one call, and one whose record is gone, or a read that fails,
/// leaves its letters without it.
fn successors(
    wake: &Wake<'_>,
    letters: &[Letter<'_>],
    records: &[Value],
    rigs: &Value,
) -> HashMap<String, String> {
    let mut ids: Vec<&str> = letters
        .iter()
        .map(|letter| letter.to)
        .filter(|to| rig_of(to, rigs).is_ok_and(|(store, _)| store.is_none()))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return HashMap::new();
    }
    let closed = wake.json(&[
        "bd",
        "list",
        "--json",
        "-n",
        "0",
        "--include-ephemeral",
        "--type",
        "session",
        "--status",
        "closed",
        "--id",
        &ids.join(","),
    ]);
    let closed = match closed {
        Ok(Value::Array(rows)) => rows,
        Ok(_) => Vec::new(),
        Err(reason) => {
            eprintln!("lost: the closed sessions could not be read: {reason}");
            Vec::new()
        }
    };
    closed
        .iter()
        .filter_map(|row| {
            let alias = text(&row["metadata"], "alias")?;
            records
                .iter()
                .any(|open| text(&open["metadata"], "alias") == Some(alias))
                .then(|| Some((text(row, "id")?.to_owned(), alias.to_owned())))?
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::Stores;
    use super::*;

    const NOW: &str = "2026-11-11T06:00:00Z";
    const LIMIT: u64 = 900;

    fn now() -> Utc {
        Utc::parse(NOW).unwrap()
    }

    fn record(id: &str, metadata: Value) -> Value {
        json!({"id": id, "issue_type": "session", "status": "open", "metadata": metadata})
    }

    fn mail(to: &str, at: &str) -> Value {
        json!({"id": format!("m-{to}"), "assignee": to, "created_at": at,
            "metadata": {"from": "mayor"}, "labels": ["thread:t-1"]})
    }

    /// The recipients of the letters among mail to each of `to`, made at `at`.
    fn lettered(to: &[&str], at: &str, records: &[Value]) -> Vec<String> {
        let mail: Vec<Value> = to.iter().map(|to| mail(to, at)).collect();
        letters(&mail, &mailboxes(records), now(), LIMIT)
            .items
            .iter()
            .map(|letter| letter.to.to_owned())
            .collect()
    }

    #[test]
    fn mail_at_any_address_of_an_open_session_is_no_letter() {
        let records = [record(
            "wf-s1",
            json!({"alias": "rig/hand.new", "session_name": "s-wf-s1",
                "alias_history": "rig/hand.old, rig/hand.older"}),
        )];
        let held = [
            "wf-s1",
            "rig/hand.new",
            "s-wf-s1",
            "rig/hand.old",
            "rig/hand.older",
        ];
        assert!(lettered(&held, "2026-11-01T00:00:00Z", &records).is_empty());
        assert_eq!(
            lettered(
                &["wf-gone", "human", "rig/hand.gone"],
                "2026-11-01T00:00:00Z",
                &records
            ),
            ["wf-gone", "rig/hand.gone"]
        );
    }

    #[test]
    fn a_letter_is_unread_and_older_than_the_limit() {
        assert!(lettered(&["gone"], "2026-11-11T05:45:00Z", &[]).is_empty());
        assert_eq!(lettered(&["gone"], "2026-11-11T05:44:59Z", &[]), ["gone"]);
        let mut read = mail("gone", "2026-11-01T00:00:00Z");
        read["labels"] = json!(["read"]);
        assert!(
            letters(&[read], &Mailboxes::new(), now(), LIMIT)
                .items
                .is_empty()
        );
    }

    #[test]
    fn a_mail_that_cannot_be_judged_hides_no_other() {
        let rows = [
            json!({"id": "m-1", "assignee": "gone"}),
            mail("gone", "2026-11-01T00:00:00Z"),
            json!({"id": "m-2", "created_at": "2026-11-01T00:00:00Z"}),
        ];
        let found = letters(&rows, &Mailboxes::new(), now(), LIMIT);
        // The one addressed to no one is a letter; the one with no time is not
        // judged, and says so.
        assert_eq!(found.items.len(), 2);
        assert!(found.whole().is_err());
    }

    /// Whether a session is told of for a mail to its alias made at `at`.
    fn owing(session: &Value, beads: &[Value], at: &str) -> bool {
        let id = session["id"].as_str().unwrap();
        let alias = session["alias"].as_str().unwrap_or(id);
        let boxes = mailboxes(&[record(id, json!({"alias": session["alias"]}))]);
        let sessions = [session.clone()];
        let mail = [mail(alias, at)];
        !holders(&sessions, beads, &mail, &boxes, now())
            .items
            .is_empty()
    }

    fn session(alias: &str, state: &str, active: &str) -> Value {
        json!({"id": "wf-s1", "alias": alias, "state": state, "last_active": active,
            "closed": false})
    }

    const HAND: &str = "rig/weforge-method.change";
    const IDLE: &str = "2026-11-11T05:57:59Z";
    const LEFT: &str = "2026-11-11T05:45:00Z";

    #[test]
    fn a_holder_is_told_of_between_turns_for_mail_of_fifteen_minutes() {
        assert!(owing(&session(HAND, "active", IDLE), &[], LEFT));
        // Its own activity since does not show that it saw the mail.
        assert!(owing(
            &session(HAND, "awake", IDLE),
            &[],
            "2026-11-11T05:00:00Z"
        ));
        for state in ["asleep", "suspended"] {
            assert!(
                owing(&session(HAND, state, NOW), &[], LEFT),
                "{state} is no turn"
            );
        }
        assert!(!owing(
            &session(HAND, "active", IDLE),
            &[],
            "2026-11-11T05:45:01Z"
        ));
        assert!(!owing(
            &session(HAND, "active", "2026-11-11T05:58:00Z"),
            &[],
            LEFT
        ));
        for state in ["creating", "drained"] {
            assert!(!owing(&session(HAND, state, IDLE), &[], LEFT), "{state}");
        }
    }

    #[test]
    fn a_session_that_holds_no_work_is_no_holder_and_neither_is_a_standing_one() {
        let step = [json!({"id": "wm-1", "status": "open", "assignee": "wf-s1"})];
        let worker = session("rig/implementer-1", "active", IDLE);
        assert!(!owing(&worker, &[], LEFT));
        assert!(owing(&worker, &step, LEFT));
        let letter = [json!({"id": "wm-2", "status": "open", "assignee": "wf-s1",
            "issue_type": "message"})];
        assert!(!owing(&worker, &letter, LEFT));
        for name in ["mayor", "liaison"] {
            assert!(!owing(&session(name, "active", IDLE), &step, LEFT));
        }
    }

    #[test]
    fn a_live_session_whose_activity_cannot_be_read_is_not_judged() {
        let hand = [session(HAND, "active", "not a time")];
        let left = [mail(HAND, LEFT)];
        let boxes = mailboxes(&[record("wf-s1", json!({"alias": HAND}))]);
        let found = holders(&hand, &[], &left, &boxes, now());
        assert!(found.items.is_empty() && found.whole().is_err());
        // Gas City's zero time is no activity yet, and no turn.
        assert!(owing(
            &session(HAND, "active", "0001-01-01T00:00:00Z"),
            &[],
            LEFT
        ));
    }

    /// The class each bead of the city is told in, with the rig empty.
    fn told(city: &[Value]) -> Vec<(String, Class)> {
        let (iced, rows): (Vec<_>, Vec<_>) = city
            .iter()
            .cloned()
            .partition(|bead| bead["status"] == "deferred");
        let beads = Beads {
            all: rows.clone(),
            stores: Stores {
                city: rows,
                rigs: vec![],
            },
            deferred: vec![(None, iced)],
            wisps: vec![],
        };
        waits(&beads, now(), LIMIT, &|_| false)
            .items
            .iter()
            .map(|wait| (wait.id.to_owned(), wait.class))
            .collect()
    }

    /// A task in `status`, last updated an hour ago, with `more` over it.
    fn bead(id: &str, status: &str, more: Value) -> Value {
        let mut bead = json!({"id": id, "status": status, "issue_type": "task",
            "updated_at": "2026-11-11T05:00:00Z"});
        for (key, value) in more.as_object().unwrap() {
            bead[key] = value.clone();
        }
        bead
    }

    fn blocked_on(id: &str) -> Value {
        json!({"dependencies": [{"type": "blocks", "depends_on_id": id}]})
    }

    #[test]
    fn a_wait_that_names_nothing_is_told_by_its_class() {
        for (status, more, class) in [
            ("blocked", json!({}), Class::Blocked),
            // Its blocker is closed, so it is in no listing.
            ("blocked", blocked_on("closed"), Class::Blocked),
            (
                "blocked",
                json!({"metadata": {"weforge.wait.proposal": "two\nlines"}}),
                Class::Blocked,
            ),
            (
                "blocked",
                json!({"labels": ["escalation"],
                    "metadata": {"weforge.escalation.waits": false}}),
                Class::Blocked,
            ),
            ("blocked", json!({"due_at": "soon"}), Class::Blocked),
            // No hand holds it, so no sweep reads its wait.
            (
                "blocked",
                json!({"metadata": {"weforge.wait.on": "owner"}}),
                Class::Blocked,
            ),
            (
                "in_progress",
                json!({"metadata": {"weforge.wait.on": "liaison"}}),
                Class::Unheld,
            ),
            ("deferred", json!({}), Class::Deferred),
            // Nothing calls a deferred bead at its due date.
            (
                "deferred",
                json!({"due_at": "2026-11-12T00:00:00Z"}),
                Class::Deferred,
            ),
            ("in_progress", json!({}), Class::Unheld),
            (
                "in_progress",
                json!({"due_at": "2026-11-12T00:00:00Z"}),
                Class::Unheld,
            ),
        ] {
            let bead = bead("wf-1", status, more);
            assert_eq!(
                told(std::slice::from_ref(&bead)),
                [("wf-1".into(), class)],
                "{bead}"
            );
        }
    }

    #[test]
    fn a_wait_a_reader_watches_is_not_told() {
        for (status, more) in [
            ("open", json!({})),
            ("blocked", blocked_on("wf-open")),
            ("deferred", blocked_on("wf-open")),
            ("in_progress", blocked_on("wf-open")),
            ("blocked", json!({"due_at": "2026-11-12T00:00:00Z"})),
            ("deferred", json!({"defer_until": "2026-11-12T00:00:00Z"})),
            (
                "blocked",
                json!({"metadata": {"weforge.wait.proposal": "p-1"}}),
            ),
            (
                "blocked",
                json!({"assignee": "rig/hand", "metadata": {"weforge.wait.on": "owner"}}),
            ),
            (
                "blocked",
                json!({"assignee": "rig/hand", "metadata": {"weforge.wait.on": "liaison"}}),
            ),
            ("blocked", json!({"metadata": {"gc.root_bead_id": "wm-r"}})),
            ("in_progress", json!({"metadata": {"gc.kind": "workflow"}})),
            ("in_progress", json!({"assignee": "rig/hand"})),
            ("in_progress", json!({"labels": ["phase:build", "slug"]})),
            ("in_progress", json!({"issue_type": "epic"})),
            // Set aside a moment ago: its session has time to name the wait.
            ("blocked", json!({"updated_at": "2026-11-11T05:45:00Z"})),
        ] {
            let bead = bead("wf-1", status, more);
            let open = json!({"id": "wf-open", "status": "open"});
            assert!(told(&[bead.clone(), open]).is_empty(), "{bead}");
        }
        for kind in NOT_WORK {
            let bead = bead("wf-1", "blocked", json!({"issue_type": kind}));
            assert!(told(&[bead]).is_empty(), "{kind}");
        }
    }

    #[test]
    fn a_bead_that_cannot_be_judged_hides_no_other() {
        let beads = Beads {
            all: vec![],
            stores: Stores {
                city: vec![
                    json!({"id": "wf-1", "status": "blocked"}),
                    bead("wf-2", "blocked", json!({})),
                ],
                rigs: vec![],
            },
            deferred: vec![],
            wisps: vec![],
        };
        let found = waits(&beads, now(), LIMIT, &|_| false);
        assert_eq!(found.items.len(), 1);
        assert!(found.whole().is_err());
    }

    #[test]
    fn a_bead_that_a_wisp_blocks_names_its_wait() {
        let waiting = bead("wf-1", "blocked", blocked_on("wf-wisp"));
        let beads = Beads {
            all: vec![waiting.clone()],
            stores: Stores {
                city: vec![waiting],
                rigs: vec![],
            },
            deferred: vec![],
            wisps: vec![json!({"id": "wf-wisp", "status": "open"})],
        };
        assert!(waits(&beads, now(), LIMIT, &|_| false).items.is_empty());
    }

    #[test]
    fn a_bead_that_a_deferred_one_blocks_names_its_wait() {
        let iced = bead("wf-iced", "deferred", json!({}));
        let waiting = bead("wf-1", "blocked", blocked_on("wf-iced"));
        assert_eq!(
            told(&[iced, waiting]),
            [("wf-iced".into(), Class::Deferred)]
        );
    }

    #[test]
    fn an_escalation_is_watched_in_the_city_alone() {
        let proposal = json!({"slug": "s", "position": "p", "proposal": "do it",
            "options": [], "reason": null, "window": "None", "deadline_reason": null,
            "waits": true})
        .to_string();
        let held = bead(
            "wf-1",
            "blocked",
            json!({"labels": ["escalation"],
                "metadata": {"weforge.escalation.proposal": proposal}}),
        );
        assert!(told(std::slice::from_ref(&held)).is_empty());
        let beads = Beads {
            all: vec![held.clone()],
            stores: Stores {
                city: vec![],
                rigs: vec![("rig".into(), vec![held])],
            },
            deferred: vec![],
            wisps: vec![],
        };
        let waits = waits(&beads, now(), LIMIT, &|_| false).items;
        assert_eq!(waits.len(), 1);
        assert_eq!(waits[0].rig, Some("rig"));
    }
}

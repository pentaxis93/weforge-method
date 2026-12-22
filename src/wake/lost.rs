//! What is lost: the mail no session takes.
//!
//! The judgments are functions of the rows the sweep has read. Nothing here
//! nudges, forwards, archives or changes anything: the Mayor acts on what it
//! reads.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::{
    GRACE, Phase, RESTART_AFTER, assigned_to, is_hand_alias, is_unread, last_active, session_phase,
    standing_name, text,
};
use crate::clock::Utc;

/// The person's address, whose mail is read at the person's pace and is never
/// told of.
const PERSON: &str = "human";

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

#[cfg(test)]
mod tests {
    use serde_json::json;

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
}

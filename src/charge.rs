//! A hand's charge's record: the comment on its bead that says what it is
//! charged with and whether it works alone.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::calls::HAND_PREFIX;
use crate::city::{City, text};
use crate::clock::Utc;
use crate::workflow::{bd, rig_of};

/// Who drives a hand's session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Works {
    Alone,
    #[serde(rename = "with a person")]
    WithPerson,
}

/// A charge's record, as far as the sweep reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Charge {
    pub works: Works,
    pub at: Utc,
}

/// What the first line of a record opens with, before the alias.
pub const OPENING: &str = "Charge for ";

/// The record for `alias` among a bead's comments, by the form the fragment
/// `weforge-method-charge-record` states.
///
/// The newest comment whose first line is `Charge for <alias>` governs, by its
/// `created_at`, and a later one in the list where two share a time. A newer
/// record that cannot be read is no record: an older one never takes its
/// place, as the fragment says a hand that cannot read its charge does not
/// guess. A comment with no readable time cannot be placed among the others
/// and is passed by. `at` is the governing comment's time.
pub fn record(comments: &[Value], alias: &str) -> Option<Charge> {
    let first = format!("{OPENING}{alias}");
    comments
        .iter()
        .filter(|comment| {
            comment["text"]
                .as_str()
                .and_then(|text| text.lines().next())
                .is_some_and(|line| line.trim_end() == first)
        })
        .filter_map(|comment| {
            let at = Utc::parse(comment["created_at"].as_str()?).ok()?;
            Some((at, comment["text"].as_str()?))
        })
        .max_by_key(|(at, _)| *at)
        .and_then(|(at, text)| {
            Some(Charge {
                works: works(text)?,
                at,
            })
        })
}

/// The aliases the records among a bead's comments are for, each once, in the
/// order the comments first name them.
pub fn aliases(comments: &[Value]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for comment in comments {
        let alias = comment["text"]
            .as_str()
            .and_then(|text| text.lines().next())
            .and_then(|line| line.trim_end().strip_prefix(OPENING));
        if let Some(alias) = alias.filter(|alias| !alias.is_empty())
            && !found.iter().any(|held| held == alias)
        {
            found.push(alias.to_owned());
        }
    }
    found
}

/// The form's second and third lines.
fn works(text: &str) -> Option<Works> {
    let mut lines = text.lines().skip(1).map(str::trim_end);
    let works = match lines.next()?.strip_prefix("Works: ")? {
        "alone" => Works::Alone,
        "with a person" => Works::WithPerson,
        _ => return None,
    };
    let place = lines.next()?.strip_prefix("Charge: ")?;
    let known = place == "below"
        || place == "with the person"
        || place
            .strip_prefix("at ")
            .is_some_and(|path| !path.trim().is_empty());
    known.then_some(works)
}

/// Whether `alias` is a hand's: `weforge-method.<slug>`, or the same under a
/// rig's prefix, `<rig>/weforge-method.<slug>`, with a `<slug>` that is not
/// the liaison's. What else a bead may be assigned to, a pool worker's session
/// or the Mayor, is no hand.
pub fn is_hand_alias(alias: &str) -> bool {
    let name = match alias.split_once('/') {
        Some((rig, name)) if !rig.is_empty() && !name.contains('/') => name,
        Some(_) => return false,
        None => alias,
    };
    name.strip_prefix(HAND_PREFIX)
        .is_some_and(|slug| !slug.is_empty() && slug != "liaison")
}

/// What was read of a hand's bead's comments: how many there were, and the
/// record each alias they name holds, whoever the bead is assigned to. The
/// record for the assignee is chosen each run, so an assignment that changes
/// never takes another alias's record. The comments are read again only when
/// their count changes.
#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Recorded {
    comments: u64,
    /// Each alias a record is for, with `Works: alone` and the record's time in
    /// seconds, or none where the record cannot be read.
    #[serde(default)]
    records: Vec<(String, Option<(bool, u64)>)>,
}

/// The record `bead` holds for `alias`, read at its count of comments and kept
/// in `charges`: whether it works alone, and when it was written.
pub(crate) fn recorded(
    city: &City<'_>,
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
            city.list(&args, "comments")?
        };
        let read = Recorded {
            comments: count.unwrap_or(comments.len() as u64),
            records: aliases(&comments)
                .into_iter()
                .map(|alias| {
                    let record = record(&comments, &alias)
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

/// Where a hand's session is in its life, by the state Gas City lists.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Phase {
    /// Reserved or being created: not started yet, and so not gone. A state
    /// the wake does not know is read so too, for a hand is never called gone
    /// on a state that may mean it lives.
    Starting,
    /// Running, or dormant with its conversation kept.
    Live,
    /// Stopped: suspended, drained, archived, quarantined or failed.
    Stopped,
}

pub(crate) fn session_phase(state: Option<&str>) -> Phase {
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
pub(crate) fn hand_session<'a>(sessions: &'a [Value], alias: &str) -> Option<&'a Value> {
    let open = || sessions.iter().filter(|s| s["closed"] == false);
    if let Some(exact) = open().find(|s| s["alias"].as_str() == Some(alias)) {
        return Some(exact);
    }
    if alias.contains('/') {
        return None;
    }
    let mut prefixed = open().filter(|s| {
        s["alias"]
            .as_str()
            .and_then(|listed| listed.split_once('/'))
            .is_some_and(|(_, name)| name == alias)
    });
    match (prefixed.next(), prefixed.next()) {
        (Some(only), None) => Some(only),
        _ => None,
    }
}

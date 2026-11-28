//! liaison-agent: the rule of a standing session, written once.
//!
//! A standing session is one the operator's city keeps running beside its work:
//! the Mayor and the liaison. A program reads whether one runs from the rows of
//! a `gc session list --json` it has already read. A read that failed, timed
//! out or answered what the program cannot read gives it no rows, which is the
//! same as no session. Nothing else says whether a liaison runs: no setting,
//! no file.

use serde_json::Value;

use crate::clock::Utc;

/// The names of the standing sessions.
pub const NAMES: [&str; 2] = ["mayor", "liaison"];

/// The row of the running session called `name`: its `alias` is the name, or
/// its `template`'s last dot-separated element is, with `closed` not true and
/// `state` `active` or `awake`. The first such row answers.
pub fn running<'a>(sessions: &'a [Value], name: &str) -> Option<&'a Value> {
    sessions.iter().find(|row| {
        let text = |field: &str| row.get(field).and_then(Value::as_str);
        let named = text("alias") == Some(name)
            || text("template").and_then(|template| template.rsplit('.').next()) == Some(name);
        named && row["closed"] != true && matches!(text("state"), Some("active" | "awake"))
    })
}

/// What a standing session owes a turn for: the unread mail it was not shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owed {
    /// The IDs of every owed mail, in the inbox's order.
    pub ids: Vec<String>,
    /// The age in seconds of each mail of `ids`, in the same order.
    pub ages: Vec<u64>,
    /// The ID of the oldest owed mail.
    pub oldest_id: String,
    /// The oldest owed mail's age in seconds.
    pub age: u64,
}

/// The mail `session` owes a turn for, read from `inbox` (the JSON of `gc mail
/// inbox <name> --json`) at `now`: the unread mail from a sender other than the
/// session whose `created_at` is later than the session's `last_active`. A mail
/// that came before the session's last activity was shown at that turn's
/// prompts, and one the session sent itself, such as a note to its next start,
/// waits for no turn, so neither is a sign of a stuck session. A session with no
/// recorded activity, or Gas City's zero time, owes every unread mail.
///
/// Gas City prints an empty inbox's `messages` as `null`, which is empty here
/// too. An inbox with no `messages` or one that holds something else, a session
/// row whose `last_active` is not a time, and an unread mail with no readable
/// `created_at` are errors: the caller's read of the inbox failed, and no answer
/// is better than a wrong one.
pub fn owed(session: &Value, inbox: &Value, now: Utc) -> Result<Option<Owed>, String> {
    let name = [
        session.get("alias").and_then(Value::as_str),
        session
            .get("template")
            .and_then(Value::as_str)
            .and_then(|template| template.rsplit('.').next()),
    ]
    .into_iter()
    .flatten()
    .find(|name| !name.is_empty());
    let active = match session.get("last_active") {
        None | Some(Value::Null) => Utc(0),
        Some(Value::String(at)) if at == ZERO_TIME => Utc(0),
        Some(Value::String(at)) => {
            Utc::parse(at).map_err(|_| "the session's last_active is not a time".to_owned())?
        }
        Some(_) => return Err("the session's last_active is not a time".into()),
    };
    let messages = match inbox.get("messages") {
        Some(Value::Array(messages)) => messages.as_slice(),
        Some(Value::Null) => &[],
        _ => return Err("the inbox did not return messages".into()),
    };
    let mut owed: Vec<(&str, Utc)> = Vec::new();
    for message in messages {
        let text = |field: &str| message.get(field).and_then(Value::as_str);
        if message["read"] == true || name.is_some() && text("from") == name {
            continue;
        }
        let created = text("created_at")
            .and_then(|at| Utc::parse(at).ok())
            .ok_or("an unread mail has no readable created_at")?;
        if created <= active {
            continue;
        }
        let id = text("id").ok_or("an unread mail has no id")?;
        owed.push((id, created));
    }
    // The first of equal times is the oldest, as the inbox lists them.
    let Some(&(oldest_id, created)) = owed
        .iter()
        .reduce(|oldest, mail| if mail.1 < oldest.1 { mail } else { oldest })
    else {
        return Ok(None);
    };
    let age = |created: Utc| now.since(created).max(0) as u64;
    Ok(Some(Owed {
        ids: owed.iter().map(|(id, _)| (*id).to_owned()).collect(),
        ages: owed.iter().map(|(_, created)| age(*created)).collect(),
        oldest_id: oldest_id.to_owned(),
        age: age(created),
    }))
}

/// Gas City's zero time, which a session that has not run lists as its
/// `last_active`.
const ZERO_TIME: &str = "0001-01-01T00:00:00Z";

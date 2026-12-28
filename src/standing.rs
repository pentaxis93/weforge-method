//! liaison-agent: the rule of a standing session, written once.
//!
//! A standing session is one the operator's city keeps running beside its work:
//! the Mayor and the liaison. A program reads whether one runs from the rows of
//! a `gc session list --json` it has already read. A read that failed, timed
//! out or answered what the program cannot read gives it no rows, which is the
//! same as no session. Nothing else says whether a liaison runs: no setting,
//! no file.
//!
//! A standing session's `last_active` is its pane's, so the keys a nudge types
//! set it whether or not the session takes the turn. Gas City discounts that
//! echo only in the process that typed, and a nudge is typed by a `gc` that
//! exits, so every later read reports the echo. What a standing session owes a
//! turn for is therefore read against its [`Activity`] apart from nudges.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::clock::Utc;

pub(crate) const MAYOR: &str = "mayor";
pub(crate) const LIAISON: &str = "liaison";
/// The names of the standing sessions.
pub const NAMES: [&str; 2] = [MAYOR, LIAISON];

/// The standing session a row is, by its alias or its template's last
/// dot-separated element, whatever its state.
pub(crate) fn name_of(session: &Value) -> Option<&'static str> {
    let text = |field: &str| session.get(field).and_then(Value::as_str);
    NAMES.into_iter().find(|name| {
        text("alias") == Some(name)
            || text("template").and_then(|template| template.rsplit('.').next()) == Some(name)
    })
}

/// The seconds a standing session must have been idle, and a mail unread,
/// before the sweep opens the turn the mail is owed.
pub const GRACE: u64 = 120;

/// The most seconds past a nudge's end that its keys' echo is read at: the
/// pane's redraw after the last of them.
const ECHO: u64 = 5;

/// The seconds an echo must be old before it is discounted: a younger one may
/// be the first output of a turn the nudge has just opened, and a running turn
/// does not leave its pane silent this long.
const QUIET: u64 = 30;

/// The most seconds before gc records a nudge as delivered that it typed it:
/// gc waits to see the session turn busy first.
const CONFIRM: u64 = 60;

/// How many of the sweep's nudges to a session are kept. The latest alone
/// explains a later activity, unless it typed nothing.
const KEPT: usize = 8;

/// What the sweep knows of a standing session's activity apart from nudges,
/// which it keeps in its state.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    /// The last activity the sweep saw that no nudge explains.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    own: Option<String>,
    /// The sweep's latest nudges to the session, each from its start to its
    /// end.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    nudges: Vec<(String, String)>,
}

impl Activity {
    /// Record a nudge about to be made at `from`, which ends by `until`. It is
    /// recorded before it is made, for gc may type and then fail or be stopped.
    pub fn nudging(&mut self, from: Utc, until: Utc) {
        self.nudges.push((from.to_string(), until.to_string()));
        let old = self.nudges.len().saturating_sub(KEPT);
        self.nudges.drain(..old);
    }

    /// The nudge last recorded ended at `at`.
    pub fn nudged(&mut self, at: Utc) {
        if let Some((_, end)) = self.nudges.last_mut() {
            *end = at.to_string();
        }
    }

    /// Keep the activity of `session`'s row where no nudge explains it.
    pub fn see(&mut self, session: &Value) {
        // Zero is what a session that has not run lists, and also what one
        // whose pane Gas City could not read does: it never replaces an
        // activity, and is kept where there is none.
        if let Ok(at) = last_active(session)
            && (at > Utc(0) || self.own.is_none())
            && !self.echo(session, at)
        {
            self.own = Some(at.to_string());
        }
    }

    /// Whether activity at `at` is a nudge's keys: within one of the sweep's
    /// own, or at the latest nudge of any sender's that the row says gc
    /// delivered. A nudge gc typed and did not see delivered is recorded
    /// nowhere where another sender made it, or where gc queued the sweep's and
    /// typed it later, and reads as the session's own.
    fn echo(&self, session: &Value, at: Utc) -> bool {
        let within = |from: u64, to: u64| (from..=to.saturating_add(ECHO)).contains(&at.0);
        let time = |text: &str| Utc::parse(text).ok();
        let delivered = session
            .get("last_nudge_delivered_at")
            .and_then(Value::as_str)
            .and_then(time);
        delivered.is_some_and(|end| within(end.0.saturating_sub(CONFIRM), end.0))
            || self.nudges.iter().any(|(from, to)| {
                time(from)
                    .zip(time(to))
                    .is_some_and(|(from, to)| within(from.0, to.0))
            })
    }

    /// When `session`, whose row says it was last active at `at`, was last
    /// active of itself: `at`, unless that is a nudge's echo more than `QUIET`
    /// old, where it is the last activity seen before it. With none seen, the
    /// echo is all there is to read.
    pub fn since(&self, session: &Value, at: Utc, now: Utc) -> Utc {
        if now.since(at).max(0) as u64 <= QUIET || !self.echo(session, at) {
            return at;
        }
        let own = self.own.as_deref().and_then(|own| Utc::parse(own).ok());
        own.map_or(at, |own| own.min(at))
    }
}

/// A session row's `last_active`; a row with none, or Gas City's zero time, has
/// no recorded activity.
fn last_active(session: &Value) -> Result<Utc, String> {
    match session.get("last_active") {
        None | Some(Value::Null) => Ok(Utc(0)),
        Some(Value::String(at)) if at == ZERO_TIME => Ok(Utc(0)),
        Some(Value::String(at)) => {
            Utc::parse(at).map_err(|_| "the session's last_active is not a time".to_owned())
        }
        Some(_) => Err("the session's last_active is not a time".into()),
    }
}

/// Whether `template` names the Mayor's agent: `mayor`, as a city declares its
/// own, or a name ending `.mayor`, as the agent arrives from a pack.
pub fn is_mayor_template(template: &str) -> bool {
    template == "mayor" || template.ends_with(".mayor")
}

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
/// session whose `created_at` is later than the session's last activity of its
/// own, as `activity` reads it from the row's `last_active`. A mail that came
/// before that was shown at that turn's prompts, and one the session sent
/// itself, such as a note to its next start, waits for no turn, so neither is a
/// sign of a stuck session. A session with no recorded activity, or Gas City's
/// zero time, owes every unread mail.
///
/// Gas City prints an empty inbox's `messages` as `null`, which is empty here
/// too. An inbox with no `messages` or one that holds something else, a session
/// row whose `last_active` is not a time, and an unread mail with no readable
/// `created_at` are errors: the caller's read of the inbox failed, and no answer
/// is better than a wrong one.
pub fn owed(
    session: &Value,
    inbox: &Value,
    activity: &Activity,
    now: Utc,
) -> Result<Option<Owed>, String> {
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
    let active = activity.since(session, last_active(session)?, now);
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

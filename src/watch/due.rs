//! What has a date that came, and what another project wrote.

use std::time::{Duration, Instant};

use serde::Deserialize;

use super::{LIAISON, MAYOR, Miss, Out, Reads, State, believed, need};
use crate::capacity::pipeline::{change_slug, labels, text};
use crate::city::City;
use crate::clock::Utc;
use crate::packet::config::sha256_hex;
use crate::standing;
use crate::workflow::rig_of;

/// A message of the operator's other projects still unread this long after it
/// was first found is told once more.
const STILL_UNREAD: u64 = 6 * 60 * 60;
const MESSAGES_BOUND: Duration = Duration::from_secs(20);

/// Each dated bead of any scope whose date has come: open, blocked or deferred,
/// and a proposal in progress too, whose date is when it lapses. A check in progress
/// is in someone's hands, and stays told as it was.
pub(super) fn a_date_came(
    _: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let (rigs, beads) = (need(&reads.rigs)?, need(&reads.beads)?);
    let mut unreadable = 0;
    for (_, bead) in beads.rows() {
        let Some(due) = text(bead, "due_at") else {
            continue;
        };
        let id = text(bead, "id").unwrap_or_default();
        let (Ok(at), Ok((_, rig))) = (Utc::parse(due), rig_of(id, rigs)) else {
            unreadable += 1;
            continue;
        };
        if reads.now < at {
            continue;
        }
        let proposal = labels(bead).any(|label| label == "escalation");
        let key = format!("date:{id} {due}");
        if bead["status"] == "in_progress" && !proposal {
            out.keep(&key);
            continue;
        }
        let kind = if proposal { "proposal" } else { "dated check" };
        let slug = change_slug(bead)
            .map(|slug| format!("{slug}: "))
            .unwrap_or_default();
        let what = text(bead, "title")
            .map(|title| format!(": {title}"))
            .unwrap_or_default();
        let line = format!("{slug}a {kind} in {rig} came due at {due}{what}.");
        out.tell(key, MAYOR, line).held().bead(id);
    }
    match unreadable {
        0 => Ok(()),
        n => Err(format!("{n} dated bead(s) have a date or an ID that cannot be read").into()),
    }
}

/// Each item of the liaison's whose own date has come, told to the liaison, or
/// to the Mayor where none runs.
pub(super) fn an_items_date_came(
    city: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let sessions = need(&reads.sessions)?;
    let left = city.deadline.saturating_duration_since(Instant::now());
    let Some(items) = crate::item::due(city.city, city.env, reads.now, left)? else {
        return Ok(());
    };
    let to = match standing::running(sessions, LIAISON) {
        Some(_) => LIAISON,
        None => MAYOR,
    };
    for crate::item::Due { id, title, due_at } in items {
        let line = format!("An item of the liaison's came due at {due_at}: {title}.");
        out.tell(format!("item:{id} {due_at}"), to, line)
            .held()
            .bead(&id);
    }
    Ok(())
}

/// One message, as the liaison's program gives it on a line of JSON.
#[derive(Deserialize)]
struct Message {
    id: String,
    mine: bool,
    read: bool,
}

/// Another project wrote: told to the liaison, in words that hold no name,
/// place or word of a message, and no more do the keys or the program's errors.
pub(super) fn another_project_wrote(
    city: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let Some(program) = &need(&reads.settings)?.watch.messages else {
        return Ok(());
    };
    let unread = "the other projects' messages could not be read".to_owned();
    let answer = city
        .call(&program.display().to_string(), &[], None, MESSAGES_BOUND)
        .map_err(|_| unread.clone())?;
    let messages = answer
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(serde_json::from_str)
        .collect::<Result<Vec<Message>, _>>()
        .map_err(|_| unread)?;
    believed(state, "other projects' messages", messages.is_empty())?;
    for message in messages
        .iter()
        .filter(|message| !message.read && !message.mine)
    {
        let key = format!("other:{}", &sha256_hex(message.id.as_bytes())[..16]);
        if reads.now.0.saturating_sub(out.since(&key)) >= STILL_UNREAD {
            let line = "A message from another project is still unread after 6 hours.";
            out.tell(format!("{key}:still"), LIAISON, line.into());
        }
        let line = "Another project wrote, and its message is unread.";
        out.tell(key, LIAISON, line.into());
    }
    Ok(())
}

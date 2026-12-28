//! What has a date that came, and what another project wrote.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::{LIAISON, MAYOR, Miss, Out, Reads, State, need};
use crate::capacity::pipeline::{change_slug, labels, text};
use crate::city::City;
use crate::clock::Utc;
use crate::packet::config::sha256_hex;
use crate::standing;
use crate::workflow::rig_of;

/// The messages of the operator's other projects are looked at this often, and
/// one still unread this long after it was told is told once more.
const LOOK: u64 = 15 * 60;
const STILL_UNREAD: u64 = 6 * 60 * 60;
const MESSAGES_BOUND: Duration = Duration::from_secs(20);

/// Each dated bead of any scope whose date has come: open or blocked, and a
/// proposal in progress too, whose date is when it lapses. A check in progress
/// is in someone's hands, and stays told as it was.
pub(super) fn dates(_: &City<'_>, reads: &Reads, _: &mut State, out: &mut Out) -> Result<(), Miss> {
    let (rigs, beads) = (need(&reads.rigs)?, need(&reads.beads)?);
    let mut unreadable = 0;
    for bead in &beads.all {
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
pub(super) fn items(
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

/// What the watcher keeps of the other projects' messages: a digest of each
/// identity told and when, dropped once the message is read.
#[derive(Default, Serialize, Deserialize)]
pub(super) struct Messages {
    told: BTreeMap<String, Told>,
    looked: u64,
}

#[derive(Serialize, Deserialize)]
struct Told {
    at: u64,
    again: bool,
}

/// One message, as the liaison's program gives it on a line of JSON.
#[derive(Deserialize)]
struct Message {
    id: String,
    mine: bool,
    read: bool,
}

/// Another project wrote: told to the liaison, in words that hold no name,
/// place or word of a message, and no more do the program's errors.
pub(super) fn messages(
    city: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let settings = crate::settings::load_or_report(city.city).watch;
    let Some(program) = settings.messages else {
        return Ok(());
    };
    let now = reads.now.0;
    let kept = &mut state.messages;
    let calls = state.told.keys().filter(|key| key.starts_with("other:"));
    if now.saturating_sub(kept.looked) < LOOK {
        calls.for_each(|key| out.keep(key));
        return Ok(());
    }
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
    kept.looked = now;
    let waiting: BTreeMap<String, bool> = messages
        .iter()
        .filter(|message| !message.read)
        .map(|message| {
            let digest = sha256_hex(message.id.as_bytes())[..16].to_owned();
            (digest, message.mine)
        })
        .collect();
    kept.told.retain(|digest, _| waiting.contains_key(digest));
    let (mut new, mut still) = (0, 0);
    for (digest, mine) in waiting {
        match kept.told.get_mut(&digest) {
            None if !mine => {
                new += 1;
                kept.told.insert(
                    digest,
                    Told {
                        at: now,
                        again: false,
                    },
                );
            }
            Some(told) if !told.again && now - told.at >= STILL_UNREAD => {
                still += 1;
                told.again = true;
            }
            _ => {}
        }
    }
    if !kept.told.is_empty() {
        calls.for_each(|key| out.keep(key));
    }
    // Several at once make one call.
    if new > 0 {
        let line = "Another project wrote, and its message is unread.";
        out.tell(format!("other:new:{now}"), LIAISON, line.into())
            .held();
    }
    if still > 0 {
        let line = "A message from another project is still unread after 6 hours.";
        out.tell(format!("other:still:{now}"), LIAISON, line.into())
            .held();
    }
    Ok(())
}

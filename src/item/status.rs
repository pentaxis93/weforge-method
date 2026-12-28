use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;

use super::bead::{Item, Party, State};
use super::load::{Load, UNREAD};
use super::open::{self, BeadReads, Reader};
use super::{Env, list, store::Store};
use crate::clock::Utc;

const BOUND: Duration = Duration::from_secs(3);
const ITEMS_UNREAD: &str = "items: could not be read";

#[derive(Deserialize)]
struct Prompt {
    session_id: String,
}

/// Read the items and the prompt input independently so a stalled read on
/// either side cannot suppress a field the other side has already read.
pub fn line(city: &Path, env: &Env) -> Option<String> {
    let deadline = Instant::now() + BOUND;
    let receive_until = deadline - Duration::from_millis(10);
    let next = |receiver: &Receiver<String>| {
        receiver.recv_timeout(receive_until.saturating_duration_since(Instant::now()))
    };
    let city = city.to_path_buf();
    let load_store = Store::at(&city);
    let env = env.clone();
    let (items, updates) = mpsc::channel();
    // Leave time for the bounded child to be reaped and the line to print.
    let read_until = deadline - Duration::from_millis(100);
    thread::Builder::new()
        .spawn(move || read_items(&city, &env, read_until, items))
        .ok()?;

    // The first update arrives only once we know the store exists.
    let mut item_line = next(&updates).ok()?;
    let (load, loaded) = mpsc::channel();
    let _ = thread::Builder::new().spawn(move || {
        let line = serde_json::from_reader::<_, Prompt>(io::stdin().lock())
            .ok()
            .filter(|prompt| !prompt.session_id.is_empty() && Instant::now() < receive_until)
            .map_or_else(
                || UNREAD.to_owned(),
                |prompt| Load::line(load_store.root(), Some(&prompt.session_id)),
            );
        if Instant::now() < receive_until {
            let _ = load.send(line);
        }
    });

    while let Ok(update) = next(&updates) {
        item_line = update;
    }
    let load_line = next(&loaded).unwrap_or_else(|_| UNREAD.into());
    Some(format!("{item_line} | {load_line}"))
}

fn read_items(city: &Path, env: &Env, until: Instant, output: Sender<String>) {
    let store = Store::at(city);
    if !store.exists() || output.send(ITEMS_UNREAD.into()).is_err() {
        return;
    }
    let remaining = until.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return;
    }
    let Ok(items) = list::read_bounded(&store, env, remaining) else {
        return;
    };
    let now = Utc::now(env).ok();
    let ids: BTreeSet<_> = items
        .iter()
        .filter(|item| item.due.is_none())
        .flat_map(open::bead_ids)
        .collect();
    if !ids.is_empty() && output.send(render(&items, &BeadReads::new(), now)).is_err() {
        return;
    }
    let (pointed, _) = Reader::direct(city, env, until).beads(ids);
    let _ = output.send(render(&items, &pointed, now));
}

fn render(items: &[Item], pointed: &BeadReads, now: Option<Utc>) -> String {
    let mut queued = 0;
    let mut waiting = 0;
    let mut held = Vec::new();
    let mut due = Vec::new();
    // The items whose deadline could not be read, by why.
    let mut unread = BTreeMap::<&str, Vec<&str>>::new();
    for item in items {
        match item.state {
            State::InHand => held.push(item),
            State::Queued => queued += 1,
            State::Waiting => waiting += 1,
            State::Closed => continue,
        }
        let why = match (open::due(item, pointed), now) {
            (Ok(Some(at)), Some(now)) => {
                if at <= now.plus(list::ONE_DAY) {
                    due.push((at, item));
                }
                continue;
            }
            (Ok(Some(_)), None) => "the time now could not be read",
            (Ok(None), _) => continue,
            (Err(why), _) => why,
        };
        unread.entry(why).or_default().push(&item.id);
    }
    held.sort_by_key(|item| (item.party != Party::Operator, item.id.as_str()));
    due.sort_by_key(|(at, item)| (*at, item.id.as_str()));
    let hand = if held.is_empty() {
        "in hand: none".into()
    } else {
        let titles: Vec<_> = held
            .into_iter()
            .map(|item| {
                let title = title_on_one_line(item);
                let party = match item.party {
                    Party::Operator => "operator",
                    Party::Liaison => "own",
                };
                format!("{title} ({party})")
            })
            .collect();
        format!("in hand {}", titles.join(", "))
    };
    let mut deadlines: Vec<_> = due
        .iter()
        .take(3)
        .map(|(at, item)| format!("{} {at}", title_on_one_line(item)))
        .collect();
    if due.len() > 3 {
        deadlines.push(format!("+{} more", due.len() - 3));
    }
    for (why, ids) in unread {
        deadlines.push(format!("deadlines unread for {} ({why})", ids.join(" ")));
    }
    if deadlines.is_empty() {
        deadlines.push("none".into());
    }
    format!(
        "items: {hand} | queued {queued} | waiting {waiting} | due: {}",
        deadlines.join(", ")
    )
}

fn title_on_one_line(item: &Item) -> String {
    item.title.replace(['\n', '\r'], " ")
}

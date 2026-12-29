//! Reports of applied holds and newly offered models.

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::readings::Snapshot;
use super::table::Table;
use crate::capacity::routes::atomic;
use crate::harness::{self, Catalogue, Failure};
use crate::process::Env;

type Roles = BTreeMap<String, String>;
pub(super) type Held = BTreeMap<String, Roles>;
type Offers = BTreeMap<String, Catalogue>;

#[derive(Default, Deserialize, Serialize)]
struct Notices {
    next_mail: u64,
    holds: Held,
    offered: Offers,
    pending: VecDeque<Notice>,
}

#[derive(Deserialize, Serialize)]
struct Notice {
    id: u64,
    subject: String,
    body: String,
}

impl Notices {
    fn queue(&mut self, subject: String, body: String) {
        self.pending.push_back(Notice {
            id: self.next_mail,
            subject,
            body,
        });
        self.next_mail += 1;
    }
}

fn difference(left: Option<&Roles>, right: Option<&Roles>) -> Vec<String> {
    left.into_iter()
        .flatten()
        .filter(|(role, _)| right.is_none_or(|right| !right.contains_key(*role)))
        .map(|(role, window)| format!("{role} ({window})"))
        .collect()
}

pub(super) fn offers(env: &Env) -> Offers {
    std::thread::scope(|scope| {
        let asked: Vec<_> = harness::ALL
            .iter()
            .map(|harness| (harness, scope.spawn(|| (harness.models)(env))))
            .collect();
        asked
            .into_iter()
            .filter_map(|(harness, answer)| {
                match answer.join().expect("a catalogue reader panicked") {
                    Ok(models) => Some((harness.name.to_owned(), models)),
                    Err(Failure::SignIn | Failure::Unreachable) => None,
                    Err(error) => {
                        eprintln!("{} model list: {error}", harness.title);
                        None
                    }
                }
            })
            .collect()
    })
}

pub(super) fn warn(table: &Table, offered: &Offers) {
    for (account, models) in offered {
        for missing in table
            .models(account)
            .filter(|model| !models.contains(*model))
            .collect::<std::collections::BTreeSet<_>>()
        {
            eprintln!("{account} does not list model {missing:?} named in models.toml");
        }
    }
}

pub(super) fn send(
    dir: &Path,
    held: Held,
    offered: Offers,
    snapshot: &Snapshot,
    mut mail: impl FnMut(&str, &str, &str) -> Result<(), String>,
) -> Result<(), String> {
    let path = dir.join("notices.json");
    let mut notices: Notices = match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|error| format!("{}: {error}", path.display()))?,
        Err(error) if error.kind() == ErrorKind::NotFound => Notices::default(),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let save = |state: &Notices| {
        let bytes = serde_json::to_vec(state).map_err(|error| error.to_string())?;
        atomic(&path, &bytes)
    };
    let room: Vec<_> = snapshot
        .accounts
        .iter()
        .filter(|reading| reading.room.is_some_and(|room| room > 0))
        .map(|reading| {
            if held.contains_key(&reading.account) {
                format!("{} (other models)", reading.account)
            } else {
                reading.account.clone()
            }
        })
        .collect();
    let room = if room.is_empty() {
        "none confirmed".into()
    } else {
        room.join(", ")
    };
    let changed = notices.holds != held
        || offered
            .iter()
            .any(|(account, models)| notices.offered.get(account) != Some(models));
    for harness in harness::ALL {
        let (account, title) = (harness.name, harness.title);
        let before = notices.holds.get(account);
        let after = held.get(account);
        let added = difference(after, before);
        let lifted = difference(before, after);
        let (start, end) = (
            if before.is_none() {
                "began"
            } else {
                "expanded"
            },
            if after.is_none() { "ended" } else { "eased" },
        );
        if !added.is_empty() {
            notices.queue(
                format!("{title} pool hold {start}"),
                format!("Held {}. Accounts with room: {room}.", added.join(", ")),
            );
        }
        if !lifted.is_empty() {
            notices.queue(
                format!("{title} pool hold {end}"),
                format!(
                    "Lifted the subscription hold on {}. Accounts with room: {room}.",
                    lifted.join(", ")
                ),
            );
        }
        if let Some(models) = offered.get(account)
            && let Some(old) = notices.offered.get(account)
        {
            let added: Vec<_> = models.difference(old).map(String::as_str).collect();
            if !added.is_empty() {
                notices.queue(format!("{title} offers new models"), added.join(", "));
            }
        }
    }

    // Save the event and its key before asking the mailbox to write it. The
    // same event remains owed if the mailbox stores it but the reply is lost.
    if changed {
        notices.holds = held;
        notices.offered.extend(offered);
        save(&notices)?;
    }
    while let Some(notice) = notices.pending.front() {
        let key = format!("models-refresh:{}", notice.id);
        mail(&key, &notice.subject, &notice.body)?;
        notices.pending.pop_front();
        save(&notices)?;
    }
    Ok(())
}

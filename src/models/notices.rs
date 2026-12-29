//! Reports of applied holds and newly offered models.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::readings::Snapshot;
use super::table::Table;
use crate::capacity::routes::atomic;
use crate::harness::{self, Catalogue, Failure};
use crate::process::Env;

pub(super) type Held = BTreeMap<String, Vec<String>>;
type Offers = BTreeMap<String, Catalogue>;

#[derive(Default, Deserialize, Serialize)]
struct Sent {
    #[serde(default)]
    next_mail: u64,
    holds: Held,
    offered: Offers,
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
    let mut sent: Sent = match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|error| format!("{}: {error}", path.display()))?,
        Err(error) if error.kind() == ErrorKind::NotFound => Sent::default(),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let save = |state: &Sent| {
        let bytes = serde_json::to_vec(state).map_err(|error| error.to_string())?;
        atomic(&path, &bytes)
    };
    // A send may reach the mailbox before its caller loses the answer.
    let mut tell = |next_mail: &mut u64, subject: &str, body: &str| {
        mail(&format!("models-refresh:{next_mail}"), subject, body)?;
        *next_mail += 1;
        Ok::<(), String>(())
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
    for harness in harness::ALL {
        let (account, title) = (harness.name, harness.title);
        let before = sent.holds.get(account);
        let after = held.get(account);
        if before != after {
            match (before, after) {
                (None, Some(roles)) => tell(
                    &mut sent.next_mail,
                    &format!("{title} pool hold began"),
                    &format!("Held {}. Accounts with room: {room}.", roles.join(", ")),
                )?,
                (Some(roles), None) => tell(
                    &mut sent.next_mail,
                    &format!("{title} pool hold ended"),
                    &format!(
                        "Lifted the subscription hold on {}. Accounts with room: {room}.",
                        roles.join(", ")
                    ),
                )?,
                _ => {}
            }
            if let Some(roles) = after {
                sent.holds.insert(account.into(), roles.clone());
            } else {
                sent.holds.remove(account);
            }
            save(&sent)?;
        }
        if let Some(models) = offered
            .get(account)
            .filter(|models| sent.offered.get(account) != Some(*models))
        {
            if let Some(old) = sent.offered.get(account) {
                let added: Vec<_> = models.difference(old).map(String::as_str).collect();
                if !added.is_empty() {
                    tell(
                        &mut sent.next_mail,
                        &format!("{title} offers new models"),
                        &added.join(", "),
                    )?;
                }
            }
            sent.offered.insert(account.into(), models.clone());
            save(&sent)?;
        }
    }
    Ok(())
}

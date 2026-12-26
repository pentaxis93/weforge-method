//! The turn a standing session is owed. A mail that arrives while its
//! recipient is in a turn is queued by Gas City and may wait long after the turn
//! ends, so a turn is owed for the unread mail from others that came after the
//! session's last activity (`standing::owed`). At 2 minutes owed an idle
//! standing session is nudged once for a mail. At 15 minutes the Mayor is
//! restarted, once for the oldest owed mail, unless it waits on a prompt, the
//! prompts could not be read, or a terminal attached to it is not proven to have
//! been left alone as long, for a restart would end what a person or a prompt
//! holds open. The liaison's conversation belongs to the
//! operator, so the Mayor is told of it instead.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::ledger::nudge;
use super::sweep::{Out, Reads};
use super::{CALL_BOUND, LIAISON, MAYOR, Wake, is_unread, last_active, save, text};
use crate::clock::Utc;
use crate::standing::{self, GRACE};

/// How long a turn is owed before the Mayor is restarted or told of.
pub(super) const RESTART_AFTER: u64 = 15 * 60;

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Turns {
    /// The IDs of the unread mail a nudge covered, by standing session's name.
    #[serde(default)]
    owed: HashMap<String, Vec<String>>,
    /// The IDs of the mail the Mayor was restarted for, so that one mail costs
    /// the Mayor one restart.
    #[serde(default)]
    restarted: Vec<String>,
}

pub(super) fn turns(
    wake: &Wake<'_>,
    reads: &Reads,
    out: &mut Out,
    path: &Path,
) -> Result<(), String> {
    let sessions = reads.sessions()?;
    let mut failed = Vec::new();
    for name in standing::NAMES {
        let Some(session) = standing::running(sessions, name) else {
            continue;
        };
        if let Err(reason) = turn(wake, reads, out, path, name, session) {
            failed.push(format!("the owed turn of {name}: {reason}"));
        }
    }
    match failed.is_empty() {
        true => Ok(()),
        false => Err(failed.join("; ")),
    }
}

fn turn(
    wake: &Wake<'_>,
    reads: &Reads,
    out: &mut Out,
    path: &Path,
    name: &'static str,
    session: &Value,
) -> Result<(), String> {
    let activity = out.state.ledger.activity(name);
    activity.see(session);
    let idle = last_active(session)
        .map(|at| activity.since(session, at, reads.now))
        .is_some_and(|at| reads.now.since(at).max(0) as u64 > GRACE);
    if !idle {
        return Ok(());
    }
    // In the shape of `gc mail inbox <name> --json`, which the same read of the
    // open mail gives.
    let inbox: Vec<Value> = reads
        .mail()?
        .iter()
        .filter(|row| text(row, "assignee") == Some(name) && is_unread(row))
        .map(|row| {
            json!({"id": row["id"], "from": row["metadata"]["from"],
                "created_at": row["created_at"], "read": false})
        })
        .collect();
    let owed = standing::owed(session, &json!({ "messages": inbox }), activity, reads.now)?;
    let ids = owed.as_ref().map_or(&[][..], |owed| &owed.ids[..]);
    // A mail no longer owed is read, gone or seen, and is forgotten.
    let covered = out.state.turns.owed.entry(name.to_owned()).or_default();
    covered.retain(|id| ids.contains(id));
    if name == MAYOR {
        out.state.turns.restarted.retain(|id| ids.contains(id));
    }
    let Some(owed) = owed else {
        return Ok(());
    };
    let stuck = owed.age >= RESTART_AFTER && covered.contains(&owed.oldest_id);
    let fresh: Vec<String> = owed
        .ids
        .iter()
        .zip(&owed.ages)
        .filter(|(id, age)| **age > GRACE && !covered.contains(id))
        .map(|(id, _)| id.clone())
        .collect();
    if !fresh.is_empty() {
        let words = format!(
            "You have {} unread mail. Read it with gc mail inbox.",
            fresh.len()
        );
        nudge(wake, out.state, path, name, &words)?;
        println!("nudged: {name}: {} unread mail", fresh.len());
        let covered = out.state.turns.owed.entry(name.to_owned()).or_default();
        covered.extend(fresh);
        // Saved at once, here and after a restart, so that a run cut short in a
        // later case repeats neither.
        save(path, out.state)?;
    }
    if name == LIAISON && stuck {
        out.tell(
            format!("turn:{}", owed.oldest_id),
            "wake: the liaison has not taken its turn".into(),
            "The liaison still owes a turn after a nudge and 15 minutes of unread mail.".into(),
            "Check its pane and whether it took a first turn after a restart.".into(),
        );
    }
    if name == MAYOR
        && owed.age >= RESTART_AFTER
        && !out.state.turns.restarted.contains(&owed.oldest_id)
        && out
            .waiting
            .as_ref()
            .is_some_and(|waiting| text(session, "id").is_some_and(|id| !waiting.contains(id)))
        // Asked last, so that tmux is read only where a reset would follow.
        && (session["attached"] != true || left_alone(wake, session, reads.now))
    {
        wake.gc(&["session", "reset", MAYOR])?;
        out.state.turns.restarted.push(owed.oldest_id.clone());
        save(path, out.state)?;
        println!("restarted: {MAYOR}: a turn owed {} minutes", owed.age / 60);
    }
    Ok(())
}

/// Whether every terminal attached to `session` is proven to have had no input
/// for longer than [`RESTART_AFTER`]. Whatever falls short of proof says no: a
/// session with no name, a session tmux does not answer for, no client, and an
/// input time that cannot be read or is after `now`.
fn left_alone(wake: &Wake<'_>, session: &Value, now: Utc) -> bool {
    let Some(name) = text(session, "session_name") else {
        return false;
    };
    let socket = socket_of(wake.city);
    // `=` holds tmux to this name, never one that only begins with it.
    let target = format!("={name}");
    let tmux = |args: &[&str]| {
        let args: Vec<OsString> = ["-L", &socket]
            .iter()
            .chain(args)
            .map(OsString::from)
            .collect();
        wake.call("tmux", &args, None, CALL_BOUND)
    };
    if tmux(&["has-session", "-t", &target]).is_err() {
        return false;
    }
    let format = "#{client_activity}";
    let Ok(clients) = tmux(&["list-clients", "-t", &target, "-F", format]) else {
        return false;
    };
    let quiet = |input: &str| {
        input.parse().is_ok_and(|at| {
            now.0
                .checked_sub(at)
                .is_some_and(|quiet| quiet > RESTART_AFTER)
        })
    };
    !clients.is_empty() && clients.lines().all(quiet)
}

/// The tmux socket of the city, as Gas City names it: `[session] socket` in its
/// `city.toml`, else the workspace name. The workspace name is `workspace_name`
/// in the site binding (`.gc/site.toml`), which Gas City reads first, else
/// `[workspace] name` in `city.toml`, else the name of the city's directory
/// (`cmd/gc/providers.go:87`, `internal/config/site_binding.go`).
fn socket_of(city: &Path) -> String {
    let table = |path: PathBuf| {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| text.parse::<toml::Table>().ok())
    };
    let text = |config: &Option<toml::Table>, table: Option<&str>, key: &str| {
        let config = config.as_ref()?;
        let holder = match table {
            Some(table) => config.get(table)?.as_table()?,
            None => config,
        };
        holder
            .get(key)
            .and_then(toml::Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    };
    let city_toml = table(city.join("city.toml"));
    let site = table(city.join(".gc").join("site.toml"));
    text(&city_toml, Some("session"), "socket")
        .or_else(|| text(&site, None, "workspace_name"))
        .or_else(|| text(&city_toml, Some("workspace"), "name"))
        .or_else(|| {
            city.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_socket_is_the_site_bindings_workspace_name_before_the_cities_own() {
        let dir = tempfile::tempdir().unwrap();
        let city = dir.path().join("directory-name");
        fs::create_dir_all(city.join(".gc")).unwrap();

        // Without a config, the directory's name.
        assert_eq!(socket_of(&city), "directory-name");
        // The workspace's name in city.toml beats the directory's.
        fs::write(city.join("city.toml"), "[workspace]\nname = \"in-city\"\n").unwrap();
        assert_eq!(socket_of(&city), "in-city");
        // The site binding beats city.toml's workspace name.
        fs::write(
            city.join(".gc/site.toml"),
            "workspace_name = \"site-bound\"\n",
        )
        .unwrap();
        assert_eq!(socket_of(&city), "site-bound");
        // An explicit [session] socket beats them all.
        fs::write(
            city.join("city.toml"),
            "[session]\nsocket = \"explicit\"\n[workspace]\nname = \"in-city\"\n",
        )
        .unwrap();
        assert_eq!(socket_of(&city), "explicit");
    }
}

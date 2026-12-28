//! The letters, the standing list and the start hook.
//!
//! A run saves its letters before it sends any, and marks each as sent. One
//! that stops between the two sends that letter again.

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::{Env, LIAISON, MAYOR, STATE, State, kept};
use crate::ORDER_MAIL_SENDER;
use crate::city::City;
use crate::clock::Utc;
use crate::state::{self, save};
use crate::wake::age_words;

/// A send and its nudge took 27.8 s on Babbie's store on 2026-11-12.
const SEND_BOUND: Duration = Duration::from_secs(60);
/// Where a silent watcher writes its letters.
const SILENT: &str = "watch-letters.txt";

pub(super) type Lines = BTreeMap<String, Vec<String>>;

fn subject(lines: &[String]) -> String {
    match lines.len() {
        1 => "watch: 1 thing needs you".to_owned(),
        n => format!("watch: {n} things need you"),
    }
}

/// Put `new` into each reader's letter, one for each. The first run that sends
/// puts all that stands into them, for what a silent run told was seen by no
/// one it was meant for. Where the settings cannot be read, `live` is unknown
/// and the watcher stays as it was.
pub(super) fn post(live: Option<bool>, state: &mut State, mut new: Lines) {
    let live = live.unwrap_or(state.live);
    if live && !state.live {
        state.pending.clear();
        new.clear();
        for told in state.told.values() {
            new.entry(told.to.clone())
                .or_default()
                .push(told.line.clone());
        }
    }
    state.live = live;
    for (reader, lines) in new {
        let letter = state.pending.entry(reader).or_default();
        for line in lines {
            if !letter.contains(&line) {
                letter.push(line);
            }
        }
    }
}

/// Send each letter, or write it to the file where the watcher is silent, and
/// mark it sent. One that fails stays for the next run.
pub(super) fn deliver(city: &City<'_>, state: &mut State, path: &Path) -> Result<(), String> {
    let mut failed = Ok(());
    let readers: Vec<String> = state.pending.keys().cloned().collect();
    for reader in readers {
        let lines = &state.pending[&reader];
        let subject = subject(lines);
        let body = format!(
            "{}\n\nRead gc --city {} weforge-method watch.",
            lines.join("\n"),
            city.city.display()
        );
        let sent = match state.live {
            true => city
                .gc_within(
                    &[
                        "mail",
                        "send",
                        &reader,
                        "--notify",
                        "--from",
                        ORDER_MAIL_SENDER,
                        "-s",
                        &subject,
                        "-m",
                        &body,
                    ],
                    SEND_BOUND,
                )
                .map(drop),
            false => write(city, &reader, &subject, &body),
        };
        match sent {
            Ok(()) => {
                println!(
                    "{}: {reader}: {subject}",
                    if state.live { "sent" } else { "written" }
                );
                state.pending.remove(&reader);
                save(path, state)?;
            }
            Err(reason) => failed = Err(format!("cannot send the letter to {reader}: {reason}")),
        }
    }
    failed
}

/// Append the letter to the silent watcher's file.
fn write(city: &City<'_>, reader: &str, subject: &str, body: &str) -> Result<(), String> {
    let path = state::city_dir(city.city).join(SILENT);
    let letter = format!("{}  to {reader}  {subject}\n{body}\n\n", city.now()?);
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut file| file.write_all(letter.as_bytes()))
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// What stands, as the last run left it.
pub(super) fn list(city: &Path, env: &Env, as_json: bool) -> Result<(), String> {
    let state = kept(&state::city_dir(city).join(STATE))?;
    let now = Utc::now(env).map_err(|_| "cannot read the current UTC time")?;
    let list = |key: &str| state.lost[key].as_array().cloned().unwrap_or_default();
    if as_json {
        let told: Vec<Value> = state
            .told
            .values()
            .map(|told| json!({"to": told.to, "line": told.line, "ids": told.ids}))
            .collect();
        let listed = json!({"letters": list("letters"), "waits": list("waits"),
            "told": told, "sessions": state.sessions, "free": state.free});
        println!("{listed}");
        return Ok(());
    }
    for reader in [MAYOR, LIAISON] {
        let lines: Vec<_> = state
            .told
            .values()
            .filter(|told| told.to == reader)
            .collect();
        if !lines.is_empty() {
            println!("to {reader}:");
        }
        for told in lines {
            let ids = match told.ids.is_empty() {
                true => String::new(),
                false => format!("  [{}]", told.ids.join(" ")),
            };
            println!("  {}{ids}", told.line);
        }
    }
    for letter in list("letters") {
        let now = letter["now"].as_str().map(|alias| format!("  now {alias}"));
        println!(
            "letter  {}  to {}  from {}  {}{}",
            letter["id"].as_str().unwrap_or("-"),
            letter["to"].as_str().unwrap_or("-"),
            letter["from"].as_str().unwrap_or("-"),
            age_words(letter["age_seconds"].as_u64().unwrap_or(0)),
            now.unwrap_or_default()
        );
    }
    for wait in list("waits") {
        let field = |name: &str| wait[name].as_str().unwrap_or("-").to_owned();
        println!(
            "wait    {}  {}  {}  {}  {}  {}",
            field("scope"),
            field("id"),
            field("status"),
            age_words(wait["age_seconds"].as_u64().unwrap_or(0)),
            field("slug"),
            field("class")
        );
    }
    for session in &state.sessions {
        let age = session
            .since
            .map(|since| age_words(now.0.saturating_sub(since)));
        println!(
            "session  {}  {}  {}",
            session.alias,
            session.state,
            age.unwrap_or_default()
        );
    }
    println!("free findings and tasks with no wait: {}", state.free);
    for (case, blind) in &state.unjudged {
        println!(
            "not judged since {}: {case}: {}",
            Utc(blind.since),
            blind.why
        );
    }
    Ok(())
}

/// The start hook's output: what is remembered for the session that starts, so
/// that nothing told is lost at a restart or a compaction.
pub(super) fn session(city: &Path, env: &Env) -> Result<(), String> {
    let alias = env.get(std::ffi::OsStr::new("GC_ALIAS"));
    let Some(reader) = [MAYOR, LIAISON]
        .into_iter()
        .find(|reader| alias.is_some_and(|alias| alias == *reader))
    else {
        return Ok(());
    };
    let state = kept(&state::city_dir(city).join(STATE))?;
    let lines: Vec<&str> = state
        .told
        .values()
        .filter(|told| state.live && told.to == reader)
        .map(|told| told.line.as_str())
        .collect();
    if !lines.is_empty() {
        println!(
            "The watcher still remembers for you what follows; gc weforge-method watch lists it with its beads.\n{}",
            lines.join("\n")
        );
    }
    Ok(())
}

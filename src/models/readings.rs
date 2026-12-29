//! A reading of every account: what the look shows, and a line of the record it
//! keeps in the city for eight weeks.

use std::fs;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::clock::Utc;
use crate::harness::{Account, Failure, Harness, Window};

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    pub at: Utc,
    pub accounts: Vec<Reading>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Reading {
    pub account: String,
    /// The least left over the windows that can stop any run on it; absent
    /// where it was not read just now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room: Option<u32>,
    /// When the figures below were read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_at: Option<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<Run>,
    /// Why it was not read just now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure: Option<String>,
    pub windows: Vec<Window>,
}

/// What a run on the account would meet.
#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Run {
    Free,
    Stops,
    Paid,
    Unknown,
}

const HOUR: i64 = 3600;

/// What each harness answered.
pub type Answers<'a> = Vec<(&'a Harness, Result<Account, Failure>)>;

/// The three readers do not wait on one another.
pub fn ask(env: &crate::process::Env) -> Answers<'static> {
    std::thread::scope(|scope| {
        let asked: Vec<_> = crate::harness::ALL
            .iter()
            .map(|harness| (harness, scope.spawn(|| (harness.read)(env))))
            .collect();
        asked
            .into_iter()
            .map(|(harness, answer)| (harness, answer.join().expect("a reader panicked")))
            .collect()
    })
}

/// A window that has renewed since its figure was read has none.
fn expire(window: &mut Window, now: Utc) {
    if window.until.is_some_and(|until| until <= now) {
        window.left = None;
    }
}

/// The reading that `answers` make at `now`, after those on record.
pub fn take(answers: Answers, record: &[Snapshot], now: Utc) -> Snapshot {
    let accounts = answers
        .into_iter()
        .map(|(harness, answer)| match answer {
            Ok(account) => read(harness.name, account, record, now),
            Err(failure) => missed(harness.name, failure, record, now),
        })
        .collect();
    Snapshot { at: now, accounts }
}

fn read(name: &str, account: Account, record: &[Snapshot], now: Utc) -> Reading {
    let room = super::hold::room(name, &account, None, now);
    let mut windows = account.windows;
    windows.iter_mut().for_each(|window| expire(window, now));
    if let Some(then) = three_hours_ago(name, record, now) {
        for window in &mut windows {
            // The same window, where the earlier one had not renewed by now.
            let earlier = then.windows.iter().find(|earlier| {
                earlier.name == window.name && earlier.until.is_none_or(|until| until > now)
            });
            window.change = window
                .left
                .zip(earlier.and_then(|earlier| earlier.left))
                .map(|(now, then)| i64::from(now) - i64::from(then));
        }
    }
    let left = if account.ended {
        Some(0)
    } else {
        windows
            .iter()
            .filter(|window| !window.one_model)
            .filter_map(|window| window.left)
            .min()
    };
    let run = left.map(|left| match account.paid {
        _ if left > 0 => Run::Free,
        Some(true) => Run::Paid,
        Some(false) => Run::Stops,
        None => Run::Unknown,
    });
    Reading {
        account: name.to_owned(),
        room,
        read_at: Some(now),
        run,
        failure: None,
        windows,
    }
}

/// The last figures on record stand in, with their age. The newest line holds
/// them, since each line carries them on.
fn missed(name: &str, failure: Failure, record: &[Snapshot], now: Utc) -> Reading {
    let last = record.last().and_then(|line| of(line, name));
    let mut windows = last.map_or_else(Vec::new, |last| last.windows.clone());
    for window in &mut windows {
        window.change = None;
        expire(window, now);
    }
    Reading {
        account: name.to_owned(),
        room: None,
        read_at: last.and_then(|last| last.read_at),
        run: None,
        failure: Some(failure.to_string()),
        windows,
    }
}

fn of<'a>(line: &'a Snapshot, name: &str) -> Option<&'a Reading> {
    line.accounts.iter().find(|reading| reading.account == name)
}

/// The account's reading nearest to three hours before `now`, within an hour
/// of it.
fn three_hours_ago<'a>(name: &str, record: &'a [Snapshot], now: Utc) -> Option<&'a Reading> {
    record
        .iter()
        .filter(|line| (2 * HOUR..=4 * HOUR).contains(&now.since(line.at)))
        .filter_map(|line| {
            let reading = of(line, name).filter(|reading| reading.failure.is_none())?;
            Some(((now.since(line.at) - 3 * HOUR).abs(), reading))
        })
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, reading)| reading)
}

const FILE: &str = ".gc/weforge-models/readings.jsonl";
const KEPT: i64 = 56 * 24 * HOUR;

/// Make the reading that `answers` make at `now`, and add it to the city's
/// record. A record that cannot be read is left as it is.
pub fn record(city: &Path, answers: Answers, now: Utc) -> (Snapshot, io::Result<()>) {
    let file = city.join(FILE);
    // Look and refresh both add to this record.
    let locked = file.parent().expect("the record lies in a directory");
    let lock = fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(locked)
        .and_then(|()| fs::File::open(locked))
        .and_then(|dir| dir.lock().map(|()| dir));
    let _locked = match lock {
        Ok(lock) => lock,
        Err(error) => return (take(answers, &[], now), Err(error)),
    };
    match load(&file) {
        Ok(record) => {
            let snapshot = take(answers, &record, now);
            let kept = keep(&file, &record, &snapshot);
            (snapshot, kept)
        }
        Err(error) => (take(answers, &[], now), Err(error)),
    }
}

/// The readings on record, oldest first; a line that cannot be read is left out.
fn load(path: &Path) -> io::Result<Vec<Snapshot>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    Ok(text
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect())
}

/// Write the eight weeks up to `snapshot` in the record's place.
fn keep(path: &Path, record: &[Snapshot], snapshot: &Snapshot) -> io::Result<()> {
    let kept = record
        .iter()
        .filter(|old| snapshot.at.since(old.at) <= KEPT)
        .chain([snapshot])
        .map(|line| serde_json::to_string(line).map(|line| line + "\n"))
        .collect::<Result<String, _>>()?;
    let new = path.with_extension(std::process::id().to_string());
    fs::write(&new, kept)?;
    fs::rename(new, path)
}

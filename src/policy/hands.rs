//! The record of a hand's kind: `hands.json` in the table's directory, a map
//! from the hand's alias to the kind and provider it was started on.
//!
//! The hand command writes an entry before it starts the session, the
//! launcher reads it at each start, and `close hand` removes it. The model and
//! effort are not recorded: the launcher resolves the kind each time, so a
//! table changed by one line takes effect at the next start of that kind.
//! Writes take the record's own lock and land by rename.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::capacity::routes::{atomic, lock_named};

/// What the record holds for one hand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub kind: String,
    pub provider: String,
    /// `up` or `down`, where the Mayor moved the hand's tier at its start.
    #[serde(rename = "move")]
    pub moved: Option<String>,
    /// When the entry was written, `YYYY-MM-DDTHH:MM:SSZ`.
    pub at: String,
}

/// The record's file in the table's directory.
pub fn path(dir: &Path) -> PathBuf {
    dir.join("hands.json")
}

/// Every entry of the record; none where the file is absent.
pub fn read(dir: &Path) -> Result<BTreeMap<String, Entry>, String> {
    let file = path(dir);
    match fs::read_to_string(&file) {
        Ok(text) => serde_json::from_str(&text)
            .map_err(|error| format!("cannot parse {}: {error}", file.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(format!("cannot read {}: {error}", file.display())),
    }
}

/// The alias's entry, if the record holds one.
pub fn get(dir: &Path, alias: &str) -> Result<Option<Entry>, String> {
    Ok(read(dir)?.remove(alias))
}

/// Set the alias's entry, replacing any.
pub fn write(dir: &Path, alias: &str, entry: Entry) -> Result<(), String> {
    let _lock = lock_named(dir, "hands")?;
    let mut record = read(dir)?;
    record.insert(alias.to_owned(), entry);
    save(dir, &record)
}

/// Remove the alias's entry. Returns whether the record held one.
pub fn remove(dir: &Path, alias: &str) -> Result<bool, String> {
    if !path(dir).exists() {
        return Ok(false);
    }
    let _lock = lock_named(dir, "hands")?;
    let mut record = read(dir)?;
    if record.remove(alias).is_none() {
        return Ok(false);
    }
    save(dir, &record)?;
    Ok(true)
}

fn save(dir: &Path, record: &BTreeMap<String, Entry>) -> Result<(), String> {
    let mut bytes = serde_json::to_vec_pretty(record).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    atomic(&path(dir), &bytes)
}

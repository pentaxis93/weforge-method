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
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::capacity::routes::{atomic, lock_named};
use crate::charge::Works;

/// What the record holds for one hand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub kind: String,
    pub provider: String,
    /// Gas City's ID, bound on the first launch after the command writes the record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// What the governing charge said when the provider was chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub works: Option<Works>,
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

/// Serialize creating and closing the same alias.
pub fn session_lock(dir: &Path, alias: &str) -> Result<fs::File, String> {
    let path = Path::new(alias);
    if path.as_os_str().is_empty()
        || path
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(format!("invalid hand alias {alias:?}"));
    }
    lock_named(&dir.join("hand-sessions").join(path), "session")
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

/// Read a launch record and bind it to its session. A bare session creation
/// cannot reuse the record of an earlier hand that used the same alias.
pub fn for_launch(
    dir: &Path,
    alias: &str,
    provider: &str,
    session: Option<&str>,
) -> Result<Option<Entry>, String> {
    let _lock = lock_named(dir, "hands")?;
    let mut records = read(dir)?;
    let Some(entry) = records.get_mut(alias) else {
        return Ok(None);
    };
    if entry
        .session
        .as_deref()
        .is_some_and(|id| Some(id) != session)
    {
        return if provider == "claude" {
            Ok(None)
        } else {
            Err(format!(
                "the record for '{alias}' belongs to an earlier session; start it with gc weforge-method hand"
            ))
        };
    }
    if entry.provider != provider {
        return Err(format!(
            "hand '{alias}' was recorded on {}, but its template launched {provider}",
            entry.provider
        ));
    }
    let bind = entry.session.is_none() && session.is_some();
    if bind {
        entry.session = session.map(str::to_owned);
    }
    let entry = entry.clone();
    if bind {
        save(dir, &records)?;
    }
    Ok(Some(entry))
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

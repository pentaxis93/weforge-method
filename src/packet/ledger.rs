//! The packet ledger: `packets.jsonl` in the state directory, one line per cut,
//! and the ids its cuts take. A packet's id is allocated, and its files are
//! written, in one locked section, so two cuts at once never share an id and
//! neither overwrites the other.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::PacketError;
use crate::capacity::readings::{append_lines, load_lines, locked};

/// The ledger's file in the state directory.
pub const LEDGER: &str = "packets.jsonl";

/// The id a cut on `date` (`YYYYMMDD`) takes, given the ledger's lines: one more
/// than the number of lines whose packet starts with the same prefix, in two
/// digits or more.
pub fn next_id(lines: &[Value], date: &str, name: &str) -> String {
    let prefix = format!("pkt-{date}-{name}-");
    let taken = lines
        .iter()
        .filter(|line| {
            line["packet"].as_str().is_some_and(|packet| {
                packet.strip_prefix(&prefix).is_some_and(|rest| {
                    !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())
                })
            })
        })
        .count();
    format!("{prefix}{:02}", taken + 1)
}

/// What a name may hold to be part of an id: letters, digits, `.` and `-`.
pub fn id_name(name: &str) -> String {
    name.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '.' || character == '-' {
                character
            } else {
                '-'
            }
        })
        .collect()
}

/// A failed read or write of one of the program's own files.
pub fn io_failure(what: &str, error: &io::Error) -> PacketError {
    PacketError::Failed(format!(
        "{what} ({})",
        error.kind().to_string().to_lowercase()
    ))
}

/// Write `bytes` to `path` whole: to a `.tmp` file beside it, then renamed.
pub fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), PacketError> {
    let mut staged = path.as_os_str().to_owned();
    staged.push(".tmp");
    let written = fs::write(&staged, bytes).and_then(|()| fs::rename(&staged, path));
    if written.is_err() {
        let _ = fs::remove_file(&staged);
    }
    written.map_err(|error| io_failure("a packet file cannot be written", &error))
}

/// Whether `id` can name a packet: letters, digits, `.`, `_` and `-`, not
/// starting with `.`. Nothing else reaches a path under the state directory.
pub fn is_packet_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

/// The manifest of packet `packet` in the state directory `dir`. A packet
/// with no manifest is an argument that names nothing: a usage error.
pub fn read_manifest(dir: &Path, packet: &str) -> Result<Value, PacketError> {
    if !is_packet_id(packet) {
        return Err(PacketError::Usage(format!("{packet:?} is not a packet id")));
    }
    let path = dir.join("manifests").join(format!("{packet}.json"));
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(PacketError::Usage(format!(
                "no packet {packet} has a manifest"
            )));
        }
        Err(error) => return Err(io_failure("a manifest cannot be read", &error)),
    };
    serde_json::from_slice(&bytes)
        .map_err(|_| PacketError::Failed(format!("the manifest of {packet} is not valid JSON")))
}

/// The lines of the packet ledger in `dir`, in order; none when it is absent.
pub fn packet_lines(dir: &Path) -> Result<Vec<Value>, PacketError> {
    load_lines(&dir.join(LEDGER)).map_err(|error| io_failure("the ledger cannot be read", &error))
}

/// Allocate the id of a cut on `date` under the ledger's lock in `dir`, run
/// `write` with it (it writes the packet's files and gives the ledger's line),
/// and append the line. Nothing is appended when `write` fails.
pub fn record<T>(
    dir: &Path,
    date: &str,
    name: &str,
    write: impl FnOnce(&str) -> Result<(T, Value), PacketError>,
) -> Result<T, PacketError> {
    locked(dir, LEDGER, |path| {
        let lines: Vec<Value> = load_lines(path)?;
        let id = next_id(&lines, date, name);
        match write(&id) {
            Ok((made, line)) => append_lines(path, &[line]).map(|()| Ok(made)),
            Err(error) => Ok(Err(error)),
        }
    })
    .map_err(|error| io_failure("the ledger cannot be written", &error))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ids_count_the_lines_with_the_same_prefix() {
        let lines = vec![
            json!({"packet": "pkt-20261218-demo-01"}),
            json!({"packet": "pkt-20261218-other-01"}),
            json!({"packet": "pkt-20261217-demo-01"}),
            json!({"packet": "pkt-20261218-demo-02"}),
            json!({"note": "no packet"}),
        ];
        assert_eq!(next_id(&lines, "20261218", "demo"), "pkt-20261218-demo-03");
        assert_eq!(next_id(&lines, "20261218", "new"), "pkt-20261218-new-01");
        assert_eq!(next_id(&[], "20261218", "demo"), "pkt-20261218-demo-01");
    }

    #[test]
    fn a_name_that_extends_another_keeps_its_own_count() {
        let lines = vec![
            json!({"packet": "pkt-20261218-foo-bar-01"}),
            json!({"packet": "pkt-20261218-foo-bar-02"}),
            json!({"packet": "pkt-20261218-foo-01"}),
        ];
        assert_eq!(next_id(&lines, "20261218", "foo"), "pkt-20261218-foo-02");
        assert_eq!(
            next_id(&lines, "20261218", "foo-bar"),
            "pkt-20261218-foo-bar-03"
        );
    }

    #[test]
    fn a_failed_write_leaves_no_staged_file() {
        let dir = tempfile::tempdir().unwrap();
        // The rename fails: the target is a directory.
        let target = dir.path().join("packet.md");
        fs::create_dir(&target).unwrap();
        assert!(write_whole(&target, b"text").is_err());
        assert!(!dir.path().join("packet.md.tmp").exists());
    }

    #[test]
    fn a_hundredth_cut_takes_three_digits() {
        let lines: Vec<Value> = (1..=99)
            .map(|n| json!({"packet": format!("pkt-20261218-demo-{n:02}")}))
            .collect();
        assert_eq!(next_id(&lines, "20261218", "demo"), "pkt-20261218-demo-100");
    }

    #[test]
    fn a_name_keeps_to_what_an_id_may_hold() {
        assert_eq!(id_name("wheel-architecture"), "wheel-architecture");
        assert_eq!(id_name("a b/c"), "a-b-c");
    }

    #[test]
    fn a_failed_write_appends_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let failed: Result<(), PacketError> = record(dir.path(), "20261218", "demo", |_| {
            Err(PacketError::Refused("no".into()))
        });
        assert_eq!(failed.unwrap_err().exit_code(), 3);
        assert!(
            fs::read_to_string(dir.path().join(LEDGER))
                .unwrap_or_default()
                .is_empty()
        );
        let id = record(dir.path(), "20261218", "demo", |id| {
            Ok((id.to_string(), json!({"packet": id})))
        })
        .unwrap();
        assert_eq!(id, "pkt-20261218-demo-01");
    }
}

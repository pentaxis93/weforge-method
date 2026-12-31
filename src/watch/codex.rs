//! What Codex says of its sessions. A session's process holds its record open,
//! a file with a line for each thing that happened, and two kinds of line say
//! that a turn began and that it ended.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

use serde_json::Value;

use super::harness::Status;
use crate::city::text;
use crate::clock::Utc;

/// A session that a live process runs in a terminal of the city.
pub(super) struct Session {
    /// Its terminal's session name.
    pub(super) name: String,
    /// In a turn or idle, and since when, in seconds; none where its record is
    /// in a form that is not known.
    pub(super) status: Option<(Status, u64)>,
}

/// Every such session that `proc` shows. A process that ends meanwhile, or
/// that is another account's, is none.
pub(super) fn sessions(proc: &Path) -> Vec<Session> {
    let processes = fs::read_dir(proc).into_iter().flatten().flatten();
    processes
        .filter_map(|process| session(&process.path()))
        .collect()
}

fn session(process: &Path) -> Option<Session> {
    let program = fs::read_to_string(process.join("comm")).ok()?;
    if !program.contains("codex") {
        return None;
    }
    let env = fs::read(process.join("environ")).ok()?;
    let name = env
        .split(|byte| *byte == 0)
        .find_map(|set| set.strip_prefix(b"GC_SESSION_NAME="))?;
    let files = fs::read_dir(process.join("fd")).ok()?.flatten();
    let status = files
        .filter_map(|file| fs::read_link(file.path()).ok())
        .filter(|file| {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            name.starts_with("rollout-") && name.ends_with(".jsonl")
        })
        .find_map(|record| status(File::open(record).ok()?))?;
    Some(Session {
        name: String::from_utf8_lossy(name).into_owned(),
        status,
    })
}

/// The words of a turn's begin and of its end.
const TURNS: [(&str, Status); 3] = [
    ("task_started", Status::Busy),
    ("task_complete", Status::Idle),
    ("turn_aborted", Status::Idle),
];

/// What `record` says last of a turn; none where it is no terminal session's,
/// but a subagent's or that of a run with a prompt and no terminal.
fn status(record: File) -> Option<Option<(Status, u64)>> {
    let mut record = BufReader::new(record);
    let mut first = Vec::new();
    record.read_until(b'\n', &mut first).ok()?;
    let first: Value = serde_json::from_slice(&first).unwrap_or_default();
    match &first["payload"]["source"] {
        Value::Null => return Some(None),
        source if source != "cli" => return None,
        _ => {}
    }
    let mut lines = Vec::new();
    record.read_to_end(&mut lines).ok()?;
    Some(lines.rsplit(|byte| *byte == b'\n').find_map(|line| {
        // Only a line that names a turn's event is parsed: a record can be 40 MB
        // long.
        let line = str::from_utf8(line).ok()?;
        if !TURNS.iter().any(|(word, _)| line.contains(word)) {
            return None;
        }
        let line: Value = serde_json::from_str(line).ok()?;
        let word = text(&line["payload"], "type").filter(|_| line["type"] == "event_msg")?;
        let (_, status) = TURNS.iter().find(|(turn, _)| *turn == word)?;
        Some((*status, Utc::parse(text(&line, "timestamp")?).ok()?.0))
    }))
}

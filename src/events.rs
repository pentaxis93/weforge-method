//! The event log's tail: the one reader of it.
//!
//! A caller names the kinds of event it wants: the benchmark's watch takes
//! `hook.timed_out`, the watchdog an order's outcomes and the controller's
//! starts. The caller keeps the cursor a read returns, the last sequence read
//! and the offset reached, and the next read goes on from that offset while
//! `events.jsonl` is the file it read. A rotation renames the log to
//! `events.jsonl.rotating-<ts>-seq-<a>-<b>` and only then compresses it to
//! `events.jsonl.archive-<ts>-seq-<a>-<b>.gz`, so after a rotation the reader
//! reads, in order, whichever of the two holds the next sequence, then the new
//! log. A cursor older than everything kept is a gap, which the caller tells;
//! the reader then starts again at the log's head.

use std::fs;
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The log's name in a city's `.gc`.
pub const LOG: &str = "events.jsonl";
/// A file can be compressed and removed between listing the directory and
/// reading it; the directory is listed again, this many times.
const RELISTS: usize = 3;

/// Where a read stopped: the last sequence it read, and the offset after it in
/// the log whose inode is named.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Cursor {
    seq: u64,
    offset: u64,
    inode: u64,
}

/// One event of a kind the caller asked for, with the fields Gas City gives
/// every event; one it left out is empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub seq: u64,
    /// The event's `type`.
    pub kind: String,
    /// When it was recorded, as Gas City wrote it.
    pub ts: String,
    pub subject: String,
    pub message: String,
    /// What the event carries of its subject, where it carries anything.
    pub payload: Value,
}

/// What a read found.
#[derive(Debug)]
pub struct Tail {
    /// Where the next read starts.
    pub cursor: Cursor,
    /// The events of the kinds asked for that came after the cursor, in
    /// sequence order.
    pub events: Vec<Event>,
    /// On a first read, which has no cursor, the events of the kinds asked for
    /// that the log already held: they are not new, but a caller may need what
    /// came before its start. Empty on every other read.
    pub earlier: Vec<Event>,
    /// The cursor was older than every file kept: events were lost between it
    /// and what remains, and the read started again at the log's head.
    pub gap: bool,
    /// When the newest event this read went over was recorded, of any kind,
    /// as Gas City wrote it; none where it went over none.
    pub at: Option<String>,
}

/// A rotated file and the sequence window its name gives.
struct Rotated {
    path: PathBuf,
    first: u64,
    last: u64,
    compressed: bool,
}

/// Read the log in `dir` (a city's `.gc`) from `cursor`, keeping the events
/// whose type is one of `kinds`. With no cursor the read starts at the log's
/// end and returns no new event, as the wake's first run starts at the event
/// head; what the log held is in [`Tail::earlier`].
pub fn read(dir: &Path, cursor: Option<&Cursor>, kinds: &[&str]) -> Result<Tail, String> {
    let log = dir.join(LOG);
    let Some(cursor) = cursor else {
        let mut lines = Lines::new(kinds);
        let (inode, offset) = scan_from(&log, 0, &mut lines)?;
        return Ok(Tail {
            cursor: Cursor {
                seq: lines.last().unwrap_or(0),
                offset,
                inode,
            },
            events: Vec::new(),
            at: lines.at.take(),
            earlier: lines.from(0),
            gap: false,
        });
    };
    let meta = fs::metadata(&log).map_err(|error| format!("{}: {error}", log.display()))?;
    let mut events = Vec::new();
    let mut at = None;
    let mut gap = false;
    let mut next = cursor.seq + 1;
    let start = if meta.ino() == cursor.inode && meta.len() >= cursor.offset {
        cursor.offset
    } else {
        // The log is not the one the cursor read: the files it rotated to hold
        // what came after it, in order.
        let head = first_seq(&log)?;
        loop {
            if head.is_some_and(|head| head <= next) {
                break;
            }
            match covering(dir, next)? {
                Some(file) => {
                    let mut lines = Lines::new(kinds);
                    read_rotated(dir, &file, &mut lines)?;
                    let after = lines
                        .last()
                        .map_or(file.last + 1, |last| last.max(file.last) + 1);
                    at = lines.at.take().or(at);
                    events.extend(lines.from(next));
                    next = after;
                }
                None => {
                    // Nothing holds the next sequence. That is a gap where a
                    // later one exists, and only a quiet log where none does.
                    gap = head.is_some_and(|head| head > next) || later(dir, next)?;
                    break;
                }
            }
        }
        0
    };
    let mut lines = Lines::new(kinds);
    let (inode, offset) = scan_from(&log, start, &mut lines)?;
    // A gap starts again at the log's head, whatever the cursor was.
    let from = if gap { 0 } else { next };
    let seq = lines
        .last()
        .filter(|last| *last >= from)
        .unwrap_or(from.saturating_sub(1));
    at = lines.at.take().or(at);
    events.extend(lines.from(from));
    events.sort_by_key(|event| event.seq);
    Ok(Tail {
        cursor: Cursor { seq, offset, inode },
        events,
        earlier: Vec::new(),
        gap,
        at,
    })
}

/// The events of a file read: each one's sequence, and the event itself when
/// it is of a kind asked for.
struct Lines<'a> {
    kinds: &'a [&'a str],
    read: Vec<(u64, Option<Event>)>,
    /// The time of the last line pushed.
    at: Option<String>,
}

impl<'a> Lines<'a> {
    fn new(kinds: &'a [&'a str]) -> Lines<'a> {
        Lines {
            kinds,
            read: Vec::new(),
            at: None,
        }
    }

    /// Add one whole line. A whole line that is not JSON, or has no `seq`, is an
    /// error and never skipped: a Gas City bump can change the log's form without
    /// notice, and a reader that skipped every line would find no event and say
    /// nothing. The caller tells an error as a failure. A line still being
    /// written never reaches here.
    fn push(&mut self, line: &[u8]) -> Result<(), String> {
        if line.is_empty() {
            return Ok(());
        }
        let event = serde_json::from_slice::<Value>(line)
            .map_err(|error| format!("an event line is not JSON: {error}"))?;
        let seq = event["seq"]
            .as_u64()
            .ok_or_else(|| "an event line has no numeric seq".to_string())?;
        let kind = event["type"].as_str().unwrap_or("");
        let text = |field: &str| event[field].as_str().unwrap_or("").to_string();
        let kept = self.kinds.contains(&kind).then(|| Event {
            seq,
            kind: kind.to_string(),
            ts: text("ts"),
            subject: text("subject"),
            message: text("message"),
            payload: event["payload"].clone(),
        });
        if let Some(ts) = event["ts"].as_str() {
            self.at = Some(ts.to_owned());
        }
        self.read.push((seq, kept));
        Ok(())
    }

    fn last(&self) -> Option<u64> {
        self.read.iter().map(|(seq, _)| *seq).max()
    }

    /// The events kept at or after `from`.
    fn from(self, from: u64) -> Vec<Event> {
        self.read
            .into_iter()
            .filter(|(seq, _)| *seq >= from)
            .filter_map(|(_, event)| event)
            .collect()
    }
}

/// Read the whole lines of `path` from `offset`, and return the file's inode and
/// the offset after the last whole line. A line still being written is left for
/// the next read.
fn scan_from(path: &Path, offset: u64, lines: &mut Lines) -> Result<(u64, u64), String> {
    let describe = |error: std::io::Error| format!("{}: {error}", path.display());
    let mut file = fs::File::open(path).map_err(describe)?;
    let inode = file.metadata().map_err(describe)?.ino();
    file.seek(SeekFrom::Start(offset)).map_err(describe)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(describe)?;
    let whole = bytes
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |at| at + 1);
    for line in bytes[..whole].split(|byte| *byte == b'\n') {
        lines
            .push(line)
            .map_err(|error| format!("{}: {error}", path.display()))?;
    }
    Ok((inode, offset + whole as u64))
}

/// The sequence of the log's first event, if it holds one.
fn first_seq(log: &Path) -> Result<Option<u64>, String> {
    let mut lines = Lines::new(&[]);
    scan_from(log, 0, &mut lines)?;
    Ok(lines.read.iter().map(|(seq, _)| *seq).min())
}

fn rotated(dir: &Path) -> Result<Vec<Rotated>, String> {
    let archive = Regex::new(r"^events\.jsonl\.archive-[0-9TZ]+-seq-(\d+)-(\d+)\.gz$")
        .expect("the archive pattern");
    let rotating = Regex::new(r"^events\.jsonl\.rotating-[0-9TZ]+-seq-(\d+)-(\d+)$")
        .expect("the rotating pattern");
    let mut found = Vec::new();
    let entries = fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        for (pattern, compressed) in [(&archive, true), (&rotating, false)] {
            if let Some(found_in) = pattern.captures(&name) {
                let window = |at: usize| found_in[at].parse::<u64>().ok();
                if let (Some(first), Some(last)) = (window(1), window(2))
                    && first <= last
                {
                    found.push(Rotated {
                        path: entry.path(),
                        first,
                        last,
                        compressed,
                    });
                }
            }
        }
    }
    Ok(found)
}

/// The rotated file whose window holds `next`. The archive is not preferred to
/// the `.rotating-` file or the reverse: the same events are in both.
fn covering(dir: &Path, next: u64) -> Result<Option<Rotated>, String> {
    Ok(rotated(dir)?
        .into_iter()
        .find(|file| file.first <= next && next <= file.last))
}

/// Whether a rotated file holds sequences after `next`.
fn later(dir: &Path, next: u64) -> Result<bool, String> {
    Ok(rotated(dir)?.iter().any(|file| file.first > next))
}

/// Read one rotated file whole. A `.rotating-` file can be compressed and
/// removed while it is read; the archive of the same window then holds it.
fn read_rotated(dir: &Path, file: &Rotated, lines: &mut Lines) -> Result<(), String> {
    let mut path = file.path.clone();
    let mut compressed = file.compressed;
    for _ in 0..RELISTS {
        let mut read = Lines::new(lines.kinds);
        match read_whole(&path, compressed, &mut read) {
            Ok(()) => {
                lines.read.extend(read.read);
                lines.at = read.at.or(lines.at.take());
                return Ok(());
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let Some(again) = rotated(dir)?
                    .into_iter()
                    .find(|other| other.first == file.first && other.last == file.last)
                else {
                    return Err(format!("{} is gone and has no archive", path.display()));
                };
                path = again.path;
                compressed = again.compressed;
            }
            Err(error) => return Err(format!("{}: {error}", path.display())),
        }
    }
    Err(format!("{} kept changing under the read", path.display()))
}

fn read_whole(path: &Path, compressed: bool, lines: &mut Lines) -> std::io::Result<()> {
    if !compressed {
        return scan_whole(path, lines);
    }
    if !path.exists() {
        return Err(ErrorKind::NotFound.into());
    }
    // A host without gzip fails here to spawn it. That is not a vanished file,
    // whatever kind the error has, so it is named for what it is.
    let output = Command::new("gzip")
        .arg("-dc")
        .arg(path)
        .output()
        .map_err(|error| std::io::Error::other(format!("cannot run gzip: {error}")))?;
    if !output.status.success() {
        if !path.exists() {
            return Err(ErrorKind::NotFound.into());
        }
        return Err(std::io::Error::other(format!(
            "gzip -dc failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    for line in output.stdout.split(|byte| *byte == b'\n') {
        lines.push(line).map_err(std::io::Error::other)?;
    }
    Ok(())
}

fn scan_whole(path: &Path, lines: &mut Lines) -> std::io::Result<()> {
    let mut bytes = Vec::new();
    fs::File::open(path)?.read_to_end(&mut bytes)?;
    let whole = bytes
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |at| at + 1);
    for line in bytes[..whole].split(|byte| *byte == b'\n') {
        lines.push(line).map_err(std::io::Error::other)?;
    }
    Ok(())
}

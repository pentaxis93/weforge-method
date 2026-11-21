//! The event log's tail: the one reader of it (Decision 22).
//!
//! The watch counts `hook.timed_out` events. It keeps the last sequence it read
//! and the offset it reached, and reads `events.jsonl` from that offset while
//! the file is the one it read. A rotation renames the log to
//! `events.jsonl.rotating-<ts>-seq-<a>-<b>` and only then compresses it to
//! `events.jsonl.archive-<ts>-seq-<a>-<b>.gz`, so after a rotation the reader
//! reads, in order, whichever of the two holds the next sequence, then the new
//! log. A cursor older than everything kept is a gap, which the caller tells; the
//! reader then starts again at the log's head.

use std::fs;
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The type of the event a hook's timeout records (Decision 14).
const TIMED_OUT: &str = "hook.timed_out";
const LOG: &str = "events.jsonl";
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

/// What a read found.
#[derive(Debug)]
pub struct Tail {
    /// Where the next read starts.
    pub cursor: Cursor,
    /// The `hook.timed_out` events read.
    pub timeouts: u64,
    /// The cursor was older than every file kept: events were lost between it
    /// and what remains, and the read started again at the log's head.
    pub gap: bool,
}

/// A rotated file and the sequence window its name gives.
struct Rotated {
    path: PathBuf,
    first: u64,
    last: u64,
    compressed: bool,
}

/// Read the log in `dir` (a city's `.gc`) from `cursor`. With no cursor the read
/// starts at the log's end and counts nothing, as the wake's first run starts at
/// the event head.
pub fn read(dir: &Path, cursor: Option<&Cursor>) -> Result<Tail, String> {
    let log = dir.join(LOG);
    let Some(cursor) = cursor else {
        let mut lines = Lines::default();
        let (inode, offset) = scan_from(&log, 0, &mut lines)?;
        return Ok(Tail {
            cursor: Cursor {
                seq: lines.last().unwrap_or(0),
                offset,
                inode,
            },
            timeouts: 0,
            gap: false,
        });
    };
    let meta = fs::metadata(&log).map_err(|error| format!("{}: {error}", log.display()))?;
    let mut timeouts = 0;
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
                    let mut lines = Lines::default();
                    read_rotated(dir, &file, &mut lines)?;
                    timeouts += lines.count_from(next);
                    next = lines
                        .last()
                        .map_or(file.last + 1, |last| last.max(file.last) + 1);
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
    let mut lines = Lines::default();
    let (inode, offset) = scan_from(&log, start, &mut lines)?;
    // A gap starts again at the log's head, whatever the cursor was.
    let from = if gap { 0 } else { next };
    timeouts += lines.count_from(from);
    let seq = lines
        .last()
        .filter(|last| *last >= from)
        .unwrap_or(from.saturating_sub(1));
    Ok(Tail {
        cursor: Cursor { seq, offset, inode },
        timeouts,
        gap,
    })
}

/// The events of a file read: each one's sequence and whether it is a timeout.
#[derive(Default)]
struct Lines(Vec<(u64, bool)>);

impl Lines {
    /// Add one whole line. A whole line that is not JSON, or has no `seq`, is an
    /// error and never skipped: a Gas City bump can change the log's form without
    /// notice, and a reader that skipped every line would count no timeouts and
    /// say nothing. The caller tells an error as a breach. A line still being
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
        self.0.push((seq, event["type"] == TIMED_OUT));
        Ok(())
    }

    fn last(&self) -> Option<u64> {
        self.0.iter().map(|(seq, _)| *seq).max()
    }

    /// The timeouts of events at or after `from`.
    fn count_from(&self, from: u64) -> u64 {
        self.0
            .iter()
            .filter(|(seq, timeout)| *timeout && *seq >= from)
            .count() as u64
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
    let mut lines = Lines::default();
    scan_from(log, 0, &mut lines)?;
    Ok(lines.0.iter().map(|(seq, _)| *seq).min())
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
        let mut read = Lines::default();
        match read_whole(&path, compressed, &mut read) {
            Ok(()) => {
                lines.0.extend(read.0);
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

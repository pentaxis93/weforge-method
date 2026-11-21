//! The tick's durations: the one reader of the session reconciler's trace
//! (Decision 21).
//!
//! Gas City's controller writes a `cycle_result` record for each tick, with its
//! `duration_ms`, to `.gc/runtime/session-reconciler-trace/segments/<year>/<month>/<day>/segment-<n>.jsonl`
//! in its baseline mode, without being armed. The watch reads the last hour's.
//! A trace that is missing, or holds a record without the fields read, is an
//! error and not an empty hour: a Gas City bump can change the form without
//! notice, and the caller tells an error as a breach.

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::clock::Utc;

/// The trace directory's place in a city, below `.gc`.
pub const ROOT: &str = "runtime/session-reconciler-trace";
/// The span the watch reads, in seconds.
pub const HOUR: u64 = 3600;
const CYCLE: &str = "cycle_result";

/// The durations, in seconds, of the cycles that ended in the hour before `now`,
/// read from the trace root's segments.
pub fn cycles(root: &Path, now: Utc) -> Result<Vec<f64>, String> {
    cycles_between(root, Utc(now.0.saturating_sub(HOUR)), now)
}

/// The durations, in seconds, of the cycles that ended in `from..=to`, read
/// from the trace root's segments. A reading reads the span of its own run.
pub fn cycles_between(root: &Path, from: Utc, now: Utc) -> Result<Vec<f64>, String> {
    let segments = root.join("segments");
    if !segments.is_dir() {
        return Err(format!("{} does not exist", segments.display()));
    }
    let mut durations = Vec::new();
    // The days the span touches, the one it began on to the one it ends on.
    let mut days = Vec::new();
    let mut day = Utc(from.0 - from.0 % 86_400);
    while day <= now {
        days.push(day.to_string()[..10].to_string());
        day = day.plus(86_400);
    }
    for day in days {
        let dir = segments.join(day.replace('-', "/"));
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("{}: {error}", dir.display())),
        };
        for entry in entries {
            let path = entry.map_err(|error| error.to_string())?.path();
            if path
                .extension()
                .is_none_or(|extension| extension != "jsonl")
            {
                continue;
            }
            let text = fs::read_to_string(&path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            // A batch is appended whole, but the last line may still be written.
            let whole = text.rfind('\n').map_or(0, |at| at + 1);
            for line in text[..whole].lines().filter(|line| !line.trim().is_empty()) {
                if let Some(seconds) =
                    cycle(line, from, now).map_err(|why| format!("{}: {why}", path.display()))?
                {
                    durations.push(seconds);
                }
            }
        }
    }
    Ok(durations)
}

/// A line's cycle duration where it is a cycle that ended in `from..=now`.
fn cycle(line: &str, from: Utc, now: Utc) -> Result<Option<f64>, String> {
    let record: Value =
        serde_json::from_str(line).map_err(|_| "a line of the trace is not JSON".to_string())?;
    if record["record_type"] != CYCLE {
        return Ok(None);
    }
    let ended = record["ts"]
        .as_str()
        .and_then(|ts| Utc::parse(ts).ok())
        .ok_or("a cycle record has no readable ts")?;
    if ended < from || ended > now {
        return Ok(None);
    }
    let millis = record["duration_ms"]
        .as_f64()
        .ok_or("a cycle record has no duration_ms")?;
    Ok(Some(millis / 1000.0))
}

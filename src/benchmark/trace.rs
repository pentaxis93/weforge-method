//! The tick's durations: the one reader of the session reconciler's trace
//! (Decision 21).
//!
//! Gas City's controller writes a `cycle_result` record for each cycle, with its
//! `duration_ms`, to `.gc/runtime/session-reconciler-trace/segments/<year>/<month>/<day>/segment-<n>.jsonl`
//! in its baseline mode, without being armed. The watch reads the last hour's.
//! A missing trace or unreadable record is an error, never an empty hour:
//! a Gas City bump can change the form, and the caller reports a breach.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::clock::Utc;

/// The trace directory's place in a city, below `.gc`.
pub const ROOT: &str = "runtime/session-reconciler-trace";
/// The span the watch reads, in seconds.
pub const HOUR: u64 = 3600;
const CYCLE: &str = "cycle_result";

/// One non-tick phase's cycles, with durations in seconds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Phase {
    pub count: u64,
    pub seconds: f64,
    pub durations: Vec<f64>,
}

/// Tick samples, the patrol subset, and every other phase over a trace span.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cycles {
    pub tick: Vec<f64>,
    pub patrol: Vec<f64>,
    pub mix: BTreeMap<String, Phase>,
}

/// The durations, in seconds, of the ticks that ended in the hour before `now`,
/// read from the trace root's segments.
pub fn cycles(root: &Path, now: Utc) -> Result<Vec<f64>, String> {
    cycles_between(root, Utc(now.0.saturating_sub(HOUR)), now).map(|cycles| cycles.tick)
}

/// The cycles that ended in `from..=now`, read from the trace root's segments.
/// A record without a phase is a tick, preserving the older trace form.
pub fn cycles_between(root: &Path, from: Utc, now: Utc) -> Result<Cycles, String> {
    if from > now {
        return Err("the trace span ends before it starts".into());
    }
    let segments = root.join("segments");
    if !segments.is_dir() {
        return Err(format!("{} does not exist", segments.display()));
    }
    let mut cycles = Cycles::default();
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
                cycle(line, from, now, &mut cycles)
                    .map_err(|why| format!("{}: {why}", path.display()))?;
            }
        }
    }
    Ok(cycles)
}

/// Accumulate a line where it is a cycle that ended in `from..=now`.
fn cycle(line: &str, from: Utc, now: Utc, cycles: &mut Cycles) -> Result<(), String> {
    let record: Value =
        serde_json::from_str(line).map_err(|_| "a line of the trace is not JSON".to_string())?;
    if record["record_type"] != CYCLE {
        return Ok(());
    }
    let ended = record["ts"]
        .as_str()
        .and_then(|ts| Utc::parse(ts).ok())
        .ok_or("a cycle record has no readable ts")?;
    if ended < from || ended > now {
        return Ok(());
    }
    let millis = match record.get("duration_ms") {
        // Schema 1 writes an integer millisecond count with Go's omitempty:
        // a sub-millisecond cycle's zero is absent from the JSON object.
        None if record["trace_schema_version"] == 1 => 0.0,
        value => value
            .and_then(Value::as_f64)
            .ok_or("a cycle record has no duration_ms")?,
    };
    let seconds = millis / 1000.0;
    let phase = match record["fields"].get("phase") {
        None => "tick",
        Some(value) => value
            .as_str()
            .ok_or("a cycle record has no readable phase")?,
    };
    if phase == "tick" {
        cycles.tick.push(seconds);
        if record["fields"]["trigger"] == "patrol" {
            cycles.patrol.push(seconds);
        }
    } else {
        let phase = cycles.mix.entry(phase.to_string()).or_default();
        phase.count += 1;
        phase.seconds += seconds;
        phase.durations.push(seconds);
    }
    Ok(())
}

/// The middle of sorted values; the mean of the two middle ones for an even count.
pub fn median(sorted: &[f64]) -> Option<f64> {
    let n = sorted.len();
    match n {
        0 => None,
        _ if n % 2 == 1 => Some(sorted[n / 2]),
        _ => Some((sorted[n / 2 - 1] + sorted[n / 2]) / 2.0),
    }
}

/// The value at the `quantile`, by the nearest rank.
pub fn nearest_rank(sorted: &[f64], quantile: f64) -> Option<f64> {
    let rank = (quantile * sorted.len() as f64).ceil() as usize;
    sorted
        .get(rank.saturating_sub(1).min(sorted.len().saturating_sub(1)))
        .copied()
}

//! A reading's result: one JSON file per reading, never overwritten (Decision
//! 19). This module alone reads and writes it.
//!
//! A result holds the reading's context, each measure's count, median and p95
//! (and the verdict a judged reading gives it), the ledger's figures, the active
//! time, and whether the run was judged. It names no bead or store: the
//! benchmark's session is read from the pack's state when a reading runs and is
//! never written here.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// What a reading ran on and under.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Context {
    pub load_average: Vec<f64>,
    /// Steal as a percentage of CPU time over the reading's samples, when read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steal_percent: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_log_bytes: Option<u64>,
    /// `gc version`'s first line.
    pub gc_version: String,
    /// The pack's pin in `packs.lock`.
    pub pack_pin: String,
    /// The supervisor's proxied-native lane: `on`, `off` or `unknown`.
    #[serde(default)]
    pub lane: String,
    /// `gc version`'s line, the pin and the supervisor's lane.
    pub deploy_side: String,
    /// The side read again when the reading ended, including at its load check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deploy_side_end: Option<String>,
    pub machine: String,
    /// The city's patrol interval, which the tick's figure is a share of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patrol_seconds: Option<f64>,
    /// `person` or `order`.
    pub started_by: String,
}

/// One timed measure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measure {
    pub count: u64,
    pub median: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p95: Option<f64>,
    /// Hook timeouts counted, for the hook pair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeouts: Option<u64>,
    /// Calls that did not answer, and so were not sampled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<u64>,
    /// `holds`, `fails` or `not judged`, once the reading has judged it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<String>,
}

/// What the process ledger gave.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LedgerFigures {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coordination_cpu_cores: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_share: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claims: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_latency_median: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_latency_p95: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supervisor_bd_reads_per_minute: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supervisor_bd_writes_per_minute: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supervisor_bd_sql_per_minute: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supervisor_bd_show_query_per_minute: Option<f64>,
    /// Claims in the run whose latency could not be read, and so are not in
    /// the median or the p95.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claims_unreadable: Option<u64>,
}

/// A figure's verdict in a judged reading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FigureResult {
    /// `holds` or `fails`.
    pub verdict: String,
    /// Whether the verdict rests on a bound still provisional.
    #[serde(default, skip_serializing_if = "is_false")]
    pub provisional: bool,
}

/// The time spent in a phase other than the tick, over the reading's span.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CyclePhase {
    pub count: u64,
    pub seconds: f64,
    pub median: f64,
}

/// One reading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// Supervisor-reported order failures during this reading, by name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub order_failures: BTreeMap<String, u64>,
    /// The wake orders are also kept apart for the move's gates.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub wake_order_failures: BTreeMap<String, u64>,
    /// The UTC start, `2026-11-20T21:29:58Z`.
    pub started: String,
    /// Whether the run was judged against the figures.
    pub judged: bool,
    /// Why it was not, when it was not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_judged_because: Option<String>,
    /// Whether this was the quiet run.
    #[serde(default, skip_serializing_if = "is_false")]
    pub quiet: bool,
    /// The no-collapse figure against the newest quiet run: `holds`, `fails`
    /// or `not judged`, with the reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_collapse: Option<String>,
    pub context: Context,
    pub measures: BTreeMap<String, Measure>,
    /// Patrol ticks alone, reported beside the tick figure, which uses all triggers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick_patrol_median: Option<f64>,
    #[serde(default)]
    pub tick_patrol_count: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cycle_mix: BTreeMap<String, CyclePhase>,
    /// Each figure the reading has a sample for, judged; empty when the run was
    /// not judged. A figure with no sample (the tick, when the trace could
    /// not be read or held no cycle) is absent, not judged, and a note says why.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub figures: BTreeMap<String, FigureResult>,
    #[serde(default)]
    pub ledger: LedgerFigures,
    /// What the reading could not see or read, stated with its numbers: the
    /// ledger's limits, a latency or a tick that was not read, and why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// The reading's own time spent calling, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_seconds: Option<f64>,
}

fn is_false(value: &bool) -> bool {
    !value
}

impl Reading {
    pub fn from_json(text: &str) -> Result<Reading, serde_json::Error> {
        serde_json::from_str(text)
    }

    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).expect("a reading serializes");
        text.push('\n');
        text
    }
}

/// The directory a city's readings are kept in, under the pack's state.
pub fn directory(city: &Path) -> PathBuf {
    crate::state::city_dir(city)
        .join("benchmark")
        .join("readings")
}

/// Keep `reading` as `<dir>/<started>.json`. A file already there is never
/// replaced: it is an error that names it.
pub fn write(dir: &Path, reading: &Reading) -> std::io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = dir.join(format!("{}.json", reading.started));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(reading.to_json().as_bytes())?;
    Ok(path)
}

/// Every kept reading in `dir`, oldest first by its start.
pub fn read_all(dir: &Path) -> std::io::Result<Vec<Reading>> {
    let mut readings = Vec::new();
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(readings),
        Err(error) => return Err(error),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let reading = Reading::from_json(&fs::read_to_string(&path)?)
            .map_err(|error| std::io::Error::other(format!("{}: {error}", path.display())))?;
        readings.push(reading);
    }
    readings.sort_by(|a, b| a.started.cmp(&b.started));
    Ok(readings)
}

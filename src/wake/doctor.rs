//! The doctor order: the checks of `gc doctor` that bear on the watch, whether
//! the reader of builds has stopped, and whether the scratch share fills. Each
//! check that fails is told once until it passes.

use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::ledger::{Ledger, Notice, Says, post};
use super::{MAYOR, Wake, builds, load, save, text};
use crate::clock::Utc;
use crate::state;
use crate::workspace::{self, Fill};

pub(super) const FILE: &str = "wake-doctor.json";
/// A minute for `gc doctor` and the mail for what it found, inside the order's
/// three minutes with room to save and exit.
pub(super) const BUDGET: Duration = Duration::from_secs(150);
/// A run of `gc doctor` over several checks took 36 seconds on Babbie's city on
/// 2026-11-19, each check alone from 9 to 31.
const BOUND: Duration = Duration::from_secs(60);
/// The checks of `gc doctor` that bear on the watch. `order-outcome-healthy` is
/// left to the watchdog's orders condition, which reads the same events: run
/// here too, one failing order would be mailed twice.
const CHECKS: [&str; 11] = [
    "controller",
    "supervisor-http-api",
    "agent-sessions",
    "zombie-sessions",
    "orphan-sessions",
    "startup-health-episodes",
    "order-firing-current",
    "beads-store",
    "events-log-size",
    "route-recovery-quarantine",
    "nudge-unconfirmed",
];
/// The builds reader's condition check moves its cursor at every tick of the
/// controller, so a cursor that has not moved for this long, with events after
/// it, is a reader that does not run.
const CURSOR_STANDS_AFTER: u64 = 15 * 60;
/// The share of the scratch share in use, in percent, from which it is told, so
/// that its owners can trim it before a write fails.
const SCRATCH_TELL_AT: u64 = 70;

/// What a check found: the words to tell where it fails, or why it could not be
/// read.
type Found = Result<Option<String>, String>;

impl Wake<'_> {
    /// A run that cannot read a check still mails what it could read, and then
    /// fails.
    pub(super) fn doctor(&self, path: &Path) -> Result<(), String> {
        let mut ledger: Ledger = load(path);
        let now = self.now()?;
        let mut found = self.gc_doctor();
        found.push(("wake-closed-cursor", self.cursor_stands(now)));
        let scratch = self.scratch_fills();
        found.push((
            "scratch-share",
            scratch.map_err(|reason| format!("scratch-share: {reason}")),
        ));
        let mut notices = Vec::new();
        let mut faults: Vec<String> = Vec::new();
        for (name, found) in found {
            let says = match found {
                Ok(None) => continue,
                Ok(Some(line)) => Some(Says {
                    to: MAYOR.into(),
                    subject: format!("wake: the doctor's check {name} fails"),
                    line,
                    next: String::new(),
                }),
                // What was told of a check that cannot be read stays told.
                Err(reason) => {
                    if !faults.contains(&reason) {
                        faults.push(reason);
                    }
                    None
                }
            };
            notices.push(Notice {
                key: format!("doctor:{name}"),
                says,
            });
        }
        if notices.is_empty() {
            println!("quiet: the doctor's checks pass");
        }
        ledger.take("doctor", now, notices, |_| true);
        if let Err(reason) = post(self, &mut ledger, path) {
            faults.push(reason);
        }
        save(path, &ledger)?;
        match faults.is_empty() {
            true => Ok(()),
            false => Err(faults.join("; ")),
        }
    }

    fn gc_doctor(&self) -> Vec<(&'static str, Found)> {
        let list = CHECKS.join(",");
        let args: Vec<OsString> = vec![
            "--city".into(),
            self.city.as_os_str().to_owned(),
            "doctor".into(),
            "--check".into(),
            list.into(),
            "--json".into(),
        ];
        // The doctor exits 1 where a check fails, and says which on its output.
        let results = self
            .output("gc", &args, None, &[1], BOUND)
            .and_then(|answer| {
                let answer: Value = serde_json::from_str(&answer.stdout)
                    .map_err(|_| "gc doctor did not return JSON")?;
                let results = answer["results"].as_array().cloned();
                results.ok_or_else(|| "gc doctor did not return results".into())
            });
        CHECKS
            .into_iter()
            .map(|name| {
                let found = results.clone().and_then(|results| {
                    let result = results
                        .iter()
                        .find(|result| text(result, "name") == Some(name))
                        .ok_or_else(|| format!("gc doctor gave no result for {name}"))?;
                    match text(result, "status") {
                        Some("error") => Ok(Some(format!(
                            "gc doctor reports its check {name} failing.\nRead gc doctor --check {name}."
                        ))),
                        Some("ok" | "warning") => Ok(None),
                        _ => Err(format!("gc doctor gave no readable status for {name}")),
                    }
                });
                (name, found)
            })
            .collect()
    }

    /// Whether the builds reader's cursor stands: it last moved too long ago and
    /// the log's head is above it. A reader that has not run has none to stand,
    /// and a head below the cursor is a log replaced since.
    fn cursor_stands(&self, now: Utc) -> Found {
        let Some((seq, Some(at))) = builds::cursor(&state::city_dir(self.city).join(builds::FILE))
        else {
            return Ok(None);
        };
        let Ok(at) = Utc::parse(&at) else {
            return Ok(None);
        };
        let age = now.since(at).max(0) as u64;
        if age <= CURSOR_STANDS_AFTER {
            return Ok(None);
        }
        let head = self.head()?;
        Ok((head > seq).then(|| {
            format!(
                "The wake of finished builds has not moved its cursor for {} minutes, and the event log holds {} events after it, so a build that stopped may go untold.\nRead the last runs of the wake-closed order.",
                age / 60,
                head - seq
            )
        }))
    }

    /// What to tell of the scratch share, where the environment configures a
    /// scratch directory and the share holding it is filling.
    fn scratch_fills(&self) -> Found {
        let Some(dir) = workspace::scratch(self.env)? else {
            return Ok(None);
        };
        Ok(scratch_words(&dir, workspace::fill(&dir)?))
    }
}

fn scratch_words(dir: &Path, fill: Fill) -> Option<String> {
    let percent = fill.percent();
    if percent < SCRATCH_TELL_AT {
        return None;
    }
    let gib = |bytes: u64| bytes as f64 / f64::from(1u32 << 30);
    Some(format!(
        "The scratch share at {dir} is {percent} percent full: {used:.1} GiB in use, {free:.1} GiB free. Writes there fail when it is full.\nFind its largest holders with du -sh {dir}/*, ask the owner of each live one to trim it, and run gc weforge-method close sweep, which removes what a closed feature keeps there.",
        dir = dir.display(),
        used = gib(fill.used),
        free = gib(fill.available),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_is_told_from_seventy_percent() {
        let dir = Path::new("/scratch");
        let share = |used: u64, available: u64| Fill {
            used: used << 30,
            available: available << 30,
        };
        assert_eq!(scratch_words(dir, share(17, 8)), None);
        let words = scratch_words(dir, share(18, 7)).unwrap();
        let start =
            "The scratch share at /scratch is 72 percent full: 18.0 GiB in use, 7.0 GiB free.";
        assert!(words.starts_with(start), "{words}");
        assert!(words.contains("du -sh /scratch/*"), "{words}");
        assert!(words.contains("gc weforge-method close sweep"), "{words}");
    }
}

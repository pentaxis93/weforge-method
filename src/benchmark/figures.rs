//! The figures a reading is judged against, read from
//! `assets/benchmark/figures.toml` (Decision 16).
//!
//! Judging a figure is separate from judging a run. A run is judged only when it
//! was at normal load and every measure reached its count (`reading`); a figure
//! is judged on whatever samples a reading has for it, so the baseline's few
//! readings can still be read against the figures. A figure with no sample in
//! the reading is not in the answer, and a measure no figure names is reported
//! and not judged.

use serde::Deserialize;

use crate::benchmark::result::Reading;

/// What a judged figure comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Holds,
    Fails,
}

/// The sampling rule.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sampling {
    pub minutes: u64,
    pub ceiling_minutes: u64,
    pub active_share: f64,
    pub cheap_samples: u64,
    pub card_samples: u64,
    pub hook_samples: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoCollapse {
    /// The date its owner set it.
    pub date: String,
    pub factor: f64,
}

/// One statistic's bound on one measure.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bound {
    pub measure: String,
    /// The machine the bound is for, when it is for one.
    #[serde(default)]
    pub machine: Option<String>,
    #[serde(default)]
    pub median_max: Option<f64>,
    #[serde(default)]
    pub p95_max: Option<f64>,
    #[serde(default)]
    pub timeouts_max: Option<u64>,
    /// The p95 as a share of the patrol interval the reading records.
    #[serde(default)]
    pub p95_patrol_share_max: Option<f64>,
    /// Coordination's CPU in cores.
    #[serde(default)]
    pub cores_max: Option<f64>,
    /// The coordination wait share, as a fraction of the active sessions' wall
    /// time.
    #[serde(default)]
    pub share_max: Option<f64>,
    /// A bound its owner has set but not yet confirmed against a reading; a
    /// verdict that rests on one says so.
    #[serde(default)]
    pub provisional: bool,
}

impl Bound {
    fn names_a_statistic(&self) -> bool {
        self.median_max.is_some()
            || self.p95_max.is_some()
            || self.timeouts_max.is_some()
            || self.p95_patrol_share_max.is_some()
            || self.cores_max.is_some()
            || self.share_max.is_some()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Figure {
    pub name: String,
    /// The date its owner set it.
    pub date: String,
    #[serde(rename = "bound")]
    pub bounds: Vec<Bound>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Figures {
    #[serde(default)]
    pub lane_bd_reads_per_minute: Option<f64>,
    pub sampling: Sampling,
    pub no_collapse: NoCollapse,
    #[serde(rename = "figure")]
    pub figures: Vec<Figure>,
}

/// One figure's verdict in a reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub name: String,
    pub verdict: Verdict,
    /// Whether a bound the verdict rests on is provisional.
    pub provisional: bool,
}

impl Figures {
    /// Read the figures file. A key the program does not know, or a bound that
    /// names no statistic, is an error: the file is edited by hand, and a bound
    /// that applied nothing would let a figure hold whatever was measured.
    pub fn from_toml(text: &str) -> Result<Figures, String> {
        let figures: Figures = toml::from_str(text).map_err(|error| error.to_string())?;
        if figures
            .lane_bd_reads_per_minute
            .is_some_and(|line| !line.is_finite() || line < 0.0)
        {
            return Err("lane_bd_reads_per_minute must be finite and nonnegative".into());
        }
        for figure in &figures.figures {
            for bound in &figure.bounds {
                if !bound.names_a_statistic() {
                    return Err(format!(
                        "figure `{}`: the bound on `{}` names no statistic (one of median_max, \
                         p95_max, timeouts_max, p95_patrol_share_max, cores_max, share_max)",
                        figure.name, bound.measure
                    ));
                }
            }
        }
        Ok(figures)
    }

    /// Each figure the reading has a sample for, with its verdict: it fails when
    /// any bound that applies to the reading's machine is broken.
    pub fn judge(&self, reading: &Reading) -> Vec<Judged> {
        self.figures
            .iter()
            .filter_map(|figure| {
                let mut sampled = false;
                let mut broken = false;
                let mut provisional = false;
                for bound in &figure.bounds {
                    if bound
                        .machine
                        .as_deref()
                        .is_some_and(|machine| machine != reading.context.machine)
                    {
                        continue;
                    }
                    if let Some(breaks) = breaks(bound, reading) {
                        sampled = true;
                        broken |= breaks;
                        provisional |= bound.provisional;
                    }
                }
                sampled.then(|| Judged {
                    name: figure.name.clone(),
                    verdict: if broken {
                        Verdict::Fails
                    } else {
                        Verdict::Holds
                    },
                    provisional,
                })
            })
            .collect()
    }
}

impl Figures {
    /// The samples a measure needs before it is judged, by the sampling rule;
    /// none for a measure the reading does not time (the tick's is every tick
    /// in the run, read from the trace).
    pub fn required(&self, measure: &str) -> Option<u64> {
        match measure {
            "gc_version" | "gc_bd_show" | "bd_show" | "gc_events_seq" | "gc_events_since" => {
                Some(self.sampling.cheap_samples)
            }
            "capacity_card" => Some(self.sampling.card_samples),
            "hook_pair" => Some(self.sampling.hook_samples),
            _ => None,
        }
    }

    /// One measure's verdict in `reading`: none when no figure bounds it (it is
    /// reported, not judged) or the reading has no sample of it.
    pub fn measure_verdict(&self, measure: &str, reading: &Reading) -> Option<Verdict> {
        let mut verdict = None;
        for bound in self.figures.iter().flat_map(|figure| &figure.bounds) {
            if bound.measure != measure
                || bound
                    .machine
                    .as_deref()
                    .is_some_and(|machine| machine != reading.context.machine)
            {
                continue;
            }
            if let Some(broken) = breaks(bound, reading) {
                verdict = match (verdict, broken) {
                    (Some(Verdict::Fails), _) | (_, true) => Some(Verdict::Fails),
                    _ => Some(Verdict::Holds),
                };
            }
        }
        verdict
    }

    /// The no-collapse figure: each timed measure's median at normal load is at
    /// most the figure's factor times the same measure's in `quiet`, the newest
    /// quiet run on the same machine and side. Only a measure both runs took to
    /// its count is compared; none comparable gives none.
    pub fn collapse(&self, reading: &Reading, quiet: &Reading) -> Option<Verdict> {
        let mut compared = false;
        let mut broken = false;
        for (name, measure) in &reading.measures {
            let Some(need) = self.required(name) else {
                continue;
            };
            let Some(base) = quiet.measures.get(name) else {
                continue;
            };
            if measure.count < need || base.count < need {
                continue;
            }
            compared = true;
            broken |= measure.median > self.no_collapse.factor * base.median;
        }
        compared.then_some(if broken {
            Verdict::Fails
        } else {
            Verdict::Holds
        })
    }
}

/// Whether `reading` breaks `bound`; `None` when it has no sample for it.
///
/// A reading with no p95 for a measure (the tick's, read from the trace, may
/// hold a median alone) is read with its median as the p95: the p95 is at least
/// the median, so a breach is certain and a hold is only as good as the median.
fn breaks(bound: &Bound, reading: &Reading) -> Option<bool> {
    if let Some(max) = bound.cores_max {
        let cores = reading.ledger.coordination_cpu_cores?;
        return Some(cores > max);
    }
    if let Some(max) = bound.share_max {
        let share = reading.ledger.wait_share?;
        return Some(share > max);
    }
    let measure = reading.measures.get(&bound.measure)?;
    let p95 = measure.p95.unwrap_or(measure.median);
    let mut broken = false;
    if let Some(max) = bound.median_max {
        broken |= measure.median > max;
    }
    if let Some(max) = bound.p95_max {
        broken |= p95 > max;
    }
    if let Some(max) = bound.timeouts_max {
        broken |= measure.timeouts.unwrap_or(0) > max;
    }
    if let Some(share) = bound.p95_patrol_share_max {
        // Without the patrol interval the share cannot be read: no sample.
        let patrol = reading.context.patrol_seconds?;
        broken |= p95 > share * patrol;
    }
    Some(broken)
}

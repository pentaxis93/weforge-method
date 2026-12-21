//! Each meter's burn, worked from its readings: the record's alone for the
//! wake and the route tool, and for the card its own live readings, with the
//! record's as their history.

use crate::clock::Utc;

use super::readings::Reading;
use super::table::Table;

/// How far from the card's time a live reading's gauge may be and still be
/// the meter as it is now. A gauge answers within seconds of its read;
/// Codex's is the newest report in its session files, which a running
/// session renews within minutes.
pub const NOW_SECONDS: u64 = 300;

/// The least time the card draws a day's rate across. A reading is exact to
/// about a point (agy answers from one of two snapshots about half a point
/// apart, and percents are whole); across an hour, as the record's rule
/// allows, a point's error can move a projection by tens of points, and
/// across twelve hours by a few, more early in the week, when most of the
/// window is still to come.
pub const DAY_RATE_SECONDS: u64 = 12 * 3600;

/// The rule by which a row's reading is judged current.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Age {
    /// The record's, for the wake and the route tool: a reading is old when
    /// the meter's run that took it is older than the table's `stale_hours`.
    Record,
    /// The card's: a reading is the meter now only when the card read it
    /// itself, its gauge's own time is within [`NOW_SECONDS`] of the card's,
    /// and its window has not reset since; any other is shown as of its time.
    Now,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Fresh,
    Early,
    Old,
    Missing,
    NoGauge,
    /// A credit pool whose gate answers but holds no key yet.
    Unconfigured,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// The newest failure kind and the first failed run after the last success.
pub struct Failure {
    pub kind: String,
    pub since: Utc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// A credit pool's figures from its newest reading, in millionths of a dollar.
pub struct CreditBurn {
    pub remaining_micros: u64,
    pub burn_24h_micros: u64,
    pub burn_7d_micros: u64,
    pub daily_rate_micros: Option<u64>,
    pub days_remaining_est: Option<u32>,
    pub anchored_at: Option<Utc>,
    pub basis: String,
    pub assumed_grants: u32,
    pub burn_anomaly: bool,
    pub model_drift: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
/// Facts for the card; absent values are withheld rather than estimated.
pub struct Row {
    pub label: String,
    pub meter: String,
    pub state: State,
    pub percent: Option<u32>,
    /// Fraction of the window elapsed at the time of `as_of`, from zero to one.
    pub gone: Option<f64>,
    pub projection: Option<i64>,
    pub spare: Option<i64>,
    pub word: Option<String>,
    /// The meter this one is part of, when the table declares it within one.
    pub within: Option<String>,
    /// The one use the city puts a meter within another to.
    pub purpose: Option<String>,
    pub resets_at: Option<Utc>,
    /// The time the percent is from: for [`rows`] the successful meter run's,
    /// independent of the gauge's timestamp; for [`current`] the gauge's own,
    /// and none where the gauge gives none.
    pub as_of: Option<Utc>,
    pub failure: Option<Failure>,
    /// The figures of a credit pool's row, which has no percent or window.
    pub credit: Option<CreditBurn>,
    /// The row is a credit pool's, whether or not a reading gave it figures:
    /// a pool the gate has not yet answered is still a pool.
    pub is_credit: bool,
}

/// Return each observed meter and a fallback for a provider with no readings.
/// Provider order comes from the table; its main meter precedes scoped meters,
/// and a meter within another follows the one it is part of.
/// Previously observed providers absent from the table follow in name order.
/// Each reading is judged by the record's rule: it is old when the meter's
/// run that took it is older than the table's `stale_hours`.
pub fn rows(table: &Table, readings: &[Reading], now: Utc) -> Vec<Row> {
    rows_by(table, readings, None, now)
}

/// As [`rows`], for the card: `live` holds the card's own readings, taken
/// now, and `history` the record's. Only a live reading can be the meter now
/// (its gauge within [`NOW_SECONDS`] of now, its window not reset since);
/// every other is shown as of its time, with nothing worked
/// from it, and a provider's live failure is its failure now, whatever the
/// record holds.
pub fn current(table: &Table, history: &[Reading], live: &[Reading], now: Utc) -> Vec<Row> {
    let readings: Vec<Reading> = history.iter().chain(live).cloned().collect();
    rows_by(table, &readings, Some(live), now)
}

fn rows_by(table: &Table, readings: &[Reading], live: Option<&[Reading]>, now: Utc) -> Vec<Row> {
    let age = if live.is_some() {
        Age::Now
    } else {
        Age::Record
    };
    let mut providers: Vec<&str> = table.providers.keys().map(String::as_str).collect();
    let extra: std::collections::BTreeSet<_> = readings
        .iter()
        .filter_map(|reading| {
            let provider = match reading {
                Reading::Meter { provider, .. }
                | Reading::Failure { provider, .. }
                | Reading::Credit { provider, .. } => provider,
            };
            (!table.providers.contains_key(provider)).then_some(provider.as_str())
        })
        .collect();
    providers.extend(extra);
    let mut result = Vec::new();
    for provider in providers {
        let mut meters = std::collections::BTreeMap::<&str, Meter>::new();
        let history = readings.len() - live.map_or(0, <[Reading]>::len);
        for (index, reading) in readings.iter().enumerate() {
            if let Reading::Meter {
                at,
                provider: owner,
                meter,
                percent,
                resets_at,
                window_seconds,
                gauge_at,
            } = reading
                && owner == provider
            {
                let is_live = index >= history;
                let value = Meter {
                    at: *at,
                    when: age.time(*at, *gauge_at),
                    live: is_live,
                    meter,
                    percent: *percent,
                    reset: *resets_at,
                    window: *window_seconds,
                };
                // A live reading is newer than any in the record, whatever
                // their times say.
                if meters
                    .get(meter.as_str())
                    .is_none_or(|old| is_live || (!old.live && old.at <= *at))
                {
                    meters.insert(meter, value);
                }
            }
        }
        let recorded = &readings[..history];
        let last_good = recorded
            .iter()
            .filter_map(|reading| match reading {
                Reading::Meter {
                    at,
                    provider: owner,
                    ..
                }
                | Reading::Credit {
                    at,
                    provider: owner,
                    ..
                } if owner == provider => Some(*at),
                _ => None,
            })
            .max();
        let failure = match live {
            None => provider_failure(provider, readings, last_good),
            Some(live) => live_failure(provider, recorded, live, last_good, now),
        };
        if let Some(config) = table
            .providers
            .get(provider)
            .filter(|config| config.reader == "credit-ledger")
        {
            let mut row = credit_row(table, provider, readings, history, age, now);
            if let Some(label) = &config.label {
                row.label.clone_from(label);
            }
            row.failure = failure;
            result.push(row);
            continue;
        }
        // Under the card's rule the longest window is among the meters read
        // now, so an old reading of a meter a read left out takes no word
        // from one it gave.
        let longest = meters
            .values()
            .filter(|meter| age == Age::Record || meter.current(table, now, age))
            .filter_map(|meter| meter.window)
            .max();
        let mut meters: Vec<_> = meters.into_values().collect();
        meters.sort_by_key(|meter| {
            let within = table.meters.get(meter.meter);
            let parent = within.map_or(meter.meter, |part| part.within.as_str());
            (parent != provider, parent, within.is_some(), meter.meter)
        });
        if meters.is_empty() {
            let mut row = empty_row(provider);
            if table
                .providers
                .get(provider)
                .is_some_and(|p| p.reader == "none")
            {
                row.state = State::NoGauge;
            }
            row.failure = failure;
            result.push(row);
        } else {
            for meter in meters {
                let mut row = burn(table, readings, meter, longest, now, age);
                row.failure = failure.clone();
                result.push(row);
            }
        }
    }
    result
}

impl Age {
    /// The time a reading's percent is from, by this rule: under the card's,
    /// its gauge's own, and a gauge that gives none is from no known time.
    fn time(self, at: Utc, gauge_at: Option<Utc>) -> Option<Utc> {
        match self {
            Self::Record => Some(at),
            Self::Now => gauge_at,
        }
    }

    /// The least time, in seconds, a day's rate is drawn across.
    fn day_span(self) -> u64 {
        match self {
            Self::Record => 3600,
            Self::Now => DAY_RATE_SECONDS,
        }
    }

    /// How old, in seconds, a reading may be and still be current.
    fn limit(self, table: &Table) -> u64 {
        match self {
            Self::Record => table.stale_hours.saturating_mul(3600),
            Self::Now => NOW_SECONDS,
        }
    }
}

#[derive(Clone, Copy)]
struct Meter<'a> {
    /// The meter's run that took the reading, which orders the readings.
    at: Utc,
    /// The time its percent is from, by the rule the rows are judged by.
    when: Option<Utc>,
    /// Whether the card read it now.
    live: bool,
    meter: &'a str,
    percent: u32,
    reset: Option<Utc>,
    window: Option<u64>,
}

impl Meter<'_> {
    /// Whether the reading is current against now by the rule: under the
    /// card's, only a reading it took now, its gauge within the limit of now
    /// either way, of a window whose reset is after both.
    fn current(&self, table: &Table, now: Utc, age: Age) -> bool {
        match (age, self.when) {
            (Age::Record, Some(when)) => now.0.saturating_sub(when.0) <= age.limit(table),
            (Age::Now, Some(when)) => {
                self.live
                    && now.0.abs_diff(when.0) <= age.limit(table)
                    && self.reset.is_some_and(|reset| reset > now && reset > when)
            }
            (_, None) => false,
        }
    }
}

/// A meter's name on the card: a scoped meter's scope, or its provider's
/// name capitalised.
pub fn label(meter: &str) -> String {
    if let Some((_, name)) = meter.split_once(':') {
        name.to_owned()
    } else {
        let mut chars = meter.chars();
        chars
            .next()
            .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
            .unwrap_or_default()
    }
}

fn empty_row(meter: &str) -> Row {
    Row {
        label: label(meter),
        meter: meter.into(),
        state: State::Missing,
        percent: None,
        gone: None,
        projection: None,
        spare: None,
        word: None,
        within: None,
        purpose: None,
        resets_at: None,
        as_of: None,
        failure: None,
        credit: None,
        is_credit: false,
    }
}

/// A credit pool's one row, from its newest credit reading, a live one
/// before any the record holds. It is old when that reading is not current
/// by the rule: under the card's, one it took now whose gauge is within
/// [`NOW_SECONDS`] of now; under the record's, one whose run is within the
/// table's `stale_hours`. A current reading that says `unconfigured` is
/// [`State::Unconfigured`]. A pool never read is the missing row.
fn credit_row(
    table: &Table,
    provider: &str,
    readings: &[Reading],
    history: usize,
    age: Age,
    now: Utc,
) -> Row {
    let mut row = empty_row(provider);
    row.is_credit = true;
    let newest = readings
        .iter()
        .enumerate()
        .filter(|(_, reading)| {
            matches!(reading, Reading::Credit { provider: owner, .. } if owner == provider)
        })
        .max_by_key(|(index, reading)| (*index >= history, reading.at()));
    let Some((
        index,
        Reading::Credit {
            at,
            remaining_micros,
            burn_24h_micros,
            burn_7d_micros,
            daily_rate_micros,
            days_remaining_est,
            anchored_at,
            basis,
            assumed_grants,
            burn_anomaly,
            model_drift,
            gauge_at,
            ..
        },
    )) = newest
    else {
        return row;
    };
    let when = age.time(*at, *gauge_at);
    row.as_of = when;
    let current = match age {
        Age::Record => now.0.saturating_sub(at.0) <= age.limit(table),
        Age::Now => {
            index >= history
                && gauge_at.is_some_and(|gauge| now.0.abs_diff(gauge.0) <= age.limit(table))
        }
    };
    row.state = if !current {
        State::Old
    } else if basis == "unconfigured" {
        State::Unconfigured
    } else {
        State::Fresh
    };
    row.credit = Some(CreditBurn {
        remaining_micros: *remaining_micros,
        burn_24h_micros: *burn_24h_micros,
        burn_7d_micros: *burn_7d_micros,
        daily_rate_micros: *daily_rate_micros,
        days_remaining_est: *days_remaining_est,
        anchored_at: *anchored_at,
        basis: basis.clone(),
        assumed_grants: *assumed_grants,
        burn_anomaly: *burn_anomaly,
        model_drift: model_drift.clone(),
    });
    row
}

fn provider_failure(
    provider: &str,
    readings: &[Reading],
    last_good: Option<Utc>,
) -> Option<Failure> {
    let failures: Vec<_> = readings
        .iter()
        .filter_map(|reading| match reading {
            Reading::Failure {
                at,
                provider: owner,
                failure,
            } if owner == provider && last_good.is_none_or(|good| *at > good) => {
                Some((*at, failure))
            }
            _ => None,
        })
        .collect();
    let (latest, kind) = failures.iter().max_by_key(|(at, _)| *at)?;
    let since = failures.iter().map(|(at, _)| *at).min().unwrap_or(*latest);
    Some(Failure {
        kind: (*kind).clone(),
        since,
    })
}

/// A provider's failure on the card: its live read's, if that failed, since
/// the first failure the record holds after its last good reading, or now,
/// the time the card is put together.
/// A live read that succeeded clears any failure the record holds.
fn live_failure(
    provider: &str,
    recorded: &[Reading],
    live: &[Reading],
    last_good: Option<Utc>,
    now: Utc,
) -> Option<Failure> {
    let mut owned = live.iter().filter(|reading| match reading {
        Reading::Meter {
            provider: owner, ..
        }
        | Reading::Failure {
            provider: owner, ..
        }
        | Reading::Credit {
            provider: owner, ..
        } => owner == provider,
    });
    let Some(first) = owned.next() else {
        // The card did not read this provider: the record's failure stands.
        return provider_failure(provider, recorded, last_good);
    };
    let Reading::Failure { failure, .. } = first else {
        return None;
    };
    let since = provider_failure(provider, recorded, last_good)
        .map_or(now, |earlier| earlier.since.min(now));
    Some(Failure {
        kind: failure.clone(),
        since,
    })
}

fn burn(
    table: &Table,
    readings: &[Reading],
    meter: Meter<'_>,
    longest: Option<u64>,
    now: Utc,
    age: Age,
) -> Row {
    let mut row = empty_row(meter.meter);
    let within = table.meters.get(meter.meter);
    row.within = within.map(|part| part.within.clone());
    row.purpose = within.and_then(|part| part.purpose.clone());
    row.state = State::Fresh;
    row.percent = Some(meter.percent);
    row.resets_at = meter.reset;
    row.as_of = meter.when;
    // Nothing is worked from a reading that is not current against now.
    let current = meter.current(table, now, age);
    let Some(when) = meter.when.filter(|_| current) else {
        row.state = State::Old;
        return row;
    };
    let (Some(reset), Some(window)) = (meter.reset, meter.window) else {
        return row;
    };
    if window == 0 {
        return row;
    }
    let Some(start) = reset.0.checked_sub(window) else {
        return row;
    };
    let Some(elapsed) = when.0.checked_sub(start) else {
        return row;
    };
    let Some(remaining) = reset.0.checked_sub(when.0) else {
        return row;
    };
    let gone = elapsed as f64 / window as f64;
    row.gone = Some(gone);
    let is_longest = Some(window) == longest;
    if gone < 0.1 {
        row.state = State::Early;
        row.word = is_longest.then(|| "early".into());
        return row;
    }
    let window_rate = meter.percent as f64 / elapsed as f64;
    // The day's rate is drawn across the rule's span at least, so that a
    // reading's own error of about a point moves it less.
    let oldest = readings
        .iter()
        .filter_map(|reading| match reading {
            Reading::Meter {
                at,
                meter: name,
                percent,
                resets_at: Some(old_reset),
                gauge_at,
                ..
            } if name == meter.meter && old_reset.0.abs_diff(reset.0) <= 60 => {
                let then = age.time(*at, *gauge_at)?;
                (then.0 >= when.0.saturating_sub(86_400) && then <= when)
                    .then_some((then, *percent))
            }
            _ => None,
        })
        .min_by_key(|(then, _)| *then);
    let day_rate = match oldest {
        Some((then, percent)) if elapsed >= 86_400 && when.0 - then.0 >= age.day_span() => {
            let rate = (f64::from(meter.percent) - f64::from(percent)) / (when.0 - then.0) as f64;
            // Use within a window never falls; a fall is a reading's error.
            if age == Age::Now { rate.max(0.0) } else { rate }
        }
        _ => window_rate,
    };
    let projection = (f64::from(meter.percent) + (window_rate + day_rate) / 2.0 * remaining as f64)
        .round() as i64;
    row.projection = Some(projection);
    // A meter within another is a share of that one's capacity, not capacity
    // beside it: it has a pace and a word of its own, but nothing to spare.
    row.spare = within
        .is_none()
        .then(|| i64::from(table.target).saturating_sub(projection));
    row.word = if projection > 100 {
        Some("over")
    } else if !is_longest {
        None
    } else if projection > i64::from(table.ahead) {
        Some("ahead")
    } else if projection < i64::from(table.behind) {
        Some("behind")
    } else {
        Some("on pace")
    }
    .map(String::from);
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_projection_blends_the_window_s_rate_and_the_day_s() {
        let table: Table = toml::from_str(
            r#"
dir = "unused"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2
classes = {}
groups = {}
[providers.claude]
reader = "claude-oauth-usage"
[meters."claude:Fable"]
within = "claude"
use = "design"
"#,
        )
        .unwrap();
        let now = Utc::parse("2026-11-11T14:00:00Z").unwrap();
        let reset = Utc::parse("2026-11-13T14:00:00Z").unwrap();
        let readings = [
            Reading::Meter {
                at: Utc::parse("2026-11-10T14:00:00Z").unwrap(),
                provider: "claude".into(),
                meter: "claude".into(),
                percent: 60,
                resets_at: Some(reset),
                window_seconds: Some(7 * 86_400),
                gauge_at: None,
            },
            Reading::Meter {
                at: now,
                provider: "claude".into(),
                meter: "claude".into(),
                percent: 70,
                resets_at: Some(reset),
                window_seconds: Some(7 * 86_400),
                gauge_at: None,
            },
        ];

        let result = rows(&table, &readings, now);

        assert_eq!(result.len(), 1, "one burn row for the recorded meter");
        let row = &result[0];
        assert_eq!(row.label, "Claude");
        assert_eq!(row.meter, "claude");
        assert_eq!(row.state, State::Fresh);
        assert_eq!(row.percent, Some(70));
        assert!((row.gone.unwrap() - 5.0 / 7.0).abs() < 1e-10);
        assert_eq!(row.projection, Some(94));
        assert_eq!(row.spare, Some(1));
        assert_eq!(row.word.as_deref(), Some("on pace"));
        assert_eq!(row.resets_at, Some(reset));
        assert_eq!(row.as_of, Some(now));
        assert_eq!(row.failure, None);
    }

    const DAY: u64 = 86_400;
    const WEEK: u64 = 7 * DAY;
    const START: Utc = Utc(1_790_000_000);

    fn table() -> Table {
        toml::from_str(
            r#"
dir = "unused"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2
classes = {}
groups = {}
[providers.claude]
reader = "claude-oauth-usage"
[meters."claude:Fable"]
within = "claude"
use = "design"
"#,
        )
        .unwrap()
    }

    fn reading(meter: &str, at: Utc, percent: u32, reset: Utc, window: u64) -> Reading {
        Reading::Meter {
            at,
            provider: meter.split(':').next().unwrap().into(),
            meter: meter.into(),
            percent,
            resets_at: Some(reset),
            window_seconds: Some(window),
            gauge_at: Some(at),
        }
    }

    fn weekly(meter: &str, elapsed: u64, percent: u32) -> Reading {
        reading(meter, START.plus(elapsed), percent, START.plus(WEEK), WEEK)
    }

    fn failure(at: Utc, kind: &str) -> Reading {
        Reading::Failure {
            at,
            provider: "claude".into(),
            failure: kind.into(),
        }
    }

    fn only(readings: &[Reading], now: Utc) -> Row {
        let mut result = rows(&table(), readings, now);
        assert_eq!(result.len(), 1);
        result.remove(0)
    }

    fn no_computation(row: &Row) {
        assert_eq!(row.gone, None);
        assert_eq!(row.projection, None);
        assert_eq!(row.spare, None);
        assert_eq!(row.word, None);
    }

    #[test]
    fn the_first_day_has_one_rate() {
        let now = START.plus(DAY / 2);
        let row = only(
            &[
                weekly("claude", DAY / 2, 7),
                weekly("claude", DAY / 2 - 3600, 1),
            ],
            now,
        );
        // Before the early threshold, even the single rate is withheld.
        assert_eq!(row.state, State::Early);
        let now = START.plus(DAY - 1);
        let row = only(
            &[weekly("claude", DAY - 1, 14), weekly("claude", DAY / 2, 1)],
            now,
        );
        assert_eq!(row.projection, Some(98));
    }

    #[test]
    fn a_day_of_readings_younger_than_an_hour_uses_the_window_s_rate() {
        let now = START.plus(5 * DAY);
        let row = only(
            &[
                weekly("claude", 5 * DAY - 3599, 69),
                weekly("claude", 5 * DAY, 70),
            ],
            now,
        );
        assert_eq!(row.projection, Some(98));
    }

    #[test]
    fn under_a_tenth_of_the_window_is_early() {
        let early = WEEK / 10 - 1;
        let row = only(&[weekly("claude", early, 10)], START.plus(early));
        assert_eq!(row.state, State::Early);
        assert_eq!(row.projection, None);
        assert_eq!(row.spare, None);
        assert_eq!(row.word.as_deref(), Some("early"));
        let row = only(&[weekly("claude", WEEK / 10, 10)], START.plus(WEEK / 10));
        assert_eq!(row.state, State::Fresh);
        assert_eq!(row.projection, Some(100));
    }

    #[test]
    fn the_bands_choose_the_word() {
        for (projection, word) in [
            (101, "over"),
            (98, "ahead"),
            (97, "on pace"),
            (90, "on pace"),
            (89, "behind"),
        ] {
            let row = only(&[weekly("claude", WEEK, projection)], START.plus(WEEK));
            assert_eq!(row.projection, Some(i64::from(projection)));
            assert_eq!(row.word.as_deref(), Some(word));
            assert_eq!(row.spare, Some(95 - i64::from(projection)));
        }
    }

    #[test]
    fn the_bands_and_target_come_from_the_table() {
        let mut table = table();
        table.target = 80;
        table.ahead = 85;
        table.behind = 75;
        let result = rows(&table, &[weekly("claude", WEEK, 86)], START.plus(WEEK));
        assert_eq!(result[0].word.as_deref(), Some("ahead"));
        assert_eq!(result[0].spare, Some(-6));
    }

    #[test]
    fn a_meter_within_another_has_its_own_word() {
        let row = only(&[weekly("claude:Fable", 5 * DAY, 70)], START.plus(5 * DAY));
        assert_eq!(row.label, "Fable");
        assert_eq!(row.state, State::Fresh);
        assert_eq!(row.percent, Some(70));
        assert_eq!(row.within.as_deref(), Some("claude"));
        assert_eq!(row.purpose.as_deref(), Some("design"));
        assert!((row.gone.unwrap() - 5.0 / 7.0).abs() < 1e-10);
        // Five days in at 70%, the pace carries it past the ahead band.
        assert_eq!(row.word.as_deref(), Some("ahead"));
        // Halfway with little used, it reads behind, as a top-level meter does:
        // the word is what lets the wake's sweep tell its room.
        let row = only(&[weekly("claude:Fable", WEEK / 2, 1)], START.plus(WEEK / 2));
        assert_eq!(row.word.as_deref(), Some("behind"));
        // Early in the window it is early, and over when it will pass its cap.
        let row = only(&[weekly("claude:Fable", DAY / 2, 1)], START.plus(DAY / 2));
        assert_eq!(row.state, State::Early);
        assert_eq!(row.word.as_deref(), Some("early"));
        let row = only(&[weekly("claude:Fable", 5 * DAY, 90)], START.plus(5 * DAY));
        assert_eq!(row.word.as_deref(), Some("over"));
    }

    #[test]
    fn it_still_adds_no_spare() {
        // Its share is part of the one it is within: the word is its own, but
        // it has no room to add beside that one's.
        for (elapsed, percent) in [(5 * DAY, 70), (WEEK / 2, 1), (5 * DAY, 90)] {
            let row = only(
                &[weekly("claude:Fable", elapsed, percent)],
                START.plus(elapsed),
            );
            assert_eq!(row.spare, None);
            assert_eq!(row.within.as_deref(), Some("claude"));
            assert_eq!(row.purpose.as_deref(), Some("design"));
        }
    }

    #[test]
    fn a_meter_within_another_follows_the_one_it_is_part_of() {
        let now = START.plus(5 * DAY);
        let result = rows(
            &table(),
            &[
                weekly("claude:Fable", 5 * DAY, 70),
                weekly("claude:Alpha", 5 * DAY, 70),
                weekly("claude", 5 * DAY, 70),
            ],
            now,
        );
        assert_eq!(
            result.iter().map(|r| r.meter.as_str()).collect::<Vec<_>>(),
            ["claude", "claude:Fable", "claude:Alpha"]
        );
        assert_eq!(result[2].within, None);
    }

    #[test]
    fn a_shorter_window_shows_only_over() {
        let now = START.plus(5 * DAY);
        for (percent, word) in [(49, None), (51, Some("over"))] {
            let result = rows(
                &table(),
                &[
                    weekly("claude", 5 * DAY, 70),
                    reading("claude:short", now, percent, now.plus(DAY / 2), DAY),
                ],
                now,
            );
            assert_eq!(result[1].projection, Some(i64::from(percent) * 2));
            assert_eq!(result[1].word.as_deref(), word);
        }
        let result = rows(
            &table(),
            &[
                weekly("claude", 5 * DAY, 70),
                reading("claude:short", now, 1, now.plus(DAY - 1), DAY),
            ],
            now,
        );
        assert_eq!(result[1].state, State::Early);
        assert_eq!(result[1].word, None);
    }

    #[test]
    fn the_longest_window_gets_the_bands_even_when_it_is_not_the_main_meter() {
        let now = START.plus(5 * DAY);
        let result = rows(
            &table(),
            &[
                weekly("claude:weekly", 5 * DAY, 70),
                reading("claude", now, 49, now.plus(DAY / 2), DAY),
            ],
            now,
        );
        assert_eq!(result[0].meter, "claude");
        assert_eq!(result[0].word, None);
        assert_eq!(result[1].word.as_deref(), Some("ahead"));
    }

    #[test]
    fn a_reset_moved_by_a_second_is_the_same_window() {
        let now = START.plus(5 * DAY);
        let row = only(
            &[
                reading("claude", now.plus(0), 70, START.plus(WEEK), WEEK),
                reading("claude", Utc(now.0 - DAY), 60, START.plus(WEEK + 1), WEEK),
            ],
            now,
        );
        assert_eq!(row.projection, Some(94));
    }

    #[test]
    fn a_reset_a_week_later_is_a_new_window() {
        let now = START.plus(5 * DAY);
        let row = only(
            &[
                reading("claude", Utc(now.0 - DAY), 99, START, WEEK),
                weekly("claude", 5 * DAY, 70),
            ],
            now,
        );
        assert_eq!(row.projection, Some(98));
    }

    #[test]
    fn reset_tolerance_is_sixty_seconds_inclusive() {
        let now = START.plus(5 * DAY);
        for (drift, expected) in [(60, 94), (61, 98)] {
            let row = only(
                &[
                    reading(
                        "claude",
                        Utc(now.0 - DAY),
                        60,
                        START.plus(WEEK + drift),
                        WEEK,
                    ),
                    weekly("claude", 5 * DAY, 70),
                ],
                now,
            );
            assert_eq!(row.projection, Some(expected));
        }
    }

    #[test]
    fn day_history_includes_exactly_twenty_four_hours_and_one_hour() {
        let now = START.plus(5 * DAY);
        let row = only(
            &[
                weekly("claude", 5 * DAY - 3600, 69),
                weekly("claude", 5 * DAY, 70),
            ],
            now,
        );
        assert_eq!(row.projection, Some(108));
        let row = only(
            &[
                weekly("claude", 4 * DAY - 1, 1),
                weekly("claude", 4 * DAY, 60),
                weekly("claude", 5 * DAY, 70),
            ],
            now,
        );
        assert_eq!(row.projection, Some(94));
        // At exactly the first day, both rates apply.
        let row = only(
            &[weekly("claude", DAY / 2, 1), weekly("claude", DAY, 14)],
            START.plus(DAY),
        );
        assert_eq!(row.projection, Some(134));
    }

    #[test]
    fn a_reading_older_than_two_hours_is_shown_as_of_its_time() {
        let at = START.plus(5 * DAY);
        let row = only(&[weekly("claude", 5 * DAY, 70)], at.plus(7201));
        assert_eq!(row.state, State::Old);
        assert_eq!(row.as_of, Some(at));
        assert_eq!(row.percent, Some(70));
        assert_eq!(row.resets_at, Some(START.plus(WEEK)));
        no_computation(&row);
        assert_eq!(
            only(&[weekly("claude", 5 * DAY, 70)], at.plus(7200)).state,
            State::Fresh
        );
    }

    #[test]
    fn a_fresh_run_with_an_old_gauge_is_fresh_and_a_stale_meter_within_another_is_old() {
        let at = START.plus(5 * DAY);
        let mut reading = weekly("claude", 5 * DAY, 70);
        if let Reading::Meter { gauge_at, .. } = &mut reading {
            *gauge_at = Some(START);
        }
        assert_eq!(only(&[reading], at).state, State::Fresh);
        let row = only(&[weekly("claude:Fable", 5 * DAY, 70)], at.plus(7201));
        assert_eq!(row.state, State::Old);
        no_computation(&row);
        let mut table = table();
        table.stale_hours = 3;
        assert_eq!(
            rows(&table, &[weekly("claude", 5 * DAY, 70)], at.plus(7201))[0].state,
            State::Fresh
        );
    }

    #[test]
    fn a_failure_after_good_readings_shows_the_last_as_of_and_the_kind() {
        let at = START.plus(5 * DAY);
        let history = [
            weekly("claude", 5 * DAY, 70),
            failure(at.plus(600), "unauthorized"),
            failure(at.plus(7201), "unreachable"),
        ];
        let row = only(&history, at.plus(7201));
        assert_eq!(row.state, State::Old);
        assert_eq!(row.as_of, Some(at));
        assert_eq!(
            row.failure,
            Some(Failure {
                kind: "unreachable".into(),
                since: at.plus(600)
            })
        );
        no_computation(&row);
        let row = only(&history[..2], at.plus(600));
        assert_eq!(row.state, State::Fresh);
        assert_eq!(row.projection, Some(98));
        assert_eq!(row.failure.unwrap().kind, "unauthorized");
    }

    #[test]
    fn a_success_ends_the_failure_streak_and_each_provider_row_gets_the_next() {
        let at = START.plus(5 * DAY);
        let history = [
            failure(at, "shape"),
            weekly("claude:Fable", 5 * DAY + 1, 70),
            weekly("claude", 5 * DAY + 1, 70),
            failure(at.plus(2), "unauthorized"),
        ];
        let result = rows(&table(), &history, at.plus(3));
        assert_eq!(result.len(), 2);
        for row in result {
            assert_eq!(
                row.failure,
                Some(Failure {
                    kind: "unauthorized".into(),
                    since: at.plus(2)
                })
            );
        }
        for row in rows(&table(), &history[..3], at.plus(3)) {
            assert_eq!(row.failure, None);
        }
    }

    #[test]
    fn a_meter_never_read_is_missing() {
        let row = only(&[], START);
        assert_eq!(row.state, State::Missing);
        assert_eq!(row.meter, "claude");
        assert_eq!(row.percent, None);
        assert_eq!(row.as_of, None);
        assert_eq!(row.failure, None);
        no_computation(&row);
    }

    #[test]
    fn a_provider_with_only_failures_is_missing_with_the_kind() {
        let row = only(
            &[
                failure(START, "no-credentials"),
                failure(START.plus(1), "shape"),
            ],
            START.plus(1),
        );
        assert_eq!(row.state, State::Missing);
        assert_eq!(
            row.failure,
            Some(Failure {
                kind: "shape".into(),
                since: START
            })
        );
        no_computation(&row);
    }

    #[test]
    fn a_reader_none_is_no_gauge() {
        let mut table = table();
        table.providers.get_mut("claude").unwrap().reader = "none".into();
        let result = rows(&table, &[], START);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].state, State::NoGauge);
        assert_eq!(result[0].percent, None);
        no_computation(&result[0]);
    }

    #[test]
    fn a_reading_without_reset_or_window_has_no_computation() {
        let now = START.plus(5 * DAY);
        for (reset, window) in [
            (None, Some(WEEK)),
            (Some(START.plus(WEEK)), None),
            (Some(START.plus(WEEK)), Some(0)),
        ] {
            let mut reading = weekly("claude", 5 * DAY, 0);
            if let Reading::Meter {
                resets_at,
                window_seconds,
                ..
            } = &mut reading
            {
                *resets_at = reset;
                *window_seconds = window;
            }
            let row = only(&[reading], now);
            assert_eq!(row.state, State::Fresh);
            assert_eq!(row.percent, Some(0));
            assert_eq!(row.resets_at, reset);
            no_computation(&row);
        }
    }

    fn gauged(meter: &str, elapsed: u64, gauge: u64, percent: u32) -> Reading {
        let mut reading = weekly(meter, elapsed, percent);
        if let Reading::Meter { gauge_at, .. } = &mut reading {
            *gauge_at = Some(START.plus(gauge));
        }
        reading
    }

    /// Claude's weekly meter as a gauge that gives no time of its own.
    fn undated(elapsed: u64, percent: u32) -> Reading {
        let mut reading = weekly("claude", elapsed, percent);
        if let Reading::Meter { gauge_at, .. } = &mut reading {
            *gauge_at = None;
        }
        reading
    }

    fn only_now(history: &[Reading], live: &[Reading], now: Utc) -> Row {
        let mut result = current(&table(), history, live, now);
        assert_eq!(result.len(), 1);
        result.remove(0)
    }

    #[test]
    fn the_card_s_reading_of_now_is_worked_against_now() {
        // The record's newest reading is a day old; the card's own, taken
        // now, is the meter now, and the day's rate runs between the two.
        let now = START.plus(5 * DAY);
        let row = only_now(
            &[weekly("claude", 4 * DAY, 60)],
            &[gauged("claude", 5 * DAY, 5 * DAY, 70)],
            now,
        );
        assert_eq!(row.state, State::Fresh);
        assert_eq!(row.as_of, Some(now));
        assert_eq!(row.percent, Some(70));
        assert_eq!(row.projection, Some(94));
        assert_eq!(row.spare, Some(1));
    }

    #[test]
    fn no_recorded_reading_is_the_meter_now_however_recent() {
        // The record's rule held a reading of 19:01 current at 19:46; the
        // card holds none of the record's current, even one a second old.
        let at = START.plus(5 * DAY);
        let history = [gauged("claude", 5 * DAY, 5 * DAY, 70)];
        assert_eq!(only(&history, at.plus(NOW_SECONDS + 1)).state, State::Fresh);
        for now in [at, at.plus(1), at.plus(NOW_SECONDS + 1)] {
            let row = only_now(&history, &[], now);
            assert_eq!(row.state, State::Old);
            assert_eq!(row.as_of, Some(at));
            assert_eq!(row.percent, Some(70));
            no_computation(&row);
        }
    }

    #[test]
    fn the_card_judges_a_live_reading_by_its_gauge_s_time_not_its_run_s() {
        // A run now that finds Codex's newest report an hour old reads the
        // meter as it was an hour ago.
        let now = START.plus(5 * DAY);
        let row = only_now(&[], &[gauged("claude", 5 * DAY, 5 * DAY - 3600, 70)], now);
        assert_eq!(row.state, State::Old);
        assert_eq!(row.as_of, Some(START.plus(5 * DAY - 3600)));
        no_computation(&row);
        // Within the limit the window's figures are worked at the gauge's time.
        let row = only_now(&[], &[gauged("claude", 5 * DAY, 5 * DAY - 60, 70)], now);
        assert_eq!(row.state, State::Fresh);
        assert_eq!(row.as_of, Some(START.plus(5 * DAY - 60)));
        assert!((row.gone.unwrap() - (5.0 * 86_400.0 - 60.0) / WEEK as f64).abs() < 1e-10);
        // A gauge from ahead of the card's time by more is not now either.
        let row = only_now(
            &[],
            &[gauged("claude", 5 * DAY, 5 * DAY + NOW_SECONDS + 1, 70)],
            now,
        );
        assert_eq!(row.state, State::Old);
        // A live gauge that gives no time is from no known time.
        let row = only_now(&[], &[undated(5 * DAY, 70)], now);
        assert_eq!(row.state, State::Old);
        assert_eq!(row.as_of, None);
        no_computation(&row);
    }

    #[test]
    fn a_live_reading_of_a_window_that_has_reset_since_is_not_the_meter_now() {
        let reset = START.plus(WEEK);
        let row = only_now(
            &[],
            &[gauged("claude", WEEK + 60, WEEK - 60, 99)],
            reset.plus(60),
        );
        assert_eq!(row.state, State::Old);
        assert_eq!(row.as_of, Some(START.plus(WEEK - 60)));
        no_computation(&row);
        // Nor is one with no reset, such as the zero Codex's reader gives a
        // window that has reset since its last report: it is from its time.
        let mut empty = gauged("claude", WEEK + 60, WEEK, 0);
        if let Reading::Meter { resets_at, .. } = &mut empty {
            *resets_at = None;
        }
        let row = only_now(&[], &[empty], reset.plus(60));
        assert_eq!(row.state, State::Old);
        assert_eq!(row.as_of, Some(reset));
    }

    #[test]
    fn a_gauge_at_or_past_its_window_s_reset_is_not_the_meter_now() {
        // A gauge's clock a minute ahead of the card's, past a reset still
        // to come by the card's: the reading is of a window gone.
        let now = START.plus(WEEK - 30);
        let row = only_now(&[], &[gauged("claude", WEEK - 30, WEEK + 30, 99)], now);
        assert_eq!(row.state, State::Old);
        no_computation(&row);
    }

    #[test]
    fn a_recorded_reading_with_no_gauge_time_is_from_no_known_time() {
        // Codex's reader takes a report with no time of its own; the record
        // keeps it undated, and the card neither shows the meter's run's time
        // for it nor draws the day's rate from it.
        let now = START.plus(5 * DAY);
        let row = only_now(&[undated(4 * DAY, 60)], &[failure(now, "timeout")], now);
        assert_eq!(row.state, State::Old);
        assert_eq!(row.as_of, None);
        let row = only_now(
            &[undated(4 * DAY + DAY / 2, 69)],
            &[gauged("claude", 5 * DAY, 5 * DAY, 70)],
            now,
        );
        let alone = only_now(&[], &[gauged("claude", 5 * DAY, 5 * DAY, 70)], now);
        assert_eq!(row.state, State::Fresh);
        assert_eq!(row.projection, alone.projection);
    }

    #[test]
    fn an_old_reading_of_a_meter_the_read_left_out_takes_no_word_from_one_it_gave() {
        // The record's month-old reading of a meter within Claude has a
        // window longer than the one the card reads now.
        let now = START.plus(5 * DAY);
        let longer = reading(
            "claude:Fable",
            START.plus(DAY),
            20,
            START.plus(WEEK + DAY),
            WEEK + DAY,
        );
        let rows = current(
            &table(),
            &[longer],
            &[gauged("claude", 5 * DAY, 5 * DAY, 70)],
            now,
        );
        let claude = rows.iter().find(|row| row.meter == "claude").unwrap();
        assert_eq!(claude.state, State::Fresh);
        assert!(claude.word.is_some(), "{claude:?}");
        let fable = rows.iter().find(|row| row.meter == "claude:Fable").unwrap();
        assert_eq!(fable.state, State::Old);
    }

    #[test]
    fn a_read_that_is_the_first_to_fail_fails_as_of_the_card_s_time() {
        // The read was started seconds before the card was put together.
        let now = START.plus(5 * DAY);
        let row = only_now(
            &[gauged("claude", 4 * DAY, 4 * DAY, 60)],
            &[failure(START.plus(5 * DAY - 10), "timeout")],
            now,
        );
        assert_eq!(row.failure.map(|failure| failure.since), Some(now));
    }

    #[test]
    fn a_read_that_fails_now_shows_the_record_s_last_as_of_its_time_and_the_failure() {
        let at = START.plus(5 * DAY);
        // The live failure stands whatever the record holds, even a good
        // reading of the same second.
        for now in [at, at.plus(3600)] {
            let row = only_now(
                &[gauged("claude", 5 * DAY, 5 * DAY, 70)],
                &[failure(now, "timeout")],
                now,
            );
            assert_eq!(row.state, State::Old);
            assert_eq!(row.as_of, Some(at));
            assert_eq!(
                row.failure,
                Some(Failure {
                    kind: "timeout".into(),
                    since: now
                })
            );
            no_computation(&row);
        }
        // A failure the meter recorded since its last reading is where the
        // failure began.
        let now = at.plus(3600);
        let row = only_now(
            &[
                weekly("claude", 5 * DAY, 70),
                failure(at.plus(600), "unreachable"),
            ],
            &[failure(now, "timeout")],
            now,
        );
        assert_eq!(
            row.failure,
            Some(Failure {
                kind: "timeout".into(),
                since: at.plus(600)
            })
        );
    }

    #[test]
    fn a_live_reading_clears_the_record_s_failure_and_a_meter_it_omits_is_old() {
        let at = START.plus(5 * DAY);
        let now = at.plus(3600);
        let mut table = table();
        table.meters.clear();
        let result = current(
            &table,
            &[
                weekly("claude", 5 * DAY, 70),
                gauged("claude:Fable", 5 * DAY, 5 * DAY, 40),
                failure(at.plus(600), "unreachable"),
            ],
            &[gauged("claude", 5 * DAY + 3600, 5 * DAY + 3600, 72)],
            now,
        );
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].state, State::Fresh);
        assert_eq!(result[0].percent, Some(72));
        assert_eq!(result[0].failure, None);
        assert_eq!(result[1].meter, "claude:Fable");
        assert_eq!(result[1].state, State::Old);
        assert_eq!(result[1].as_of, Some(at));
        no_computation(&result[1]);
    }

    #[test]
    fn a_snapshot_s_point_does_not_swing_the_projection() {
        // agy answers from one of two snapshots; a point between two reads an
        // hour apart moves the projection by about that point, not by tens.
        let now = START.plus(5 * DAY);
        let history = [gauged("claude", 5 * DAY - 3600, 5 * DAY - 3600, 70)];
        let low = only_now(&history, &[gauged("claude", 5 * DAY, 5 * DAY, 70)], now);
        let high = only_now(&history, &[gauged("claude", 5 * DAY, 5 * DAY, 71)], now);
        assert_eq!(low.projection, Some(98));
        assert_eq!(high.projection, Some(99));
    }

    #[test]
    fn the_card_draws_the_day_s_rate_across_twelve_hours_at_least() {
        let now = START.plus(5 * DAY);
        let live = [gauged("claude", 5 * DAY, 5 * DAY, 70)];
        let at = |seconds| [gauged("claude", seconds, seconds, 69)];
        let row = only_now(&at(5 * DAY - DAY_RATE_SECONDS), &live, now);
        assert_eq!(row.projection, Some(86));
        let row = only_now(&at(5 * DAY - DAY_RATE_SECONDS + 1), &live, now);
        assert_eq!(row.projection, Some(98));
        // A reading below the record's is its own error, not a fall in use.
        let history = [gauged("claude", 4 * DAY, 4 * DAY, 71)];
        let row = only_now(&history, &live, now);
        assert_eq!(row.projection, Some(84));
    }

    #[test]
    fn rows_follow_provider_order_with_the_main_meter_first_and_latest_run_selected() {
        let mut table = table();
        table.providers.insert(
            "codex".into(),
            super::super::table::Provider {
                reader: "codex-session-files".into(),
                socket: None,
                label: None,
            },
        );
        let now = START.plus(5 * DAY);
        let history = [
            weekly("codex:secondary", 5 * DAY, 70),
            weekly("claude:Fable", 5 * DAY, 70),
            weekly("codex", 5 * DAY, 70),
            weekly("claude", 5 * DAY, 70),
            weekly("claude", 4 * DAY, 60),
        ];
        let result = rows(&table, &history, now);
        assert_eq!(
            result.iter().map(|r| r.meter.as_str()).collect::<Vec<_>>(),
            ["claude", "claude:Fable", "codex", "codex:secondary"]
        );
        assert_eq!(result[0].percent, Some(70));
        assert_eq!(result[0].projection, Some(94));
    }
}

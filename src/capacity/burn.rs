//! Each meter's burn, worked from its readings: the record's alone for the
//! wake and the route tool, and for the card its own live readings, with the
//! record's as their history.

use crate::clock::Utc;

use super::readings::Reading;
use super::table::{Table, provider_of};

/// How far from the card's time a live reading's gauge may be and still be
/// the meter as it is now. A gauge answers within seconds of its read;
/// Codex's is the newest report in its session files, which a running
/// session renews within minutes.
pub const NOW_SECONDS: u64 = 300;

/// The least time the last day's use is drawn across. A reading is exact to
/// about a point (agy answers from one of two snapshots about half a point
/// apart, and percents are whole), and across an hour a point's error would
/// move a forecast by tens of points.
const DAY_RATE_SECONDS: u64 = 12 * 3600;

/// The most a meter falls between two readings by their own error. A greater
/// fall inside one window is a reset pressed there.
const READING_ERROR: u32 = 2;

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
    pub forecast: Option<Forecast>,
    /// The meter this one is part of, when the table declares it within one.
    pub within: Option<String>,
    /// The one use the city puts a meter within another to.
    pub purpose: Option<String>,
    /// The window is shorter than a day.
    pub short: bool,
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

/// Where the last day's use leads, if it went on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forecast {
    /// The meter is used up at this time, before its reset.
    UsedUp(Utc),
    /// These points are left unused at its reset.
    Unused(u32),
}

impl Row {
    /// The points left.
    pub fn left(&self) -> Option<u32> {
        self.percent.map(|percent| 100_u32.saturating_sub(percent))
    }

    /// The reset until which the meter is used up. It holds however old the
    /// reading is, since use does not fall before the reset: Codex reports
    /// nothing while nobody runs it.
    pub fn used_up(&self, now: Utc) -> Option<Utc> {
        self.resets_at
            .filter(|reset| *reset > now && self.left() == Some(0))
    }
}

/// What a provider's account can still take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Room {
    /// The points left, and the reset they last until, where it is known.
    Left(u32, Option<Utc>),
    UsedUp(Utc),
    /// A meter has no reading, or none recent enough to go by.
    Unread,
}

/// The name of the account, and so of its meter, that a provider's work is
/// drawn from: Antigravity is the provider that runs on Gemini's.
pub fn account(provider: &str) -> &str {
    match provider {
        "antigravity" => "gemini",
        other => other,
    }
}

/// A provider's room: the least its account's meters have left. A short window
/// within a meter stops all its work once used up; a longer one, such as one
/// model's share, does not.
pub fn room(rows: &[Row], provider: &str, now: Utc) -> Room {
    let own = || {
        rows.iter().filter(|row| {
            provider_of(&row.meter) == account(provider) && (row.within.is_none() || row.short)
        })
    };
    if let Some(until) = own().filter_map(|row| row.used_up(now)).max() {
        return Room::UsedUp(until);
    }
    let whole: Vec<_> = own().filter(|row| row.within.is_none()).collect();
    if whole.iter().any(|row| {
        row.state != State::Fresh
            || row.resets_at.is_some_and(|reset| reset <= now)
            || row.left() == Some(0)
    }) {
        return Room::Unread;
    }
    whole
        .iter()
        .filter_map(|row| Some((row.left()?, row.resets_at)))
        .min()
        .map_or(Room::Unread, |(left, until)| Room::Left(left, until))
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
                let mut row = burn(table, readings, meter, now, age);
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
        forecast: None,
        within: None,
        purpose: None,
        short: false,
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

fn burn(table: &Table, readings: &[Reading], meter: Meter<'_>, now: Utc, age: Age) -> Row {
    let mut row = empty_row(meter.meter);
    let within = table.meters.get(meter.meter);
    row.within = within.map(|part| part.within.clone());
    row.purpose = within.and_then(|part| part.purpose.clone());
    row.short = meter.window.is_some_and(|window| window < 86_400);
    row.state = State::Fresh;
    row.percent = Some(meter.percent);
    row.resets_at = meter.reset;
    row.as_of = meter.when;
    // Nothing is forecast from a reading that is not current against now.
    let current = meter.current(table, now, age);
    let Some(when) = meter.when.filter(|_| current) else {
        row.state = State::Old;
        return row;
    };
    row.forecast = meter
        .reset
        .and_then(|reset| forecast(readings, &meter, when, reset, age));
    row
}

/// Where the use of the day before `when` leads by `reset`: drawn from the
/// window's oldest reading in that day, or, where a reset was pressed since,
/// from the first reading after it.
fn forecast(
    readings: &[Reading],
    meter: &Meter<'_>,
    when: Utc,
    reset: Utc,
    age: Age,
) -> Option<Forecast> {
    let remaining = reset.0.checked_sub(when.0)?;
    let mut day: Vec<(Utc, u32)> = readings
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
        .collect();
    day.sort_by_key(|(then, _)| *then);
    day.push((when, meter.percent));
    let start = day
        .windows(2)
        .rposition(|pair| pair[0].1 > pair[1].1 + READING_ERROR)
        .map_or(0, |fall| fall + 1);
    let (then, percent) = day[start];
    let span = when.0 - then.0;
    let left = 100_u32.saturating_sub(meter.percent);
    if span < DAY_RATE_SECONDS || left == 0 {
        return None;
    }
    let used = u64::from(meter.percent.saturating_sub(percent));
    Some(if used * remaining > u64::from(left) * span {
        Forecast::UsedUp(when.plus(u64::from(left) * span / used))
    } else {
        let more = (used * remaining) as f64 / span as f64;
        Forecast::Unused((f64::from(left) - more).round() as u32)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400;
    const WEEK: u64 = 7 * DAY;
    const START: Utc = Utc(1_790_000_000);

    fn table() -> Table {
        toml::from_str(
            r#"
dir = "unused"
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
        assert_eq!(row.forecast, None);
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
    fn a_reset_moved_by_a_second_is_the_same_window() {
        let now = START.plus(5 * DAY);
        let row = only(
            &[
                reading("claude", now.plus(0), 70, START.plus(WEEK), WEEK),
                reading("claude", Utc(now.0 - DAY), 60, START.plus(WEEK + 1), WEEK),
            ],
            now,
        );
        assert_eq!(row.forecast, Some(Forecast::Unused(10)));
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
        assert_eq!(row.forecast, None);
    }

    #[test]
    fn reset_tolerance_is_sixty_seconds_inclusive() {
        let now = START.plus(5 * DAY);
        for (drift, expected) in [(60, Some(Forecast::Unused(10))), (61, None)] {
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
            assert_eq!(row.forecast, expected);
        }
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
    fn a_reading_without_a_reset_has_no_computation_and_no_room_once_full() {
        let now = START.plus(5 * DAY);
        for (percent, expected) in [(0, Room::Left(100, None)), (100, Room::Unread)] {
            let mut reading = weekly("claude", 5 * DAY, percent);
            if let Reading::Meter { resets_at, .. } = &mut reading {
                *resets_at = None;
            }
            let row = only(&[reading], now);
            assert_eq!(row.state, State::Fresh);
            assert_eq!(row.percent, Some(percent));
            no_computation(&row);
            assert_eq!(room(&[row], "claude", now), expected);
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
        assert_eq!(row.forecast, Some(Forecast::Unused(10)));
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
        let row = only_now(&[], &[gauged("claude", 5 * DAY, 5 * DAY - 60, 70)], now);
        assert_eq!(row.state, State::Fresh);
        assert_eq!(row.as_of, Some(START.plus(5 * DAY - 60)));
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
        assert_eq!(row.state, State::Fresh);
        assert_eq!(row.forecast, None);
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
        assert_eq!(result[0].forecast, Some(Forecast::Unused(10)));
    }

    #[test]
    fn the_last_day_s_use_says_when_the_meter_is_used_up_or_what_it_leaves() {
        let now = START.plus(5 * DAY);
        let live = [gauged("claude", 5 * DAY, 5 * DAY, 70)];
        // Two days are left. A reading more than a day old says nothing of the
        // last day, and one under twelve hours old is too near to draw from.
        for (ago, percent, expected) in [
            (DAY, 60, Some(Forecast::Unused(10))),
            (DAY, 40, Some(Forecast::UsedUp(now.plus(DAY)))),
            // Used up at the reset itself is not before it.
            (DAY, 55, Some(Forecast::Unused(0))),
            (DAY + 1, 40, None),
            (DAY_RATE_SECONDS, 69, Some(Forecast::Unused(26))),
            (DAY_RATE_SECONDS - 1, 69, None),
            // A point's fall is a reading's error.
            (DAY, 71, Some(Forecast::Unused(30))),
        ] {
            let then = 5 * DAY - ago;
            let row = only_now(&[gauged("claude", then, then, percent)], &live, now);
            assert_eq!(row.forecast, expected, "{percent}% {ago}s ago");
        }
    }

    #[test]
    fn use_counts_from_a_reset_pressed_inside_the_window() {
        // 97% before the press and 2% after it: 48 points in 21 hours since.
        let now = START.plus(5 * DAY);
        let hours = |ago: u64, percent| {
            let then = 5 * DAY - ago * 3600;
            gauged("claude", then, then, percent)
        };
        let live = [hours(0, 50)];
        let row = only_now(&[hours(22, 97), hours(21, 2), hours(10, 20)], &live, now);
        assert_eq!(
            row.forecast,
            Some(Forecast::UsedUp(now.plus(50 * 21 * 3600 / 48)))
        );
        // Too soon after it there is no forecast, not one from before it.
        let row = only_now(&[hours(20, 90), hours(3, 40)], &live, now);
        assert_eq!(row.forecast, None);
    }

    fn at(text: &str) -> Utc {
        Utc::parse(text).unwrap()
    }

    /// The city's three accounts, as the meter read them at `now`.
    fn accounts(now: Utc, claude: u32, codex: u32, gemini: u32, five_hour: u32) -> Vec<Row> {
        let table: Table = toml::from_str(
            r#"
dir = "unused"
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2
classes = {}
groups = {}
providers = { claude = { reader = "none" }, codex = { reader = "none" }, gemini = { reader = "none" }, antigravity = { reader = "none" } }
[meters."claude:Fable"]
within = "claude"
use = "design"
[meters."gemini:Five-hour"]
within = "gemini"
"#,
        )
        .unwrap();
        let friday = at("2026-12-25T14:00:00Z");
        rows(
            &table,
            &[
                reading("claude", now, claude, friday, WEEK),
                reading("claude:Fable", now, 100, friday, WEEK),
                reading("codex", now, codex, at("2026-12-26T21:57:26Z"), WEEK),
                reading("gemini", now, gemini, at("2026-12-29T04:42:02Z"), WEEK),
                reading("gemini:Five-hour", now, five_hour, now.plus(3600), 5 * 3600),
            ],
            now,
        )
    }

    #[test]
    fn a_provider_s_room_is_what_its_account_has_left() {
        let now = at("2026-12-23T05:43:31Z");
        let gemini = Some(at("2026-12-29T04:42:02Z"));
        let rows = accounts(now, 9, 69, 40, 11);
        // One model's share used up does not stop the others.
        assert!(matches!(room(&rows, "claude", now), Room::Left(91, _)));
        assert!(matches!(room(&rows, "codex", now), Room::Left(31, _)));
        assert_eq!(room(&rows, "antigravity", now), Room::Left(60, gemini));
        // The five hours used up stop all of it until they are over.
        let rows = accounts(now, 9, 69, 40, 100);
        assert_eq!(
            room(&rows, "antigravity", now),
            Room::UsedUp(now.plus(3600))
        );
        // A reading three hours old is no room to go by, but a meter used up
        // stays so until its reset, past which nothing is known.
        let rows = accounts(now, 9, 100, 40, 11);
        let rows = |later| {
            let mut rows = rows.clone();
            for row in &mut rows {
                row.state = State::Old;
            }
            (room(&rows, "claude", later), room(&rows, "codex", later))
        };
        let reset = at("2026-12-26T21:57:26Z");
        assert_eq!(
            rows(now.plus(3 * 3600)),
            (Room::Unread, Room::UsedUp(reset))
        );
        assert_eq!(rows(reset), (Room::Unread, Room::Unread));
    }
}

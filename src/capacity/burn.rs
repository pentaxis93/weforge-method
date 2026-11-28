//! Each meter's burn, worked from recorded readings alone.

use crate::clock::Utc;

use super::readings::Reading;
use super::table::Table;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Fresh,
    Early,
    Old,
    Missing,
    NoGauge,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// The newest failure kind and the first failed run after the last success.
pub struct Failure {
    pub kind: String,
    pub since: Utc,
}

#[derive(Debug, Clone, PartialEq)]
/// Facts for the card; absent values are withheld rather than estimated.
pub struct Row {
    pub label: String,
    pub meter: String,
    pub state: State,
    pub percent: Option<u32>,
    /// Fraction of the window elapsed at the run, from zero to one.
    pub gone: Option<f64>,
    pub projection: Option<i64>,
    pub spare: Option<i64>,
    pub word: Option<String>,
    /// The meter this one is part of, when the table declares it within one.
    pub within: Option<String>,
    /// The one use the city puts a meter within another to.
    pub purpose: Option<String>,
    pub resets_at: Option<Utc>,
    /// The successful meter run's time, independent of the gauge's timestamp.
    pub as_of: Option<Utc>,
    pub failure: Option<Failure>,
}

/// Return each observed meter and a fallback for a provider with no readings.
/// Provider order comes from the table; its main meter precedes scoped meters,
/// and a meter within another follows the one it is part of.
/// Previously observed providers absent from the table follow in name order.
pub fn rows(table: &Table, readings: &[Reading], now: Utc) -> Vec<Row> {
    let mut providers: Vec<&str> = table.providers.keys().map(String::as_str).collect();
    let extra: std::collections::BTreeSet<_> = readings
        .iter()
        .filter_map(|reading| {
            let provider = match reading {
                Reading::Meter { provider, .. } | Reading::Failure { provider, .. } => provider,
            };
            (!table.providers.contains_key(provider)).then_some(provider.as_str())
        })
        .collect();
    providers.extend(extra);
    let mut result = Vec::new();
    for provider in providers {
        let mut meters = std::collections::BTreeMap::<&str, Meter>::new();
        for reading in readings {
            if let Reading::Meter {
                at,
                provider: owner,
                meter,
                percent,
                resets_at,
                window_seconds,
                ..
            } = reading
                && owner == provider
            {
                let value = Meter {
                    at: *at,
                    meter,
                    percent: *percent,
                    reset: *resets_at,
                    window: *window_seconds,
                };
                if meters.get(meter.as_str()).is_none_or(|old| old.at <= *at) {
                    meters.insert(meter, value);
                }
            }
        }
        let last_good = meters.values().map(|meter| meter.at).max();
        let failure = provider_failure(provider, readings, last_good);
        let longest = meters.values().filter_map(|meter| meter.window).max();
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
                let mut row = burn(table, readings, meter, longest, now);
                row.failure = failure.clone();
                result.push(row);
            }
        }
    }
    result
}

#[derive(Clone, Copy)]
struct Meter<'a> {
    at: Utc,
    meter: &'a str,
    percent: u32,
    reset: Option<Utc>,
    window: Option<u64>,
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
    }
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

fn burn(
    table: &Table,
    readings: &[Reading],
    meter: Meter<'_>,
    longest: Option<u64>,
    now: Utc,
) -> Row {
    let mut row = empty_row(meter.meter);
    let within = table.meters.get(meter.meter);
    row.within = within.map(|part| part.within.clone());
    row.purpose = within.and_then(|part| part.purpose.clone());
    row.state = State::Fresh;
    row.percent = Some(meter.percent);
    row.resets_at = meter.reset;
    row.as_of = Some(meter.at);
    if now.0.saturating_sub(meter.at.0) > table.stale_hours.saturating_mul(3600) {
        row.state = State::Old;
        return row;
    }
    let (Some(reset), Some(window)) = (meter.reset, meter.window) else {
        return row;
    };
    if window == 0 {
        return row;
    }
    let Some(start) = reset.0.checked_sub(window) else {
        return row;
    };
    let Some(elapsed) = meter.at.0.checked_sub(start) else {
        return row;
    };
    let Some(remaining) = reset.0.checked_sub(meter.at.0) else {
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
    let oldest = readings
        .iter()
        .filter_map(|reading| match reading {
            Reading::Meter {
                at,
                meter: name,
                percent,
                resets_at: Some(old_reset),
                ..
            } if name == meter.meter
                && old_reset.0.abs_diff(reset.0) <= 60
                && at.0 >= meter.at.0.saturating_sub(86_400)
                && *at <= meter.at =>
            {
                Some((*at, *percent))
            }
            _ => None,
        })
        .min_by_key(|(at, _)| *at);
    let day_rate = match oldest {
        Some((at, percent)) if elapsed >= 86_400 && meter.at.0 - at.0 >= 3600 => {
            (f64::from(meter.percent) - f64::from(percent)) / (meter.at.0 - at.0) as f64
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
            gauge_at: None,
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

    #[test]
    fn rows_follow_provider_order_with_the_main_meter_first_and_latest_run_selected() {
        let mut table = table();
        table.providers.insert(
            "codex".into(),
            super::super::table::Provider {
                reader: "codex-session-files".into(),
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

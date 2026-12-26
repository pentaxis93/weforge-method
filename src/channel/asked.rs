//! What was asked of the operator: the proposals in the city's store, counted
//! over a window of days and the window before it. It reads the record and the
//! stamps the channel already writes, and writes nothing. What a record or a
//! stamp does not say is counted as not stated, never as none.

use std::collections::{BTreeMap, BTreeSet};

use super::message::{Need, Proposal, names_a_relative_day};
use super::store::Row;
use super::{DELIVERED_BY, PINGED_AT, PROPOSAL, REMINDED_AT, SENT_AT};
use crate::clock::Utc;

const DAY_SECS: u64 = 24 * 60 * 60;

/// The statuses in which a proposal is still open.
const OPEN: [&str; 3] = ["open", "in_progress", "blocked"];

/// A window of `days` days in seconds; none for no day at all, or where the two
/// windows that end at `now` would start before the clock does.
pub fn window(days: u64, now: Utc) -> Option<u64> {
    let secs = days.checked_mul(DAY_SECS)?;
    (secs > 0 && secs.checked_mul(2)? <= now.0).then_some(secs)
}

/// A question asked of each proposal, which its record may not answer.
#[derive(Default)]
struct Tally {
    yes: usize,
    not_stated: usize,
}

impl Tally {
    fn add(&mut self, answer: Option<bool>) {
        match answer {
            Some(yes) => self.yes += usize::from(yes),
            None => self.not_stated += 1,
        }
    }
}

/// The proposals made in one window.
#[derive(Default)]
struct Cohort {
    put: usize,
    words: usize,
    hands: usize,
    kind_not_stated: usize,
    minutes: u64,
    estimates: usize,
    minutes_not_stated: usize,
    rings: usize,
    in_conversation: usize,
    sent_back: Tally,
    day_words: Tally,
    lapsing: Tally,
    causes: BTreeMap<String, usize>,
    cause_not_stated: usize,
    /// The seconds from making to close of those closed.
    waits: Vec<u64>,
    /// Those closed whose close says no time at or after the making.
    waits_not_read: usize,
}

impl Cohort {
    fn count(&mut self, row: &Row, made: Utc) {
        let record: Option<Proposal> = row
            .meta_text(PROPOSAL)
            .and_then(|text| serde_json::from_str(&text).ok());
        let record = record.as_ref();
        self.put += 1;
        match record.map(Proposal::need) {
            Some(Need::Word) => self.words += 1,
            Some(Need::Hand) => self.hands += 1,
            None => self.kind_not_stated += 1,
        }
        match record.and_then(|record| record.takes_minutes) {
            Some(minutes) => {
                self.minutes += u64::from(minutes);
                self.estimates += 1;
            }
            None => self.minutes_not_stated += 1,
        }
        // A stamp with no deliverer is from before there was one to record,
        // and was the carrier's. A bead keeps only its latest reminder.
        if row.metadata.contains_key(PINGED_AT) {
            if row.meta_text(DELIVERED_BY).as_deref() == Some("conversation") {
                self.in_conversation += 1;
            } else {
                self.rings += 1;
            }
        }
        self.rings += usize::from(row.metadata.contains_key(REMINDED_AT));
        self.sent_back.add(
            record
                .and_then(|record| record.send_back.as_ref())
                .map(|text| !text.trim().is_empty()),
        );
        self.day_words.add(record.map(says_a_relative_day));
        let sent = row
            .meta_text(SENT_AT)
            .and_then(|text| Utc::parse(&text).ok());
        self.lapsing.add(
            record
                .and_then(|record| record.lapses_at)
                .zip(sent)
                .map(|(lapses, sent)| lapses.since(sent) < DAY_SECS as i64),
        );
        match record.and_then(|record| record.cause.clone()) {
            Some(cause) => *self.causes.entry(cause).or_default() += 1,
            None => self.cause_not_stated += 1,
        }
        if row.status == "closed" {
            let waited = match row.closed_at {
                Some(Ok(closed)) => u64::try_from(closed.since(made)).ok(),
                _ => None,
            };
            match waited {
                Some(waited) => self.waits.push(waited),
                None => self.waits_not_read += 1,
            }
        }
    }

    fn minutes_text(&self) -> Option<u64> {
        (self.estimates > 0).then_some(self.minutes)
    }

    /// Half and nine in ten of the waits, by nearest rank; of fewer than five,
    /// the longest.
    fn waited(&self) -> String {
        let mut waits = self.waits.clone();
        waits.sort_unstable();
        let count = waits.len();
        let rank = |percent: usize| span_up(waits[(count * percent).div_ceil(100) - 1]);
        match count {
            0 => "— · of 0 closed".to_string(),
            1..5 => format!("longest {} · of {count} closed", rank(100)),
            _ => format!(
                "half within {} · 9 in 10 within {} · of {count} closed",
                rank(50),
                rank(90)
            ),
        }
    }
}

/// Whether any prose the operator is shown names a relative day.
fn says_a_relative_day(record: &Proposal) -> bool {
    let choices = record
        .options
        .iter()
        .flat_map(|choice| [&choice.label, &choice.tradeoff]);
    [&record.proposal, &record.position]
        .into_iter()
        .chain(choices)
        .chain(&record.reason)
        .chain(&record.deadline_reason)
        .chain(&record.send_back)
        .any(|text| names_a_relative_day(text))
}

/// `secs` in the unit that reads shortest, `per` rounding what is left over.
fn span(secs: u64, per: fn(u64, u64) -> u64) -> String {
    if secs < 60 * 60 {
        format!("{} min", per(secs, 60))
    } else if secs < 2 * DAY_SECS {
        format!("{} h", per(secs, 60 * 60))
    } else {
        format!("{} days", per(secs, DAY_SECS))
    }
}

/// A time something took at most: rounded up.
fn span_up(secs: u64) -> String {
    span(secs, u64::div_ceil)
}

/// An age reached: rounded down.
fn span_down(secs: u64) -> String {
    span(secs, |secs, unit| secs / unit)
}

fn not_stated(current: usize, previous: usize) -> String {
    if current == 0 && previous == 0 {
        String::new()
    } else {
        format!(" · not stated {current} ({previous})")
    }
}

/// Each cause with its two counts, the most frequent of the window first.
fn causes(current: &Cohort, previous: &Cohort) -> String {
    let count = |cohort: &Cohort, cause: &str| cohort.causes.get(cause).copied().unwrap_or(0);
    let mut names: Vec<&String> = current
        .causes
        .keys()
        .chain(previous.causes.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    // Stable, so that causes with one count stay in the alphabet's order.
    names.sort_by_key(|name| std::cmp::Reverse(count(current, name)));
    let mut ranked: Vec<String> = names
        .iter()
        .map(|name| {
            format!(
                "{name} {} ({})",
                count(current, name),
                count(previous, name)
            )
        })
        .collect();
    if current.cause_not_stated + previous.cause_not_stated > 0 {
        ranked.push(format!(
            "not stated {} ({})",
            current.cause_not_stated, previous.cause_not_stated
        ));
    }
    if ranked.is_empty() {
        "—".to_string()
    } else {
        ranked.join(" · ")
    }
}

/// The proposals open at `now`, whenever they were made, and the age of the
/// oldest.
fn open_now(rows: &[Row], now: Utc) -> String {
    let open = || {
        rows.iter()
            .filter(|row| OPEN.contains(&row.status.as_str()))
    };
    let ages: Vec<u64> = open()
        .filter_map(|row| row.created_at.as_ref()?.as_ref().ok())
        .map(|made| u64::try_from(now.since(*made)).unwrap_or(0))
        .collect();
    let count = open().count();
    let mut text = count.to_string();
    if let Some(oldest) = ages.iter().max() {
        text.push_str(&format!(" · the oldest {}", span_down(*oldest)));
    }
    if count > ages.len() {
        text.push_str(&format!(" · age not known for {}", count - ages.len()));
    }
    text
}

/// The report on `rows` at `now`, its windows `window` seconds long
/// ([`window`]).
pub fn report(rows: &[Row], now: Utc, window: u64) -> String {
    let from = Utc(now.0 - window);
    let before = Utc(from.0 - window);
    let mut cohorts = [Cohort::default(), Cohort::default()];
    let mut undated = 0;
    for row in rows {
        let Some(Ok(made)) = row.created_at else {
            undated += 1;
            continue;
        };
        // Each window holds its first second and not its last.
        if before <= made && made < now {
            cohorts[usize::from(made < from)].count(row, made);
        }
    }
    let [c, p] = &cohorts;

    let days = window / DAY_SECS;
    let unit = if days == 1 { "day" } else { "days" };
    let current_minutes = c
        .minutes_text()
        .map_or_else(|| "—".to_string(), |minutes| format!("about {minutes}"));
    let previous_minutes = p
        .minutes_text()
        .map_or_else(|| "—".to_string(), |minutes| minutes.to_string());
    let mut waited = format!("{} ({})", c.waited(), p.waited());
    if c.waits_not_read + p.waits_not_read > 0 {
        waited.push_str(&format!(
            " · times not readable for {} ({})",
            c.waits_not_read, p.waits_not_read
        ));
    }
    let mut lines = vec![
        (
            "Put",
            format!(
                "{} ({}) · a word {} ({}) · your hand {} ({}){}",
                c.put,
                p.put,
                c.words,
                p.words,
                c.hands,
                p.hands,
                not_stated(c.kind_not_stated, p.kind_not_stated)
            ),
        ),
        (
            "Minutes",
            format!(
                "{current_minutes}, the city's estimate ({previous_minutes}){}",
                not_stated(c.minutes_not_stated, p.minutes_not_stated)
            ),
        ),
        (
            "Rings",
            format!(
                "at least {} ({}) · in conversation {} ({})",
                c.rings, p.rings, c.in_conversation, p.in_conversation
            ),
        ),
        (
            "Sent back",
            format!(
                "{} ({}){}",
                c.sent_back.yes,
                p.sent_back.yes,
                not_stated(c.sent_back.not_stated, p.sent_back.not_stated)
            ),
        ),
        (
            "Day words",
            format!(
                "{} ({}){}",
                c.day_words.yes,
                p.day_words.yes,
                not_stated(c.day_words.not_stated, p.day_words.not_stated)
            ),
        ),
        (
            "Lapsing",
            format!(
                "{} inside a day ({}){}",
                c.lapsing.yes,
                p.lapsing.yes,
                not_stated(c.lapsing.not_stated, p.lapsing.not_stated)
            ),
        ),
        ("Open now", open_now(rows, now)),
        ("Causes", causes(c, p)),
        ("City waited", waited),
    ];
    if undated > 0 {
        lines.push((
            "Gaps",
            format!("no readable time of making: {undated}, in neither window"),
        ));
    }

    let mut text = format!(
        "Asked of the operator · {days} {unit} to {} (the {days} before)\n",
        now.brief()
    );
    for (label, value) in lines {
        text.push_str(&format!("{label:<13}{value}\n"));
    }
    text
}

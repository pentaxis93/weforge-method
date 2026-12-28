//! UTC instants as seconds since the epoch, in the form bd writes.
//!
//! The civil calendar conversion is written here, by days from civil and back,
//! so that one format costs no dependency.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

/// The variable that fixes "now" for tests.
const NOW_VARIABLE: &str = "WEFORGE_NOW";

const SECONDS_PER_DAY: i64 = 86_400;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A time that could not be read, or a clock that could not be trusted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClockError(String);

impl fmt::Display for ClockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ClockError {}

/// An instant: whole seconds since 1970-01-01T00:00:00Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Utc(pub u64);

impl Utc {
    /// Read `YYYY-MM-DDTHH:MM:SSZ`, or the same with a fractional part before
    /// the `Z`, which is truncated.
    pub fn parse(text: &str) -> Result<Utc, ClockError> {
        let refuse = |why: &str| ClockError(format!("not a UTC time ({why}): {text:?}"));
        let bytes = text.as_bytes();
        let body = bytes
            .strip_suffix(b"Z")
            .ok_or_else(|| refuse("it must end in Z"))?;
        let (whole, fraction) = match body.iter().position(|&byte| byte == b'.') {
            Some(dot) => (&body[..dot], Some(&body[dot + 1..])),
            None => (body, None),
        };
        if let Some(digits) = fraction
            && (digits.is_empty() || !digits.iter().all(u8::is_ascii_digit))
        {
            return Err(refuse("the fraction must be digits"));
        }
        if whole.len() != 19
            || whole[4] != b'-'
            || whole[7] != b'-'
            || whole[10] != b'T'
            || whole[13] != b':'
            || whole[16] != b':'
        {
            return Err(refuse("expected YYYY-MM-DDTHH:MM:SS"));
        }
        let number = |from: usize, to: usize| -> Result<i64, ClockError> {
            let digits = &whole[from..to];
            if !digits.iter().all(u8::is_ascii_digit) {
                return Err(refuse("the date and time must be digits"));
            }
            Ok(digits
                .iter()
                .fold(0, |value, digit| value * 10 + i64::from(digit - b'0')))
        };
        let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
        let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
        if !(1..=12).contains(&month) {
            return Err(refuse("the month must be 1 to 12"));
        }
        if day < 1 || day > days_in_month(year, month) {
            return Err(refuse("no such day in that month"));
        }
        if hour > 23 || minute > 59 || second > 59 {
            return Err(refuse("no such time of day"));
        }
        let seconds = days_from_civil(year, month, day) * SECONDS_PER_DAY
            + hour * 3600
            + minute * 60
            + second;
        u64::try_from(seconds)
            .map(Utc)
            .map_err(|_| refuse("it is before the epoch"))
    }

    /// Read an HTTP date, `Thu, 12 Nov 2026 00:52:41 GMT`.
    pub fn parse_http_date(text: &str) -> Result<Utc, ClockError> {
        let refuse = || ClockError(format!("not an HTTP date: {text:?}"));
        let words: Vec<&str> = text.split_whitespace().collect();
        let [weekday, day, month, year, time, "GMT"] = words[..] else {
            return Err(refuse());
        };
        let month = MONTHS
            .iter()
            .position(|name| *name == month)
            .ok_or_else(refuse)?;
        if !weekday.ends_with(',') || day.len() != 2 {
            return Err(refuse());
        }
        Utc::parse(&format!("{year}-{:02}-{day}T{time}Z", month + 1)).map_err(|_| refuse())
    }

    /// The current instant: `WEFORGE_NOW` in `env` when it is set (a value
    /// that does not parse is an error, never the real clock), else the
    /// system clock.
    pub fn now(env: &HashMap<OsString, OsString>) -> Result<Utc, ClockError> {
        if let Some(value) = env.get(&OsString::from(NOW_VARIABLE)) {
            return value
                .to_str()
                .ok_or_else(|| ClockError(format!("{NOW_VARIABLE} is not text")))
                .and_then(Utc::parse)
                .map_err(|error| ClockError(format!("{NOW_VARIABLE}: {error}")));
        }
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| Utc(elapsed.as_secs()))
            .map_err(|error| ClockError(format!("the system clock is before the epoch: {error}")))
    }

    /// The instant as a reading names it, `Tue 29 Dec, 19:50Z`.
    pub fn brief(self) -> String {
        // 1970-01-01 was a Thursday.
        const WEEKDAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
        let seconds = self.0 as i64;
        let days = seconds.div_euclid(SECONDS_PER_DAY);
        let (_, month, day) = civil_from_days(days);
        let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
        format!(
            "{} {day} {}, {:02}:{:02}Z",
            WEEKDAYS[days.rem_euclid(7) as usize],
            MONTHS[month as usize - 1],
            of_day / 3600,
            of_day % 3600 / 60
        )
    }

    /// The weekday and the time of day, `Tue 19:50Z`.
    pub fn weekday_time(self) -> String {
        let brief = self.brief();
        format!("{} {}", &brief[..3], &brief[brief.len() - 6..])
    }

    /// The time of day alone, `19:50Z`.
    pub fn time_of_day(self) -> String {
        format!("{}Z", &self.to_string()[11..16])
    }

    /// This instant `secs` seconds later.
    pub fn plus(self, secs: u64) -> Utc {
        Utc(self.0.saturating_add(secs))
    }

    /// Seconds from `other` to this instant; negative when this is earlier.
    pub fn since(self, other: Utc) -> i64 {
        // Both are far below i64::MAX for any time that parses.
        self.0 as i64 - other.0 as i64
    }
}

impl serde::Serialize for Utc {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> serde::Deserialize<'de> for Utc {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Utc::parse(&text).map_err(serde::de::Error::custom)
    }
}

impl fmt::Display for Utc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let seconds = self.0 as i64;
        let (year, month, day) = civil_from_days(seconds.div_euclid(SECONDS_PER_DAY));
        let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
        write!(
            f,
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
            of_day / 3600,
            of_day % 3600 / 60,
            of_day % 60
        )
    }
}

/// [`Utc::now`].
pub fn now(env: &HashMap<OsString, OsString>) -> Result<Utc, ClockError> {
    Utc::now(env)
}

fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days from 1970-01-01 to the given proleptic Gregorian date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let shifted_month = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The date `days` days after 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_http_date_is_read() {
        assert_eq!(
            Utc::parse_http_date("Thu, 12 Nov 2026 00:52:41 GMT"),
            Utc::parse("2026-11-12T00:52:41Z")
        );
        for bad in [
            "",
            "12 Nov 2026 00:52:41 GMT",
            "Thu, 12 Now 2026 00:52:41 GMT",
            "Thu, 12 Nov 2026 00:52:41 UTC",
            "Thu, 31 Nov 2026 00:52:41 GMT",
        ] {
            assert!(Utc::parse_http_date(bad).is_err(), "{bad:?}");
        }
    }
}

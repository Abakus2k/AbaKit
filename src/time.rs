//! Time as the apps store and send it, one way for all of them:
//!
//! - an **instant** (when something happened) is UTC RFC 3339 text with milliseconds,
//!   `2026-11-28T13:05:09.120Z`: the form a browser's `Date.toISOString()` writes, and text that
//!   sorts in time order in SQLite;
//! - a **calendar day** (a date a person means, without a time) is `YYYY-MM-DD` in local time;
//! - local time with a clock is only for display.
//!
//! ```
//! use aba_kit::time;
//!
//! let at = time::parse("2026-11-28T14:05:09+01:00")?;
//! assert_eq!(time::format(at), "2026-11-28T13:05:09.000Z");
//! let day = time::parse_day("2026-11-28")?;
//! assert_eq!(time::format_day(day), "2026-11-28");
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! The types are chrono's (`DateTime<Utc>`, `NaiveDate`), so an app uses chrono 0.4.

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Local, NaiveDate, SecondsFormat, TimeZone, Utc};

/// The current instant as stored text: `2026-11-28T13:05:09.120Z`.
pub fn now() -> String {
    format(Utc::now())
}

/// An instant as stored text: UTC, milliseconds, `Z`. Every instant has the same length (for
/// the years 0 to 9999), so the text sorts in time order.
pub fn format(instant: DateTime<Utc>) -> String {
    instant.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Reads an RFC 3339 instant with any offset (`Z`, `+01:00`) and any number of fraction
/// digits, as UTC. Text without an offset is refused: it does not say which instant it means.
pub fn parse(text: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text)
        .map(|instant| instant.with_timezone(&Utc))
        .with_context(|| format!("{text:?} is not an RFC 3339 instant (like 2026-11-28T13:05:09Z)"))
}

/// Today's calendar day in local time (the process's time zone, `TZ` on a server).
pub fn today() -> String {
    format_day(Local::now().date_naive())
}

/// The calendar day `instant` falls on in `zone`: [`chrono::Local`], or an app's own zone such
/// as a `chrono_tz::Tz`.
pub fn day_of<Z: TimeZone>(instant: DateTime<Utc>, zone: &Z) -> String {
    format_day(instant.with_timezone(zone).date_naive())
}

/// A calendar day as stored text: `YYYY-MM-DD`.
pub fn format_day(day: NaiveDate) -> String {
    day.format("%Y-%m-%d").to_string()
}

/// Reads a calendar day written as exactly `YYYY-MM-DD` (`2026-1-5` and `2026-02-30` are
/// refused).
pub fn parse_day(text: &str) -> Result<NaiveDate> {
    let refused = || format!("{text:?} is not a calendar day (like 2026-11-28)");
    let day = NaiveDate::parse_from_str(text, "%Y-%m-%d").with_context(refused)?;
    if format_day(day) != text {
        bail!(refused());
    }
    Ok(day)
}

#[cfg(test)]
mod tests {
    use chrono::{Datelike, FixedOffset, Timelike};

    use super::*;

    #[test]
    fn an_instant_is_utc_text_with_milliseconds() {
        let at = Utc.with_ymd_and_hms(2026, 11, 28, 13, 5, 9).unwrap()
            + chrono::TimeDelta::milliseconds(120);
        assert_eq!(format(at), "2026-11-28T13:05:09.120Z");
        assert_eq!(parse(&format(at)).unwrap(), at);
        // Another offset, other fraction digits: the same instant in UTC.
        assert_eq!(
            format(parse("2026-11-28T14:05:09.12+01:00").unwrap()),
            "2026-11-28T13:05:09.120Z"
        );
        assert_eq!(
            format(parse("2026-11-28T13:05:09Z").unwrap()),
            "2026-11-28T13:05:09.000Z"
        );
        for local_text in ["2026-11-28T13:05:09", "2026-11-28 13:05", "2026-11-28", ""] {
            assert!(parse(local_text).is_err(), "{local_text:?}");
        }
    }

    #[test]
    fn the_text_sorts_in_time_order() {
        let early = Utc.with_ymd_and_hms(2026, 11, 28, 9, 0, 0).unwrap();
        let mut texts: Vec<String> = [3_600_000, 1, 0, 999, 86_400_000, 10_000]
            .into_iter()
            .map(|ms| format(early + chrono::TimeDelta::milliseconds(ms)))
            .collect();
        let lengths: Vec<usize> = texts.iter().map(String::len).collect();
        assert!(lengths.iter().all(|&n| n == 24), "{lengths:?}");
        texts.sort();
        let parsed: Vec<i64> = texts
            .iter()
            .map(|t| (parse(t).unwrap() - early).num_milliseconds())
            .collect();
        assert_eq!(parsed, [0, 1, 999, 10_000, 3_600_000, 86_400_000]);
    }

    #[test]
    fn now_is_a_current_instant() {
        let before = Utc::now();
        let at = parse(&now()).unwrap();
        assert!(at >= before - chrono::TimeDelta::milliseconds(1));
        assert!(at <= Utc::now());
        assert_eq!(at.nanosecond() % 1_000_000, 0, "milliseconds only");
    }

    #[test]
    fn a_calendar_day_is_the_zones_date() {
        let late = Utc.with_ymd_and_hms(2026, 11, 28, 23, 30, 0).unwrap();
        let berlin_winter = FixedOffset::east_opt(3_600).unwrap();
        let new_york_winter = FixedOffset::west_opt(5 * 3_600).unwrap();
        assert_eq!(day_of(late, &Utc), "2026-11-28");
        assert_eq!(day_of(late, &berlin_winter), "2026-11-29");
        assert_eq!(
            day_of(
                Utc.with_ymd_and_hms(2026, 11, 29, 2, 0, 0).unwrap(),
                &new_york_winter
            ),
            "2026-11-28"
        );
        let today = parse_day(&today()).unwrap();
        assert_eq!(today, Local::now().date_naive());
        assert!(today.year() >= 2026);
    }

    #[test]
    fn a_calendar_day_is_read_strictly() {
        let day = parse_day("2028-02-29").unwrap();
        assert_eq!((day.year(), day.month(), day.day()), (2028, 2, 29));
        assert_eq!(format_day(day), "2028-02-29");
        for wrong in [
            "2026-1-5",
            "2026-02-30",
            "2026-11-28T00:00:00Z",
            " 2026-11-28",
            "28.11.2026",
            "",
        ] {
            assert!(parse_day(wrong).is_err(), "{wrong:?}");
        }
    }
}

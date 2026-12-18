//! Scales and axes: [`Linear`], [`nice_ticks`], the calendar day [`Day`] with [`date_ticks`],
//! and the label crowding rules ([`thin_labels`], [`text_px`], [`crowded`], [`minor`]).
//!
//! Everything here is plain arithmetic on `f64` and `i32`: no clock, no time zone, no
//! dependency. A [`Day`] is a calendar day (days since 1970-01-01 in the proleptic Gregorian
//! calendar), so a DST change never makes a day 23 or 25 hours long.

use crate::{Lang, fill, texts};

/// A linear map from a domain to a range: `Linear::new((0.0, 10.0), (100.0, 0.0)).at(5.0)` is
/// 50. A domain without width (or one that is not finite) maps every value to the middle of the
/// range, so a flat series is drawn across the middle and nothing divides by zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Linear {
    domain: (f64, f64),
    range: (f64, f64),
}

impl Linear {
    pub fn new(domain: (f64, f64), range: (f64, f64)) -> Linear {
        Linear { domain, range }
    }

    /// Where `value` lands in the range (outside the domain it lands outside the range).
    pub fn at(&self, value: f64) -> f64 {
        let (d0, d1) = self.domain;
        let (r0, r1) = self.range;
        let span = d1 - d0;
        if !span.is_finite() || span.abs() < 1e-12 || !value.is_finite() {
            return (r0 + r1) / 2.0;
        }
        r0 + (value - d0) / span * (r1 - r0)
    }

    pub fn domain(&self) -> (f64, f64) {
        self.domain
    }

    pub fn range(&self) -> (f64, f64) {
        self.range
    }
}

/// Round ticks around `min..=max`, about `target` of them (at least 2): steps of 1, 2, 2.5 or
/// 5 times a power of ten, the first tick at or below `min`, the last at or above `max`. The
/// step is the first round one that `target` ticks cover the range with, and the ends are
/// rounded outward, so there can be one tick more than `target` (`-1.3..4.2` at 7 gives 8).
/// The first and last tick are the axis' domain.
///
/// Each tick is rounded to nine decimals, so `0.1 + 0.2` is written as `0.3`; so a range
/// narrower than about 1e-9 (or a billionth of the values' size, above 1) counts as flat: a
/// flat range gets one unit of room either side (a millionth of the values' size, when that is
/// more). A range that is not finite, or one too wide to step through (`-f64::MAX..f64::MAX`),
/// gives `[0, 1]`.
pub fn nice_ticks(min: f64, max: f64, target: usize) -> Vec<f64> {
    const FALLBACK: [f64; 2] = [0.0, 1.0];
    if !min.is_finite() || !max.is_finite() {
        return FALLBACK.to_vec();
    }
    let (mut lo, mut hi) = if min <= max { (min, max) } else { (max, min) };
    let size = lo.abs().max(hi.abs()).max(1.0);
    if hi - lo < 1e-9 * size {
        let room = (size * 1e-6).max(1.0);
        lo -= room;
        hi += room;
    }
    let raw = (hi - lo) / (target.max(2) - 1) as f64;
    if !raw.is_finite() || raw <= 0.0 {
        return FALLBACK.to_vec();
    }
    let power = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .iter()
        .map(|f| f * power)
        .find(|s| *s >= raw - 1e-12)
        .unwrap_or(10.0 * power);
    let start = (lo / step).floor() * step;
    let end = (hi / step).ceil() * step;
    let count = ((end - start) / step).round();
    // a step that loses precision against huge values can count wrong: never more than a few
    // ticks past the target
    if !count.is_finite() || count < 1.0 || count > (target.max(2) + 2) as f64 {
        return FALLBACK.to_vec();
    }
    let ticks: Vec<f64> = (0..=count as usize)
        .map(|i| {
            let v = start + i as f64 * step;
            let v = if v.abs() < 1e290 {
                (v * 1e9).round() / 1e9
            } else {
                v
            };
            if v == 0.0 { 0.0 } else { v }
        })
        .collect();
    if ticks.iter().all(|t| t.is_finite()) && ticks.windows(2).all(|w| w[0] < w[1]) {
        ticks
    } else {
        FALLBACK.to_vec()
    }
}

/// How many decimals the ticks need so that each is written exactly (`[0, 2.5, 5]` needs 1,
/// `[0, 0.25]` needs 2), at most 6.
pub fn tick_digits(ticks: &[f64]) -> u8 {
    (0..=6u8)
        .find(|d| {
            let f = 10f64.powi(i32::from(*d));
            ticks
                .iter()
                .all(|t| ((t * f) - (t * f).round()).abs() < 1e-6)
        })
        .unwrap_or(6)
}

/// A calendar day: days since 1970-01-01 (proleptic Gregorian, negative before 1970).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(pub i32);

impl Day {
    /// The day of `year`-`month`-`day`, or none when the date does not exist (31 April, 29
    /// February of a common year, month 13).
    pub fn from_ymd(year: i32, month: u32, day: u32) -> Option<Day> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Day(days_from_civil(year, month, day)))
    }

    /// A `YYYY-MM-DD` date (what aba-kit's time module stores), or none.
    pub fn parse(iso: &str) -> Option<Day> {
        let mut parts = iso.trim().splitn(3, '-');
        let year = parts.next()?;
        let month = parts.next()?;
        let day = parts.next()?;
        if year.len() != 4 || month.len() != 2 || day.len() != 2 {
            return None;
        }
        Day::from_ymd(year.parse().ok()?, month.parse().ok()?, day.parse().ok()?)
    }

    /// `(year, month 1..=12, day 1..=31)`.
    pub fn ymd(self) -> (i32, u32, u32) {
        civil_from_days(self.0)
    }

    /// `YYYY-MM-DD`.
    pub fn iso(self) -> String {
        let (y, m, d) = self.ymd();
        format!("{y:04}-{m:02}-{d:02}")
    }

    /// The day `n` days later (earlier for a negative `n`).
    pub fn plus(self, n: i32) -> Day {
        Day(self.0 + n)
    }

    /// 0 for Monday to 6 for Sunday.
    pub fn weekday(self) -> u8 {
        // 1970-01-01 was a Thursday (3).
        (self.0 + 3).rem_euclid(7) as u8
    }

    /// The first day of this day's month.
    pub fn first_of_month(self) -> Day {
        let (y, m, _) = self.ymd();
        Day(days_from_civil(y, m, 1))
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days from 1970-01-01 to `year`-`month`-`day` (Howard Hinnant's `days_from_civil`).
fn days_from_civil(year: i32, month: u32, day: u32) -> i32 {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (i64::from(month) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468) as i32
}

fn civil_from_days(days: i32) -> (i32, u32, u32) {
    let z = i64::from(days) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y as i32, m, d)
}

/// What a mark on a time axis stands for, so the label fits: a day ("16 Dec"), the day a week
/// mark falls on (written as a day), the first of a month ("Dec"; January as its year) or the
/// first of a year ("2027").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateKind {
    Day,
    Week,
    Month,
    Year,
}

/// One mark on a time axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateTick {
    pub day: Day,
    pub kind: DateKind,
}

/// The room one time label takes on the axis, with its gap (a day label, "16 Dec", is about
/// 40 px at 11 px).
pub const DATE_LABEL_PX: f64 = 56.0;

/// The marks of a time axis from `first` to `last` on a plot `width_px` wide: every day while
/// they fit, else whole weeks back from `last` (so the newest day is always marked), else the
/// first of every 1, 2, 3 or 6 months, else the first of every 1, 2, 5, 10, ... years. At most
/// `width_px / DATE_LABEL_PX` marks (at least 2); `first == last` gives one day mark; `first`
/// after `last` is read the other way round.
pub fn date_ticks(first: Day, last: Day, width_px: f64) -> Vec<DateTick> {
    let (first, last) = if first <= last {
        (first, last)
    } else {
        (last, first)
    };
    let fit = if width_px.is_finite() {
        ((width_px / DATE_LABEL_PX).floor() as i64).max(2)
    } else {
        2
    };
    let span = i64::from(last.0 - first.0);
    let mark = |day: Day, kind| DateTick { day, kind };
    if span == 0 {
        return vec![mark(last, DateKind::Day)];
    }
    if span < fit {
        return (first.0..=last.0)
            .map(|d| mark(Day(d), DateKind::Day))
            .collect();
    }
    for weeks in [1, 2] {
        let step = 7 * weeks;
        if span / step < fit {
            let mut out: Vec<DateTick> = (0..=span / step)
                .map(|k| mark(Day(last.0 - (k * step) as i32), DateKind::Week))
                .collect();
            out.reverse();
            return out;
        }
    }
    let (fy, fm, _) = first.ymd();
    let month_index = |y: i32, m: u32| i64::from(y) * 12 + i64::from(m) - 1;
    let starts: Vec<(i64, Day)> = {
        let (ly, lm, _) = last.ymd();
        (month_index(fy, fm)..=month_index(ly, lm))
            .map(|k| {
                let day = Day(days_from_civil(
                    k.div_euclid(12) as i32,
                    (k.rem_euclid(12) + 1) as u32,
                    1,
                ));
                (k, day)
            })
            .filter(|(_, day)| *day >= first)
            .collect()
    };
    for every in [1, 2, 3, 6] {
        let picked: Vec<DateTick> = starts
            .iter()
            .filter(|(k, _)| k.rem_euclid(every) == 0)
            .map(|(k, day)| {
                let kind = if k.rem_euclid(12) == 0 {
                    DateKind::Year
                } else {
                    DateKind::Month
                };
                mark(*day, kind)
            })
            .collect();
        if (picked.len() as i64) <= fit && !picked.is_empty() {
            return picked;
        }
    }
    let (ly, _, _) = last.ymd();
    let first_year = if first == first.first_of_month() && first.ymd().1 == 1 {
        fy
    } else {
        fy + 1
    };
    // 1, 2, 5, 10, 20, 50, ... years
    let mut every = 1;
    let mut k = 0;
    loop {
        let years: Vec<DateTick> = (first_year..=ly)
            .filter(|y| y.rem_euclid(every) == 0)
            .map(|y| mark(Day(days_from_civil(y, 1, 1)), DateKind::Year))
            .collect();
        if years.is_empty() {
            // no first of January inside a range this long on a plot this narrow: its two ends
            return vec![mark(first, DateKind::Day), mark(last, DateKind::Day)];
        }
        if (years.len() as i64) <= fit || every >= 100_000 {
            return years;
        }
        k += 1;
        every = [1, 2, 5][k % 3] * 10i32.pow((k / 3) as u32);
    }
}

/// The short label of a day: "16 Dec" in English, "16. Dez." in German.
pub fn day_label(lang: Lang, day: Day) -> String {
    let (_, m, d) = day.ymd();
    let t = texts(lang).charts;
    fill(
        t.day_short,
        &[("day", &d.to_string()), ("month", month_short(lang, m))],
    )
}

/// The long label of a day: "16 Dec 2026" in English, "16. Dez. 2026" in German.
pub fn day_label_long(lang: Lang, day: Day) -> String {
    let (y, m, d) = day.ymd();
    let t = texts(lang).charts;
    fill(
        t.day_long,
        &[
            ("day", &d.to_string()),
            ("month", month_short(lang, m)),
            ("year", &y.to_string()),
        ],
    )
}

/// The short name of month `month` (1..=12; any other number is read modulo 12).
pub fn month_short(lang: Lang, month: u32) -> &'static str {
    let t = texts(lang).charts;
    [
        t.month_jan,
        t.month_feb,
        t.month_mar,
        t.month_apr,
        t.month_may,
        t.month_jun,
        t.month_jul,
        t.month_aug,
        t.month_sep,
        t.month_oct,
        t.month_nov,
        t.month_dec,
    ][((month + 11) % 12) as usize]
}

/// The label of a time axis mark: a day or a week mark as a day ("16 Dec"), a month mark as the
/// month ("Dec"), a year mark (and a month mark on 1 January) as the year ("2027").
pub fn date_tick_label(lang: Lang, tick: DateTick) -> String {
    let (y, m, _) = tick.day.ymd();
    match tick.kind {
        DateKind::Day | DateKind::Week => day_label(lang, tick.day),
        DateKind::Month if m != 1 => month_short(lang, m).to_string(),
        DateKind::Month | DateKind::Year => y.to_string(),
    }
}

/// About `n` evenly spaced indexes out of `n` labels so that labels `label_px` wide (with a
/// 6 px gap) fit `width_px`: the first and the last always among them, at least 2 (or `n` when
/// fewer). Use it to pick the labels of an evenly spaced axis (categories, time points).
pub fn thin_labels(n: usize, width_px: f64, label_px: f64) -> Vec<usize> {
    let room = (label_px.max(1.0)) + 6.0;
    let max = if width_px.is_finite() {
        ((width_px / room).floor() as usize).max(2)
    } else {
        2
    };
    spaced(n, max)
}

/// About `max` evenly spaced indexes out of `n`, the first and the last among them.
pub(crate) fn spaced(n: usize, max: usize) -> Vec<usize> {
    let max = max.max(2);
    if n <= max {
        return (0..n).collect();
    }
    let mut out: Vec<usize> = (0..max)
        .map(|k| ((k * (n - 1)) as f64 / (max - 1) as f64).round() as usize)
        .collect();
    out.dedup();
    out
}

/// About how wide `text` is as an 11 px chart label, in px. Per character a little wider than
/// measured in Chrome (Segoe UI: a digit 5.7 px, "prev. close" 51 px) and as wide as Roboto's
/// digits, so the estimate errs wide.
pub fn text_px(text: &str) -> f64 {
    text.chars()
        .map(|c| match c {
            '0'..='9' => 6.2,
            '.' | ',' | ':' | ' ' | '·' | '\u{a0}' | '\u{202f}' => 3.3,
            '%' => 10.0,
            '+' | '−' => 8.2,
            '-' | 'i' | 'j' | 'l' | 't' | 'f' | 'r' | 'I' => 3.5,
            'm' | 'w' | 'M' | 'W' => 9.0,
            'A'..='Z' => 7.5,
            'a'..='z' => 6.0,
            _ => 6.5,
        })
        .sum()
}

/// Whether the `k`th of `count` axis labels is one a phone leaves out: every other one, keeping
/// the first and the last (with an odd last index the one before the last goes instead).
pub fn minor(k: usize, count: usize) -> bool {
    if count <= 3 {
        return false;
    }
    let last = count - 1;
    if k == last {
        return false;
    }
    k % 2 == 1 || (last % 2 == 1 && k == last - 1)
}

/// How a label sits on its mark: from it (the first), around it, or up to it (the last).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    Start,
    Middle,
    End,
}

impl Anchor {
    /// The SVG `text-anchor` value.
    pub fn as_str(self) -> &'static str {
        match self {
            Anchor::Start => "start",
            Anchor::Middle => "middle",
            Anchor::End => "end",
        }
    }
}

/// `hide` with each label added that would come closer than 2 px to the shown one before it on a
/// plot `plot_px` wide. `marks` are `(position 0..=1, anchor, label width in px)`. The last label
/// stays; where it would collide, the one before it goes instead, even the first (two long
/// labels on a narrow plot leave only the last, never two on top of each other).
pub fn crowded(marks: &[(f64, Anchor, f64)], plot_px: f64, mut hide: Vec<bool>) -> Vec<bool> {
    let count = marks.len();
    hide.resize(count, false);
    let span = |k: usize| -> (f64, f64) {
        let (at, anchor, width) = marks[k];
        let at = at * plot_px;
        match anchor {
            Anchor::Start => (at, at + width),
            Anchor::Middle => (at - width / 2.0, at + width / 2.0),
            Anchor::End => (at - width, at),
        }
    };
    let mut before: Option<usize> = None;
    for k in 0..count {
        if hide[k] {
            continue;
        }
        if let Some(b) = before
            && span(b).1 + 2.0 > span(k).0
        {
            if k + 1 < count {
                hide[k] = true;
                continue;
            }
            hide[b] = true;
        }
        before = Some(k);
    }
    hide
}

/// The anchor of a mark at `at` (0..=1): from the left edge, up to the right edge, else around.
/// A mark that `alone` is around its place too, unless that place is an edge: a lone label at the
/// right edge (seven days thinned to one week tick) ends there instead of hanging half outside.
pub fn anchor_at(at: f64, alone: bool) -> Anchor {
    if alone && at > 1e-9 && at < 1.0 - 1e-9 {
        Anchor::Middle
    } else if at <= 1e-9 {
        Anchor::Start
    } else if at >= 1.0 - 1e-9 {
        Anchor::End
    } else {
        Anchor::Middle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_linear_scale_maps_and_survives_a_flat_domain() {
        let s = Linear::new((0.0, 10.0), (100.0, 0.0));
        assert_eq!(s.at(5.0), 50.0);
        assert_eq!(s.at(0.0), 100.0);
        assert_eq!(s.at(12.0), -20.0);
        let flat = Linear::new((3.0, 3.0), (0.0, 200.0));
        assert_eq!(flat.at(3.0), 100.0);
        assert_eq!(s.at(f64::NAN), 50.0);
    }

    #[test]
    fn ticks_have_round_steps_around_the_values() {
        assert_eq!(
            nice_ticks(-1.3, 4.2, 7),
            [-2.0, -1.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0]
        );
        assert_eq!(nice_ticks(0.0, 10.0, 5), [0.0, 2.5, 5.0, 7.5, 10.0]);
        assert_eq!(nice_ticks(0.0, 0.3, 4), [0.0, 0.1, 0.2, 0.3]);
        // the other way round, flat, not finite
        assert_eq!(nice_ticks(10.0, 0.0, 5), nice_ticks(0.0, 10.0, 5));
        let flat = nice_ticks(0.5, 0.5, 7);
        assert!(flat[0] < 0.5 && *flat.last().unwrap() > 0.5);
        assert_eq!(nice_ticks(f64::NAN, 1.0, 5), [0.0, 1.0]);
        assert_eq!(nice_ticks(0.0, f64::INFINITY, 5), [0.0, 1.0]);
        // a target below 2 is read as 2; never a -0
        assert_eq!(nice_ticks(-0.4, 0.0, 0).len(), 2);
        assert!(
            nice_ticks(-1.0, 1.0, 3)
                .iter()
                .all(|t| !(*t == 0.0 && t.is_sign_negative()))
        );
        // big and tiny numbers
        assert_eq!(nice_ticks(0.0, 1.0e6, 3), [0.0, 500_000.0, 1_000_000.0]);
        assert_eq!(nice_ticks(0.0, 0.004, 3), [0.0, 0.002, 0.004]);
        // finite but extreme: a fallback, never a NaN; a huge flat value keeps its place
        assert_eq!(nice_ticks(-f64::MAX, f64::MAX, 5), [0.0, 1.0]);
        let huge = nice_ticks(1e300, 1e300, 5);
        assert!(huge.iter().all(|t| t.is_finite()), "{huge:?}");
        assert!(huge[0] < 1e300 && *huge.last().unwrap() > 1e300, "{huge:?}");
        // about the target: the ends round outward, so one more is allowed
        for target in 2..12 {
            let ticks = nice_ticks(-1.3, 4.2, target);
            assert!(ticks.len() <= target + 1, "{target}: {ticks:?}");
        }
    }

    #[test]
    fn tick_digits_write_each_tick_exactly() {
        assert_eq!(tick_digits(&[0.0, 5.0, 10.0]), 0);
        assert_eq!(tick_digits(&[0.0, 2.5, 5.0]), 1);
        assert_eq!(tick_digits(&[0.0, 0.25, 0.5]), 2);
        assert_eq!(tick_digits(&nice_ticks(0.0, 0.3, 4)), 1);
        assert_eq!(tick_digits(&[]), 0);
    }

    #[test]
    fn days_count_from_1970_and_back() {
        assert_eq!(Day::from_ymd(1970, 1, 1), Some(Day(0)));
        assert_eq!(Day::from_ymd(1969, 12, 31), Some(Day(-1)));
        assert_eq!(Day::from_ymd(2000, 3, 1), Some(Day(11_017)));
        assert_eq!(Day::parse("2026-12-16").unwrap().ymd(), (2026, 12, 16));
        assert_eq!(Day::parse("2024-02-29").unwrap().iso(), "2024-02-29");
        for bad in [
            "2023-02-29",
            "2026-04-31",
            "2026-13-01",
            "2026-00-10",
            "26-1-1",
            "x",
        ] {
            assert_eq!(Day::parse(bad), None, "{bad}");
        }
        // every day of four centuries goes there and back
        let start = Day::from_ymd(1900, 1, 1).unwrap();
        for k in 0..146_097 {
            let day = start.plus(k);
            let (y, m, d) = day.ymd();
            assert_eq!(Day::from_ymd(y, m, d), Some(day));
        }
        assert_eq!(Day(0).weekday(), 3);
        assert_eq!(Day::parse("2026-12-14").unwrap().weekday(), 0);
        assert_eq!(
            Day::parse("2026-12-16").unwrap().first_of_month().iso(),
            "2026-12-01"
        );
    }

    fn d(iso: &str) -> Day {
        Day::parse(iso).unwrap()
    }

    fn kinds(ticks: &[DateTick]) -> Vec<(String, DateKind)> {
        ticks.iter().map(|t| (t.day.iso(), t.kind)).collect()
    }

    #[test]
    fn date_ticks_pick_days_weeks_months_or_years() {
        // one day
        assert_eq!(
            kinds(&date_ticks(d("2026-12-16"), d("2026-12-16"), 600.0)),
            [("2026-12-16".to_string(), DateKind::Day)]
        );
        // five days on a wide plot: every day
        let days = date_ticks(d("2026-12-12"), d("2026-12-16"), 600.0);
        assert_eq!(days.len(), 5);
        assert!(days.iter().all(|t| t.kind == DateKind::Day));
        // 30 days on 300 px (5 labels): whole weeks back from the last day
        let weeks = date_ticks(d("2026-11-17"), d("2026-12-16"), 300.0);
        assert_eq!(weeks.last().unwrap().day, d("2026-12-16"));
        assert_eq!(weeks.len(), 5);
        assert!(weeks.iter().all(|t| t.kind == DateKind::Week));
        assert!(weeks.windows(2).all(|w| w[1].day.0 - w[0].day.0 == 7));
        // 60 days on 300 px: every second week
        let fortnights = date_ticks(d("2026-10-18"), d("2026-12-16"), 300.0);
        assert!(fortnights.len() <= 5);
        assert!(fortnights.windows(2).all(|w| w[1].day.0 - w[0].day.0 == 14));
        // a year on 300 px: the first of every third month, January as the year
        let months = date_ticks(d("2026-01-01"), d("2026-12-16"), 300.0);
        assert_eq!(
            kinds(&months),
            [
                ("2026-01-01".to_string(), DateKind::Year),
                ("2026-04-01".to_string(), DateKind::Month),
                ("2026-07-01".to_string(), DateKind::Month),
                ("2026-10-01".to_string(), DateKind::Month),
            ]
        );
        // twenty years on a phone: years, a round step
        let years = date_ticks(d("2006-06-01"), d("2026-12-16"), 200.0);
        assert!(years.len() <= 3 && years.iter().all(|t| t.kind == DateKind::Year));
        // the other way round is the same; a width that is not finite still gives marks
        assert_eq!(
            date_ticks(d("2026-12-16"), d("2026-11-17"), 300.0),
            date_ticks(d("2026-11-17"), d("2026-12-16"), 300.0)
        );
        assert!(!date_ticks(d("2026-01-01"), d("2026-12-31"), f64::NAN).is_empty());
    }

    #[test]
    fn date_labels_speak_both_languages() {
        let day = d("2026-12-16");
        assert_eq!(day_label(Lang::English, day), "16 Dec");
        assert_eq!(day_label(Lang::German, day), "16. Dez.");
        assert_eq!(day_label_long(Lang::English, day), "16 Dec 2026");
        assert_eq!(day_label_long(Lang::German, day), "16. Dez. 2026");
        let month = DateTick {
            day: d("2026-03-01"),
            kind: DateKind::Month,
        };
        assert_eq!(date_tick_label(Lang::German, month), "März");
        let january = DateTick {
            day: d("2027-01-01"),
            kind: DateKind::Month,
        };
        assert_eq!(date_tick_label(Lang::English, january), "2027");
    }

    #[test]
    fn thin_labels_keep_the_ends() {
        assert_eq!(thin_labels(3, 600.0, 40.0), [0, 1, 2]);
        let picked = thin_labels(77, 300.0, 40.0);
        assert_eq!((picked[0], *picked.last().unwrap()), (0, 76));
        assert_eq!(picked.len(), 6);
        assert_eq!(thin_labels(77, 10.0, 40.0), [0, 76]);
        assert_eq!(thin_labels(0, 300.0, 40.0), Vec::<usize>::new());
        assert_eq!(thin_labels(1, 300.0, 40.0), [0]);
    }

    #[test]
    fn a_phone_keeps_every_other_label_and_the_ends() {
        let kept =
            |count: usize| -> Vec<usize> { (0..count).filter(|k| !minor(*k, count)).collect() };
        assert_eq!(kept(3), [0, 1, 2]);
        assert_eq!(kept(7), [0, 2, 4, 6]);
        assert_eq!(kept(6), [0, 2, 5]);
        assert_eq!(kept(5), [0, 2, 4]);
    }

    #[test]
    fn a_label_estimate_errs_wide() {
        // measured in headless Chrome at 11 px (Segoe UI)
        for (text, measured) in [
            ("prev. close", 51.3),
            ("27.11.", 28.5),
            ("14:45", 26.1),
            ("+2,5 %", 33.8),
            // the same letters as a long series name it was measured with
            ("modern-crust-gen2 +3,7 %", 131.7),
        ] {
            let estimate = text_px(text);
            assert!(
                estimate >= measured && estimate < measured * 1.2,
                "{text}: {estimate}"
            );
        }
    }

    #[test]
    fn crowded_labels_give_way_and_the_last_one_stays() {
        // "prev. close" and 78 checks from 09:30 on, seven picked: on 300 px the second runs
        // into the long first one and goes
        let mut labels = vec!["prev. close".to_string()];
        labels.extend(
            (0..78).map(|k| format!("{:02}:{:02}", 9 + (30 + 5 * k) / 60, (30 + 5 * k) % 60)),
        );
        let n = labels.len();
        let picks = spaced(n, 7);
        let marks: Vec<(f64, Anchor, f64)> = picks
            .iter()
            .map(|i| {
                let at = *i as f64 / (n - 1) as f64;
                (at, anchor_at(at, false), text_px(&labels[*i]))
            })
            .collect();
        let hidden = crowded(&marks, 300.0, vec![false; marks.len()]);
        let shown: Vec<&str> = picks
            .iter()
            .zip(&hidden)
            .filter(|(_, h)| !**h)
            .map(|(i, _)| labels[*i].as_str())
            .collect();
        assert_eq!(
            shown,
            ["prev. close", "11:35", "12:40", "13:45", "14:50", "15:55"]
        );
        // two labels that collide: only the last stays; of three, the middle goes
        let two = [(0.9, Anchor::Middle, 40.0), (1.0, Anchor::End, 40.0)];
        assert_eq!(crowded(&two, 300.0, vec![]), [true, false]);
        let apart = [(0.0, Anchor::Start, 40.0), (1.0, Anchor::End, 40.0)];
        assert_eq!(crowded(&apart, 300.0, vec![]), [false, false]);
        // two long end labels on a phone: never on top of each other
        let long = text_px("a category with a long name here");
        let ends = [(0.1, Anchor::Middle, long), (0.9, Anchor::Middle, long)];
        assert_eq!(crowded(&ends, 200.0, vec![]), [true, false]);
        let three = [
            (0.0, Anchor::Start, 40.0),
            (0.9, Anchor::Middle, 40.0),
            (1.0, Anchor::End, 40.0),
        ];
        assert_eq!(crowded(&three, 300.0, vec![]), [false, true, false]);
    }

    #[test]
    fn a_lone_mark_sits_around_its_place_unless_that_is_an_edge() {
        assert_eq!(anchor_at(0.5, true), Anchor::Middle);
        assert_eq!(anchor_at(0.5, false), Anchor::Middle);
        // the only tick of a thinned day axis is the last day, at the right edge
        assert_eq!(anchor_at(1.0, true), Anchor::End);
        assert_eq!(anchor_at(0.0, true), Anchor::Start);
        assert_eq!(anchor_at(0.0, false), Anchor::Start);
        assert_eq!(anchor_at(1.0, false), Anchor::End);
    }
}

//! Numbers, money (`i64` cents, never a float), percent, signed values and durations as a page
//! writes them, in German and English; both twins and every chart's `Unit` use it (0.6.0).
//!
//! | Function | German | English |
//! |---|---|---|
//! | [`money`] (`Money::eur(123_456)`) | `1.234,56 €` (a no-break space before the sign) | `€1,234.56` |
//! | [`number`] (`1234.5`, 1 digit) | `1.234,5` | `1,234.5` |
//! | [`percent`] (`2.1`, 1 digit) | `2,1 %` | `2.1%` |
//! | [`signed`], [`signed_percent`] (`2.1`) | `+2,1`, `+2,1 %` | `+2.1`, `+2.1%` |
//! | [`duration`] (`3905`) | `1 h 05 min` | `1 h 05 min` |
//! | [`clock`] (`3905`) | `1:05:05` | `1:05:05` |
//! | [`range`] (`0`, `500`) | `Zwischen 0 und 500.` | `Between 0 and 500.` |
//!
//! A negative value is written with the real minus sign (U+2212), never the hyphen, and a value
//! that rounds to zero at the digits asked for has no sign at all (no `-0,0`). A number that is
//! not finite is written as an en dash (`–`), the kit's sign for a missing value.
//!
//! Money is `i64` cents and a currency; [`parse_money`] reads what a person types without a
//! float anywhere: `1.234,56`, `-0,05`, `1234.5`, `€ 12,50`, `12.50 EUR`.
//!
//! ```
//! use aba_core::Lang;
//! use aba_core::format::{Money, Sign, money, parse_money};
//!
//! let rent = Money::eur(-123_456);
//! assert_eq!(money(Lang::German, rent, Sign::Auto), "\u{2212}1.234,56\u{a0}\u{20ac}");
//! assert_eq!(money(Lang::English, rent, Sign::Auto), "\u{2212}\u{20ac}1,234.56");
//! assert_eq!(parse_money(Lang::German, "1.234,56"), Ok(123_456));
//! assert_eq!(parse_money(Lang::English, "1234.5"), Ok(123_450));
//! ```

use std::fmt;

use crate::lang::{Lang, fill};
use crate::texts::texts;

/// The real minus sign.
pub const MINUS: char = '\u{2212}';

/// The no-break space (before a `%` or a currency sign in German).
const NBSP: char = '\u{a0}';

/// What is written for a number that is not finite.
const MISSING: &str = "\u{2013}";

// ---- money --------------------------------------------------------------------------------

/// A currency. Only the euro for now; the code and symbol are what a page writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Currency {
    #[default]
    Eur,
}

impl Currency {
    /// The ISO 4217 code (`EUR`).
    pub const fn code(self) -> &'static str {
        match self {
            Currency::Eur => "EUR",
        }
    }

    /// The sign a page writes (`€`).
    pub const fn symbol(self) -> &'static str {
        match self {
            Currency::Eur => "\u{20ac}",
        }
    }
}

/// An amount of money: whole cents (never a float) and a currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Money {
    pub cents: i64,
    pub currency: Currency,
}

impl Money {
    pub const fn new(cents: i64, currency: Currency) -> Money {
        Money { cents, currency }
    }

    /// `cents` in euros.
    pub const fn eur(cents: i64) -> Money {
        Money::new(cents, Currency::Eur)
    }
}

/// When a sign is written in front of a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Sign {
    /// A minus for a negative value, nothing else.
    #[default]
    Auto,
    /// A plus for a positive value as well as a minus for a negative one (a change).
    Always,
    /// No sign: the size of the value.
    Never,
}

impl Sign {
    /// The sign written for a value that is negative, positive or zero (after rounding).
    fn glyph(self, negative: bool, zero: bool) -> &'static str {
        match self {
            Sign::Never => "",
            _ if zero => "",
            _ if negative => "\u{2212}",
            Sign::Always => "+",
            Sign::Auto => "",
        }
    }
}

/// The grouping and decimal separator of `lang`.
const fn separators(lang: Lang) -> (char, char) {
    match lang {
        Lang::German => ('.', ','),
        Lang::English => (',', '.'),
    }
}

/// `digits` (ASCII, no sign) with `sep` between groups of three, counted from the right.
fn grouped(digits: &str, sep: char) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// `money` as a page writes it: `1.234,56 €` (German, with a no-break space) or `€1,234.56`
/// (English), a minus in front of the whole (`−1.234,56 €`, `−€1,234.56`).
pub fn money(lang: Lang, money: Money, sign: Sign) -> String {
    let magnitude = money.cents.unsigned_abs();
    let (group, decimal) = separators(lang);
    let amount = format!(
        "{}{decimal}{:02}",
        grouped(&(magnitude / 100).to_string(), group),
        magnitude % 100
    );
    let sign = sign.glyph(money.cents < 0, money.cents == 0);
    match lang {
        Lang::German => format!("{sign}{amount}{NBSP}{}", money.currency.symbol()),
        Lang::English => format!("{sign}{}{amount}", money.currency.symbol()),
    }
}

/// Why a text is not an amount of money.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyError {
    /// Nothing but spaces.
    Empty,
    /// Not a number (a letter, two separators in a row, a misplaced sign, no digit).
    Invalid,
    /// More than two decimals that are not all zeros: it would be a part of a cent.
    TooManyDecimals,
    /// More than an `i64` holds in cents.
    Overflow,
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MoneyError::Empty => "no amount",
            MoneyError::Invalid => "not an amount",
            MoneyError::TooManyDecimals => "more than two decimals",
            MoneyError::Overflow => "amount too large",
        })
    }
}

impl std::error::Error for MoneyError {}

/// A space a person may type or paste between the groups of an amount.
fn is_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{202f}'
}

/// Takes a leading `+`, `-` or `−` off `text`: `Some(negative)` when there was one.
fn take_sign(text: &mut &str) -> Option<bool> {
    let first = text.chars().next()?;
    let negative = match first {
        '-' | MINUS | '\u{2012}' | '\u{2013}' => true,
        '+' => false,
        _ => return None,
    };
    *text = text[first.len_utf8()..].trim_start_matches(is_space);
    Some(negative)
}

/// Takes the currency marker (`€`, `EUR`) off the front or the back of `text`.
fn take_currency(text: &mut &str) {
    for symbol in ["\u{20ac}", "EUR", "eur", "Eur"] {
        if let Some(rest) = text.strip_prefix(symbol) {
            *text = rest.trim_start_matches(is_space);
        }
        if let Some(rest) = text.strip_suffix(symbol) {
            *text = rest.trim_end_matches(is_space);
        }
    }
}

/// Whether `groups` (the digits between separators) are a thousands grouping: one to three
/// digits first, then groups of exactly three.
fn is_grouping(groups: &[&str]) -> bool {
    match groups.split_first() {
        Some((first, rest)) => {
            (1..=3).contains(&first.len()) && !rest.is_empty() && rest.iter().all(|g| g.len() == 3)
        }
        None => false,
    }
}

/// Reads an amount of money as a person writes it, in cents. `lang` says which separator is the
/// decimal one when the text alone leaves it open: a text with both (`1.234,56`, `1,234.56`)
/// is read by its last separator; a single one is the language's decimal separator, or, when
/// it is the other one, a thousands separator only if exactly three digits follow it
/// (`1.234` is 1234 euros in German; `1234.5` and `1.5` are euros and cents in either language).
/// A sign (`-`, `−`, `+`), spaces between the groups, and `€` or `EUR` before or after are
/// accepted. No float is involved; a part of a cent (`1,005`) and an amount past the `i64` are
/// errors.
///
/// ```
/// use aba_core::Lang;
/// use aba_core::format::{MoneyError, parse_money};
///
/// assert_eq!(parse_money(Lang::German, "-0,05"), Ok(-5));
/// assert_eq!(parse_money(Lang::German, "1.234"), Ok(123_400));
/// assert_eq!(parse_money(Lang::English, "1,234"), Ok(123_400));
/// assert_eq!(parse_money(Lang::English, "12.505"), Err(MoneyError::TooManyDecimals));
/// assert_eq!(parse_money(Lang::English, "99999999999999999999"), Err(MoneyError::Overflow));
/// ```
pub fn parse_money(lang: Lang, text: &str) -> Result<i64, MoneyError> {
    let mut rest = text.trim_matches(is_space);
    if rest.is_empty() {
        return Err(MoneyError::Empty);
    }
    let mut negative = take_sign(&mut rest);
    take_currency(&mut rest);
    if negative.is_none() {
        negative = take_sign(&mut rest);
    }
    let negative = negative.unwrap_or(false);
    // Spaces between groups go; anything but digits and the two separators is no amount.
    let body: String = rest.chars().filter(|c| !is_space(*c)).collect();
    if body.is_empty()
        || !body
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
    {
        return Err(MoneyError::Invalid);
    }
    let (group_pref, decimal_pref) = separators(lang);
    let last_dot = body.rfind('.');
    let last_comma = body.rfind(',');
    // The decimal separator, if the text has one.
    let decimal = match (last_dot, last_comma) {
        (None, None) => None,
        (Some(_), Some(_)) => {
            let last = last_dot.max(last_comma).unwrap_or(0);
            let c = body[last..].chars().next().unwrap_or('.');
            // the other kind is the grouping and must not appear after it
            let other = if c == '.' { ',' } else { '.' };
            if body[last..].contains(other) || body.matches(c).count() != 1 {
                return Err(MoneyError::Invalid);
            }
            Some(c)
        }
        (Some(_), None) | (None, Some(_)) => {
            let c = if last_dot.is_some() { '.' } else { ',' };
            if body.matches(c).count() > 1 {
                // repeated: only a grouping can repeat
                None
            } else {
                let tail = body.split(c).nth(1).unwrap_or("");
                let head = body.split(c).next().unwrap_or("");
                if c == decimal_pref {
                    Some(c)
                } else if tail.len() == 3 && (1..=3).contains(&head.len()) {
                    // the other language's decimal separator before exactly three digits
                    debug_assert_eq!(c, group_pref);
                    None
                } else {
                    Some(c)
                }
            }
        }
    };
    let (whole_text, frac_text) = match decimal {
        Some(c) => {
            let mut parts = body.splitn(2, c);
            (parts.next().unwrap_or(""), parts.next().unwrap_or(""))
        }
        None => (body.as_str(), ""),
    };
    // The whole part: digits, with the grouping separator (the one that is not the decimal one)
    // between groups of three.
    let group_char = match decimal {
        Some('.') => ',',
        Some(_) => '.',
        None if body.contains('.') => '.',
        None => ',',
    };
    let groups: Vec<&str> = whole_text.split(group_char).collect();
    if groups.len() > 1 && !is_grouping(&groups) {
        return Err(MoneyError::Invalid);
    }
    let whole: String = groups.concat();
    if frac_text.contains(['.', ',']) || (whole.is_empty() && frac_text.is_empty()) {
        return Err(MoneyError::Invalid);
    }
    if decimal.is_some() && frac_text.is_empty() {
        return Err(MoneyError::Invalid);
    }
    let (kept, extra) = if frac_text.len() > 2 {
        frac_text.split_at(2)
    } else {
        (frac_text, "")
    };
    if extra.chars().any(|c| c != '0') {
        return Err(MoneyError::TooManyDecimals);
    }
    let mut cents: u64 = 0;
    for c in whole.chars() {
        let digit = u64::from(c.to_digit(10).ok_or(MoneyError::Invalid)?);
        cents = cents
            .checked_mul(10)
            .and_then(|v| v.checked_add(digit))
            .ok_or(MoneyError::Overflow)?;
    }
    cents = cents.checked_mul(100).ok_or(MoneyError::Overflow)?;
    let frac: u64 = match kept.len() {
        0 => 0,
        1 => {
            u64::from(
                kept.chars()
                    .next()
                    .and_then(|c| c.to_digit(10))
                    .ok_or(MoneyError::Invalid)?,
            ) * 10
        }
        _ => kept.parse::<u64>().map_err(|_| MoneyError::Invalid)?,
    };
    cents = cents.checked_add(frac).ok_or(MoneyError::Overflow)?;
    if negative {
        // i64::MIN is one more than i64::MAX
        if cents <= 1 << 63 {
            Ok((cents as i64).wrapping_neg())
        } else {
            Err(MoneyError::Overflow)
        }
    } else {
        i64::try_from(cents).map_err(|_| MoneyError::Overflow)
    }
}

// ---- numbers ------------------------------------------------------------------------------

/// The decimals no page needs more than; a larger request is cut to this.
const MAX_DIGITS: u8 = 12;

/// The number as text: grouped, `digits` decimals, the sign as `sign` says. Not finite: `–`.
fn write_number(lang: Lang, x: f64, digits: u8, sign: Sign) -> String {
    if !x.is_finite() {
        return MISSING.to_string();
    }
    let digits = usize::from(digits.min(MAX_DIGITS));
    let fixed = format!("{:.*}", digits, x.abs());
    let (whole, frac) = fixed.split_once('.').unwrap_or((&fixed, ""));
    let zero = fixed.bytes().all(|b| b == b'0' || b == b'.');
    let (group, decimal) = separators(lang);
    let mut out = String::from(sign.glyph(x < 0.0, zero));
    out.push_str(&grouped(whole, group));
    if !frac.is_empty() {
        out.push(decimal);
        out.push_str(frac);
    }
    out
}

/// `x` with `digits` decimals and thousands grouping: `1.234,5` or `1,234.5`. A negative value has
/// the real minus; a value that rounds to zero has no sign.
pub fn number(lang: Lang, x: f64, digits: u8) -> String {
    write_number(lang, x, digits, Sign::Auto)
}

/// [`number`] with a plus in front of a positive value: a change (`+2,1`, `−0,5`).
pub fn signed(lang: Lang, x: f64, digits: u8) -> String {
    write_number(lang, x, digits, Sign::Always)
}

/// [`number`] with a sign as `sign` says.
pub fn number_with(lang: Lang, x: f64, digits: u8, sign: Sign) -> String {
    write_number(lang, x, digits, sign)
}

/// Whether `x` is written as zero with `digits` decimals (so it has no sign).
fn rounds_to_zero(x: f64, digits: u8) -> bool {
    format!("{:.*}", usize::from(digits.min(MAX_DIGITS)), x.abs())
        .bytes()
        .all(|b| b == b'0' || b == b'.')
}

fn with_percent(lang: Lang, number: String) -> String {
    if number == MISSING {
        return number;
    }
    match lang {
        Lang::German => format!("{number}{NBSP}%"),
        Lang::English => format!("{number}%"),
    }
}

/// `x` percent (2.1 is 2.1 %, not 0.021): `2,1 %` with a no-break space in German, `2.1%` in
/// English.
pub fn percent(lang: Lang, x: f64, digits: u8) -> String {
    with_percent(lang, number(lang, x, digits))
}

/// [`percent`] with a plus in front of a positive value (`+2,1 %`).
pub fn signed_percent(lang: Lang, x: f64, digits: u8) -> String {
    with_percent(lang, signed(lang, x, digits))
}

/// `x` as a limit is written in a hint: no grouping (a field's `1000` stays `1000`), the decimals
/// it has (at most six), the language's decimal separator and the real minus.
fn limit(lang: Lang, x: f64) -> String {
    if !x.is_finite() {
        return MISSING.to_string();
    }
    let fixed = format!("{:.6}", x.abs());
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    let (_, decimal) = separators(lang);
    let mut out = String::new();
    if x < 0.0 && trimmed != "0" {
        out.push('\u{2212}');
    }
    out.push_str(&trimmed.replace('.', &decimal.to_string()));
    out
}

/// The range a number field takes as a sentence in `lang`: `Between 0 and 500.`,
/// `At least 0.5.`, `At most 12.`; `None` when there is no limit at all.
///
/// ```
/// use aba_core::Lang;
/// use aba_core::format::range;
///
/// assert_eq!(range(Lang::English, Some(0.0), Some(500.0)).unwrap(), "Between 0 and 500.");
/// assert_eq!(range(Lang::German, Some(0.5), None).unwrap(), "Mindestens 0,5.");
/// assert_eq!(range(Lang::German, None, None), None);
/// ```
pub fn range(lang: Lang, min: Option<f64>, max: Option<f64>) -> Option<String> {
    let t = &texts(lang).existing;
    match (min, max) {
        (Some(min), Some(max)) => Some(fill(
            t.range_between,
            &[("min", &limit(lang, min)), ("max", &limit(lang, max))],
        )),
        (Some(min), None) => Some(fill(t.range_at_least, &[("min", &limit(lang, min))])),
        (None, Some(max)) => Some(fill(t.range_at_most, &[("max", &limit(lang, max))])),
        (None, None) => None,
    }
}

/// A length of time as words in units: `45 s`, `12 min 05 s`, `1 h 05 min` (the seconds go once
/// the hours start). The units are the same in both languages. Negative: a minus in front.
pub fn duration(secs: i64) -> String {
    let total = secs.unsigned_abs();
    let (h, m, s) = (total / 3600, total % 3600 / 60, total % 60);
    let sign = if secs < 0 { "\u{2212}" } else { "" };
    if h > 0 {
        format!("{sign}{h} h {m:02} min")
    } else if m > 0 {
        format!("{sign}{m} min {s:02} s")
    } else {
        format!("{sign}{s} s")
    }
}

/// A length of time as a clock: `0:45`, `12:05`, `1:05:05`. Negative: a minus in front.
pub fn clock(secs: i64) -> String {
    let total = secs.unsigned_abs();
    let (h, m, s) = (total / 3600, total % 3600 / 60, total % 60);
    let sign = if secs < 0 { "\u{2212}" } else { "" };
    if h > 0 {
        format!("{sign}{h}:{m:02}:{s:02}")
    } else {
        format!("{sign}{m}:{s:02}")
    }
}

/// A time before or after a zero time, as a clock with the zero time's name in front: `T\u{2212}0:10`,
/// `T+1:05`, with `digits` decimals of the seconds (`T+0:02.4`). The zero time itself is `T+0:00`.
pub fn relative_time(lang: Lang, zero: &str, secs: f64, digits: u8) -> String {
    let digits = digits.min(3);
    let scale = 10_u64.pow(u32::from(digits));
    let secs = if secs.is_finite() { secs } else { 0.0 };
    // Rounded first, so 59.96 is a whole minute and not `0:60`.
    let units = (secs.abs() * scale as f64).round() as u64;
    let sign = if secs < 0.0 && units > 0 {
        '\u{2212}'
    } else {
        '+'
    };
    let time = clock((units / scale) as i64);
    if digits == 0 {
        return format!("{zero}{sign}{time}");
    }
    let point = separators(lang).1;
    let rest = units % scale;
    format!(
        "{zero}{sign}{time}{point}{rest:0width$}",
        width = usize::from(digits)
    )
}

// ---- a change (Delta) ---------------------------------------------------------------------

/// A change as the value widget Delta shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeltaValue {
    /// A change in percent (2.1 is +2.1 %).
    Pct(f64),
    /// A change in the unit of the number beside it (+3, −0.5).
    Abs(f64),
    /// A change in money, in cents.
    Money(Money),
}

/// Which direction is the good one for a figure: more profit is good, more cost is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Better {
    #[default]
    Higher,
    Lower,
}

/// The way a change went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    /// No change at the digits shown (also a value that is not finite).
    Flat,
}

impl Direction {
    /// The class of the widget: `up`, `down` or `flat`.
    pub const fn class(self) -> &'static str {
        match self {
            Direction::Up => "up",
            Direction::Down => "down",
            Direction::Flat => "flat",
        }
    }
}

/// What the change means for the reader, from its direction and [`Better`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tone {
    Good,
    Bad,
    Neutral,
}

impl Tone {
    /// The class of the widget: `ok`, `danger`, none for a neutral change. The colour is never
    /// the only sign: the text has the sign glyph, the widget an arrow and the screen reader the
    /// words.
    pub const fn class(self) -> Option<&'static str> {
        match self {
            Tone::Good => Some("ok"),
            Tone::Bad => Some("danger"),
            Tone::Neutral => None,
        }
    }
}

/// Everything both twins of Delta write, worked out once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeltaText {
    pub direction: Direction,
    pub tone: Tone,
    /// What is seen: the value with its sign (`+2.1%`, `−€12.50`).
    pub text: String,
    /// What a screen reader reads in its place: `up 2.1 percent`, `minus €12.50`, `unchanged`.
    pub words: String,
}

/// The text of a change. `digits` is the decimals of a percent or a plain number (money has
/// cents).
pub fn delta_text(lang: Lang, value: DeltaValue, better: Better, digits: u8) -> DeltaText {
    let words = texts(lang).value;
    let direction = match value {
        DeltaValue::Pct(x) | DeltaValue::Abs(x) => {
            if !x.is_finite() || rounds_to_zero(x, digits) {
                Direction::Flat
            } else if x > 0.0 {
                Direction::Up
            } else {
                Direction::Down
            }
        }
        DeltaValue::Money(m) => match m.cents {
            0 => Direction::Flat,
            c if c > 0 => Direction::Up,
            _ => Direction::Down,
        },
    };
    let tone = match (direction, better) {
        (Direction::Flat, _) => Tone::Neutral,
        (Direction::Up, Better::Higher) | (Direction::Down, Better::Lower) => Tone::Good,
        _ => Tone::Bad,
    };
    let (text, size) = match value {
        DeltaValue::Pct(x) => (
            signed_percent(lang, x, digits),
            format!("{} {}", number(lang, x.abs(), digits), words.percent_word),
        ),
        DeltaValue::Abs(x) => (signed(lang, x, digits), number(lang, x.abs(), digits)),
        DeltaValue::Money(m) => (money(lang, m, Sign::Always), money(lang, m, Sign::Never)),
    };
    let spoken = match direction {
        Direction::Up => fill(words.up, &[("value", &size)]),
        Direction::Down => fill(words.down, &[("value", &size)]),
        Direction::Flat => words.unchanged.to_string(),
    };
    DeltaText {
        direction,
        tone,
        text,
        words: spoken,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DE: Lang = Lang::German;
    const EN: Lang = Lang::English;

    #[test]
    fn money_is_written_in_each_language() {
        let m = Money::eur(123_456);
        assert_eq!(money(DE, m, Sign::Auto), "1.234,56\u{a0}\u{20ac}");
        assert_eq!(money(EN, m, Sign::Auto), "\u{20ac}1,234.56");
        assert_eq!(money(DE, Money::eur(5), Sign::Auto), "0,05\u{a0}\u{20ac}");
        assert_eq!(money(EN, Money::eur(0), Sign::Auto), "\u{20ac}0.00");
        assert_eq!(
            money(EN, Money::eur(100_000_000), Sign::Auto),
            "\u{20ac}1,000,000.00"
        );
        assert_eq!(
            money(DE, Money::eur(-5), Sign::Auto),
            "\u{2212}0,05\u{a0}\u{20ac}"
        );
        assert_eq!(
            money(EN, Money::eur(-123_456), Sign::Auto),
            "\u{2212}\u{20ac}1,234.56"
        );
    }

    #[test]
    fn money_signs() {
        assert_eq!(money(EN, Money::eur(250), Sign::Always), "+\u{20ac}2.50");
        assert_eq!(
            money(EN, Money::eur(-250), Sign::Always),
            "\u{2212}\u{20ac}2.50"
        );
        assert_eq!(money(EN, Money::eur(0), Sign::Always), "\u{20ac}0.00");
        assert_eq!(money(EN, Money::eur(-250), Sign::Never), "\u{20ac}2.50");
        assert_eq!(
            money(DE, Money::eur(250), Sign::Always),
            "+2,50\u{a0}\u{20ac}"
        );
    }

    #[test]
    fn money_survives_the_extremes() {
        assert_eq!(
            money(EN, Money::eur(i64::MAX), Sign::Auto),
            "\u{20ac}92,233,720,368,547,758.07"
        );
        assert_eq!(
            money(EN, Money::eur(i64::MIN), Sign::Auto),
            "\u{2212}\u{20ac}92,233,720,368,547,758.08"
        );
        assert_eq!(parse_money(EN, "92233720368547758.07"), Ok(i64::MAX));
        assert_eq!(parse_money(EN, "-92233720368547758.08"), Ok(i64::MIN));
        assert_eq!(
            parse_money(EN, "92233720368547758.08"),
            Err(MoneyError::Overflow)
        );
        assert_eq!(
            parse_money(EN, "-92233720368547758.09"),
            Err(MoneyError::Overflow)
        );
        assert_eq!(
            parse_money(EN, "1000000000000000000000"),
            Err(MoneyError::Overflow)
        );
    }

    #[test]
    fn money_is_parsed_in_german_and_english() {
        // the note's three cases, in both languages
        for lang in [DE, EN] {
            assert_eq!(parse_money(lang, "1234.5"), Ok(123_450), "{lang:?}");
            assert_eq!(parse_money(lang, "-0,05"), Ok(-5), "{lang:?}");
        }
        assert_eq!(parse_money(DE, "1.234,56"), Ok(123_456));
        assert_eq!(parse_money(EN, "1,234.56"), Ok(123_456));
        assert_eq!(parse_money(DE, "1.234,56"), parse_money(EN, "1.234,56"));
        assert_eq!(parse_money(DE, "12"), Ok(1200));
        assert_eq!(parse_money(DE, "12,5"), Ok(1250));
        assert_eq!(parse_money(EN, "12.5"), Ok(1250));
        assert_eq!(parse_money(EN, ".5"), Ok(50));
        assert_eq!(parse_money(DE, ",5"), Ok(50));
        assert_eq!(parse_money(DE, "0,00"), Ok(0));
        assert_eq!(parse_money(DE, "-0"), Ok(0));
    }

    #[test]
    fn a_lone_separator_is_a_decimal_or_a_grouping_by_its_digits() {
        assert_eq!(parse_money(DE, "1.234"), Ok(123_400));
        assert_eq!(parse_money(EN, "1,234"), Ok(123_400));
        assert_eq!(parse_money(DE, "1.234.567"), Ok(123_456_700));
        assert_eq!(parse_money(EN, "1,234,567"), Ok(123_456_700));
        assert_eq!(parse_money(DE, "1.5"), Ok(150));
        assert_eq!(parse_money(EN, "1,5"), Ok(150));
        assert_eq!(parse_money(DE, "12345.67"), Ok(1_234_567));
        // a decimal separator that is the language's own is always one
        assert_eq!(parse_money(DE, "1,234"), Err(MoneyError::TooManyDecimals));
        assert_eq!(parse_money(EN, "1.234"), Err(MoneyError::TooManyDecimals));
    }

    #[test]
    fn money_takes_signs_spaces_and_currency_marks() {
        assert_eq!(parse_money(DE, "  \u{2212}12,50 \u{20ac}  "), Ok(-1250));
        assert_eq!(parse_money(DE, "+12,50"), Ok(1250));
        assert_eq!(parse_money(EN, "\u{20ac}12.50"), Ok(1250));
        assert_eq!(parse_money(EN, "\u{20ac} -12.50"), Ok(-1250));
        assert_eq!(parse_money(EN, "-\u{20ac}12.50"), Ok(-1250));
        assert_eq!(parse_money(EN, "12.50 EUR"), Ok(1250));
        assert_eq!(parse_money(DE, "1\u{a0}234,56\u{a0}\u{20ac}"), Ok(123_456));
        assert_eq!(parse_money(DE, "1 234,56"), Ok(123_456));
        assert_eq!(parse_money(EN, "12.500"), Ok(1250));
        assert_eq!(parse_money(EN, "12.5000"), Ok(1250));
    }

    #[test]
    fn money_refuses_what_is_not_an_amount() {
        assert_eq!(parse_money(DE, ""), Err(MoneyError::Empty));
        assert_eq!(parse_money(DE, "   "), Err(MoneyError::Empty));
        for bad in [
            "abc",
            "12a",
            "--5",
            "1,2,3",
            "1.2,3.4",
            "12,",
            "-",
            ",",
            "\u{20ac}",
            "1..2",
            "1,234,56",
            "12.34.5",
            "1.23,456,7",
            "\u{0663}",
        ] {
            assert_eq!(parse_money(DE, bad), Err(MoneyError::Invalid), "{bad}");
            assert_eq!(parse_money(EN, bad), Err(MoneyError::Invalid), "{bad}");
        }
        assert_eq!(parse_money(EN, "1.005"), Err(MoneyError::TooManyDecimals));
        assert_eq!(parse_money(DE, "0,001"), Err(MoneyError::TooManyDecimals));
    }

    #[test]
    fn money_round_trips() {
        for cents in [0, 1, 99, 100, 123_456, -5, -123_456, i64::MAX, i64::MIN] {
            for lang in [DE, EN] {
                let text = money(lang, Money::eur(cents), Sign::Auto);
                assert_eq!(parse_money(lang, &text), Ok(cents), "{text}");
            }
        }
    }

    #[test]
    fn numbers_are_grouped_and_rounded() {
        assert_eq!(number(DE, 1234.5, 1), "1.234,5");
        assert_eq!(number(EN, 1234.5, 1), "1,234.5");
        assert_eq!(number(EN, 1_234_567.891, 2), "1,234,567.89");
        assert_eq!(number(EN, 999.0, 0), "999");
        assert_eq!(number(EN, 1000.0, 0), "1,000");
        assert_eq!(number(DE, 0.4, 0), "0");
        assert_eq!(number(DE, 0.6, 0), "1");
        assert_eq!(number(EN, 2.0, 3), "2.000");
        assert_eq!(number(EN, -1234.5, 1), "\u{2212}1,234.5");
        assert_eq!(number(EN, 0.0, 1), "0.0");
    }

    #[test]
    fn no_minus_zero_and_no_float_garbage() {
        assert_eq!(number(EN, -0.0, 1), "0.0");
        assert_eq!(number(EN, -0.04, 1), "0.0");
        assert_eq!(number(EN, -0.06, 1), "\u{2212}0.1");
        assert_eq!(signed(EN, -0.04, 1), "0.0");
        assert_eq!(signed(EN, 0.04, 1), "0.0");
        assert_eq!(signed(DE, 0.06, 1), "+0,1");
        assert_eq!(percent(DE, -0.01, 1), "0,0\u{a0}%");
    }

    #[test]
    fn not_finite_is_a_dash() {
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(number(EN, x, 1), "\u{2013}");
            assert_eq!(signed(DE, x, 1), "\u{2013}");
            assert_eq!(percent(EN, x, 1), "\u{2013}");
            assert_eq!(signed_percent(DE, x, 1), "\u{2013}");
        }
    }

    #[test]
    fn huge_digits_and_values_do_not_break() {
        assert_eq!(number(EN, 1.0, 255).len(), 2 + usize::from(MAX_DIGITS));
        assert!(number(EN, 1e300, 0).starts_with("1,000"));
        assert!(number(EN, f64::MAX, 0).len() > 300);
    }

    #[test]
    fn percent_signed_and_plain() {
        assert_eq!(percent(DE, 2.1, 1), "2,1\u{a0}%");
        assert_eq!(percent(EN, 2.1, 1), "2.1%");
        assert_eq!(percent(EN, 1234.0, 0), "1,234%");
        assert_eq!(signed_percent(DE, 2.1, 1), "+2,1\u{a0}%");
        assert_eq!(signed_percent(EN, -2.1, 1), "\u{2212}2.1%");
        assert_eq!(signed(EN, 3.0, 0), "+3");
        assert_eq!(signed(DE, -0.5, 1), "\u{2212}0,5");
        assert_eq!(number_with(EN, 3.0, 0, Sign::Never), "3");
        assert_eq!(number_with(EN, -3.0, 0, Sign::Never), "3");
    }

    #[test]
    fn durations_and_clocks() {
        assert_eq!(duration(0), "0 s");
        assert_eq!(duration(45), "45 s");
        assert_eq!(duration(60), "1 min 00 s");
        assert_eq!(duration(725), "12 min 05 s");
        assert_eq!(duration(3905), "1 h 05 min");
        assert_eq!(duration(90_000), "25 h 00 min");
        assert_eq!(duration(-725), "\u{2212}12 min 05 s");
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(45), "0:45");
        assert_eq!(clock(725), "12:05");
        assert_eq!(clock(3905), "1:05:05");
        assert_eq!(clock(-3905), "\u{2212}1:05:05");
        assert!(duration(i64::MIN).starts_with('\u{2212}'));
    }

    #[test]
    fn a_change_says_its_direction_in_text_arrow_class_and_words() {
        let up = delta_text(EN, DeltaValue::Pct(2.1), Better::Higher, 1);
        assert_eq!(
            (up.direction, up.tone, up.text.as_str(), up.words.as_str()),
            (Direction::Up, Tone::Good, "+2.1%", "up 2.1 percent")
        );
        let down = delta_text(DE, DeltaValue::Pct(-2.1), Better::Higher, 1);
        assert_eq!(
            (
                down.direction,
                down.tone,
                down.text.as_str(),
                down.words.as_str()
            ),
            (
                Direction::Down,
                Tone::Bad,
                "\u{2212}2,1\u{a0}%",
                "minus 2,1 Prozent"
            )
        );
        // lower is better: a rise is bad, a fall is good
        let cost = delta_text(EN, DeltaValue::Pct(4.0), Better::Lower, 0);
        assert_eq!((cost.direction, cost.tone), (Direction::Up, Tone::Bad));
        let saved = delta_text(EN, DeltaValue::Abs(-3.0), Better::Lower, 0);
        assert_eq!((saved.direction, saved.tone), (Direction::Down, Tone::Good));
        assert_eq!(
            (saved.text.as_str(), saved.words.as_str()),
            ("\u{2212}3", "down 3")
        );
        let spent = delta_text(EN, DeltaValue::Money(Money::eur(-1250)), Better::Lower, 1);
        assert_eq!(
            (spent.text.as_str(), spent.words.as_str(), spent.tone),
            ("\u{2212}\u{20ac}12.50", "down \u{20ac}12.50", Tone::Good)
        );
    }

    #[test]
    fn a_change_that_rounds_to_nothing_is_flat_and_neutral() {
        for value in [
            DeltaValue::Pct(0.0),
            DeltaValue::Pct(-0.04),
            DeltaValue::Abs(f64::NAN),
            DeltaValue::Money(Money::eur(0)),
        ] {
            let flat = delta_text(EN, value, Better::Lower, 1);
            assert_eq!(
                (flat.direction, flat.tone),
                (Direction::Flat, Tone::Neutral)
            );
            assert_eq!(flat.words, "unchanged");
            assert!(
                !flat.text.contains('+') && !flat.text.contains('\u{2212}'),
                "{}",
                flat.text
            );
        }
        assert_eq!(
            delta_text(EN, DeltaValue::Pct(-0.04), Better::Higher, 1).text,
            "0.0%"
        );
        assert_eq!(
            delta_text(DE, DeltaValue::Pct(0.0), Better::Higher, 0).words,
            "unverändert"
        );
        // the same change is visible with more digits
        assert_eq!(
            delta_text(EN, DeltaValue::Pct(-0.04), Better::Higher, 2).direction,
            Direction::Down
        );
    }

    #[test]
    fn a_time_around_a_zero_time_has_a_sign_and_whole_minutes() {
        assert_eq!(relative_time(EN, "T", -10.0, 0), "T\u{2212}0:10");
        assert_eq!(relative_time(EN, "T", 65.4, 0), "T+1:05");
        assert_eq!(relative_time(EN, "T", 0.0, 0), "T+0:00");
        assert_eq!(relative_time(EN, "T", -0.2, 0), "T+0:00", "no minus zero");
        assert_eq!(relative_time(EN, "T", 59.96, 1), "T+1:00.0");
        assert_eq!(relative_time(DE, "H", -2.45, 2), "H\u{2212}0:02,45");
        assert_eq!(relative_time(EN, "T", 3725.0, 0), "T+1:02:05");
        assert_eq!(relative_time(EN, "T", f64::NAN, 0), "T+0:00");
    }

    #[test]
    fn a_range_is_a_sentence_in_each_language() {
        assert_eq!(
            range(EN, Some(0.0), Some(500.0)).as_deref(),
            Some("Between 0 and 500.")
        );
        assert_eq!(
            range(DE, Some(0.25), Some(1000.0)).as_deref(),
            Some("Zwischen 0,25 und 1000.")
        );
        assert_eq!(
            range(EN, Some(-2.5), None).as_deref(),
            Some("At least \u{2212}2.5.")
        );
        assert_eq!(
            range(DE, None, Some(12.0)).as_deref(),
            Some("Höchstens 12.")
        );
        assert_eq!(range(EN, None, None), None);
        assert_eq!(
            range(EN, Some(-0.0000001), Some(1.0)).as_deref(),
            Some("Between 0 and 1.")
        );
    }
}

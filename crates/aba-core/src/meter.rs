//! What a progress bar and a meter of both twins share (0.11.0): their numbers made harmless
//! and the value text they show when the app gives none, so a server-rendered and a
//! client-rendered page read the same.

use crate::format::number;
use crate::{Lang, fill, texts};

/// `value` as a whole percent of `max`, kept between 0 and 100; 0 when `max` is not positive or
/// a number is not one.
pub fn percent_of(value: f64, max: f64) -> u32 {
    if max.is_nan() || max <= 0.0 || value.is_nan() {
        return 0;
    }
    (value / max * 100.0).round().clamp(0.0, 100.0) as u32
}

/// A progress bar's `(value, max)`: `max` is a finite number above zero (else 1, and nothing is
/// done), `value` a finite number between 0 and `max` (else 0).
pub fn progress_range(value: f64, max: f64) -> (f64, f64) {
    if !(max.is_finite() && max > 0.0) {
        return (0.0, 1.0);
    }
    let value = if value.is_finite() { value } else { 0.0 };
    (value.clamp(0.0, max), max)
}

/// The value text of a progress bar the app gives none: the percentage (`30 %`, with a no-break
/// space).
pub fn progress_text(lang: Lang, value: f64, max: f64) -> String {
    let (value, max) = progress_range(value, max);
    fill(
        texts(lang).widgets.percent,
        &[("n", &percent_of(value, max).to_string())],
    )
}

/// A meter's range: `min` is finite (else 0), `max` is finite and above `min` (else `min + 1`).
pub fn meter_range(min: f64, max: f64) -> (f64, f64) {
    let min = if min.is_finite() { min } else { 0.0 };
    let max = if max.is_finite() && max > min {
        max
    } else {
        min + 1.0
    };
    (min, max)
}

/// `value` held in the range `(min, max)` of [`meter_range`]; `min` for a number that is none.
pub fn held(value: f64, (min, max): (f64, f64)) -> f64 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        min
    }
}

/// The value text of a meter the app gives none: the number as the language writes it, with at
/// most two decimals and no zeros at their end (`0,3`, `62`, `1,500`). Pass the held value.
pub fn meter_text(lang: Lang, value: f64) -> String {
    let value = if value.is_finite() { value } else { 0.0 };
    let written = number(lang, value, 2);
    let decimal = match lang {
        Lang::German => ',',
        Lang::English => '.',
    };
    match written.split_once(decimal) {
        Some((whole, frac)) => {
            let frac = frac.trim_end_matches('0');
            if frac.is_empty() {
                whole.to_string()
            } else {
                format!("{whole}{decimal}{frac}")
            }
        }
        None => written,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_percentage_is_rounded_and_kept_in_range() {
        assert_eq!(percent_of(30.0, 100.0), 30);
        assert_eq!(percent_of(1.0, 3.0), 33);
        assert_eq!(percent_of(2.0, 3.0), 67);
        assert_eq!(percent_of(150.0, 100.0), 100);
        assert_eq!(percent_of(-5.0, 100.0), 0);
        assert_eq!(percent_of(5.0, 0.0), 0);
        assert_eq!(percent_of(f64::NAN, 100.0), 0);
    }

    #[test]
    fn a_number_that_is_none_does_no_harm() {
        assert_eq!(progress_range(f64::NAN, 100.0), (0.0, 100.0));
        assert_eq!(progress_range(f64::INFINITY, 100.0), (0.0, 100.0));
        assert_eq!(progress_range(5.0, 0.0), (0.0, 1.0));
        assert_eq!(progress_range(5.0, f64::NAN), (0.0, 1.0));
        assert_eq!(progress_range(250.0, 100.0), (100.0, 100.0));
        assert_eq!(progress_range(-3.0, 100.0), (0.0, 100.0));
        assert_eq!(meter_range(f64::NAN, f64::INFINITY), (0.0, 1.0));
        assert_eq!(meter_range(10.0, 3.0), (10.0, 11.0));
        assert_eq!(held(f64::NAN, (10.0, 20.0)), 10.0);
        assert_eq!(held(25.0, (10.0, 20.0)), 20.0);
        assert_eq!(meter_text(Lang::English, f64::NAN), "0");
    }

    #[test]
    fn a_value_is_written_short_in_the_language() {
        assert_eq!(meter_text(Lang::English, 62.0), "62");
        assert_eq!(meter_text(Lang::English, 0.1 + 0.2), "0.3");
        assert_eq!(meter_text(Lang::German, 0.1 + 0.2), "0,3");
        assert_eq!(meter_text(Lang::English, 1.0 / 3.0), "0.33");
        assert_eq!(meter_text(Lang::German, 1500.0), "1.500");
        assert_eq!(meter_text(Lang::English, 1500.0), "1,500");
        assert_eq!(meter_text(Lang::German, -2.5), "\u{2212}2,5");
        assert_eq!(progress_text(Lang::German, 3.0, 8.0), "38\u{a0}%");
    }
}

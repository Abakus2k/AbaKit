//! A text as a QR code (0.10.0), drawn as one SVG path: what `QrCode` of both twins shares.

use std::fmt::Write as _;

use qrcode::{Color, EcLevel, QrCode};

/// The empty edge a scanner needs around a code, in modules.
const QUIET: usize = 4;
/// The least size of a module in px: smaller ones are hard to read from a screen.
const MODULE_PX: f64 = 4.0;

/// The drawing of a code, in modules, with the empty edge around it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrGeom {
    /// How many modules it is wide and high, with the edge.
    pub side: usize,
    /// The dark modules.
    pub path: String,
}

impl QrGeom {
    pub fn view_box(&self) -> String {
        format!("0 0 {0} {0}", self.side)
    }

    /// The px it is wide: `least`, or more where its modules would be too small.
    pub fn px(&self, least: f64) -> f64 {
        let least = if least.is_finite() { least } else { 0.0 };
        (self.side as f64 * MODULE_PX).max(least).round()
    }
}

/// The side in px of a code drawn at a fixed size (`QrCode`'s `size`): the px the drawn square with
/// its empty edge takes, whatever the text. None for no size, and for one that is zero, negative,
/// less than one px or not a number: the code then takes its size from the text.
pub fn fixed_px(size: Option<f64>) -> Option<f64> {
    size.filter(|px| px.is_finite() && *px >= 1.0)
        .map(f64::round)
}

/// The code of `text`, a seventh of which may be unreadable; none for an empty text and for one
/// that is too long (about 2,300 bytes).
pub fn qr(text: &str) -> Option<QrGeom> {
    if text.is_empty() {
        return None;
    }
    let code = QrCode::with_error_correction_level(text, EcLevel::M).ok()?;
    let width = code.width();
    let dark = code.to_colors();
    let mut path = String::new();
    for (y, row) in dark.chunks(width).enumerate() {
        let mut x = 0;
        while x < width {
            let run = row[x..].iter().take_while(|c| **c == Color::Dark).count();
            if run == 0 {
                x += 1;
                continue;
            }
            // Writing to a string does not fail.
            let _ = write!(path, "M{} {}h{run}v1h-{run}z", x + QUIET, y + QUIET);
            x += run;
        }
    }
    Some(QrGeom {
        side: width + 2 * QUIET,
        path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_has_its_three_corners_and_an_empty_edge() {
        let code = qr("https://example.org/a").expect("a code");
        // 21 bytes fit version 2: 25 modules and the edge.
        assert_eq!(code.side, 33);
        assert_eq!(code.view_box(), "0 0 33 33");
        // The top rows of the finder patterns: seven dark modules in two corners.
        assert!(code.path.starts_with("M4 4h7v1h-7z"), "{}", code.path);
        assert!(code.path.contains("M22 4h7v1h-7z") && code.path.contains("M4 22h7v1h-7z"));
        let columns = code.path.split('M').skip(1).map(|p| {
            let x: usize = p
                .split(' ')
                .next()
                .and_then(|x| x.parse().ok())
                .unwrap_or(0);
            let run = p.split('h').nth(1).and_then(|r| r.split('v').next());
            (
                x,
                x + run.and_then(|r| r.parse::<usize>().ok()).unwrap_or(99),
            )
        });
        assert!(columns.into_iter().all(|(from, to)| from >= 4 && to <= 29));
    }

    #[test]
    fn its_modules_are_never_too_small() {
        let short = qr("a").expect("a code");
        assert_eq!((short.side, short.px(160.0)), (29, 160.0));
        let long = qr(&"a".repeat(500)).expect("a code");
        assert!(long.px(160.0) >= long.side as f64 * 4.0);
        assert_eq!(short.px(f64::NAN), 116.0);
    }

    #[test]
    fn a_fixed_size_is_a_whole_number_of_px_or_none() {
        assert_eq!(fixed_px(Some(224.0)), Some(224.0));
        assert_eq!(fixed_px(Some(223.6)), Some(224.0));
        for bad in [0.0, -5.0, 0.4, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(fixed_px(Some(bad)), None, "{bad}");
        }
        assert_eq!(fixed_px(None), None);
    }

    #[test]
    fn nothing_and_too_much_have_no_code() {
        assert_eq!(qr(""), None);
        assert_eq!(qr(&"a".repeat(5000)), None);
        assert!(qr("Grüße, 東京").is_some());
    }
}

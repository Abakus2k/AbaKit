//! The chart geometry both twins share: aba-kit's maud charts (`aba_kit::ui`) and aba-ui's
//! Leptos charts call the same functions and only turn the result into markup, so for the same
//! input both write the same SVG, byte for byte (docs/charts.md holds the markup contract).
//!
//! Pure Rust, no dependency, no clock and no time zone: it builds for the host and for
//! `wasm32-unknown-unknown`.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`scale`] | [`Linear`], [`nice_ticks`], the calendar [`Day`] with [`date_ticks`], label crowding ([`thin_labels`], [`text_px`]) |
//! | [`path`] | [`coord`], the one writer of every number in a chart; [`path::line`], [`path::area`], [`path::bar`] |
//! | [`line`](mod@line) | [`line()`](fn@line): a [`LineSpec`] in, a [`LineGeom`] out; [`moving_average`] |
//! | [`live`](mod@live) | [`live()`](fn@live): up to a few long series over seconds that grow while they are shown (0.10.0) |
//! | [`small`] | [`bars`], [`spark`], [`dot_pair`], [`share`], [`heat_step`], [`heat_level`] |
//!
//! The plot of a line or a bar chart is one SVG with the view box `0 0` [`PLOT_W`] `height`
//! that stretches to the width of its box (`preserveAspectRatio="none"`, strokes with
//! `vector-effect="non-scaling-stroke"`); its axis labels sit in SVGs that keep their size,
//! placed in percent. So x is in view-box units (0 to 1000), y in pixels.
//!
//! A value that is not finite (NaN, an infinity) is refused everywhere: it counts as a missing
//! value, so it never reaches a coordinate, an axis or a read-out.

pub mod line;
pub mod live;
pub mod path;
pub mod scale;
pub mod small;

use std::fmt;
use std::sync::Arc;

pub use line::{
    EndLabel, HoverRow, HoverSlot, LineGeom, LineSpec, SeriesGeom, XTick, YTick, line,
    moving_average,
};
pub(crate) use live::place_marks;
pub use live::{
    CursorRow, LIVE_LEAST_HEIGHT, LimitLine, LiveCursor, LiveGeom, LiveLimit, LiveLine, LiveMark,
    LivePath, LiveSpec, MarkLine, TimeTick, live, live_cursor, live_height, moved_range, time_text,
    zoomed_range,
};
pub use path::{End, Gaps, coord};
pub use scale::{
    Anchor, DateKind, DateTick, Day, Linear, date_tick_label, date_ticks, day_label,
    day_label_long, month_short, nice_ticks, text_px, thin_labels, tick_digits,
};
pub use small::{
    Band, BarGeom, BarItem, BarLayout, BarRow, BarSpec, Better, CategoryLabel, DotPairGeom, DotRow,
    Lead, ShareSeg, SparkGeom, ValueTick, bars, dot_pair, dot_pair_by, heat_level, heat_step,
    share, spark,
};

/// The width of a plot's view box: x runs from 0 to this.
pub const PLOT_W: f64 = 1000.0;

/// The room above the highest and below the lowest y tick inside a plot, in px, so a line on the
/// frame is not cut in half.
pub const PLOT_PAD: f64 = 8.0;

/// The narrowest plot on a phone (a 320 px screen), in px: the axis labels a phone shows must
/// fit it.
pub const PHONE_PLOT_PX: f64 = 200.0;

/// A series' colour: 1 to 8 are the categorical colours (`--series-1` to `--series-8`, class
/// `s-1` to `s-8`), 0 is the neutral context line (`--series-0`, class `s-0`). A ninth series
/// gets no ninth hue: it is a context line. A number above 8 is read as 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Slot(pub u8);

impl Slot {
    /// The neutral context line.
    pub const NEUTRAL: Slot = Slot(0);

    /// The colour of the `index`th series (0-based): slots 1 to 8 in order, then the neutral
    /// slot. A colour follows its entity: give a series the same slot on every chart.
    pub fn nth(index: usize) -> Slot {
        if index < 8 {
            Slot(index as u8 + 1)
        } else {
            Slot::NEUTRAL
        }
    }

    /// The slot as the markup writes it (1..=8, else 0).
    pub fn get(self) -> u8 {
        if self.0 <= 8 { self.0 } else { 0 }
    }

    /// Its class: `s-0` to `s-8`.
    pub fn class(self) -> String {
        format!("s-{}", self.get())
    }
}

/// How a line is drawn. A dash is a second signal beside the colour (never colour alone).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Dash {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

impl Dash {
    /// Its class (`dash-dashed`, `dash-dotted`), none for a solid line.
    pub fn class(self) -> Option<&'static str> {
        match self {
            Dash::Solid => None,
            Dash::Dashed => Some("dash-dashed"),
            Dash::Dotted => Some("dash-dotted"),
        }
    }
}

/// One series: its id (stable, for the legend toggle and the markup), its label (what a person
/// reads), its colour slot and dash, and one value per x (`None` where it has none).
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub id: String,
    pub label: String,
    pub slot: Slot,
    pub dash: Dash,
    pub values: Vec<Option<f64>>,
}

impl Series {
    /// A solid series in `slot`.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        slot: Slot,
        values: Vec<Option<f64>>,
    ) -> Series {
        Series {
            id: id.into(),
            label: label.into(),
            slot,
            dash: Dash::Solid,
            values,
        }
    }

    /// Drawn with `dash`.
    pub fn dash(mut self, dash: Dash) -> Series {
        self.dash = dash;
        self
    }

    /// The value at `i` when it is finite.
    pub fn at(&self, i: usize) -> Option<f64> {
        self.values
            .get(i)
            .copied()
            .flatten()
            .filter(|v| v.is_finite())
    }

    /// The last finite value and its index.
    pub fn last(&self) -> Option<(usize, f64)> {
        (0..self.values.len())
            .rev()
            .find_map(|i| self.at(i).map(|v| (i, v)))
    }
}

/// The x axis: labels at even steps (categories, points in time the app has written), or
/// calendar days placed by their date (a missing day leaves room). Give the days ascending and
/// each once; days out of order still draw one line from left to right with hover bands that
/// never overlap (`data-i` stays the index given), and a day given twice shares its x.
#[derive(Debug, Clone, PartialEq)]
pub enum XAxis {
    Labels(Vec<String>),
    Days(Vec<Day>),
}

impl XAxis {
    /// How many x there are.
    pub fn len(&self) -> usize {
        match self {
            XAxis::Labels(labels) => labels.len(),
            XAxis::Days(days) => days.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// How a value is written on an axis and in a read-out: a function of the value and the number
/// of decimals (`aba_core::format` writes numbers in the page's language). Two units are equal
/// when they are the same function.
#[derive(Clone)]
pub struct Unit(Arc<dyn Fn(f64, u8) -> String + Send + Sync>);

impl Unit {
    pub fn new(write: impl Fn(f64, u8) -> String + Send + Sync + 'static) -> Unit {
        Unit(Arc::new(write))
    }

    /// The value with a point and the decimals, nothing else ("2.5"): for tests and as a start.
    pub fn plain() -> Unit {
        Unit::new(|v, digits| format!("{v:.0$}", usize::from(digits)))
    }

    /// `value` written with `digits` decimals. A value that rounds to zero at `digits` is
    /// written as zero, so no unit writes a minus zero ("-0.0", "−0,0 %" with the real minus,
    /// "+0.0" for a small negative), whatever sign it writes.
    pub fn write(&self, value: f64, digits: u8) -> String {
        // -0.0 and NaN: the first is zero, the second never rounds to zero
        if (value * 10f64.powi(i32::from(digits))).round() == 0.0 {
            (self.0)(0.0, digits)
        } else {
            (self.0)(value, digits)
        }
    }
}

impl Default for Unit {
    fn default() -> Unit {
        Unit::plain()
    }
}

impl fmt::Debug for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Unit(..)")
    }
}

impl PartialEq for Unit {
    fn eq(&self, other: &Unit) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// The size a chart is laid out for, in px: `width` is the plot's width the labels must fit
/// (the plot stretches; the label crowding rules assume at least this much), `height` the plot's
/// height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub fn new(width: f64, height: f64) -> Size {
        Size { width, height }
    }
}

impl Default for Size {
    /// A plot about 300 px wide (two panels side by side on a wide screen) and 200 px high.
    fn default() -> Size {
        Size {
            width: 300.0,
            height: 200.0,
        }
    }
}

/// The finite values among `values`.
pub(crate) fn finite(values: impl IntoIterator<Item = Option<f64>>) -> Vec<f64> {
    values
        .into_iter()
        .flatten()
        .filter(|v| v.is_finite())
        .collect()
}

/// `text` cut to `max` characters with an ellipsis, so one long name cannot push a column off
/// a phone's screen (the full name stays in the legend, the read-out and the table).
pub fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_run_from_one_to_eight_then_turn_neutral() {
        assert_eq!(Slot::nth(0), Slot(1));
        assert_eq!(Slot::nth(7), Slot(8));
        assert_eq!(Slot::nth(8), Slot::NEUTRAL);
        assert_eq!(Slot::nth(11).class(), "s-0");
        assert_eq!(Slot(3).class(), "s-3");
        assert_eq!(Slot(12).class(), "s-0");
        assert_eq!(Dash::Dashed.class(), Some("dash-dashed"));
        assert_eq!(Dash::Solid.class(), None);
    }

    #[test]
    fn a_unit_never_writes_minus_zero() {
        let unit = Unit::plain();
        assert_eq!(unit.write(2.26, 1), "2.3");
        assert_eq!(unit.write(-0.04, 1), "0.0");
        assert_eq!(unit.write(-0.06, 1), "-0.1");
        assert_eq!(unit.write(-0.0, 1), "0.0");
        assert_eq!(unit, unit.clone());
        assert_ne!(unit, Unit::plain());
        // a signed percent with the real minus (U+2212) and a plus, as aba_core::format writes
        let signed = Unit::new(|v, digits| {
            let body = format!("{:.1$}", v.abs(), usize::from(digits)).replace('.', ",");
            let sign = if v > 0.0 {
                "+"
            } else if v < 0.0 {
                "\u{2212}"
            } else {
                ""
            };
            format!("{sign}{body} %")
        });
        assert_eq!(signed.write(-0.04, 1), "0,0 %");
        assert_eq!(signed.write(0.04, 1), "0,0 %");
        assert_eq!(signed.write(-0.06, 1), "\u{2212}0,1 %");
        assert_eq!(signed.write(2.25, 0), "+2 %");
        assert_eq!(signed.write(-0.4, 0), "0 %");
    }

    #[test]
    fn a_series_skips_what_is_not_finite() {
        let s = Series::new(
            "a",
            "A",
            Slot(1),
            vec![Some(1.0), Some(f64::NAN), None, Some(f64::INFINITY)],
        );
        assert_eq!(s.at(0), Some(1.0));
        assert_eq!(s.at(1), None);
        assert_eq!(s.at(9), None);
        assert_eq!(s.last(), Some((0, 1.0)));
    }

    #[test]
    fn clip_keeps_short_names() {
        assert_eq!(clip("series-a", 20), "series-a");
        assert_eq!(clip("a very long name of a series", 10), "a very lo…");
        assert_eq!(clip("äöüäöüäöüäöü", 5).chars().count(), 5);
    }
}

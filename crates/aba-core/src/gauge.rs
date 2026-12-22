//! The geometry of the gauge both twins draw (0.10.0): a range with zones and a marker, as a bar
//! or as a half circle. Everything is an SVG attribute (a percentage, a path, a `rotate(..)`),
//! never a style, so a server-rendered page draws the same under the apps' CSP.
//!
//! The levels differ in thickness as well as in colour (a normal zone is the thinnest, a warning
//! zone the thickest), so the zones can be told apart without seeing the colours.

use crate::lang::Lang;
use crate::live::{LiveState, value_text};

/// What it means when the value is in a zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum ZoneLevel {
    /// Where the value should be.
    #[default]
    Normal,
    Caution,
    Warning,
}

impl ZoneLevel {
    /// The class of the zone's shape.
    pub const fn class(self) -> &'static str {
        match self {
            ZoneLevel::Normal => "gauge-zone",
            ZoneLevel::Caution => "gauge-zone caution",
            ZoneLevel::Warning => "gauge-zone warning",
        }
    }

    /// The state of a value inside the zone.
    pub const fn state(self) -> LiveState {
        match self {
            ZoneLevel::Normal => LiveState::Normal,
            ZoneLevel::Caution => LiveState::Caution,
            ZoneLevel::Warning => LiveState::Warning,
        }
    }

    /// How thick the zone is drawn, in px of the bar.
    const fn thickness(self) -> u32 {
        match self {
            ZoneLevel::Normal => 8,
            ZoneLevel::Caution => 12,
            ZoneLevel::Warning => 16,
        }
    }
}

/// A part of a gauge's range, both ends included.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GaugeZone {
    pub from: f64,
    pub to: f64,
    pub level: ZoneLevel,
}

impl GaugeZone {
    /// The part of the range where the value should be.
    pub const fn normal(from: f64, to: f64) -> GaugeZone {
        GaugeZone {
            from,
            to,
            level: ZoneLevel::Normal,
        }
    }

    pub const fn caution(from: f64, to: f64) -> GaugeZone {
        GaugeZone {
            from,
            to,
            level: ZoneLevel::Caution,
        }
    }

    pub const fn warning(from: f64, to: f64) -> GaugeZone {
        GaugeZone {
            from,
            to,
            level: ZoneLevel::Warning,
        }
    }
}

/// How a gauge is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GaugeShape {
    /// A horizontal bar, as wide as its place.
    #[default]
    Bar,
    /// A half circle with a needle.
    Arc,
}

impl GaugeShape {
    /// The class beside `.gauge`; empty for the bar.
    pub const fn class(self) -> &'static str {
        match self {
            GaugeShape::Bar => "",
            GaugeShape::Arc => "arc",
        }
    }
}

/// The height of the bar's drawing, in px.
pub const BAR_HEIGHT: u32 = 32;
/// The line the bar's zones are centred on, from the top.
const BAR_MIDDLE: u32 = 21;
/// The marker of the bar at its own origin: a triangle over the bar and a line across it.
pub const BAR_MARK: &str = "M-8 0H8L1.5 11V32H-1.5V11Z";
/// The coordinates of the arc's drawing.
pub const ARC_VIEW: &str = "0 0 200 108";
/// The needle of the arc, pointing up; it turns around the middle of the circle.
pub const ARC_MARK: &str = "M100 3L95 62H105Z";
const ARC_RADIUS: f64 = 84.0;

/// One zone, ready to draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneDraw {
    pub class: &'static str,
    /// The bar: `x` and `width` in percent, `y` and `height` in px.
    pub x: String,
    pub width: String,
    pub y: u32,
    pub height: u32,
    /// The arc: the path of its stroke.
    pub d: String,
}

/// Where `value` stands between `min` and `max`, from 0 to 1 (a value outside stands at the
/// end). 0 for a range that is none.
pub fn fraction(min: f64, max: f64, value: f64) -> f64 {
    let at = (value - min) / (max - min);
    if at.is_finite() {
        at.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// A number with at most two decimals, no trailing zeros and no minus zero.
fn short(x: f64) -> String {
    let text = format!("{x:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".to_string()
    } else {
        text.to_string()
    }
}

/// `at` (0 to 1) as the `x` of the bar's marker or zone.
pub fn percent(at: f64) -> String {
    format!("{}%", short(at * 100.0))
}

/// The `transform` that turns the arc's needle to `at` (0 to 1).
pub fn turn(at: f64) -> String {
    format!("rotate({} 100 100)", short(at.mul_add(180.0, -90.0)))
}

/// The arc's path between two places (0 to 1), from left to right over the top.
fn arc(from: f64, to: f64) -> String {
    let point = |at: f64| {
        let angle = std::f64::consts::PI * (1.0 - at);
        (
            short(ARC_RADIUS.mul_add(angle.cos(), 100.0)),
            short(ARC_RADIUS.mul_add(-angle.sin(), 100.0)),
        )
    };
    let ((x0, y0), (x1, y1)) = (point(from), point(to));
    format!("M{x0} {y0}A{ARC_RADIUS} {ARC_RADIUS} 0 0 1 {x1} {y1}")
}

/// The path of the whole range: the track under the zones.
pub fn arc_track() -> String {
    arc(0.0, 1.0)
}

/// The zones of a gauge from `min` to `max`, cut to the range, the stronger ones last (on top).
/// A zone outside the range or without a width is left out.
pub fn zones(min: f64, max: f64, zones: &[GaugeZone]) -> Vec<ZoneDraw> {
    let mut sorted: Vec<&GaugeZone> = zones.iter().collect();
    sorted.sort_by_key(|zone| zone.level);
    sorted
        .into_iter()
        .filter_map(|zone| {
            let (from, to) = (fraction(min, max, zone.from), fraction(min, max, zone.to));
            (to > from).then(|| {
                let height = zone.level.thickness();
                ZoneDraw {
                    class: zone.level.class(),
                    x: percent(from),
                    width: percent(to - from),
                    y: BAR_MIDDLE - height / 2,
                    height,
                    d: arc(from, to),
                }
            })
        })
        .collect()
}

/// The state of `value` by the zones it is in: the strongest one's, normal outside every zone. A
/// value outside `min` to `max` counts as the end it is beyond.
pub fn zone_state(min: f64, max: f64, zones: &[GaugeZone], value: f64) -> LiveState {
    let value = if min <= max {
        value.clamp(min, max)
    } else {
        value
    };
    zones
        .iter()
        .filter(|zone| (zone.from..=zone.to).contains(&value))
        .map(|zone| zone.level)
        .max()
        .unwrap_or_default()
        .state()
}

/// The end of the range whose number is the longer text: how much room the number needs.
pub fn widest_end(lang: Lang, min: f64, max: f64, digits: u8) -> f64 {
    let long = |end| value_text(lang, Some(end), digits).chars().count();
    if long(min) > long(max) { min } else { max }
}

/// The decimals an end of the scale is written with: none for a whole number.
pub fn end_digits(end: f64, digits: u8) -> u8 {
    if end.fract() == 0.0 { 0 } else { digits }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZONES: [GaugeZone; 3] = [
        GaugeZone::warning(90.0, 120.0),
        GaugeZone::normal(20.0, 70.0),
        GaugeZone::caution(70.0, 90.0),
    ];

    #[test]
    fn a_value_has_a_place_in_the_range_and_stays_inside() {
        assert_eq!(fraction(0.0, 200.0, 50.0), 0.25);
        assert_eq!(fraction(-10.0, 10.0, 0.0), 0.5);
        assert_eq!(fraction(0.0, 10.0, -5.0), 0.0);
        assert_eq!(fraction(0.0, 10.0, 50.0), 1.0);
        assert_eq!(fraction(5.0, 5.0, 5.0), 0.0, "a range that is none");
        assert_eq!(fraction(0.0, 1.0, f64::NAN), 0.0);
    }

    #[test]
    fn the_zones_are_cut_to_the_range_and_the_strong_ones_lie_on_top() {
        let drawn = zones(0.0, 100.0, &ZONES);
        let classes: Vec<_> = drawn.iter().map(|z| z.class).collect();
        assert_eq!(
            classes,
            ["gauge-zone", "gauge-zone caution", "gauge-zone warning"]
        );
        assert_eq!(
            (drawn[0].x.as_str(), drawn[0].width.as_str()),
            ("20%", "50%")
        );
        assert_eq!(
            (drawn[2].x.as_str(), drawn[2].width.as_str()),
            ("90%", "10%")
        );
        // Thicker the stronger, on one middle line.
        for pair in drawn.windows(2) {
            assert!(pair[0].height < pair[1].height);
        }
        assert!(drawn.iter().all(|z| z.y + z.height / 2 == BAR_MIDDLE));
        // Outside, or without a width.
        let none = [
            GaugeZone::caution(110.0, 120.0),
            GaugeZone::normal(5.0, 5.0),
        ];
        assert!(zones(0.0, 100.0, &none).is_empty());
    }

    #[test]
    fn the_arc_runs_from_left_over_the_top_to_the_right() {
        assert_eq!(arc_track(), "M16 100A84 84 0 0 1 184 100");
        assert_eq!(arc(0.0, 0.5), "M16 100A84 84 0 0 1 100 16");
        assert_eq!(turn(0.0), "rotate(-90 100 100)");
        assert_eq!(turn(0.5), "rotate(0 100 100)");
        assert_eq!(turn(1.0), "rotate(90 100 100)");
        assert_eq!(percent(1.0 / 3.0), "33.33%");
    }

    #[test]
    fn the_strongest_zone_the_value_is_in_gives_the_state() {
        let at = |value| zone_state(0.0, 100.0, &ZONES, value);
        assert_eq!(at(10.0), LiveState::Normal, "in no zone");
        assert_eq!(at(50.0), LiveState::Normal);
        assert_eq!(
            at(70.0),
            LiveState::Caution,
            "a shared border is the stronger"
        );
        assert_eq!(at(90.0), LiveState::Warning);
        assert_eq!(at(500.0), LiveState::Warning, "beyond the end");
        assert_eq!(zone_state(0.0, 100.0, &[], 50.0), LiveState::Normal);
    }

    #[test]
    fn the_longer_number_of_the_two_ends_gives_the_width() {
        let en = Lang::English;
        assert_eq!(widest_end(en, 0.0, 80.0, 1), 80.0);
        assert_eq!(widest_end(en, -120.0, -30.0, 0), -120.0);
        assert_eq!(widest_end(en, -1.0, 1000.0, 0), 1000.0);
    }

    #[test]
    fn a_whole_end_has_no_decimals() {
        assert_eq!(end_digits(100.0, 1), 0);
        assert_eq!(end_digits(0.5, 1), 1);
    }
}

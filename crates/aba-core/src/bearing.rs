//! Directions and distances on the ground (0.10.0): what the bearing pointer and the ground track of
//! both twins share. An angle is in degrees clockwise from north.

use crate::chart::coord;
use crate::chart::scale::text_px;
use crate::format;
use crate::lang::{Lang, fill};
use crate::live::room_class;
use crate::texts::texts;

/// `degrees` between 0 and 360.
pub fn normal(degrees: f64) -> f64 {
    let turned = degrees.rem_euclid(360.0);
    // A tiny negative angle comes out as 360 itself.
    if turned >= 360.0 { 0.0 } else { turned }
}

/// The direction from the origin to a place `east` and `north` of it.
pub fn bearing_of(east: f64, north: f64) -> f64 {
    normal(east.atan2(north).to_degrees())
}

/// How far to turn from `heading` to look along `bearing`: right is positive, never more than
/// half a turn.
pub fn turn(bearing: f64, heading: f64) -> f64 {
    let turn = normal(bearing - heading);
    if turn > 180.0 { turn - 360.0 } else { turn }
}

/// The angle to draw `target` at when `shown` is drawn now: the same direction, reached the short
/// way round (from 350 to 370 for 10), so an arrow never spins back through south.
pub fn next_angle(shown: f64, target: f64) -> f64 {
    shown + turn(target, shown)
}

fn eighth(degrees: f64) -> usize {
    (normal(degrees) / 45.0).round() as usize % 8
}

/// Where a phone looks, from the angles of a browser's `deviceorientation` event measured against
/// the earth (`alpha`, `beta`, `gamma` in degrees) and the angle its screen is turned by: the
/// direction of the screen's upper edge when it lies flat, of its back when it is held upright,
/// and between the two in between. None when it looks straight up or down.
pub fn compass_heading(alpha: f64, beta: f64, gamma: f64, screen: f64) -> Option<f64> {
    let (sa, ca) = alpha.to_radians().sin_cos();
    let (sb, cb) = beta.to_radians().sin_cos();
    let (sg, cg) = gamma.to_radians().sin_cos();
    let (st, ct) = screen.to_radians().sin_cos();
    // The device's own axes on the ground (east, north): right, top, and out of the screen.
    let right = (ca * cg - sa * sb * sg, sa * cg + ca * sb * sg);
    let top = (-sa * cb, ca * cb);
    let out = (ca * sg + sa * sb * cg, sa * sg - ca * sb * cg);
    let east = right.0 * st + top.0 * ct - out.0;
    let north = right.1 * st + top.1 * ct - out.1;
    let long = east.hypot(north);
    (long.is_finite() && long > 0.05).then(|| bearing_of(east, north))
}

/// The compass word of a direction, short: "NE", in German "NO".
pub fn compass(lang: Lang, degrees: f64) -> &'static str {
    let t = texts(lang).live;
    [t.n, t.ne, t.e, t.se, t.s, t.sw, t.w, t.nw][eighth(degrees)]
}

/// The compass word of a direction in full: "northeast", "Nordosten".
pub fn compass_word(lang: Lang, degrees: f64) -> &'static str {
    let t = texts(lang).live;
    [
        t.north,
        t.northeast,
        t.east,
        t.southeast,
        t.south,
        t.southwest,
        t.west,
        t.northwest,
    ][eighth(degrees)]
}

/// A direction in whole degrees: "42°", never "360°".
pub fn degrees_text(degrees: f64) -> String {
    format!("{}°", normal(degrees).round() as u32 % 360)
}

/// A distance as a person says it: whole metres up to a kilometre ("380 m"), then kilometres with
/// one decimal ("1.2 km"), whole ones from a hundred on.
pub fn distance_text(lang: Lang, metres: f64) -> String {
    let km = metres / 1000.0;
    if metres.abs().round() < 1000.0 {
        format!("{} m", format::number(lang, metres, 0))
    } else if km.abs() < 100.0 {
        format!("{} km", format::number(lang, km, 1))
    } else {
        format!("{} km", format::number(lang, km, 0))
    }
}

/// Where a pointer stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PointerState {
    /// It points somewhere.
    #[default]
    Pointing,
    /// The target is as near as asked for.
    Arrived,
    /// There is nothing to point to.
    NoTarget,
    /// There is a target, but where the pointer is itself is unknown.
    NoPosition,
}

impl PointerState {
    /// The class of the state beside `.pointer`; none while it points.
    pub const fn class(self) -> Option<&'static str> {
        match self {
            PointerState::Pointing => None,
            PointerState::Arrived => Some("arrived"),
            PointerState::NoTarget => Some("no-target"),
            PointerState::NoPosition => Some("no-position"),
        }
    }

    /// The word in the place of the direction; none while it points.
    pub fn word(self, lang: Lang) -> Option<&'static str> {
        let t = texts(lang).live;
        match self {
            PointerState::Pointing => None,
            PointerState::Arrived => Some(t.arrived),
            PointerState::NoTarget => Some(t.no_target),
            PointerState::NoPosition => Some(t.no_position),
        }
    }

    /// The state of a pointer: arrived within `arrived_within` of the target, no target without a
    /// bearing, unless the page says that its own position is what is missing.
    pub fn of(
        bearing: Option<f64>,
        distance: Option<f64>,
        arrived_within: Option<f64>,
        position_known: bool,
    ) -> PointerState {
        if !position_known {
            return PointerState::NoPosition;
        }
        match (distance, arrived_within) {
            (Some(distance), Some(within)) if distance <= within => PointerState::Arrived,
            _ if bearing.is_some() => PointerState::Pointing,
            _ => PointerState::NoTarget,
        }
    }
}

/// The `n-N` class of a large pointer's words (`.pointer.big`, `.pointer.fill`, 0.11.0): how many
/// digits wide its widest piece is that must not be broken (the direction `way`, the distance
/// `far`, the longest word of the state), so that the stylesheet makes it small enough for its
/// place.
pub fn pointer_room(way: Option<&str>, far: Option<&str>, state: Option<&str>) -> String {
    let widest = way
        .into_iter()
        .chain(far)
        .chain(state.into_iter().flat_map(str::split_whitespace))
        .max_by(|a, b| text_px(a).total_cmp(&text_px(b)))
        .unwrap_or_default();
    room_class(widest, None, false, 0.0)
}

/// The view box of the pointer's dial.
pub const DIAL_VIEW: &str = "0 0 100 100";
/// The arrow, pointing north.
pub const DIAL_ARROW: &str = "M50 10 L74 72 L50 60 L26 72 Z";
/// The mark of north on the rim.
pub const DIAL_NORTH: &str = "M50 2 L55 9 L45 9 Z";

/// The `transform` that turns a part of the dial.
pub fn dial_turn(degrees: f64) -> String {
    format!("rotate({} 50 50)", coord(degrees))
}

/// What the dial means: north is up, or the turn from the heading ("30° to the right").
pub fn turn_text(lang: Lang, bearing: f64, heading: Option<f64>) -> String {
    let t = texts(lang).live;
    let Some(heading) = heading else {
        return t.north_up.to_string();
    };
    let turn = turn(bearing, heading);
    let angle = degrees_text(turn.abs());
    if turn.abs() < 10.0 {
        t.ahead.to_string()
    } else if turn > 0.0 {
        fill(t.to_the_right, &[("angle", &angle)])
    } else {
        fill(t.to_the_left, &[("angle", &angle)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_of_a_large_pointer_is_its_widest_unbroken_piece() {
        assert_eq!(
            pointer_room(Some("NE 42\u{b0}"), Some("380 m"), None),
            "n-6"
        );
        // A state's words may stand under each other: its longest one counts.
        assert_eq!(
            pointer_room(None, None, Some("Own position unknown")),
            pointer_room(None, None, Some("unknown"))
        );
        let far = pointer_room(None, Some("12,345,678 yd"), None);
        assert_eq!(far, "n-12");
        assert_eq!(pointer_room(None, None, None), "n-1");
    }

    #[test]
    fn a_phone_looks_the_same_way_flat_and_upright_and_turned() {
        let looks = |a, b, g, s| compass_heading(a, b, g, s).map(|h| h.round() as i32 % 360);
        // alpha counts to the left: 90 is west, 270 is east.
        for tilt in [0.0, 30.0, 60.0, 90.0] {
            assert_eq!(looks(0.0, tilt, 0.0, 0.0), Some(0), "{tilt}");
            assert_eq!(looks(270.0, tilt, 0.0, 0.0), Some(90), "{tilt}");
        }
        // Flat and turned a quarter to the left: its top points west, the screen's top north.
        assert_eq!(looks(90.0, 0.0, 0.0, 90.0), Some(0));
        assert_eq!(looks(270.0, 0.0, 0.0, 270.0), Some(0));
        // Straight up and down has no direction, and a sensor without values has none.
        assert_eq!(looks(10.0, -45.0, 0.0, 0.0), None);
        assert_eq!(looks(f64::NAN, 0.0, 0.0, 0.0), None);
    }

    #[test]
    fn an_angle_is_normal_and_a_direction_comes_from_a_place() {
        assert_eq!(normal(-10.0), 350.0);
        assert_eq!(normal(720.0), 0.0);
        assert_eq!(normal(-1e-20), 0.0);
        assert_eq!(bearing_of(0.0, 5.0), 0.0);
        assert!((bearing_of(5.0, 5.0) - 45.0).abs() < 1e-9);
        assert!((bearing_of(-5.0, 0.0) - 270.0).abs() < 1e-9);
    }

    #[test]
    fn an_arrow_takes_the_short_way_round() {
        assert_eq!(turn(10.0, 350.0), 20.0);
        assert_eq!(turn(350.0, 10.0), -20.0);
        assert_eq!(next_angle(350.0, 10.0), 370.0);
        assert_eq!(next_angle(370.0, 350.0), 350.0);
        // Ten times round and never a jump of more than half a turn.
        let mut shown = 0.0;
        for k in 1..100 {
            let next = next_angle(shown, f64::from(k) * 37.0);
            assert!((next - shown - 37.0).abs() < 1e-9);
            shown = next;
        }
    }

    #[test]
    fn the_compass_has_eight_words_in_each_language() {
        assert_eq!(compass(Lang::English, 42.0), "NE");
        assert_eq!(compass(Lang::German, 42.0), "NO");
        assert_eq!(compass(Lang::English, 337.6), "N");
        assert_eq!(compass_word(Lang::German, 225.0), "Südwesten");
        for lang in [Lang::English, Lang::German] {
            let words: std::collections::HashSet<_> =
                (0..8).map(|k| compass(lang, f64::from(k) * 45.0)).collect();
            assert_eq!(words.len(), 8);
        }
    }

    #[test]
    fn numbers_are_written_as_a_person_says_them() {
        assert_eq!(degrees_text(359.7), "0°");
        assert_eq!(degrees_text(41.6), "42°");
        assert_eq!(distance_text(Lang::English, 380.4), "380 m");
        assert_eq!(distance_text(Lang::English, 999.7), "1.0 km");
        assert_eq!(distance_text(Lang::German, 1234.0), "1,2 km");
        assert_eq!(distance_text(Lang::English, 123_456.0), "123 km");
    }

    #[test]
    fn the_state_follows_what_is_known() {
        let of = PointerState::of;
        assert_eq!(
            of(Some(1.0), Some(50.0), Some(10.0), true),
            PointerState::Pointing
        );
        assert_eq!(
            of(Some(1.0), Some(9.0), Some(10.0), true),
            PointerState::Arrived
        );
        assert_eq!(of(None, None, Some(10.0), true), PointerState::NoTarget);
        assert_eq!(
            of(Some(1.0), Some(9.0), Some(10.0), false),
            PointerState::NoPosition
        );
    }

    #[test]
    fn the_turn_is_said_from_the_viewers_side() {
        let en = |bearing, heading| turn_text(Lang::English, bearing, heading);
        assert_eq!(en(42.0, None), "North is up");
        assert_eq!(en(42.0, Some(40.0)), "Straight ahead");
        assert_eq!(en(10.0, Some(340.0)), "30° to the right");
        assert_eq!(en(340.0, Some(10.0)), "30° to the left");
    }
}

//! What the live-display widgets of both twins share (0.10.0): the state of a value that changes
//! while it is read, its word and its icon, and how the value itself is written.
//!
//! A state is never colour alone: each one has a word ([`LiveState::word`]) and a drawing of its
//! own ([`LiveState::icon`]), and the stylesheet adds an edge.

use crate::chart::text_px;
use crate::format;
use crate::icon::Icon;
use crate::lang::Lang;
use crate::texts::texts;

/// The state of a shown value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LiveState {
    /// Everything as it should be: no word, no icon.
    #[default]
    Normal,
    /// Worth a look.
    Caution,
    /// Needs action.
    Warning,
    /// The value is the last one known and too old to trust.
    Stale,
    /// There is no value.
    NoData,
}

impl LiveState {
    /// Every state, in the order of the enum.
    pub const ALL: [LiveState; 5] = [
        LiveState::Normal,
        LiveState::Caution,
        LiveState::Warning,
        LiveState::Stale,
        LiveState::NoData,
    ];

    /// The class of the state on the widget's block; none for the normal one.
    pub const fn class(self) -> Option<&'static str> {
        match self {
            LiveState::Normal => None,
            LiveState::Caution => Some("caution"),
            LiveState::Warning => Some("warning"),
            LiveState::Stale => Some("stale"),
            LiveState::NoData => Some("no-data"),
        }
    }

    /// The icon beside the word; none for the normal state.
    pub const fn icon(self) -> Option<Icon> {
        match self {
            LiveState::Normal => None,
            LiveState::Caution => Some(Icon::Warning),
            LiveState::Warning => Some(Icon::WarningOctagon),
            LiveState::Stale => Some(Icon::Clock),
            LiveState::NoData => Some(Icon::CloudOff),
        }
    }

    /// The word of the state in `lang` ("Caution"). The normal state has one too, for a screen
    /// reader that hears a value return to it.
    pub fn word(self, lang: Lang) -> &'static str {
        let t = texts(lang).live;
        match self {
            LiveState::Normal => t.normal,
            LiveState::Caution => t.caution,
            LiveState::Warning => t.warning,
            LiveState::Stale => t.stale,
            LiveState::NoData => t.no_data,
        }
    }

    /// The state that is shown: the app's own, unless there is nothing to show (`has_value`
    /// false), which is always [`LiveState::NoData`].
    pub const fn shown(self, has_value: bool) -> LiveState {
        if has_value { self } else { LiveState::NoData }
    }
}

/// The state of a named lamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LampState {
    /// Not switched on; nothing is wrong.
    #[default]
    Off,
    Ok,
    /// Worth a look.
    Caution,
    /// Needs action.
    Warning,
    /// Nothing is known about it (no answer, too old).
    Unknown,
}

impl LampState {
    /// Every state, in the order of the enum.
    pub const ALL: [LampState; 5] = [
        LampState::Off,
        LampState::Ok,
        LampState::Caution,
        LampState::Warning,
        LampState::Unknown,
    ];

    /// The class of the state beside `.lamp`.
    pub const fn class(self) -> &'static str {
        match self {
            LampState::Off => "off",
            LampState::Ok => "ok",
            LampState::Caution => "caution",
            LampState::Warning => "warning",
            LampState::Unknown => "unknown",
        }
    }

    /// The drawing in the light: another one per state.
    pub const fn icon(self) -> Icon {
        match self {
            LampState::Off => Icon::Minus,
            LampState::Ok => Icon::Check,
            LampState::Caution => Icon::Warning,
            LampState::Warning => Icon::WarningOctagon,
            LampState::Unknown => Icon::CloudOff,
        }
    }

    /// The word of the state in `lang`.
    pub fn word(self, lang: Lang) -> &'static str {
        let t = texts(lang).live;
        match self {
            LampState::Off => t.off,
            LampState::Ok => t.ok,
            LampState::Caution => t.caution,
            LampState::Warning => t.warning,
            LampState::Unknown => t.unknown,
        }
    }
}

/// `value` if it is a number a page can show (finite).
pub fn known(value: Option<f64>) -> Option<f64> {
    value.filter(|v| v.is_finite())
}

/// A live value as text: [`format::number`] with `digits` decimals, an en dash without a value.
pub fn value_text(lang: Lang, value: Option<f64>, digits: u8) -> String {
    format::number(lang, value.unwrap_or(f64::NAN), digits)
}

/// The text a value's place is as wide as: the longer of the `widest` value the app expects and
/// the text shown now, so a digit more or less moves nothing beside it.
pub fn size_text(lang: Lang, widest: Option<f64>, digits: u8, shown: &str) -> String {
    let reserved = known(widest).map(|w| value_text(lang, Some(w), digits));
    match reserved {
        Some(reserved) if reserved.chars().count() >= shown.chars().count() => reserved,
        _ => shown.to_string(),
    }
}

/// The most digits [`room_class`] counts.
const MOST_ROOM: f64 = 24.0;

/// The class that tells the stylesheet how wide a value is, in digits (`n-1` to `n-24`): the
/// number is drawn as large as its size says or as its place allows, whichever is smaller.
/// `beside` is how large the unit is against the number where the unit and the trend must fit into
/// the same line (the size that fills its box, the compact one); 0 where the unit may go below.
pub fn room_class(size: &str, unit: Option<&str>, trend: bool, beside: f64) -> String {
    let mut px = text_px(size);
    if beside > 0.0 {
        px += unit.map_or(0.0, |unit| text_px(unit) * beside + 2.0);
        px += if trend { 7.0 } else { 0.0 };
    }
    // `text_px` counts 6.2 px a digit; a hair less than a whole digit is no digit.
    let digits = (px / 6.2 - 0.05).ceil().clamp(1.0, MOST_ROOM);
    format!("n-{digits}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_class_counts_digits_and_what_stands_beside_them() {
        assert_eq!(room_class("123", None, false, 0.0), "n-3");
        assert_eq!(room_class("\u{2212}1,000.0", None, false, 0.0), "n-8");
        assert_eq!(room_class("", None, false, 0.0), "n-1");
        assert_eq!(room_class("123", Some("m/s"), true, 0.0), "n-3");
        assert_eq!(room_class("123", Some("m/s"), true, 0.5), "n-7");
        assert_eq!(room_class(&"8".repeat(90), None, false, 0.0), "n-24");
    }

    #[test]
    fn every_state_but_the_normal_one_has_a_class_an_icon_and_a_word_of_its_own() {
        let mut seen = std::collections::HashSet::new();
        for state in LiveState::ALL {
            let normal = state == LiveState::Normal;
            assert_eq!(state.class().is_none(), normal, "{state:?}");
            assert_eq!(state.icon().is_none(), normal, "{state:?}");
            for lang in [Lang::English, Lang::German] {
                assert!(seen.insert((lang, state.word(lang))), "{state:?} {lang:?}");
            }
        }
        let icons: std::collections::HashSet<Icon> = LiveState::ALL
            .into_iter()
            .filter_map(LiveState::icon)
            .collect();
        assert_eq!(icons.len(), 4, "two states share a drawing");
    }

    #[test]
    fn every_lamp_state_has_a_class_a_drawing_and_a_word_of_its_own() {
        let states = LampState::ALL;
        let classes: std::collections::HashSet<_> = states.iter().map(|s| s.class()).collect();
        let icons: std::collections::HashSet<_> = states.iter().map(|s| s.icon()).collect();
        assert_eq!((classes.len(), icons.len()), (5, 5));
        for lang in [Lang::English, Lang::German] {
            let words: std::collections::HashSet<_> = states.iter().map(|s| s.word(lang)).collect();
            assert_eq!(words.len(), 5, "{lang:?}");
        }
    }

    #[test]
    fn a_value_that_is_missing_is_no_data_whatever_the_app_says() {
        assert_eq!(LiveState::Warning.shown(true), LiveState::Warning);
        assert_eq!(LiveState::Normal.shown(false), LiveState::NoData);
        assert_eq!(LiveState::Stale.shown(false), LiveState::NoData);
        assert_eq!(known(Some(f64::NAN)), None);
        assert_eq!(known(Some(f64::INFINITY)), None);
        assert_eq!(known(Some(-1.5)), Some(-1.5));
    }

    #[test]
    fn a_value_is_written_in_the_language_and_a_missing_one_is_a_dash() {
        assert_eq!(value_text(Lang::English, Some(1234.56), 1), "1,234.6");
        assert_eq!(
            value_text(Lang::German, Some(-1234.5), 1),
            "\u{2212}1.234,5"
        );
        assert_eq!(value_text(Lang::German, None, 1), "\u{2013}");
    }

    #[test]
    fn the_place_is_as_wide_as_the_widest_value_or_the_longer_text() {
        let en = Lang::English;
        assert_eq!(size_text(en, Some(-1000.0), 1, "5.0"), "\u{2212}1,000.0");
        assert_eq!(size_text(en, None, 1, "5.0"), "5.0");
        assert_eq!(size_text(en, Some(10.0), 1, "12,345.0"), "12,345.0");
        assert_eq!(size_text(en, Some(f64::NAN), 1, "5.0"), "5.0");
    }
}

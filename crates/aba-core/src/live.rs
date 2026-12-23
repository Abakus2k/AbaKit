//! What the live-display widgets of both twins share (0.10.0): the state of a value that changes
//! while it is read, its word and its icon, and how the value itself is written.
//!
//! A state is never colour alone: each one has a word ([`LiveState::word`]) and a drawing of its
//! own ([`LiveState::icon`]), and the stylesheet adds an edge.

use crate::chart::text_px;
use crate::format::{self, Direction};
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
    digits_class(text_px(size) + beside_px(unit, trend, beside))
}

/// What the unit and the trend take of the line the number stands in.
fn beside_px(unit: Option<&str>, trend: bool, beside: f64) -> f64 {
    if beside <= 0.0 {
        return 0.0;
    }
    let unit = unit.map_or(0.0, |unit| text_px(unit) * beside + 2.0);
    unit + if trend { 7.0 } else { 0.0 }
}

fn digits_class(px: f64) -> String {
    // `text_px` counts 6.2 px a digit; a hair less than a whole digit is no digit.
    let digits = (px / 6.2 - 0.05).ceil().clamp(1.0, MOST_ROOM);
    format!("n-{digits}")
}

/// How much wider than [`text_px`] says a bold word, and a bold number, can be in a wide system font
/// (DejaVu Sans, Verdana), against the 0.62 em the stylesheet gives a digit.
const WORD_ROOM: f64 = 1.2;
const NUMBER_ROOM: f64 = 1.15;

/// The text of `texts` that is drawn widest, by the width of its letters and not by their number
/// ("WWW" is wider than "lllll"); blank ones do not count.
pub fn widest_text<'a>(texts: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    texts
        .into_iter()
        .filter(|text| !text.trim().is_empty())
        .max_by(|a, b| text_px(a).total_cmp(&text_px(b)))
}

/// The hidden texts that keep a value's place (0.12.0): each of `words` that is not blank, then
/// the widest `number`. Empty when there is nothing to keep it by.
pub fn room_texts(words: &[String], number: Option<String>) -> Vec<String> {
    words
        .iter()
        .filter(|word| !word.trim().is_empty())
        .cloned()
        .chain(number)
        .collect()
}

/// [`room_class`] for a place that `words` keep, beside the widest `number` where one can come:
/// by the wider of the two. The shown word does not count, so no word changes the size.
pub fn words_room_class(
    words: &[String],
    number: Option<&str>,
    unit: Option<&str>,
    trend: bool,
    beside: f64,
) -> String {
    let word = widest_text(words.iter().map(String::as_str)).map_or(0.0, text_px) * WORD_ROOM;
    let number = number.map_or(0.0, text_px) * NUMBER_ROOM;
    digits_class(word.max(number) + beside_px(unit, trend, beside) * WORD_ROOM)
}

/// The unit whose room counts: the wider one of the shown `unit` and the `widest` the app names (a
/// blank one is none).
pub fn room_unit<'a>(unit: Option<&'a str>, widest: Option<&'a str>) -> Option<&'a str> {
    match widest_text(widest) {
        // The first of two equal ones is the app's own, so nothing depends on the shown one.
        Some(widest) if unit.is_none_or(|unit| text_px(unit) <= text_px(widest)) => Some(widest),
        _ => unit,
    }
}

/// The word of a trend, for a screen reader ("rising").
pub fn trend_word(lang: Lang, way: Direction) -> &'static str {
    let t = texts(lang).live;
    match way {
        Direction::Up => t.rising,
        Direction::Down => t.falling,
        Direction::Flat => t.steady,
    }
}

/// The name of a value that can be pressed (0.12.0), what a screen reader says for the whole of
/// it: "Altitude est., 120.0 m, rising, Caution". It begins with the visible label and its note, as
/// a person who speaks to the page says it. `value` is the shown text, none while there is no value
/// (then the unit and the trend say nothing either: "Altitude, No data"); `state` is the shown word
/// of the state, none for the normal one.
pub fn press_name(
    lang: Lang,
    label: &str,
    note: Option<&str>,
    value: Option<&str>,
    unit: Option<&str>,
    trend: Option<Direction>,
    state: Option<&str>,
) -> String {
    let joined = |first: &str, second: Option<&str>| {
        let second = second.unwrap_or_default();
        format!("{} {}", first.trim(), second.trim())
            .trim()
            .to_string()
    };
    let parts = [
        joined(label, note),
        value.map(|value| joined(value, unit)).unwrap_or_default(),
        trend
            .filter(|_| value.is_some())
            .map(|way| trend_word(lang, way).to_string())
            .unwrap_or_default(),
        state.unwrap_or_default().trim().to_string(),
    ];
    let said: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    said.join(", ")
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

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn the_widest_word_is_the_one_drawn_widest_not_the_one_with_the_most_letters() {
        assert_eq!(widest_text(["lllll", "WWW", "", "  "]), Some("WWW"));
        assert_eq!(widest_text(["OPEN", "connected"]), Some("connected"));
        assert_eq!(widest_text(["", " "]), None);
        assert_eq!(widest_text([]), None);
    }

    #[test]
    fn the_room_of_words_is_theirs_and_never_the_shown_ones() {
        let list = words(&["OPEN", "", "connected", "  "]);
        assert_eq!(room_texts(&list, None), ["OPEN", "connected"]);
        assert_eq!(
            room_texts(&list, Some("12.0".into())),
            ["OPEN", "connected", "12.0"]
        );
        assert!(room_texts(&words(&["", " "]), None).is_empty());
        // By the letters: three wide ones need more than five narrow ones.
        assert_eq!(
            words_room_class(&words(&["lllll", "WWW"]), None, None, false, 0.0),
            words_room_class(&words(&["WWW"]), None, None, false, 0.0),
        );
        // The wider of the words and the number.
        let short = words(&["on"]);
        assert_eq!(words_room_class(&short, None, None, false, 0.0), "n-3");
        assert_eq!(
            words_room_class(&short, Some("\u{2212}1,000.0"), None, false, 0.0),
            "n-9"
        );
        // 60 letters are as many digits as the stylesheet knows.
        let long = words(&[&"m".repeat(60)]);
        assert_eq!(words_room_class(&long, None, None, false, 0.0), "n-24");
    }

    #[test]
    fn the_unit_that_keeps_the_room_is_the_wider_one() {
        assert_eq!(room_unit(None, Some("km/h")), Some("km/h"));
        assert_eq!(room_unit(Some("m"), Some("km/h")), Some("km/h"));
        assert_eq!(
            room_unit(Some("m/s per s"), Some("km/h")),
            Some("m/s per s")
        );
        assert_eq!(room_unit(Some("m"), None), Some("m"));
        assert_eq!(room_unit(Some("m"), Some(" ")), Some("m"));
        assert_eq!(room_unit(None, None), None);
    }

    #[test]
    fn the_name_of_a_pressable_value_says_all_of_it_in_both_languages() {
        let up = Some(Direction::Up);
        let name = |lang, note, value, state| {
            press_name(lang, "Altitude", note, value, Some("m"), up, state)
        };
        let (en, de) = (Lang::English, Lang::German);
        assert_eq!(
            name(en, Some("est."), Some("120.0"), Some("Caution")),
            "Altitude est., 120.0 m, rising, Caution"
        );
        assert_eq!(
            name(de, None, Some("120,0"), Some("Vorsicht")),
            "Altitude, 120,0 m, steigend, Vorsicht"
        );
        assert_eq!(name(en, None, Some("5.0"), None), "Altitude, 5.0 m, rising");
        // Without a value its unit and its trend say nothing.
        assert_eq!(name(en, None, None, Some("No data")), "Altitude, No data");
        assert_eq!(
            name(de, None, None, Some("Keine Daten")),
            "Altitude, Keine Daten"
        );
        // Blank parts leave no gap and no comma.
        assert_eq!(
            press_name(
                en,
                "Mode",
                Some(" "),
                Some("OPEN"),
                Some(""),
                None,
                Some(" ")
            ),
            "Mode, OPEN"
        );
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

//! An answer as a light (0.12.0): yes, no or not known, what both twins of `AnswerLight` share.
//!
//! The sign tells the answer (a tick, a cross, a third for none); the state, which gives the
//! colour and the edge, tells what the answer means, and the app says which.

use crate::icon::Icon;
use crate::lang::Lang;
use crate::live::LampState;
use crate::texts::texts;

/// How large a lamp is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LampSize {
    /// The size of a panel of lamps.
    #[default]
    Normal,
    /// To be read from a few metres, beside large numbers.
    Big,
}

impl LampSize {
    /// The class beside `.lamp`, none for the normal size.
    pub const fn class(self) -> &'static str {
        match self {
            LampSize::Normal => "",
            LampSize::Big => "big",
        }
    }
}

/// The state an answer is shown in: `yes` for yes, `no` for no, always
/// [`Unknown`](LampState::Unknown) for none.
pub const fn state(answer: Option<bool>, yes: LampState, no: LampState) -> LampState {
    match answer {
        Some(true) => yes,
        Some(false) => no,
        None => LampState::Unknown,
    }
}

/// The sign of an answer: a tick, a cross, and for none the sign of the unknown.
pub const fn icon(answer: Option<bool>) -> Icon {
    match answer {
        Some(true) => Icon::Check,
        Some(false) => Icon::Close,
        None => Icon::CloudOff,
    }
}

/// The words of the three answers: the app's own where it gives a text that says something, else
/// the built-in one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub yes: String,
    pub no: String,
    pub unknown: String,
}

impl Words {
    pub fn new(lang: Lang, yes: Option<&str>, no: Option<&str>, unknown: Option<&str>) -> Words {
        let t = &texts(lang).live;
        let pick = |own: Option<&str>, built_in: &str| {
            own.filter(|word| !word.trim().is_empty())
                .unwrap_or(built_in)
                .to_string()
        };
        Words {
            yes: pick(yes, t.yes),
            no: pick(no, t.no),
            unknown: pick(unknown, t.not_known),
        }
    }

    /// The word of an answer.
    pub fn of(&self, answer: Option<bool>) -> &str {
        match answer {
            Some(true) => &self.yes,
            Some(false) => &self.no,
            None => &self.unknown,
        }
    }

    /// The three words, in the order yes, no, not known.
    pub fn all(&self) -> [&str; 3] {
        [&self.yes, &self.no, &self.unknown]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_says_what_yes_and_no_mean_and_none_is_always_unknown() {
        let (yes, no) = (LampState::Warning, LampState::Off);
        assert_eq!(state(Some(true), yes, no), LampState::Warning);
        assert_eq!(state(Some(false), yes, no), LampState::Off);
        assert_eq!(state(None, yes, no), LampState::Unknown);
        assert_eq!(
            state(None, LampState::Ok, LampState::Ok),
            LampState::Unknown
        );
    }

    #[test]
    fn each_answer_has_a_sign_of_its_own() {
        let signs = [Some(true), Some(false), None].map(icon);
        assert_eq!(signs, [Icon::Check, Icon::Close, Icon::CloudOff]);
    }

    #[test]
    fn a_blank_word_is_the_built_in_one() {
        let words = Words::new(Lang::English, Some("open"), Some("  "), None);
        assert_eq!(words.all(), ["open", "No", "Not known"]);
        assert_eq!(words.of(None), "Not known");
        let german = Words::new(Lang::German, None, None, None);
        assert_eq!(german.all(), ["Ja", "Nein", "Nicht bekannt"]);
    }

    #[test]
    fn only_the_big_size_has_a_class() {
        assert_eq!(LampSize::default().class(), "");
        assert_eq!(LampSize::Big.class(), "big");
    }
}

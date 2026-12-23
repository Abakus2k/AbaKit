//! Named lamps on a server-rendered page (0.10.0): the twins of aba-ui's `StatusLight`,
//! `AnswerLight` (0.12.0) and `Annunciator`, with the same markup (fixtures `live/lamp*`). The
//! page says how long the state has lasted when it is rendered; nothing counts on.

pub use aba_core::answer::LampSize;
use aba_core::answer::{self, Words};
use aba_core::format::duration;
pub use aba_core::live::LampState;
use aba_core::{Lang, fill, texts};
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::class_list;

/// A lamp: its name, its state as a light (a drawing of its own per state) and a word, and how
/// long it has been so.
///
/// ```
/// use aba_kit::{Lang, ui::{LampState, StatusLight}};
///
/// let lamp = StatusLight::new(Lang::English, "Pump", LampState::Caution).age(72);
/// let html = maud::Render::render(&lamp).into_string();
/// assert!(html.contains("Caution") && html.contains("for 1 min 12 s"));
/// ```
#[derive(Debug, Clone)]
pub struct StatusLight {
    lang: Lang,
    label: String,
    state: LampState,
    state_text: Option<String>,
    age: Option<i64>,
    size: LampSize,
    class: Option<String>,
}

impl StatusLight {
    pub fn new(lang: Lang, label: impl Into<String>, state: LampState) -> StatusLight {
        StatusLight {
            lang,
            label: label.into(),
            state,
            state_text: None,
            age: None,
            size: LampSize::Normal,
            class: None,
        }
    }

    /// Read from a few metres, beside large numbers (0.12.0, [`LampSize::Big`]).
    pub fn big(mut self) -> StatusLight {
        self.size = LampSize::Big;
        self
    }

    /// The page's own word for the state ("Armed").
    pub fn state_text(mut self, text: impl Into<String>) -> StatusLight {
        self.state_text = Some(text.into());
        self
    }

    /// The seconds since the state last changed.
    pub fn age(mut self, seconds: i64) -> StatusLight {
        self.age = Some(seconds.max(0));
        self
    }

    /// An extra class of the app (layout only).
    pub fn class(mut self, class: impl Into<String>) -> StatusLight {
        self.class = Some(class.into());
        self
    }
}

impl Render for StatusLight {
    fn render(&self) -> Markup {
        let own = self.state_text.as_deref().filter(|s| !s.trim().is_empty());
        let classes = [
            Some(self.state.class()),
            Some(self.size.class()),
            self.class.as_deref(),
        ];
        html! {
            div class=(class_list("lamp", &classes)) {
                span class="lamp-light" aria-hidden="true" { (icon(self.state.icon())) }
                span class="lamp-name" { (self.label) }
                span class="lamp-state" { (own.unwrap_or(self.state.word(self.lang))) }
                @if let Some(age) = self.age {
                    span class="lamp-age" { (for_time(self.lang, age)) }
                }
            }
        }
    }
}

/// How long a state has lasted, as a lamp says it.
fn for_time(lang: Lang, seconds: i64) -> String {
    fill(texts(lang).live.for_time, &[("time", &duration(seconds))])
}

/// A light for an answer: yes, no or not known (0.12.0). A tick, a cross and a third sign tell
/// the answer; the state tells what it means ([`yes`](AnswerLight::yes), OK by default, and
/// [`no`](AnswerLight::no), warning; no answer is always unknown). The room of all three words
/// is kept.
///
/// ```
/// use aba_kit::{Lang, ui::AnswerLight};
///
/// let lamp = AnswerLight::new(Lang::English, "Door", Some(false)).words("shut", "open", "?").big();
/// let html = maud::Render::render(&lamp).into_string();
/// assert!(html.contains(r#"<span class="lamp-word">open</span>"#), "{html}");
/// assert!(html.contains("lamp answer warning big"), "{html}");
/// ```
#[derive(Debug, Clone)]
pub struct AnswerLight {
    lang: Lang,
    label: String,
    answer: Option<bool>,
    yes: LampState,
    no: LampState,
    words: [Option<String>; 3],
    size: LampSize,
    age: Option<i64>,
    class: Option<String>,
}

impl AnswerLight {
    pub fn new(lang: Lang, label: impl Into<String>, answer: Option<bool>) -> AnswerLight {
        AnswerLight {
            lang,
            label: label.into(),
            answer,
            yes: LampState::Ok,
            no: LampState::Warning,
            words: [None, None, None],
            size: LampSize::Normal,
            age: None,
            class: None,
        }
    }

    /// The state a yes is shown in.
    pub fn yes(mut self, state: LampState) -> AnswerLight {
        self.yes = state;
        self
    }

    /// The state a no is shown in.
    pub fn no(mut self, state: LampState) -> AnswerLight {
        self.no = state;
        self
    }

    /// The page's own words for yes, no and not known; a blank one is the built-in word.
    pub fn words(
        mut self,
        yes: impl Into<String>,
        no: impl Into<String>,
        unknown: impl Into<String>,
    ) -> AnswerLight {
        self.words = [Some(yes.into()), Some(no.into()), Some(unknown.into())];
        self
    }

    /// Read from a few metres, beside large numbers ([`LampSize::Big`]).
    pub fn big(mut self) -> AnswerLight {
        self.size = LampSize::Big;
        self
    }

    /// The seconds since the answer last changed.
    pub fn age(mut self, seconds: i64) -> AnswerLight {
        self.age = Some(seconds.max(0));
        self
    }

    /// An extra class of the app (layout only).
    pub fn class(mut self, class: impl Into<String>) -> AnswerLight {
        self.class = Some(class.into());
        self
    }
}

impl Render for AnswerLight {
    fn render(&self) -> Markup {
        let [yes, no, unknown] = &self.words;
        let words = Words::new(self.lang, yes.as_deref(), no.as_deref(), unknown.as_deref());
        let state = answer::state(self.answer, self.yes, self.no);
        let classes = [
            Some(state.class()),
            Some(self.size.class()),
            self.class.as_deref(),
        ];
        html! {
            div class=(class_list("lamp answer", &classes)) {
                span class="lamp-light" aria-hidden="true" { (icon(answer::icon(self.answer))) }
                span class="lamp-name" { (self.label) }
                span class="lamp-state" {
                    span class="lamp-words" {
                        @for word in words.all() {
                            span class="lamp-size" aria-hidden="true" { (word) }
                        }
                        span class="lamp-word" { (words.of(self.answer)) }
                    }
                }
                // Always there: the place of the time is kept, as the Leptos light keeps it.
                span class="lamp-age" {
                    @if let Some(age) = self.age {
                        (for_time(self.lang, age))
                    }
                }
            }
        }
    }
}

/// A named panel of [`StatusLight`]s and [`AnswerLight`]s: a grid that fills the width.
#[derive(Debug, Clone)]
pub struct Annunciator {
    label: String,
    lamps: Vec<Markup>,
}

impl Annunciator {
    pub fn new(
        label: impl Into<String>,
        lamps: impl IntoIterator<Item = StatusLight>,
    ) -> Annunciator {
        Annunciator {
            label: label.into(),
            lamps: lamps.into_iter().map(|lamp| lamp.render()).collect(),
        }
    }

    /// One more lamp, after the ones there are: an [`AnswerLight`], or another
    /// [`StatusLight`] (0.12.0).
    ///
    /// ```
    /// use aba_kit::{Lang, ui::{AnswerLight, Annunciator, LampState, StatusLight}};
    ///
    /// let panel = Annunciator::new("Doors", [StatusLight::new(Lang::English, "Power", LampState::Ok)])
    ///     .lamp(AnswerLight::new(Lang::English, "Front", Some(true)));
    /// let html = maud::Render::render(&panel).into_string();
    /// assert_eq!(html.matches(r#"<div class="lamp "#).count(), 2, "{html}");
    /// ```
    pub fn lamp(mut self, lamp: impl Render) -> Annunciator {
        self.lamps.push(lamp.render());
        self
    }
}

impl Render for Annunciator {
    fn render(&self) -> Markup {
        html! {
            div class="lamps" role="group" aria-label=(self.label) {
                @for lamp in &self.lamps {
                    (lamp)
                }
            }
        }
    }
}

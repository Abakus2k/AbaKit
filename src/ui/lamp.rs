//! Named lamps on a server-rendered page (0.10.0): the twins of aba-ui's `StatusLight` and
//! `Annunciator`, with the same markup (fixtures `live/lamp*`). The page says how long the state
//! has lasted when it is rendered; nothing counts on.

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
            class: None,
        }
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
        let classes = [Some(self.state.class()), self.class.as_deref()];
        html! {
            div class=(class_list("lamp", &classes)) {
                span class="lamp-light" aria-hidden="true" { (icon(self.state.icon())) }
                span class="lamp-name" { (self.label) }
                span class="lamp-state" { (own.unwrap_or(self.state.word(self.lang))) }
                @if let Some(age) = self.age {
                    span class="lamp-age" {
                        (fill(texts(self.lang).live.for_time, &[("time", &duration(age))]))
                    }
                }
            }
        }
    }
}

/// A named panel of [`StatusLight`]s: a grid that fills the width.
#[derive(Debug, Clone)]
pub struct Annunciator {
    label: String,
    lamps: Vec<StatusLight>,
}

impl Annunciator {
    pub fn new(
        label: impl Into<String>,
        lamps: impl IntoIterator<Item = StatusLight>,
    ) -> Annunciator {
        Annunciator {
            label: label.into(),
            lamps: lamps.into_iter().collect(),
        }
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

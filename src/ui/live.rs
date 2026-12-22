//! A live value on a server-rendered page (0.10.0): the twins of aba-ui's `Readout` and
//! `Readouts`, with the same markup (fixtures `live/readout*`). The page shows the value it was
//! rendered with; a page that wants it to change reloads or replaces the block with a script of
//! its own.

pub use aba_core::format::Direction;
pub use aba_core::live::LiveState;
use aba_core::live::{known, size_text, value_text};
use aba_core::{Icon, Lang, fill, texts};
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::{class_list, uid};

/// How large the number of a [`Readout`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReadoutSize {
    /// 2 rem: several beside each other.
    #[default]
    Normal,
    /// 2.75 rem on a phone, up to 5 rem on a wide screen: the one value read from a distance.
    Big,
}

/// `p.live-value`: the number in a place as wide as `size`, its unit and its trend.
pub(super) fn value_line(
    lang: Lang,
    shown: &str,
    size: &str,
    unit: Option<&str>,
    trend: Option<Direction>,
) -> Markup {
    let t = texts(lang).live;
    html! {
        p class="live-value" {
            span class="live-number" {
                span class="live-size" aria-hidden="true" { (size) }
                span class="live-digits" { (shown) }
            }
            @if let Some(unit) = unit {
                span class="live-unit" { (unit) }
            }
            @if let Some(way) = trend {
                @let (which, word) = match way {
                    Direction::Up => (Icon::ArrowUp, t.rising),
                    Direction::Down => (Icon::ArrowDown, t.falling),
                    Direction::Flat => (Icon::Minus, t.steady),
                };
                span class="live-trend" {
                    (icon(which))
                    span class="sr-only" { (word) }
                }
            }
        }
    }
}

/// `p.live-state`: the state's icon and word, empty (and as high) when normal.
pub(super) fn state_line(lang: Lang, state: LiveState, own: Option<&str>) -> Markup {
    html! {
        p class="live-state" {
            @if let Some(which) = state.icon() {
                (icon(which))
                span { (own.unwrap_or(state.word(lang))) }
            }
        }
    }
}

/// One big number with its label, its unit and its state (normal, caution, warning, stale, no
/// data): a word and an icon say the state beside the colour. A value that is `None` or not
/// finite is a dash and "no data".
///
/// ```
/// use aba_kit::{Lang, ui::{LiveState, Readout}};
///
/// let html = maud::Render::render(
///     &Readout::new(Lang::English, "Altitude", Some(1234.5)).unit("m").state(LiveState::Caution),
/// )
/// .into_string();
/// assert!(html.contains("1,234.5") && html.contains("Caution"));
/// ```
#[derive(Debug, Clone)]
pub struct Readout {
    lang: Lang,
    label: String,
    value: Option<f64>,
    text: Option<String>,
    unit: Option<String>,
    digits: u8,
    widest: Option<f64>,
    state: LiveState,
    state_text: Option<String>,
    trend: Option<Direction>,
    lowest: Option<f64>,
    highest: Option<f64>,
    size: ReadoutSize,
    class: Option<String>,
}

impl Readout {
    pub fn new(lang: Lang, label: impl Into<String>, value: Option<f64>) -> Readout {
        Readout {
            lang,
            label: label.into(),
            value,
            text: None,
            unit: None,
            digits: 1,
            widest: None,
            state: LiveState::Normal,
            state_text: None,
            trend: None,
            lowest: None,
            highest: None,
            size: ReadoutSize::Normal,
            class: None,
        }
    }

    /// A text in the place of the number (a clock, a mode).
    pub fn text(mut self, text: impl Into<String>) -> Readout {
        self.text = Some(text.into());
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Readout {
        self.unit = Some(unit.into());
        self
    }

    /// The decimals of the number and of the extremes (1 by default).
    pub fn digits(mut self, digits: u8) -> Readout {
        self.digits = digits;
        self
    }

    /// The widest value to expect: its place is kept free.
    pub fn widest(mut self, widest: f64) -> Readout {
        self.widest = Some(widest);
        self
    }

    pub fn state(mut self, state: LiveState) -> Readout {
        self.state = state;
        self
    }

    /// The page's own word for the state ("Stale, 12 s").
    pub fn state_text(mut self, text: impl Into<String>) -> Readout {
        self.state_text = Some(text.into());
        self
    }

    /// Which way the value goes: an arrow beside the unit.
    pub fn trend(mut self, way: Direction) -> Readout {
        self.trend = Some(way);
        self
    }

    /// The lowest value seen, under the number.
    pub fn lowest(mut self, lowest: f64) -> Readout {
        self.lowest = Some(lowest);
        self
    }

    /// The highest value seen, under the number.
    pub fn highest(mut self, highest: f64) -> Readout {
        self.highest = Some(highest);
        self
    }

    /// The large size: the one value read from a distance.
    pub fn size(mut self, size: ReadoutSize) -> Readout {
        self.size = size;
        self
    }

    /// An extra class of the app (layout only).
    pub fn class(mut self, class: impl Into<String>) -> Readout {
        self.class = Some(class.into());
        self
    }
}

impl Render for Readout {
    fn render(&self) -> Markup {
        let t = texts(self.lang).live;
        let value = known(self.value);
        let shown = match &self.text {
            Some(text) => text.clone(),
            None => value_text(self.lang, value, self.digits),
        };
        let state = self.state.shown(self.text.is_some() || value.is_some());
        let size = size_text(self.lang, self.widest, self.digits, &shown);
        let big = (self.size == ReadoutSize::Big).then_some("big");
        let end = |pattern: &str, value: Option<f64>| {
            known(value).map(|v| {
                let text = value_text(self.lang, Some(v), self.digits);
                fill(pattern, &[("value", &text)])
            })
        };
        let ends = [end(t.lowest, self.lowest), end(t.highest, self.highest)];
        let own = self.state_text.as_deref().filter(|s| !s.trim().is_empty());
        let id = uid("readout");
        html! {
            div class=(class_list("readout", &[big, state.class(), self.class.as_deref()]))
                role="group" aria-labelledby=(id) {
                p class="live-label" id=(id) { (self.label) }
                (value_line(self.lang, &shown, &size, self.unit.as_deref(), self.trend))
                @if ends.iter().any(Option::is_some) {
                    p class="live-range" {
                        @for end in ends.iter().flatten() {
                            span { (end) }
                        }
                    }
                }
                (state_line(self.lang, state, own))
            }
        }
    }
}

/// A grid of [`Readout`]s (or gauges) that fills the width and wraps: as many as fit at 9.5 rem
/// each, two in a row on most phones.
pub fn readouts<R: Render>(items: impl IntoIterator<Item = R>) -> Markup {
    html! {
        div class="readouts" {
            @for item in items {
                (item)
            }
        }
    }
}

//! A live value on a server-rendered page (0.10.0): the twins of aba-ui's `Readout` and
//! `Readouts`, with the same markup (fixtures `live/readout*`). The page shows the value it was
//! rendered with; a page that wants it to change reloads or replaces the block with a script of
//! its own.

pub use aba_core::format::Direction;
pub use aba_core::live::LiveState;
use aba_core::live::{known, room_class, size_text, value_text};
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
    /// As large as its box allows, for a value read from across a room; the box needs a height
    /// (10 rem without one).
    Fill,
    /// Two short lines for a [`StatusStrip`]: the state is its icon and edge, its word is read by
    /// a screen reader.
    Compact,
}

impl ReadoutSize {
    /// The class that goes with `.readout`; none for the normal size.
    const fn class(self) -> Option<&'static str> {
        match self {
            ReadoutSize::Normal => None,
            ReadoutSize::Big => Some("big"),
            ReadoutSize::Fill => Some("fill"),
            ReadoutSize::Compact => Some("compact"),
        }
    }

    /// How large the unit is against the number where both must fit one line (0 where it may go
    /// below); the stylesheet draws it so.
    const fn beside(self) -> f64 {
        match self {
            ReadoutSize::Fill => 0.5,
            ReadoutSize::Compact => 0.7,
            _ => 0.0,
        }
    }
}

/// `p.live-value`: the number in a place as wide as `size`, its unit and its trend; `beside`
/// as in [`room_class`].
pub(super) fn value_line(
    lang: Lang,
    shown: &str,
    size: &str,
    unit: Option<&str>,
    trend: Option<Direction>,
    beside: f64,
) -> Markup {
    let t = texts(lang).live;
    let room = room_class(size, unit, trend.is_some(), beside);
    html! {
        p class=(class_list("live-value", &[Some(&room)])) {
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
    note: Option<String>,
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
            note: None,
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

    /// A short word on where the value comes from, beside the label ("est.", "max", "derived").
    pub fn note(mut self, note: impl Into<String>) -> Readout {
        self.note = Some(note.into());
        self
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

    /// How large the number is ([`ReadoutSize`]).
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
            div class=(class_list("readout", &[self.size.class(), state.class(), self.class.as_deref()]))
                role="group" aria-labelledby=(id) {
                p class="live-label" id=(id) {
                    (self.label)
                    @if let Some(note) = &self.note {
                        " " span class="live-note" { (note) }
                    }
                }
                (value_line(self.lang, &shown, &size, self.unit.as_deref(), self.trend,
                    self.size.beside()))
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

/// A named row of compact [`Readout`]s that wraps to two lines on a phone, with a control at its end
/// (the twin of aba-ui's `StatusStrip`). [`StatusStrip::sticky`] keeps it at the top of the window
/// while the page scrolls: write it first in the page's content.
///
/// ```
/// use aba_kit::{Lang, ui::{Readout, ReadoutSize, StatusStrip}};
///
/// let level = Readout::new(Lang::English, "Level", Some(4.2)).unit("m").size(ReadoutSize::Compact);
/// let html = maud::Render::render(&StatusStrip::new("Plant status", [level]).sticky()).into_string();
/// assert!(html.contains("strip sticky"));
/// ```
#[derive(Debug, Clone)]
pub struct StatusStrip {
    label: String,
    values: Vec<Markup>,
    end: Option<Markup>,
    sticky: bool,
}

impl StatusStrip {
    pub fn new<R: Render>(
        label: impl Into<String>,
        values: impl IntoIterator<Item = R>,
    ) -> StatusStrip {
        StatusStrip {
            label: label.into(),
            values: values.into_iter().map(|value| value.render()).collect(),
            end: None,
            sticky: false,
        }
    }

    /// A control at the end of the strip (a link, a one-button form).
    pub fn end(mut self, control: impl Render) -> StatusStrip {
        self.end = Some(control.render());
        self
    }

    /// Stays at the top of the window while the page scrolls. A control that gets the focus and the
    /// target of a link into the page stay clear of it. A sticky [`FilterBar`](super::FilterBar),
    /// sticky day headings and toasts at the top stand under it only where the page sets the
    /// strip's height as `--strip-h` on `:root` (a server does not know it).
    pub fn sticky(mut self) -> StatusStrip {
        self.sticky = true;
        self
    }
}

impl Render for StatusStrip {
    fn render(&self) -> Markup {
        html! {
            div class=(class_list("strip", &[self.sticky.then_some("sticky")]))
                role="region" aria-label=(self.label) {
                div class="strip-values" {
                    @for value in &self.values {
                        (value)
                    }
                }
                @if let Some(end) = &self.end {
                    div class="strip-end" { (end) }
                }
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

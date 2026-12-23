//! A live value on a server-rendered page (0.10.0): the twins of aba-ui's `Readout` and
//! `Readouts`, with the same markup (fixtures `live/readout*`). The page shows the value it was
//! rendered with; a page that wants it to change reloads or replaces the block with a script of
//! its own.
//!
//! 0.12.0: a readout with [`Readout::href`] is one link as a whole, with one name; the words and the
//! unit whose room it keeps are [`Readout::widest_of`] and [`Readout::widest_unit`].

pub use aba_core::format::Direction;
pub use aba_core::live::LiveState;
use aba_core::live::{
    known, press_name, room_class, room_texts, room_unit, size_text, trend_word, value_text,
    words_room_class,
};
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
    let room = room_class(size, unit, trend.is_some(), beside);
    let inside = value_parts(lang, shown, &[size.to_string()], unit, None, trend);
    line(false, &class_list("live-value", &[Some(&room)]), &inside)
}

/// A line of a readout: a paragraph, or a `span` inside a link, which holds none.
fn line(target: bool, class: &str, inside: &Markup) -> Markup {
    html! {
        @if target {
            span class=(class) { (inside) }
        } @else {
            p class=(class) { (inside) }
        }
    }
}

/// What stands in `.live-value`: the hidden texts that keep the room and the shown one over them,
/// the unit (in the room of `widest_unit`, when there is one) and the trend.
fn value_parts(
    lang: Lang,
    shown: &str,
    kept: &[String],
    unit: Option<&str>,
    widest_unit: Option<&str>,
    trend: Option<Direction>,
) -> Markup {
    html! {
        span class="live-number" {
            @for text in kept {
                span class="live-size" aria-hidden="true" { (text) }
            }
            span class="live-digits" { (shown) }
        }
        @if let Some(widest) = widest_unit {
            span class="live-unit kept" {
                span class="live-size" aria-hidden="true" { (widest) }
                span class="live-unit-now" { (unit.unwrap_or_default()) }
            }
        } @else if let Some(unit) = unit {
            span class="live-unit" { (unit) }
        }
        @if let Some(way) = trend {
            @let which = match way {
                Direction::Up => Icon::ArrowUp,
                Direction::Down => Icon::ArrowDown,
                Direction::Flat => Icon::Minus,
            };
            span class="live-trend" {
                (icon(which))
                span class="sr-only" { (trend_word(lang, way)) }
            }
        }
    }
}

/// `p.live-state`: the state's icon and word, empty (and as high) when normal.
pub(super) fn state_line(lang: Lang, state: LiveState, own: Option<&str>) -> Markup {
    line(false, "live-state", &state_parts(lang, state, own))
}

fn state_parts(lang: Lang, state: LiveState, own: Option<&str>) -> Markup {
    html! {
        @if let Some(which) = state.icon() {
            (icon(which))
            span { (own.unwrap_or(state.word(lang))) }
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
    widest_of: Vec<String>,
    widest_unit: Option<String>,
    href: Option<String>,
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
            widest_of: Vec::new(),
            widest_unit: None,
            href: None,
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

    /// The words that can stand in the place of the number (0.12.0): it is as wide as the widest of
    /// them (and of [`Readout::widest`]), and a text wider than all of them ends in an ellipsis. A
    /// number is never cut.
    pub fn widest_of(mut self, words: impl IntoIterator<Item = impl Into<String>>) -> Readout {
        self.widest_of = words.into_iter().map(Into::into).collect();
        self
    }

    /// The widest unit to expect (0.12.0): its place is kept, also while there is no unit.
    pub fn widest_unit(mut self, unit: impl Into<String>) -> Readout {
        self.widest_unit = Some(unit.into());
        self
    }

    /// The whole readout is a link to here (0.12.0), named by its label, value, unit, trend and
    /// state ("Altitude, 120.0 m, Caution"; the lowest and the highest value are not in it).
    pub fn href(mut self, href: impl Into<String>) -> Readout {
        self.href = Some(href.into());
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
        let end = |pattern: &str, value: Option<f64>| {
            known(value).map(|v| {
                let text = value_text(self.lang, Some(v), self.digits);
                fill(pattern, &[("value", &text)])
            })
        };
        let ends = [end(t.lowest, self.lowest), end(t.highest, self.highest)];
        let own = self.state_text.as_deref().filter(|s| !s.trim().is_empty());
        let (class, kept) = self.room(&shown, value);
        let widest_unit = self
            .widest_unit
            .as_deref()
            .filter(|unit| !unit.trim().is_empty());
        let unit = self.unit.as_deref();
        let target = self.href.is_some();
        let label = html! {
            (self.label)
            @if let Some(note) = &self.note {
                " " span class="live-note" { (note) }
            }
        };
        let lines = html! {
            (line(target, &class,
                &value_parts(self.lang, &shown, &kept, unit, widest_unit, self.trend)))
            @if ends.iter().any(Option::is_some) {
                (line(target, "live-range", &html! {
                    @for end in ends.iter().flatten() {
                        span { (end) }
                    }
                }))
            }
            (line(target, "live-state", &state_parts(self.lang, state, own)))
        };
        let extra = [self.size.class(), state.class(), self.class.as_deref()];
        let Some(href) = &self.href else {
            let id = uid("readout");
            return html! {
                div class=(class_list("readout", &extra)) role="group" aria-labelledby=(id) {
                    p class="live-label" id=(id) { (label) }
                    (lines)
                }
            };
        };
        let has_value = self.text.is_some() || value.is_some();
        let word = own.unwrap_or(state.word(self.lang));
        let name = press_name(
            self.lang,
            &self.label,
            self.note.as_deref(),
            has_value.then_some(shown.as_str()),
            unit,
            self.trend,
            (state != LiveState::Normal).then_some(word),
        );
        html! {
            div class=(class_list("readout pressable", &extra)) {
                a class="readout-press" href=(href) aria-label=(name) {
                    span class="live-label" { (label) }
                    (lines)
                }
            }
        }
    }
}

impl Readout {
    /// The class of `.live-value` and the hidden texts that keep its place.
    fn room(&self, shown: &str, value: Option<f64>) -> (String, Vec<String>) {
        let unit = room_unit(self.unit.as_deref(), self.widest_unit.as_deref());
        let (trend, beside) = (self.trend.is_some(), self.size.beside());
        let words = room_texts(&self.widest_of, None);
        if words.is_empty() {
            let size = size_text(self.lang, self.widest, self.digits, shown);
            let room = room_class(&size, unit, trend, beside);
            return (class_list("live-value", &[Some(&room)]), vec![size]);
        }
        let number = match (&self.text, value) {
            (None, Some(_)) => Some(size_text(self.lang, self.widest, self.digits, shown)),
            _ => known(self.widest).map(|w| value_text(self.lang, Some(w), self.digits)),
        };
        let room = words_room_class(&words, number.as_deref(), unit, trend, beside);
        let cut = self.text.is_some().then_some("words");
        (
            class_list("live-value", &[cut, Some(&room)]),
            room_texts(&words, number),
        )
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

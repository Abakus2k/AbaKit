//! A live value: one big number that changes while it is read (0.10.0).
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `live/readout*`, which the maud
//! twin (`aba_kit::ui::Readout`) matches.
//!
//! - [`Readout`]: a label, the number with its unit, an optional trend arrow, an optional line
//!   with the lowest and the highest value, and the state (normal, caution, warning, stale, no
//!   data) as a word and an icon beside the colour.
//! - [`Readouts`]: a grid of them that fills the width.
//!
//! Made for ten changes a second: a new value changes one text node, the digits are all as wide
//! as each other, and the number's place is as wide as the widest value (`widest`, else the
//! longest text shown so far), so nothing beside it moves. The state's line keeps its height
//! when it is empty.
//!
//! A screen reader reads the value when a person goes to it and is told nothing when it changes.
//! With `announce` a change of the *state* is said once ("Altitude: Caution"), after it lasted a
//! second, so a value that flickers around a limit does not talk without end. Set it on the few
//! values that matter: twenty readouts that go stale together would all speak.

use aba_core::format::Direction;
use aba_core::live::{known, room_class, size_text, value_text};
use leptos::prelude::*;

pub use aba_core::live::LiveState;

use super::common::join_class;
use crate::icon::{Icon, icon as draw};
use crate::lang::{lang, texts};
use crate::util::{after, in_browser, uid};
use aba_core::fill;

/// How long a state must last before it is announced.
pub(super) const SETTLE_MS: u64 = 1000;

/// How large the number of a [`Readout`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReadoutSize {
    /// 2 rem: several beside each other.
    #[default]
    Normal,
    /// 2.75 rem on a phone, up to 5 rem on a wide screen: the one value read from a distance.
    Big,
    /// As large as its box allows, for a value read from across a room: the readout takes the
    /// height and the width its place gives it (a grid cell, a box with a height; 10 rem high
    /// without one). Digits 1.5 cm high can be read from 3 m.
    Fill,
    /// Two short lines for a [`StatusStrip`](crate::StatusStrip): the label over the number, the
    /// state as its icon and edge (a screen reader still reads its word).
    Compact,
}

impl ReadoutSize {
    /// The class that goes with `.readout`; empty for the normal size.
    pub const fn class(self) -> &'static str {
        match self {
            ReadoutSize::Normal => "",
            ReadoutSize::Big => "big",
            ReadoutSize::Fill => "fill",
            ReadoutSize::Compact => "compact",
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

/// `block`, a variant and the state's class, in the order the contract writes them.
pub(super) fn live_class(block: &str, variant: &str, state: LiveState) -> String {
    [block, variant, state.class().unwrap_or_default()]
        .into_iter()
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The text of `source` once it stayed the same for `ms`; empty until the first change. What a
/// live region says: nothing when the page opens, and only what lasted.
pub(super) fn settled(source: Signal<String>, ms: u64) -> Signal<String> {
    let said = RwSignal::new(String::new());
    if in_browser() {
        let newest = StoredValue::new(0_u64);
        let first = StoredValue::new(None::<String>);
        Effect::new(move |_| {
            let now = source.get();
            let mine = newest.try_update_value(|n| {
                *n += 1;
                *n
            });
            if first.with_value(Option::is_none) {
                first.set_value(Some(now));
                return;
            }
            after(ms, move || {
                if newest.try_get_value() != mine {
                    return;
                }
                // Back where it was before anything was said: still nothing to say.
                let unchanged = first.with_value(|f| f.as_ref() == Some(&now));
                if unchanged && said.try_with_untracked(String::is_empty) == Some(true) {
                    return;
                }
                said.try_set(now);
            });
        });
    }
    said.into()
}

/// The number, its unit and its trend: `p.live-value`; `beside` as in
/// [`room_class`].
pub(super) fn value_line(
    shown: Signal<String>,
    size: Signal<String>,
    unit: MaybeProp<String>,
    trend: MaybeProp<Direction>,
    beside: f64,
) -> impl IntoView {
    let room = move || {
        let room = size.with(|size| {
            unit.with(|unit| {
                let trend = trend.with(Option::is_some);
                room_class(size, unit.as_deref(), trend, beside)
            })
        });
        format!("live-value {room}")
    };
    view! {
        <p class=room>
            <span class="live-number">
                <span class="live-size" aria-hidden="true">
                    {move || size.get()}
                </span>
                <span class="live-digits">{move || shown.get()}</span>
            </span>
            {move || unit.get().map(|unit| view! { <span class="live-unit">{unit}</span> })}
            {move || {
                trend
                    .get()
                    .map(|way| {
                        let t = texts().live;
                        let (which, word) = match way {
                            Direction::Up => (Icon::ArrowUp, t.rising),
                            Direction::Down => (Icon::ArrowDown, t.falling),
                            Direction::Flat => (Icon::Minus, t.steady),
                        };
                        view! {
                            <span class="live-trend">
                                {draw(which)} <span class="sr-only">{word}</span>
                            </span>
                        }
                    })
            }}
        </p>
    }
}

/// The state's line: `p.live-state` with an icon and a word, empty (and as high) when normal.
pub(super) fn state_line(state: Signal<LiveState>, word: Signal<String>) -> impl IntoView {
    view! {
        <p class="live-state">
            {move || {
                state
                    .get()
                    .icon()
                    .map(|which| view! { {draw(which)} <span>{move || word.get()}</span> })
            }}
        </p>
    }
}

/// The word of a state: the app's own text, else the built-in one.
pub(super) fn state_word(state: Signal<LiveState>, own: MaybeProp<String>) -> Signal<String> {
    Signal::derive(move || {
        let state = state.get();
        own.get()
            .filter(|text| state != LiveState::Normal && !text.trim().is_empty())
            .unwrap_or_else(|| state.word(lang()).to_string())
    })
}

/// The live region of a value that announces: empty, then "NAME: STATE" for each state that lasted.
pub(super) fn announced(label: Signal<String>, state: Signal<LiveState>) -> impl IntoView {
    let change = Signal::derive(move || {
        // The built-in word: an app's own text may count seconds.
        let word = state.get().word(lang());
        fill(
            texts().live.changed,
            &[("name", &label.get()), ("state", word)],
        )
    });
    let said = settled(change, SETTLE_MS);
    view! { <span class="sr-only" role="status">{move || said.get()}</span> }
}

/// The width a value's place keeps: the widest value the app names, else the longest text shown
/// so far.
pub(super) fn kept_size(shown: Signal<String>, widest: Option<f64>, digits: u8) -> Signal<String> {
    Memo::new(move |before: Option<&String>| {
        let now = shown.with(|shown| size_text(lang(), widest, digits, shown));
        match before {
            Some(before) if before.chars().count() > now.chars().count() => before.clone(),
            _ => now,
        }
    })
    .into()
}

/// One big live number with its label, its unit and its state.
///
/// ```ignore
/// <Readout label="Altitude" value=altitude unit="m" widest=10_000.0
///     state=altitude_state trend=climbing highest=highest />
/// // A text in the place of the number (a clock, a mode); the state is the app's:
/// <Readout label="Mode" text=mode size=ReadoutSize::Big />
/// // One value on a screen across the room, computed from others:
/// <Readout label="Speed" note="derived" value=speed unit="m/s" size=ReadoutSize::Fill />
/// ```
#[component]
pub fn Readout(
    /// What the number is; it names the group.
    #[prop(into)]
    label: Signal<String>,
    /// A short word on where the value comes from, beside the label and quieter ("est.", "max",
    /// "derived"); it is read with the label.
    #[prop(optional, into)]
    note: MaybeProp<String>,
    /// The number: a plain one, or a signal of an `f64` or an `Option<f64>`. Without a value (or
    /// with one that is not finite) the widget shows a dash and the state "no data".
    #[prop(optional, into)]
    value: MaybeProp<f64>,
    /// A text in the place of the number.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    #[prop(optional, into)] unit: MaybeProp<String>,
    /// The decimals of the number and of the extremes.
    #[prop(default = 1)]
    digits: u8,
    /// The widest value to expect (`-1000.0`): its place is kept free from the start.
    #[prop(optional, into)]
    widest: Option<f64>,
    #[prop(optional, into)] state: Signal<LiveState>,
    /// The app's word for the state it is in ("Stale, 12 s"); the built-in one without it.
    #[prop(optional, into)]
    state_text: MaybeProp<String>,
    /// Which way the value goes: an arrow beside the unit.
    #[prop(optional, into)]
    trend: MaybeProp<Direction>,
    /// The lowest value seen, under the number.
    #[prop(optional, into)]
    lowest: MaybeProp<f64>,
    /// The highest value seen, under the number.
    #[prop(optional, into)]
    highest: MaybeProp<f64>,
    #[prop(optional)] size: ReadoutSize,
    /// Tells a screen reader when the state changes (never when the value does).
    #[prop(optional)]
    announce: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let shown = Signal::derive(move || {
        text.get()
            .unwrap_or_else(|| value_text(lang(), known(value.get()), digits))
    });
    let has_value =
        Signal::derive(move || text.with(Option::is_some) || known(value.get()).is_some());
    let state: Signal<LiveState> = Memo::new(move |_| state.get().shown(has_value.get())).into();
    let word = state_word(state, state_text);
    let kept = kept_size(shown, widest, digits);
    let label_id = uid("readout");
    let range = move || {
        let t = texts().live;
        let end = |pattern: &str, value: Option<f64>| {
            known(value).map(|v| {
                let text = value_text(lang(), Some(v), digits);
                view! { <span>{fill(pattern, &[("value", &text)])}</span> }
            })
        };
        let (low, high) = (end(t.lowest, lowest.get()), end(t.highest, highest.get()));
        (low.is_some() || high.is_some()).then(|| view! { <p class="live-range">{low} {high}</p> })
    };
    view! {
        <div
            class=move || join_class(&live_class("readout", size.class(), state.get()), class.get())
            role="group"
            aria-labelledby=label_id.clone()
        >
            <p class="live-label" id=label_id.clone()>
                {move || label.get()}
                {move || {
                    note.get().map(|note| view! { " " <span class="live-note">{note}</span> })
                }}
            </p>
            {value_line(shown, kept, unit, trend, size.beside())}
            {range}
            {state_line(state, word)}
            {announce.then(|| announced(label, state))}
        </div>
    }
}

/// A grid of [`Readout`]s (or gauges) that fills the width and wraps: as many as fit at 9.5 rem
/// each, two in a row on most phones.
#[component]
pub fn Readouts(
    #[prop(optional, into)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! { <div class=move || join_class("readouts", class.get())>{children()}</div> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_classes_are_the_block_the_variant_and_the_state() {
        assert_eq!(live_class("readout", "", LiveState::Normal), "readout");
        assert_eq!(
            live_class("readout", "big", LiveState::Stale),
            "readout big stale"
        );
        assert_eq!(
            live_class("gauge", "arc", LiveState::NoData),
            "gauge arc no-data"
        );
    }

    #[test]
    fn the_kept_width_never_shrinks() {
        Owner::new().with(|| {
            let shown = RwSignal::new("1.0".to_string());
            let kept = kept_size(shown.into(), None, 1);
            assert_eq!(kept.get_untracked(), "1.0");
            shown.set("10.0".into());
            assert_eq!(kept.get_untracked(), "10.0");
            shown.set("2.0".into());
            assert_eq!(kept.get_untracked(), "10.0");
        });
    }

    #[test]
    fn an_apps_word_stands_for_a_state_but_never_for_normal() {
        Owner::new().with(|| {
            let state = RwSignal::new(LiveState::Stale);
            let own = MaybeProp::from("Old, 12 s".to_string());
            let word = state_word(state.into(), own);
            assert_eq!(word.get_untracked(), "Old, 12 s");
            state.set(LiveState::Normal);
            assert_eq!(word.get_untracked(), "Normal");
        });
    }
}

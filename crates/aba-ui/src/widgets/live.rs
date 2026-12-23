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
//!
//! **Words and units (0.12.0).** `widest_of` names the words that can stand in the number's place:
//! its room is theirs from the start, a text wider than all of them ends in an ellipsis, and the
//! size of the type never changes. `widest_unit` does the same for the unit, also while there is
//! none. The shown texts then change nothing beside them.
//!
//! **Pressing (0.12.0).** With `on_click` or `href` the whole readout is one button or one link
//! (`.readout-press`), of the same size and with everything in the same place, at least 44 px high.
//! It has one name: "Altitude est., 120.0 m, rising, Caution" (the lowest and the highest value are
//! not in it). A screen reader speaks a focused control again when its name changes, so:
//!
//! - while it does not have the focus, the name follows the value, at most every 2 s;
//! - while it has the focus, the name stands still. It is made current as the focus comes and as it
//!   goes. Someone who wants the new value leaves the button and comes back, or presses it;
//! - a change of the label or of the language goes through at once;
//! - a change of the state is said by the live region of `announce`, which stands beside the button
//!   (inside it, it would be none), and never through the name.

use aba_core::format::Direction;
use aba_core::live::{
    known, press_name, room_class, room_texts, room_unit, size_text, trend_word, value_text,
    words_room_class,
};
use leptos::prelude::*;

pub use aba_core::live::LiveState;

use super::button::Haspopup;
use super::common::join_class;
use crate::icon::{Icon, icon as draw};
use crate::lang::{lang, texts};
use crate::util::{after, in_browser, throttled, uid};
use aba_core::fill;

/// How long a state must last before it is announced.
pub(super) const SETTLE_MS: u64 = 1000;

/// How often the name of a pressable readout follows its value, at most.
const NAME_MS: f64 = 2000.0;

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
    let class = Signal::derive(move || {
        let room = size.with(|size| {
            unit.with(|unit| {
                let trend = trend.with(Option::is_some);
                room_class(size, unit.as_deref(), trend, beside)
            })
        });
        format!("live-value {room}")
    });
    let kept = Signal::derive(move || vec![size.get()]);
    let parts = value_parts(shown, kept, unit, Signal::stored(None), trend);
    line(false, class, parts)
}

/// A line of a readout: a paragraph, or a `span` inside a button or a link, which hold none.
fn line(target: bool, class: Signal<String>, inside: impl IntoView + 'static) -> AnyView {
    if target {
        view! { <span class=move || class.get()>{inside}</span> }.into_any()
    } else {
        view! { <p class=move || class.get()>{inside}</p> }.into_any()
    }
}

/// What stands in `.live-value`: the hidden texts that keep the room and the shown one over them,
/// the unit (in the room of `widest_unit`, when there is one) and the trend.
fn value_parts(
    shown: Signal<String>,
    kept: Signal<Vec<String>>,
    unit: MaybeProp<String>,
    widest_unit: Signal<Option<String>>,
    trend: MaybeProp<Direction>,
) -> impl IntoView {
    view! {
        <span class="live-number">
            {move || {
                kept.get()
                    .into_iter()
                    .map(|text| {
                        view! {
                            <span class="live-size" aria-hidden="true">
                                {text}
                            </span>
                        }
                    })
                    .collect_view()
            }} <span class="live-digits">{move || shown.get()}</span>
        </span>
        {move || match widest_unit.get() {
            Some(widest) => {
                view! {
                    <span class="live-unit kept">
                        <span class="live-size" aria-hidden="true">
                            {widest}
                        </span>
                        <span class="live-unit-now">{move || unit.get()}</span>
                    </span>
                }
                    .into_any()
            }
            None => {
                (move || unit.get().map(|unit| view! { <span class="live-unit">{unit}</span> }))
                    .into_any()
            }
        }}
        {move || {
            trend
                .get()
                .map(|way| {
                    let which = match way {
                        Direction::Up => Icon::ArrowUp,
                        Direction::Down => Icon::ArrowDown,
                        Direction::Flat => Icon::Minus,
                    };
                    view! {
                        <span class="live-trend">
                            {draw(which)} <span class="sr-only">{trend_word(lang(), way)}</span>
                        </span>
                    }
                })
        }}
    }
}

/// The state's line: `p.live-state` with an icon and a word, empty (and as high) when normal.
pub(super) fn state_line(state: Signal<LiveState>, word: Signal<String>) -> impl IntoView {
    line(
        false,
        "live-state".to_string().into(),
        state_parts(state, word),
    )
}

fn state_parts(state: Signal<LiveState>, word: Signal<String>) -> impl IntoView {
    move || {
        state
            .get()
            .icon()
            .map(|which| view! { {draw(which)} <span>{move || word.get()}</span> })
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

/// The widest number a place that words keep has to hold too: the widest the app names or the
/// longest one shown so far (a number is never cut); none while no number was there.
fn kept_number(
    number: Signal<Option<String>>,
    widest: Option<f64>,
    digits: u8,
) -> Signal<Option<String>> {
    Memo::new(move |before: Option<&Option<String>>| {
        let now = match number.get() {
            Some(shown) => Some(size_text(lang(), widest, digits, &shown)),
            None => known(widest).map(|widest| value_text(lang(), Some(widest), digits)),
        };
        let long = |text: &Option<String>| text.as_deref().map_or(0, |text| text.chars().count());
        match before {
            Some(before) if long(before) > long(&now) => before.clone(),
            _ => now,
        }
    })
    .into()
}

/// The name of a pressable readout as its button says it (the rule is in the module's doc). A
/// lamp that is a link is named by the same rule.
#[derive(Clone, Copy)]
pub(super) struct Called {
    /// The name as it would be now.
    name: Signal<String>,
    /// The name as it is written.
    pub(super) said: RwSignal<String>,
    focused: StoredValue<bool>,
}

impl Called {
    pub(super) fn new(name: Signal<String>, label: Signal<String>) -> Called {
        let called = Called {
            name,
            said: RwSignal::new(name.get_untracked()),
            focused: StoredValue::new(false),
        };
        if in_browser() {
            let turn = throttled(NAME_MS, move || name.with(|_| ()));
            Effect::new(move |_| {
                turn.track();
                if called.focused.try_get_value() == Some(false) {
                    called.refresh();
                }
            });
            let whose = Memo::new(move |_| (lang(), label.get()));
            Effect::new(move |before: Option<()>| {
                // Read, not only tracked: a memo nobody reads does not follow its sources.
                whose.with(|_| ());
                if before.is_some() {
                    called.refresh();
                }
            });
        }
        called
    }

    fn refresh(self) {
        if let Some(now) = self.name.try_get_untracked()
            && self.said.try_with_untracked(|said| *said != now) == Some(true)
        {
            self.said.try_set(now);
        }
    }

    /// The focus came or went: the name is current at that moment.
    pub(super) fn focus(self, on: bool) {
        self.focused.try_set_value(on);
        self.refresh();
    }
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
/// // A word from a list, which keeps its room from the start (0.12.0):
/// <Readout label="Valve" text=word widest_of=vec!["OPEN".to_string(), "not known".to_string()] />
/// // A number or a word, with or without its unit, in one room:
/// <Readout label="Height" value=height text=word unit=unit
///     widest=-1000.0 widest_of=words widest_unit="km/h" />
/// // The whole of it is a button, or a link:
/// <Readout label="Altitude" value=altitude unit="m" size=ReadoutSize::Compact
///     on_click=open_details haspopup=Haspopup::Dialog />
/// <Readout label="Altitude" value=altitude unit="m" href="/altitude" />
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
    /// The words that can stand in the place of the number (0.12.0): it is as wide as the widest of
    /// them (and of `widest`) from the start, and a `text` wider than all of them ends in an
    /// ellipsis. A number is never cut.
    #[prop(optional, into)]
    widest_of: Signal<Vec<String>>,
    /// The widest unit to expect (0.12.0): its place is kept, also while there is no `unit`.
    #[prop(optional, into)]
    widest_unit: MaybeProp<String>,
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
    /// The whole readout is a button that runs this (0.12.0); with `href` it runs before the
    /// browser or the router follows the link.
    #[prop(optional)]
    on_click: Option<Callback<()>>,
    /// The whole readout is a link to here (0.12.0).
    #[prop(optional, into)]
    href: MaybeProp<String>,
    /// What the button opens (`aria-haspopup`, 0.12.0); a link has none.
    #[prop(optional)]
    haspopup: Option<Haspopup>,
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
    let longest = kept_size(shown, widest, digits);
    let number = Signal::derive(move || {
        let number = text.with(Option::is_none) && known(value.get()).is_some();
        number.then(|| shown.get())
    });
    let number = kept_number(number, widest, digits);
    let words = Memo::new(move |_| widest_of.with(|words| room_texts(words, None)));
    let kept: Signal<Vec<String>> = Memo::new(move |_| {
        words.with(|words| match words.is_empty() {
            true => vec![longest.get()],
            false => room_texts(words, number.get()),
        })
    })
    .into();
    let widest_unit: Signal<Option<String>> =
        Memo::new(move |_| widest_unit.get().filter(|unit| !unit.trim().is_empty())).into();
    let value_class = Signal::derive(move || {
        let (shown_unit, widest_unit) = (unit.get(), widest_unit.get());
        let unit = room_unit(shown_unit.as_deref(), widest_unit.as_deref());
        let (trend, beside) = (trend.with(Option::is_some), size.beside());
        words.with(|words| {
            if words.is_empty() {
                let room = longest.with(|longest| room_class(longest, unit, trend, beside));
                return format!("live-value {room}");
            }
            let number = number.get();
            let room = words_room_class(words, number.as_deref(), unit, trend, beside);
            let cut = if text.with(Option::is_some) {
                " words"
            } else {
                ""
            };
            format!("live-value{cut} {room}")
        })
    });
    let range = move || {
        let t = texts().live;
        let end = |pattern: &str, value: Option<f64>| {
            known(value).map(|v| {
                let text = value_text(lang(), Some(v), digits);
                view! { <span>{fill(pattern, &[("value", &text)])}</span> }
            })
        };
        let (low, high) = (end(t.lowest, lowest.get()), end(t.highest, highest.get()));
        (low.is_some() || high.is_some()).then(|| view! { {low} {high} })
    };
    let label_parts = move || {
        view! {
            {move || label.get()}
            {move || {
                note.get().map(|note| view! { " " <span class="live-note">{note}</span> })
            }}
        }
    };
    // Everything under the label.
    let lines = move |target: bool| {
        view! {
            {line(target, value_class, value_parts(shown, kept, unit, widest_unit, trend))}
            {move || range().map(|ends| line(target, "live-range".to_string().into(), ends))}
            {line(target, "live-state".to_string().into(), state_parts(state, word))}
        }
    };
    let name: Signal<String> = Memo::new(move |_| {
        let (note, unit, shown, word) = (note.get(), unit.get(), shown.get(), word.get());
        press_name(
            lang(),
            &label.get(),
            note.as_deref(),
            has_value.get().then_some(shown.as_str()),
            unit.as_deref(),
            trend.get(),
            (state.get() != LiveState::Normal).then_some(word.as_str()),
        )
    })
    .into();
    // Only whether there is a link decides what the readout is, so a changing address keeps the
    // element and the focus on it.
    let linked = Memo::new(move |_| href.with(Option::is_some));
    move || {
        let link = linked.get();
        if !link && on_click.is_none() {
            let label_id = uid("readout");
            return view! {
                <div
                    class=move || {
                        join_class(&live_class("readout", size.class(), state.get()), class.get())
                    }
                    role="group"
                    aria-labelledby=label_id.clone()
                >
                    <p class="live-label" id=label_id.clone()>
                        {label_parts()}
                    </p>
                    {lines(false)}
                    {announce.then(|| announced(label, state))}
                </div>
            }
            .into_any();
        }
        let called = Called::new(name, label);
        let inside = view! {
            <span class="live-label">{label_parts()}</span>
            {lines(true)}
        };
        let press = move |_| {
            if let Some(callback) = on_click {
                callback.run(());
            }
        };
        let target = if link {
            view! {
                <a
                    class="readout-press"
                    href=move || href.get()
                    aria-label=move || called.said.get()
                    on:click=press
                    on:focus=move |_| called.focus(true)
                    on:blur=move |_| called.focus(false)
                >
                    {inside}
                </a>
            }
            .into_any()
        } else {
            view! {
                <button
                    class="readout-press"
                    type="button"
                    aria-label=move || called.said.get()
                    aria-haspopup=haspopup.map(Haspopup::as_str)
                    on:click=press
                    on:focus=move |_| called.focus(true)
                    on:blur=move |_| called.focus(false)
                >
                    {inside}
                </button>
            }
            .into_any()
        };
        view! {
            <div class=move || {
                let block = live_class("readout pressable", size.class(), state.get());
                join_class(&block, class.get())
            }>{target} {announce.then(|| announced(label, state))}</div>
        }
        .into_any()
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
    fn a_number_among_words_keeps_the_widest_there_was_and_none_before_the_first() {
        Owner::new().with(|| {
            let number = RwSignal::new(None::<String>);
            let kept = kept_number(number.into(), None, 1);
            assert_eq!(kept.get_untracked(), None);
            number.set(Some("12.0".into()));
            number.set(None);
            let named = kept_number(number.into(), Some(-100.0), 1);
            assert_eq!(named.get_untracked().as_deref(), Some("\u{2212}100,0"));
            number.set(Some("12,345.0".into()));
            assert_eq!(named.get_untracked().as_deref(), Some("12,345.0"));
            number.set(None);
            assert_eq!(named.get_untracked().as_deref(), Some("12,345.0"));
            // NaN is an app's "none".
            assert_eq!(
                kept_number(number.into(), Some(f64::NAN), 1).get_untracked(),
                None
            );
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

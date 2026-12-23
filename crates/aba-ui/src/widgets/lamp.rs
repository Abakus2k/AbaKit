//! Named lamps: a light with its state and how long it has been so, and a panel of them (0.10.0).
//!
//! Markup: docs/markup-contract.md, sections 5h and 5m, and the fixtures `live/lamp*`, which the
//! maud twin (`aba_kit::ui::StatusLight`, `AnswerLight`, `Annunciator`) matches.
//!
//! - [`StatusLight`]: a name, a light (a drawing of its own per state, never only a colour), the
//!   state as a word and the time since it last changed.
//! - [`AnswerLight`] (0.12.0): the same for yes, no or not known. The sign tells the answer, the
//!   state tells what it means, and the room of all three words is kept, so a new answer moves
//!   nothing.
//! - [`Annunciator`]: a named grid of them. It is also the one voice of its lamps: when lamps
//!   change, a screen reader hears the changes of a second together ("Pump: Warning. Battery:
//!   Caution"), and nothing when a lamp only flickered and is back where it was.

use std::collections::BTreeMap;
use std::time::Duration;

use aba_core::answer::{self, Words};
use aba_core::fill;
use aba_core::format::duration;
use leptos::prelude::*;

pub use aba_core::answer::LampSize;
pub use aba_core::live::LampState;

use super::common::{class_attr, join_class};
use super::live::SETTLE_MS;
use crate::icon::icon as draw;
use crate::lang::{lang, texts};
use crate::util::{after, in_browser, now_ms};

/// How long an announcement stays in the live region: the same change later is a new text then.
const SAID_MS: u64 = 8000;

/// The changes of a panel's lamps that were not announced yet: the lamp's name, the state it had
/// before the first of them and the one it has now.
#[derive(Debug, Clone, Default)]
struct Changes(BTreeMap<u64, (String, String, String)>);

impl Changes {
    fn note(&mut self, lamp: u64, name: String, from: String, to: String) {
        let entry = self
            .0
            .entry(lamp)
            .or_insert_with(|| (String::new(), from, String::new()));
        entry.0 = name;
        entry.2 = to;
    }

    /// What there is to say, and starts anew. A lamp that is back where it was says nothing.
    fn take(&mut self, pattern: &str) -> String {
        std::mem::take(&mut self.0)
            .into_values()
            .filter(|(_, from, to)| from != to)
            .map(|(name, _, to)| fill(pattern, &[("name", &name), ("state", &to)]))
            .collect::<Vec<_>>()
            .join(". ")
    }
}

/// The voice of a panel, which its lamps find in their context.
#[derive(Clone, Copy)]
struct Voice {
    changes: StoredValue<Changes>,
    waiting: StoredValue<bool>,
    said: RwSignal<String>,
    runs: StoredValue<u64>,
}

impl Voice {
    fn new() -> Voice {
        Voice {
            changes: StoredValue::new(Changes::default()),
            waiting: StoredValue::new(false),
            said: RwSignal::new(String::new()),
            runs: StoredValue::new(0),
        }
    }

    fn note(self, lamp: u64, name: String, from: String, to: String) {
        self.changes
            .try_update_value(|changes| changes.note(lamp, name, from, to));
        if self.waiting.try_get_value() != Some(false) {
            return;
        }
        self.waiting.set_value(true);
        let pattern = texts().live.changed;
        after(SETTLE_MS, move || {
            self.waiting.try_set_value(false);
            let text = self
                .changes
                .try_update_value(|changes| changes.take(pattern))
                .unwrap_or_default();
            if text.is_empty() {
                return;
            }
            let run = self.runs.try_update_value(|n| {
                *n += 1;
                *n
            });
            self.said.try_set(text);
            after(SAID_MS, move || {
                if self.runs.try_get_value() == run {
                    self.said.try_set(String::new());
                }
            });
        });
    }
}

/// A lamp: its name, its state as a light and a word, and how long it has been so.
///
/// Without `changed_at` the lamp measures from the changes it sees itself, and shows no time
/// before the first one.
///
/// ```ignore
/// <StatusLight label="Pump" state=pump />
/// <StatusLight label="Radio link" state=link state_text=link_word changed_at=link_since />
/// ```
#[component]
pub fn StatusLight(
    /// What the lamp stands for.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into)] state: Signal<LampState>,
    /// The app's word for the state ("Armed"); the built-in one without it.
    #[prop(optional, into)]
    state_text: MaybeProp<String>,
    /// When the state last changed, in milliseconds since 1970 (`Date.now()`).
    #[prop(optional, into)]
    changed_at: MaybeProp<f64>,
    /// [`LampSize::Big`] (0.12.0) is read from a few metres, beside large numbers. Give it at
    /// least 16 rem of width.
    #[prop(optional)]
    size: LampSize,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let state = Memo::new(move |_| state.get());
    let word = Memo::new(move |_| {
        state_text
            .get()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| state.get().word(lang()).to_string())
    });
    let age = lamp_changes(state, label, changed_at, |state| {
        state.word(lang()).to_string()
    });
    view! {
        <div class=move || lamp_class("lamp", state.get(), size, class.get())>
            <span class="lamp-light" aria-hidden="true">
                {move || draw(state.get().icon())}
            </span>
            <span class="lamp-name">{move || label.get()}</span>
            <span class="lamp-state">{move || word.get()}</span>
            {move || {
                age.with(Option::is_some)
                    .then(|| view! { <span class="lamp-age">{move || age.get()}</span> })
            }}
        </div>
    }
}

/// A light for an answer (0.12.0): yes, no or not known. A tick, a cross and a third sign tell
/// the answer; the colour and the edge tell what it means, which the app says with `yes` and
/// `no` (a yes can be the bad one). No answer is always shown as unknown.
///
/// The word is the app's, else the built-in "Yes", "No" and "Not known". The room of all three
/// is kept, and that of the time since the last change, so no answer moves anything. In an
/// [`Annunciator`] a change is said with the word that shows ("Main valve: closed").
///
/// Without `changed_at` the lamp measures from the changes it sees itself, and shows no time
/// before the first one.
///
/// ```ignore
/// <AnswerLight label="Door" answer=shut yes_word="shut" no_word="open" size=LampSize::Big />
/// <AnswerLight label="Fault" answer=fault yes=LampState::Warning no=LampState::Off />
/// ```
#[component]
pub fn AnswerLight(
    /// What the lamp stands for.
    #[prop(into)]
    label: Signal<String>,
    /// `Some(true)` yes, `Some(false)` no, `None` not known.
    #[prop(into)]
    answer: Signal<Option<bool>>,
    /// The state a yes is shown in.
    #[prop(default = LampState::Ok)]
    yes: LampState,
    /// The state a no is shown in.
    #[prop(default = LampState::Warning)]
    no: LampState,
    /// The word for yes.
    #[prop(optional, into)]
    yes_word: MaybeProp<String>,
    /// The word for no.
    #[prop(optional, into)]
    no_word: MaybeProp<String>,
    /// The word for no answer.
    #[prop(optional, into)]
    unknown_word: MaybeProp<String>,
    /// [`LampSize::Big`] is read from a few metres, beside large numbers. Give it at least
    /// 16 rem of width.
    #[prop(optional)]
    size: LampSize,
    /// When the answer last changed, in milliseconds since 1970 (`Date.now()`).
    #[prop(optional, into)]
    changed_at: MaybeProp<f64>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let answer = Memo::new(move |_| answer.get());
    let words = Memo::new(move |_| {
        Words::new(
            lang(),
            yes_word.get().as_deref(),
            no_word.get().as_deref(),
            unknown_word.get().as_deref(),
        )
    });
    let age = lamp_changes(answer, label, changed_at, move |answer| {
        words.with_untracked(|words| words.of(*answer).to_string())
    });
    let state = move || answer::state(answer.get(), yes, no);
    view! {
        <div class=move || lamp_class("lamp answer", state(), size, class.get())>
            <span class="lamp-light" aria-hidden="true">
                {move || draw(answer::icon(answer.get()))}
            </span>
            <span class="lamp-name">{move || label.get()}</span>
            <span class="lamp-state">
                <span class="lamp-words">
                    {move || {
                        words
                            .get()
                            .all()
                            .map(|word| {
                                let word = word.to_string();
                                view! {
                                    <span class="lamp-size" aria-hidden="true">
                                        {word}
                                    </span>
                                }
                            })
                            .into_iter()
                            .collect_view()
                    }}
                    <span class="lamp-word">
                        {move || words.with(|words| words.of(answer.get()).to_string())}
                    </span>
                </span>
            </span>
            // Always there: the place of the time is kept from the start.
            <span class="lamp-age">{move || age.get()}</span>
        </div>
    }
}

/// The classes of a lamp's root: its own, its state, its size, then the app's.
fn lamp_class(own: &str, state: LampState, size: LampSize, extra: Option<String>) -> String {
    let mut classes = format!("{own} {}", state.class());
    if !size.class().is_empty() {
        classes = format!("{classes} {}", size.class());
    }
    join_class(&classes, extra)
}

/// What both lights do with a change of what they show: they count the time since it, and tell
/// the panel around them, with the word `said` gives for what was and for what is. Returns that
/// time as a text ("for 12 s"), none before the first change without `changed_at`.
fn lamp_changes<T>(
    shown: Memo<T>,
    label: Signal<String>,
    changed_at: MaybeProp<f64>,
    said: impl Fn(&T) -> String + Send + Sync + 'static,
) -> Memo<Option<String>>
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    // The change this lamp saw itself.
    let seen = RwSignal::new(None::<f64>);
    let now = RwSignal::new(now_ms());
    let since = move || changed_at.get().or(seen.get()).filter(|at| at.is_finite());
    let age = Memo::new(move |_| {
        since().map(|at| {
            let seconds = ((now.get() - at) / 1000.0).max(0.0) as i64;
            fill(texts().live.for_time, &[("time", &duration(seconds))])
        })
    });
    if in_browser() {
        if let Ok(clock) = set_interval_with_handle(
            move || {
                now.try_set(now_ms());
            },
            Duration::from_secs(1),
        ) {
            on_cleanup(move || clock.clear());
        }
        let voice = use_context::<Voice>();
        let me = next_lamp();
        Effect::new(move |before: Option<T>| {
            let current = shown.get();
            if let Some(before) = before.filter(|before| *before != current) {
                let at = now_ms();
                now.set(at);
                seen.set(Some(at));
                if let Some(voice) = voice {
                    voice.note(me, label.get_untracked(), said(&before), said(&current));
                }
            }
            current
        });
    }
    age
}

/// A number of its own for each lamp.
fn next_lamp() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// A named panel of [`StatusLight`]s and [`AnswerLight`]s: a grid that fills the width, and one
/// live region for all of its lamps.
///
/// ```ignore
/// <Annunciator label="Systems">
///     <StatusLight label="Pump" state=pump />
///     <StatusLight label="Heater" state=heater />
/// </Annunciator>
/// ```
#[component]
pub fn Annunciator(
    /// What the lamps have in common; it names the panel.
    #[prop(into)]
    label: Signal<String>,
    /// Tells a screen reader which lamps changed (the changes of a second in one sentence).
    #[prop(default = true)]
    announce: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let voice = Voice::new();
    view! {
        <div class=class_attr("lamps", class) role="group" aria-label=move || label.get()>
            // Provided inside, so only this panel's lamps find the voice.
            {move || {
                if announce {
                    provide_context(voice);
                }
                children()
            }}
            {announce
                .then(|| {
                    view! {
                        <span class="sr-only" role="status">
                            {move || voice.said.get()}
                        </span>
                    }
                })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(changes: &mut Changes, lamp: u64, name: &str, from: &str, to: &str) {
        changes.note(lamp, name.into(), from.into(), to.into());
    }

    #[test]
    fn the_changes_of_a_second_are_one_sentence_each_lamp_once() {
        let mut changes = Changes::default();
        note(&mut changes, 1, "Pump", "OK", "Caution");
        note(&mut changes, 2, "Heater", "Off", "OK");
        note(&mut changes, 1, "Pump", "Caution", "Warning");
        assert_eq!(changes.take("{name}: {state}"), "Pump: Warning. Heater: OK");
        assert_eq!(changes.take("{name}: {state}"), "", "said once");
    }

    #[test]
    fn a_lamp_that_is_back_where_it_was_says_nothing() {
        let mut changes = Changes::default();
        note(&mut changes, 1, "Pump", "OK", "Warning");
        note(&mut changes, 1, "Pump", "Warning", "OK");
        assert_eq!(changes.take("{name}: {state}"), "");
    }
}

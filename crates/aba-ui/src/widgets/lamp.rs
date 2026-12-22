//! Named lamps: a light with its state and how long it has been so, and a panel of them (0.10.0).
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `live/lamp*`, which the maud twin
//! (`aba_kit::ui::StatusLight`, `Annunciator`) matches.
//!
//! - [`StatusLight`]: a name, a light (a drawing of its own per state, never only a colour), the
//!   state as a word and the time since it last changed.
//! - [`Annunciator`]: a named grid of them. It is also the one voice of its lamps: when lamps
//!   change, a screen reader hears the changes of a second together ("Pump: Warning. Battery:
//!   Caution"), and nothing when a lamp only flickered and is back where it was.

use std::collections::BTreeMap;
use std::time::Duration;

use aba_core::fill;
use aba_core::format::duration;
use leptos::prelude::*;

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
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let state = Memo::new(move |_| state.get());
    let word = Memo::new(move |_| {
        state_text
            .get()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| state.get().word(lang()).to_string())
    });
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
        Effect::new(move |before: Option<LampState>| {
            let current = state.get();
            if let Some(before) = before.filter(|before| *before != current) {
                let at = now_ms();
                now.set(at);
                seen.set(Some(at));
                if let Some(voice) = voice {
                    let lang = lang();
                    voice.note(
                        me,
                        label.get_untracked(),
                        before.word(lang).to_string(),
                        current.word(lang).to_string(),
                    );
                }
            }
            current
        });
    }
    view! {
        <div class=move || join_class(&format!("lamp {}", state.get().class()), class.get())>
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

/// A number of its own for each lamp.
fn next_lamp() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// A named panel of [`StatusLight`]s: a grid that fills the width, and one live region for all of
/// its lamps.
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

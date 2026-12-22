//! Items ticked off by hand, each with the time it was ticked (0.10.0): [`CheckList`].
//!
//! Markup: docs/markup-contract.md, section 5i, and the fixtures `tools/check-list*`; the maud twin
//! is a form (`aba_kit::ui::CheckList`). The rules are [`aba_core::checklist`].

use aba_core::checklist::{Press, left, press};
use aba_core::{fill, plural};
use leptos::prelude::*;

use super::common::class_attr;
use crate::flows::confirm::ConfirmInline;
use crate::form::Bind;
use crate::icon::{Icon, icon as draw};
use crate::lang::texts;
use crate::util::{in_browser, now_ms};

/// `14:05:12`: the time of day of `ms` (`Date.now()`) where the browser is; UTC on the host.
fn time_of_day(ms: f64) -> String {
    let (h, m, s) = if in_browser() {
        let at = js_sys::Date::new(&ms.into());
        (at.get_hours(), at.get_minutes(), at.get_seconds())
    } else {
        let s = (ms / 1000.0).rem_euclid(86_400.0) as u32;
        (s / 3600, s / 60 % 60, s % 60)
    };
    format!("{h:02}:{m:02}:{s:02}")
}

/// A list to tick off.
///
/// ```ignore
/// let ticked = RwSignal::new(Vec::new()); // Vec<Option<f64>>: Date.now() of each tick
/// view! {
///     <CheckList
///         label="Before the start"
///         items=vec!["Valve closed".to_string(), "Area clear".to_string()]
///         bind=ticked
///     />
/// }
/// ```
#[component]
pub fn CheckList(
    /// What the list is for; it names the group.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into)] items: Signal<Vec<String>>,
    /// When each item was ticked (milliseconds since 1970, `Date.now()`), by its place in `items`;
    /// none, or a list that is too short, for one that is open.
    #[prop(into)]
    bind: Bind<Vec<Option<f64>>>,
    /// Only the next item can be ticked, and only the last tick taken back.
    #[prop(default = true)]
    in_order: bool,
    /// The text of a tick's time, instead of the time of day.
    #[prop(optional)]
    time: Option<Callback<f64, String>>,
    /// The button that takes every tick back, after a second press.
    #[prop(default = true)]
    reset: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let count = Memo::new(move |_| items.with(Vec::len));
    let times = Memo::new(move |_| {
        let mut times = bind.value.get();
        times.resize(count.get(), None);
        times
    });
    let ticked =
        Memo::new(move |_| times.with(|t| t.iter().map(Option::is_some).collect::<Vec<_>>()));
    let act = move |index: usize| {
        let mut now = times.get_untracked();
        match press(&ticked.get_untracked(), index, in_order) {
            Press::Tick => now[index] = Some(now_ms()),
            Press::Untick => now[index] = None,
            Press::NotYet => return,
        }
        bind.set.run(now);
    };
    let row = move |index: usize| {
        let on = move || ticked.with(|t| t.get(index).copied().unwrap_or(false));
        view! {
            <li>
                <button
                    class="check-item"
                    type="button"
                    role="checkbox"
                    aria-checked=move || if on() { "true" } else { "false" }
                    aria-disabled=move || {
                        (ticked.with(|t| press(t, index, in_order)) == Press::NotYet)
                            .then_some("true")
                    }
                    on:click=move |_| act(index)
                >
                    <span class="check-box" aria-hidden="true">
                        {move || on().then(|| draw(Icon::Check))}
                    </span>
                    <span class="check-name">
                        {move || items.with(|i| i.get(index).cloned().unwrap_or_default())}
                    </span>
                    <span class="check-time">
                        {move || {
                            times
                                .with(|t| t.get(index).copied().flatten())
                                .map(|at| match time {
                                    Some(time) => time.run(at),
                                    None => time_of_day(at),
                                })
                        }}
                    </span>
                </button>
            </li>
        }
    };
    view! {
        <div class=class_attr("checks", class) role="group" aria-label=move || label.get()>
            <p class="checks-left" role="status">
                {move || {
                    let t = texts().tools;
                    let (open, all) = (ticked.with(|t| left(t)), count.get().to_string());
                    if open == 0 {
                        fill(t.all_ticked, &[("all", &all)])
                    } else {
                        let text = plural(open as i64, t.items_left_one, t.items_left_other);
                        fill(&text, &[("all", &all)])
                    }
                }}
            </p>
            <ol class="checks-list">
                {move || (0..count.get()).map(row).collect_view()}
            </ol>
            {reset
                .then(|| {
                    view! {
                        <ConfirmInline
                            label=Signal::derive(move || texts().tools.reset_list.to_string())
                            question=Signal::derive(move || {
                                texts().tools.reset_question.to_string()
                            })
                            disabled=Signal::derive(move || !ticked.with(|t| t.contains(&true)))
                            on_confirm=Callback::new(move |()| {
                                bind.set.run(vec![None; count.get_untracked()]);
                            })
                        />
                    }
                })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_of_day_has_two_digits_each() {
        assert_eq!(time_of_day(0.0), "00:00:00");
        assert_eq!(time_of_day(50_712_000.0), "14:05:12");
        assert_eq!(time_of_day(f64::NAN), "00:00:00");
    }
}

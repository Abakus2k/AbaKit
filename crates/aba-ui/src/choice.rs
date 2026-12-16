//! One of a few: the segmented control (a setting) and tabs (which panel shows). Markup:
//! docs/markup-contract.md section 1 ("Behaviour without a fixture of its own").
//!
//! Both are one Tab stop with a roving `tabindex`: the chosen button takes the focus, the arrow
//! keys move it and choose (wrapping), Home and End go to the ends. Both take the value as a
//! [`Bind`] (`value`): an `RwSignal` converts by itself, `bind()` edits one part of a bigger
//! value.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::form::Bind;
use crate::lang::text_or;
use crate::util::{focus_id, roving_target};

/// The index of the element `ev` was sent to among its parent's element children.
pub(crate) fn index_in_parent(ev: &leptos::ev::KeyboardEvent) -> Option<usize> {
    let target = ev.target()?.dyn_into::<web_sys::Element>().ok()?;
    let parent = target.parent_element()?;
    let children = parent.children();
    (0..children.length()).position(|i| {
        children
            .item(i)
            .is_some_and(|child| child.is_same_node(Some(&target)))
    })
}

/// Focuses the `index`th element child of the element `ev` was sent to's parent.
pub(crate) fn focus_sibling(ev: &leptos::ev::KeyboardEvent, index: usize) {
    let sibling = ev
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .and_then(|el| el.parent_element())
        .and_then(|parent| parent.children().item(index as u32))
        .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
    if let Some(el) = sibling {
        let _ = el.focus();
    }
}

/// The option an arrow key, Home or End moves to, skipping the ones that are off (0.7.0): an index
/// into the whole list, or `None` for another key or when no option is on. `enabled[i]` says
/// whether option `i` can be chosen; `current` is the option the focus is on.
pub(crate) fn enabled_target(key: &str, current: usize, enabled: &[bool]) -> Option<usize> {
    let on: Vec<usize> = (0..enabled.len()).filter(|i| enabled[*i]).collect();
    // The focus is on an enabled button; a stale index counts from the first one that is on.
    let at = on.iter().position(|i| *i >= current).unwrap_or(0);
    roving_target(key, at, on.len(), true).map(|next| on[next])
}

/// A segmented control: a few exclusive choices as joined buttons with `aria-pressed`, in a
/// fieldset whose legend names the setting. One Tab stop (the chosen button); the arrow keys
/// choose the next or the previous one, Home and End the first and the last.
///
/// From 0.7.0 `options` may be a signal (a list that follows the app's data; a plain `Vec`
/// still works) and `option_disabled` switches single options off: a disabled option is not
/// chosen, not the Tab stop, and the arrow keys, Home and End skip it.
///
/// ```ignore
/// <Segmented label="Range" options=ranges value=range option_disabled=Callback::new(move |r| !has_data(r)) />
/// ```
#[component]
pub fn Segmented<T>(
    /// What is chosen ("Theme", "Language"); the fieldset's legend.
    #[prop(into)]
    label: Signal<String>,
    /// Each choice's value and text, in order; a `Vec` or a signal of one.
    #[prop(into)]
    options: Signal<Vec<(T, Signal<String>)>>,
    /// The chosen value (an `RwSignal` or a [`Bind`]).
    #[prop(into)]
    value: Bind<T>,
    /// Runs after a tap or a key changed `value` (not when the app sets it), for a side effect
    /// such as saving the choice.
    #[prop(optional)]
    on_change: Option<Callback<T>>,
    /// The legend is for screen readers only (the choices explain themselves).
    #[prop(optional)]
    hide_label: bool,
    /// An extra class on each choice's button (a colour per level of a rating), asked when the
    /// buttons are built (again when `options` changes); an empty text adds none.
    #[prop(optional)]
    option_class: Option<Callback<T, String>>,
    /// Whether one option is switched off (0.7.0), read reactively: it may read signals.
    #[prop(optional)]
    option_disabled: Option<Callback<T, bool>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// More classes on the fieldset, for the app's layout.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let is_off = move |choice: T| {
        disabled.get() || option_disabled.is_some_and(|callback| callback.run(choice))
    };
    // The Tab stop: the chosen option, else the first one that is on, else (everything is off) as
    // before 0.7.0 the chosen one or the first.
    let stop_index = move || {
        let options = options.get();
        let chosen = options.iter().position(|(v, _)| *v == value.value.get());
        chosen
            .filter(|i| !is_off(options[*i].0))
            .or_else(|| options.iter().position(|(v, _)| !is_off(*v)))
            .or(chosen)
            .unwrap_or(0)
    };
    let choose = move |choice: T| {
        if value.value.get_untracked() != choice {
            value.set.run(choice);
            if let Some(callback) = on_change {
                callback.run(choice);
            }
        }
    };
    let buttons = move || {
        options
            .get()
            .into_iter()
            .enumerate()
            .map(|(index, (choice, text))| {
                let tab_stop = move || {
                    if stop_index() == index { "0" } else { "-1" }
                };
                let pressed = move || (value.value.get() == choice).to_string();
                let off = move || is_off(choice);
                // Two branches: a `class` attribute without a value would still be written.
                match option_class
                    .map(|c| untrack(|| c.run(choice)))
                    .filter(|c| !c.trim().is_empty())
                {
                    Some(extra) => view! {
                        <button
                            type="button"
                            class=extra
                            tabindex=tab_stop
                            disabled=off
                            aria-pressed=pressed
                            on:click=move |_| choose(choice)
                        >
                            {move || text.get()}
                        </button>
                    }
                    .into_any(),
                    None => view! {
                        <button
                            type="button"
                            tabindex=tab_stop
                            disabled=off
                            aria-pressed=pressed
                            on:click=move |_| choose(choice)
                        >
                            {move || text.get()}
                        </button>
                    }
                    .into_any(),
                }
            })
            .collect_view()
    };
    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let Some(current) = index_in_parent(&ev) else {
            return;
        };
        let options = options.get_untracked();
        let enabled: Vec<bool> = options
            .iter()
            .map(|(v, _)| !untrack(|| is_off(*v)))
            .collect();
        if let Some(next) = enabled_target(&ev.key(), current, &enabled) {
            ev.prevent_default();
            choose(options[next].0);
            focus_sibling(&ev, next);
        }
    };
    // Two branches: a `class` attribute without a value would still be written (`class=""`).
    let legend = if hide_label {
        view! { <legend class="sr-only">{move || label.get()}</legend> }.into_any()
    } else {
        view! { <legend>{move || label.get()}</legend> }.into_any()
    };
    let fieldset_class = move || match class.get().filter(|c| !c.trim().is_empty()) {
        Some(more) => format!("segmented {more}"),
        None => "segmented".to_string(),
    };
    view! {
        <fieldset class=fieldset_class>
            {legend}
            <div class="segmented-options" on:keydown=on_key>
                {buttons}
            </div>
        </fieldset>
    }
}

/// Tabs: the ARIA tabs pattern. A tablist of buttons (`role="tab"`, `aria-selected`,
/// `aria-controls`) and the panel below them (`role="tabpanel"`, named by the chosen tab), which
/// holds the children: the app shows the content of `value` there. One Tab stop in the list;
/// the left and right arrows choose the next or the previous tab (wrapping), Home and End the
/// first and the last; Tab goes on into the panel.
///
/// `marked` puts a dot after a tab's text (the tab has content, or news) and says so in words
/// for a screen reader (`marked_label`, the built-in "(marked)").
#[component]
pub fn Tabs<T>(
    /// The tablist's accessible name.
    #[prop(into)]
    label: Signal<String>,
    options: Vec<(T, Signal<String>)>,
    /// The chosen tab (an `RwSignal` or a [`Bind`]).
    #[prop(into)]
    value: Bind<T>,
    /// Whether a tab shows the dot; read inside a reactive closure, so it may read signals.
    #[prop(optional)]
    marked: Option<Callback<T, bool>>,
    /// What a screen reader says for the dot; the built-in `existing.tab_marked` by default.
    #[prop(optional, into)]
    marked_label: MaybeProp<String>,
    /// Runs after a tap or a key chose another tab (not when the app sets `value`).
    #[prop(optional)]
    on_change: Option<Callback<T>>,
    /// The panel's content (it reads `value` to show the chosen tab's part).
    children: Children,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let panel_id = crate::util::uid("tabpanel");
    let ids: Vec<String> = options.iter().map(|_| crate::util::uid("tab")).collect();
    let values: Vec<T> = options.iter().map(|(v, _)| *v).collect();
    let marked_text = text_or(marked_label, |t| t.existing.tab_marked);
    // The tab that is the Tab stop and names the panel: the chosen one, else the first.
    let stop = {
        let values = values.clone();
        move || {
            values
                .iter()
                .position(|v| *v == value.value.get())
                .unwrap_or(0)
        }
    };
    let choose = move |choice: T| {
        if value.value.get_untracked() != choice {
            value.set.run(choice);
            if let Some(callback) = on_change {
                callback.run(choice);
            }
        }
    };
    let tabs = options
        .into_iter()
        .enumerate()
        .map(|(index, (choice, text))| {
            let dot = marked.map(|m| {
                view! {
                    <span class="tab-dot" class:on=move || m.run(choice) aria-hidden="true"></span>
                    {move || {
                        m.run(choice)
                            .then(|| {
                                view! {
                                    <span class="sr-only">{move || format!(" {}", marked_text.get())}</span>
                                }
                            })
                    }}
                }
            });
            let stop = stop.clone();
            view! {
                <button
                    type="button"
                    role="tab"
                    class="tab"
                    id=ids[index].clone()
                    aria-selected=move || (value.value.get() == choice).to_string()
                    aria-controls=panel_id.clone()
                    tabindex=move || if stop() == index { "0" } else { "-1" }
                    on:click=move |_| choose(choice)
                >
                    {move || text.get()}
                    {dot}
                </button>
            }
        })
        .collect_view();
    let on_key = {
        let ids = ids.clone();
        move |ev: leptos::ev::KeyboardEvent| {
            let Some(current) = index_in_parent(&ev) else {
                return;
            };
            if let Some(next) = roving_target(&ev.key(), current, values.len(), false) {
                ev.prevent_default();
                choose(values[next]);
                focus_id(&ids[next]);
            }
        }
    };
    let labelled_by = move || ids[stop()].clone();
    view! {
        <div class="tabs" role="tablist" aria-label=move || label.get() on:keydown=on_key>
            {tabs}
        </div>
        <div class="tab-panel" role="tabpanel" id=panel_id.clone() aria-labelledby=labelled_by tabindex="0">
            {children()}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::enabled_target;

    #[test]
    fn the_arrow_keys_skip_the_options_that_are_off() {
        let on = [true, false, true, false, true];
        assert_eq!(enabled_target("ArrowRight", 0, &on), Some(2));
        assert_eq!(enabled_target("ArrowRight", 2, &on), Some(4));
        assert_eq!(enabled_target("ArrowRight", 4, &on), Some(0), "wraps");
        assert_eq!(enabled_target("ArrowLeft", 0, &on), Some(4), "wraps");
        assert_eq!(enabled_target("ArrowLeft", 4, &on), Some(2));
        assert_eq!(enabled_target("ArrowDown", 2, &on), Some(4));
        assert_eq!(enabled_target("ArrowUp", 2, &on), Some(0));
    }

    #[test]
    fn home_and_end_go_to_the_first_and_the_last_option_that_is_on() {
        let on = [false, true, true, true, false];
        assert_eq!(enabled_target("Home", 3, &on), Some(1));
        assert_eq!(enabled_target("End", 1, &on), Some(3));
    }

    #[test]
    fn nothing_moves_for_another_key_or_when_every_option_is_off() {
        assert_eq!(enabled_target("Enter", 0, &[true, true]), None);
        assert_eq!(enabled_target("ArrowRight", 0, &[false, false]), None);
        assert_eq!(enabled_target("ArrowRight", 0, &[]), None);
        // One option on: the key lands on it again (it is chosen already).
        assert_eq!(
            enabled_target("ArrowRight", 1, &[false, true, false]),
            Some(1)
        );
    }

    #[test]
    fn a_stale_index_never_lands_on_an_option_that_is_off() {
        // The focus was on option 1, which went off meanwhile, or the index is past the end.
        for current in [1, 9] {
            for key in ["ArrowRight", "ArrowLeft", "Home", "End"] {
                let target = enabled_target(key, current, &[true, false, true]);
                assert!(
                    matches!(target, Some(0 | 2)),
                    "{key} from {current}: {target:?}"
                );
            }
        }
    }
}

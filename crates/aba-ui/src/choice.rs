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

/// A segmented control: a few exclusive choices as joined buttons with `aria-pressed`, in a
/// fieldset whose legend names the setting. One Tab stop (the chosen button); the arrow keys
/// choose the next or the previous one, Home and End the first and the last.
#[component]
pub fn Segmented<T>(
    /// What is chosen ("Theme", "Language"); the fieldset's legend.
    #[prop(into)]
    label: Signal<String>,
    /// Each choice's value and text, in order.
    options: Vec<(T, Signal<String>)>,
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
    /// An extra class on each choice's button (a colour per level of a rating), asked once when
    /// the control is built; an empty text adds none.
    #[prop(optional)]
    option_class: Option<Callback<T, String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// More classes on the fieldset, for the app's layout.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let values: Vec<T> = options.iter().map(|(v, _)| *v).collect();
    let chosen_index = {
        let values = values.clone();
        move || values.iter().position(|v| *v == value.value.get())
    };
    let choose = move |choice: T| {
        if value.value.get_untracked() != choice {
            value.set.run(choice);
            if let Some(callback) = on_change {
                callback.run(choice);
            }
        }
    };
    let buttons = options
        .into_iter()
        .enumerate()
        .map(|(index, (choice, text))| {
            let chosen_index = chosen_index.clone();
            let tab_stop = move || {
                if chosen_index().unwrap_or(0) == index {
                    "0"
                } else {
                    "-1"
                }
            };
            let pressed = move || (value.value.get() == choice).to_string();
            // Two branches: a `class` attribute without a value would still be written.
            match option_class
                .map(|c| c.run(choice))
                .filter(|c| !c.trim().is_empty())
            {
                Some(extra) => view! {
                    <button
                        type="button"
                        class=extra
                        tabindex=tab_stop
                        disabled=move || disabled.get()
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
                        disabled=move || disabled.get()
                        aria-pressed=pressed
                        on:click=move |_| choose(choice)
                    >
                        {move || text.get()}
                    </button>
                }
                .into_any(),
            }
        })
        .collect_view();
    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let Some(current) = index_in_parent(&ev) else {
            return;
        };
        if let Some(next) = roving_target(&ev.key(), current, values.len(), true) {
            ev.prevent_default();
            choose(values[next]);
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

//! One of a few: the segmented control (a setting) and tabs (which panel shows).

use leptos::prelude::*;

/// A segmented control: a few exclusive choices as joined buttons with `aria-pressed`, in a
/// fieldset whose legend names the setting.
#[component]
pub fn Segmented<T>(
    /// What is chosen ("Theme", "Language"); the fieldset's legend.
    #[prop(into)]
    label: Signal<String>,
    /// Each choice's value and text, in order.
    options: Vec<(T, Signal<String>)>,
    value: RwSignal<T>,
    /// Runs after a tap changed `value` (not when the app sets it), for a side effect such as
    /// saving the choice.
    #[prop(optional)]
    on_change: Option<Callback<T>>,
    /// The legend is for screen readers only (the choices explain themselves).
    #[prop(optional)]
    hide_label: bool,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let buttons = options
        .into_iter()
        .map(|(choice, text)| {
            view! {
                <button
                    type="button"
                    aria-pressed=move || (value.get() == choice).to_string()
                    on:click=move |_| {
                        if value.get_untracked() != choice {
                            value.set(choice);
                            if let Some(callback) = on_change {
                                callback.run(choice);
                            }
                        }
                    }
                >
                    {move || text.get()}
                </button>
            }
        })
        .collect_view();
    // Two branches: a `class` attribute without a value would still be written (`class=""`).
    let legend = if hide_label {
        view! { <legend class="sr-only">{move || label.get()}</legend> }.into_any()
    } else {
        view! { <legend>{move || label.get()}</legend> }.into_any()
    };
    view! {
        <fieldset class="segmented">
            {legend}
            <div class="segmented-options">{buttons}</div>
        </fieldset>
    }
}

/// Tabs: a tablist of buttons with `aria-selected`; the app shows the panel of `value` below.
/// `marked` puts a dot after a tab's text (the tab has content, or news).
#[component]
pub fn Tabs<T>(
    /// The tablist's accessible name.
    #[prop(into)]
    label: Signal<String>,
    options: Vec<(T, Signal<String>)>,
    value: RwSignal<T>,
    /// Whether a tab shows the dot; read inside a reactive closure, so it may read signals.
    #[prop(optional)]
    marked: Option<Callback<T, bool>>,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let tabs = options
        .into_iter()
        .map(|(choice, text)| {
            let dot = marked.map(|m| {
                view! { <span class="tab-dot" class:on=move || m.run(choice) aria-hidden="true"></span> }
            });
            view! {
                <button
                    type="button"
                    role="tab"
                    class="tab"
                    aria-selected=move || (value.get() == choice).to_string()
                    on:click=move |_| value.set(choice)
                >
                    {move || text.get()}
                    {dot}
                </button>
            }
        })
        .collect_view();
    view! {
        <div class="tabs" role="tablist" aria-label=move || label.get()>
            {tabs}
        </div>
    }
}

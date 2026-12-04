//! The search field.

use leptos::prelude::*;

use crate::form::Bind;
use crate::icon::{Icon, icon as draw};
use crate::lang::text_or;

/// A search input (`type="search"`, the search key on a phone keyboard, no suggestions, no
/// autocorrect) with a clear button, an x of 44 px that shows while there is text: it empties
/// the field and keeps the focus there. Escape empties it too; in an empty field Escape is left
/// to whatever is around it (a sheet closes). Enter runs `on_enter` and never submits a form
/// the field sits in. The page empties `value` when a result is picked.
#[component]
pub fn SearchField(
    /// The search text (an `RwSignal` or a [`Bind`]).
    #[prop(into)]
    value: Bind<String>,
    /// The field's accessible name.
    #[prop(into)]
    label: Signal<String>,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    /// The clear button's name; the built-in `existing.clear_search` by default.
    #[prop(optional, into)]
    clear_label: MaybeProp<String>,
    /// A sign in front of the text (usually [`Icon::Search`]); none by default.
    #[prop(optional)]
    icon: Option<Icon>,
    /// Runs with the text when Enter (the phone's search key) is pressed. With or without it,
    /// Enter never submits a form around the field.
    #[prop(optional)]
    on_enter: Option<Callback<String>>,
    /// The field's name in a form post.
    #[prop(optional, into)]
    name: MaybeProp<String>,
) -> impl IntoView {
    let clear_label = text_or(clear_label, |t| t.existing.clear_search);
    let node = NodeRef::<leptos::html::Input>::new();
    // The view has no typed attribute for autocorrect (Safari's), so it is set once mounted.
    Effect::new(move |_| {
        if let Some(el) = node.get() {
            let _ = el.set_attribute("autocorrect", "off");
        }
    });
    let clear = move || {
        value.set.run(String::new());
        if let Some(el) = node.get_untracked() {
            el.set_value("");
            let _ = el.focus();
        }
    };
    let empty = move || value.value.with(String::is_empty);
    view! {
        <div class="search-field">
            {icon.map(draw)}
            <input
                node_ref=node
                class="input search"
                type="search"
                name=move || name.get()
                inputmode="search"
                enterkeyhint="search"
                autocomplete="off"
                autocapitalize="none"
                spellcheck="false"
                aria-label=move || label.get()
                placeholder=move || placeholder.get()
                prop:value=move || value.value.get()
                on:input=move |ev| value.set.run(event_target_value(&ev))
                on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                    if ev.key() == "Escape" && !value.value.with_untracked(String::is_empty) {
                        ev.prevent_default();
                        ev.stop_propagation();
                        clear();
                    } else if ev.key() == "Enter" && !ev.is_composing() {
                        // Enter searches; it never submits a form around the field.
                        ev.prevent_default();
                        if let Some(callback) = on_enter {
                            callback.run(event_target_value(&ev));
                        }
                    }
                }
            />
            {move || {
                (!empty())
                    .then(|| {
                        view! {
                            <button
                                class="icon-btn search-clear"
                                type="button"
                                aria-label=move || clear_label.get()
                                title=move || clear_label.get()
                                // The focus stays in the field (no pointerdown moves it away).
                                on:pointerdown=move |ev| ev.prevent_default()
                                on:click=move |_| clear()
                            >
                                {draw(Icon::Clear)}
                            </button>
                        }
                    })
            }}
        </div>
    }
}

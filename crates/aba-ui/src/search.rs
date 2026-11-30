//! The search field.

use leptos::prelude::*;

use crate::icon::{Icon, icon};

/// A search input (`type="search"`, the search key on a phone keyboard, no suggestions, no
/// autocorrect) with a clear button, an x of 44 px that shows while there is text: it empties
/// the field and keeps the focus there. Escape empties it too; in an empty field Escape is left
/// to whatever is around it (a sheet closes). The page empties `value` when a result is picked.
#[component]
pub fn SearchField(
    value: RwSignal<String>,
    /// The field's accessible name.
    #[prop(into)]
    label: Signal<String>,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    #[prop(into, default = "Clear search".into())] clear_label: Signal<String>,
    /// A sign in front of the text (usually [`Icon::Search`]); none by default.
    #[prop(optional)]
    icon: Option<Icon>,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Input>::new();
    // The view has no typed attribute for autocorrect (Safari's), so it is set once mounted.
    Effect::new(move |_| {
        if let Some(el) = node.get() {
            let _ = el.set_attribute("autocorrect", "off");
        }
    });
    let clear = move || {
        value.set(String::new());
        if let Some(el) = node.get_untracked() {
            el.set_value("");
            let _ = el.focus();
        }
    };
    let sign = icon.map(self::icon_of);
    view! {
        <div class="search-field">
            {sign}
            <input
                node_ref=node
                class="input search"
                type="search"
                inputmode="search"
                enterkeyhint="search"
                autocomplete="off"
                autocapitalize="none"
                spellcheck="false"
                aria-label=move || label.get()
                placeholder=move || placeholder.get()
                prop:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))
                on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                    if ev.key() == "Escape" && !value.with_untracked(String::is_empty) {
                        ev.prevent_default();
                        ev.stop_propagation();
                        clear();
                    }
                }
            />
            {move || {
                (!value.with(String::is_empty))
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
                                {self::icon_of(Icon::Clear)}
                            </button>
                        }
                    })
            }}
        </div>
    }
}

/// [`icon`] under another name: the component's `icon` prop shadows it inside the component.
fn icon_of(which: Icon) -> impl IntoView {
    icon(which)
}

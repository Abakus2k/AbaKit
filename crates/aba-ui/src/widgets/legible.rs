//! The high legibility mode (0.10.0): thicker lines, no small type and strong edges on the live
//! widgets, for reading in bright sun.
//!
//! The look is the class `legible` (assets/theme/59-tools.css) on `<html>` or on any element around
//! the widgets: a page that always wants it writes the class itself. [`provide_legibility`] keeps a
//! person's choice in the browser and puts the class on `<html>`; [`LegibilitySwitch`] changes it.

use leptos::prelude::*;

use crate::form::{Bind, Checkbox};
use crate::lang::text;
use crate::util::root_element;

/// Where the browser remembers the choice.
const KEY: &str = "aba_legible";

fn stored() -> bool {
    root_element().is_some()
        && web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(KEY).ok().flatten())
            .is_some_and(|word| word == "1")
}

fn store(on: bool) {
    let Some(root) = root_element() else {
        return;
    };
    let _ = root.class_list().toggle_with_force("legible", on);
    // A browser that refuses the storage keeps the choice until the page is left.
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = if on {
            storage.set_item(KEY, "1")
        } else {
            storage.remove_item(KEY)
        };
    }
}

#[derive(Clone, Copy)]
struct Legibility(RwSignal<bool>);

/// Puts the mode a person chose on the page, now and whenever it changes. Call it once where the
/// app starts; the signal it gives is the choice.
pub fn provide_legibility() -> RwSignal<bool> {
    let on = RwSignal::new(stored());
    Effect::new(move |_| store(on.get()));
    provide_context(Legibility(on));
    on
}

/// The switch of the high legibility mode, for a page or its settings.
#[component]
pub fn LegibilitySwitch(
    /// The app's own value, for example one around a part of the page; the page's choice
    /// ([`provide_legibility`]) without it.
    #[prop(optional, into)]
    bind: Option<Bind<bool>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let bind = bind.unwrap_or_else(|| {
        use_context::<Legibility>()
            .map_or_else(provide_legibility, |mode| mode.0)
            .into()
    });
    let help = text(|t| t.tools.legible_help);
    view! {
        <Checkbox
            label=text(|t| t.tools.legible)
            bind=bind
            switch=true
            help=help
            class=class
        />
    }
}

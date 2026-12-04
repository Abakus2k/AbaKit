//! Owner: W2. The empty state: an icon, a title, a line of text and an action.
//!
//! Markup: docs/markup-contract.md, section 2 (EmptyState): `div.empty > ICON + p.empty-title +
//! p.empty-text + the action (children)`. It is not a live region: it is what the page shows
//! when a list has nothing in it.

use leptos::prelude::*;

use super::common::class_attr;
use crate::icon::{Icon, icon as draw};

/// What a list shows when it is empty: say so, and offer the way to fill it.
///
/// ```ignore
/// <EmptyState icon=Icon::Book title="No recipes yet" text="Add the first one with the plus.">
///     <LinkButton href="/new" label="Add a recipe" kind=ButtonKind::Primary icon=Icon::Plus />
/// </EmptyState>
/// ```
#[component]
pub fn EmptyState(
    #[prop(into)] title: Signal<String>,
    /// One line that says why it is empty or what to do.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    #[prop(optional)] icon: Option<Icon>,
    /// The action: a button or a link.
    #[prop(optional)]
    children: Option<Children>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div class=class_attr("empty", class)>
            {icon.map(draw)}
            <p class="empty-title">{move || title.get()}</p>
            {move || text.get().map(|line| view! { <p class="empty-text">{line}</p> })}
            {children.map(|children| children())}
        </div>
    }
}

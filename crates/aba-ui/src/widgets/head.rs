//! The head of a screen: the way back, the title, a line below it and the screen's actions, each in
//! one place that does not depend on how long the title is.
//!
//! Markup: docs/markup-contract.md, section 5n, and the fixtures `widgets/page-head*`, which the
//! maud twin (`aba_kit::ui::PageHead`) matches; rules in `31-page-head.css`.
//!
//! The class `.page-head` with a `h1` and a `.sub` written by hand stays as it was; this widget adds
//! `.with-line` to it.

use aba_core::fill;
use leptos::prelude::*;

use super::common::class_attr;
use crate::icon::{Icon, icon};
use crate::lang::text_or;

/// The way back of a [`PageHead`]: the name of the screen it leads to and its address. A pair of
/// the two converts: `back=("Recipes", "/recipes")`.
#[derive(Debug, Clone, Copy)]
pub struct PageBack {
    /// The name of the parent screen, alone ("Recipes"); a screen reader hears "Back to Recipes".
    pub label: Signal<String>,
    /// The parent's address.
    pub href: Signal<String>,
}

impl PageBack {
    pub fn new(label: impl Into<Signal<String>>, href: impl Into<Signal<String>>) -> Self {
        PageBack {
            label: label.into(),
            href: href.into(),
        }
    }
}

impl<L: Into<Signal<String>>, H: Into<Signal<String>>> From<(L, H)> for PageBack {
    fn from((label, href): (L, H)) -> Self {
        PageBack::new(label, href)
    }
}

/// The head of a screen, first in its page.
///
/// ```ignore
/// <PageHead title="Pancakes" back=("Recipes", "/recipes") sub="Four people, 20 minutes"
///     actions=move || view! { <Button label="Add to week" on_click=add /> } />
/// // One to three icon buttons, right of the title at every width:
/// <PageHead title=name back=("Recipes", "/recipes") actions=icons actions_beside=true />
/// // A live dashboard whose strip or marked tab names the view:
/// <PageHead title="Live" hide_title=true />
/// ```
///
/// - The way back is an ordinary link to the parent's address, never the browser's "back": the
///   person may have come from outside.
/// - The actions stand on a line of their own below the title on a narrow screen and right of it from
///   480 px, whatever the title's length. From there their column is two fifths of the head, so one
///   that comes later does not wrap the title anew.
/// - Room is kept from the start: a blank `title` (still loading) and a blank `sub` keep one line
///   each, and the actions' place is there while it is empty. A button that cannot act yet is
///   **disabled, not missing**; a `sub` that is still loading is `""`, not `None`.
/// - With `actions_beside` the column is as wide as its buttons: put them there from the first
///   paint (disabled while they cannot act), or their arrival can wrap a long title.
#[component]
pub fn PageHead(
    /// The screen's name, its one `h1`: the screen, not the app.
    #[prop(into)]
    title: Signal<String>,
    /// The way back to the parent screen, on a screen that is not in the navigation.
    #[prop(optional, into)]
    back: Option<PageBack>,
    /// A line below the title.
    #[prop(optional, into)]
    sub: MaybeProp<String>,
    /// The actions for the whole screen: one main button, further ones in a menu.
    #[prop(optional, into)]
    actions: Option<ViewFn>,
    /// The actions stay right of the title on a narrow screen as well: for one to three icon
    /// buttons.
    #[prop(optional)]
    actions_beside: bool,
    /// The title is only heard (`.sr-only`). For a live dashboard whose view is named by its strip
    /// or by the marked tab, and for nothing else.
    #[prop(optional)]
    hide_title: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let back_to = text_or(MaybeProp::default(), |t| t.widgets.back_to);
    let back = back.map(|PageBack { label, href }| {
        view! {
            <a
                class="page-head-back"
                href=move || href.get()
                aria-label=move || fill(&back_to.get(), &[("name", &label.get())])
            >
                {icon(Icon::Back)}
                <span>{move || label.get()}</span>
            </a>
        }
    });
    let has_sub = Memo::new(move |_| sub.with(Option::is_some));
    view! {
        <div class=class_attr(head_class(actions_beside, hide_title), class)>
            {back}
            <div class="page-head-line">
                <h1 class=hide_title.then_some("sr-only")>{move || title.get()}</h1>
                {actions
                    .map(|actions| {
                        view! { <div class="page-head-actions">{move || actions.run()}</div> }
                    })}
            </div>
            {move || {
                has_sub
                    .get()
                    .then(|| view! { <p class="sub">{move || sub.get().unwrap_or_default()}</p> })
            }}
        </div>
    }
}

/// The widget's own classes.
fn head_class(beside: bool, hide_title: bool) -> String {
    let mut class = "page-head with-line".to_string();
    if beside {
        class.push_str(" beside");
    }
    if hide_title {
        class.push_str(" no-title");
    }
    class
}

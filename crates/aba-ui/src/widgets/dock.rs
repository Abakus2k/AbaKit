//! A floating action button and a docked panel: things that stay on the screen while the page
//! scrolls (0.7.0).
//!
//! Markup: docs/markup-contract.md, section 2 (FloatingButton, Dock): `button.fab` (or `a.fab`)
//! with the icon and, when `extended`, the label in a `span`; `section.dock` with a name. The
//! side is a second class: nothing for the end corner, `start` for the other one. The classes
//! are in `assets/theme/60-flows.css`, with the placement.
//!
//! Where they stand is the theme's business, not the app's: above the tab bar on a phone
//! (`--nav-h` and `--safe-b`), at the window's bottom edge from 900 px, where the navigation is
//! a side bar and the start corner is the content's start, beside it. A discard bar in the page
//! lifts them above it. Their layer is 30: over the page and the tab bar, under the toasts (40),
//! and while a floating button is in the page the toasts stand above it. The page keeps room
//! for the button at its end and the document's scroll padding keeps a focused control from
//! ending under it (WCAG 2.4.11). A dock stands above a floating button of the same page, so the
//! two never cover each other on a phone.
//!
//! - [`FloatingButton`]: the one main action of a page that must stay at hand (add, compose).
//!   Icon only, it is named by `label` (`aria-label` and tooltip); `extended` shows the label
//!   beside the icon (a signal: it may shrink to the icon while the page scrolls). With `href` it
//!   is a link.
//! - [`Dock`]: a panel that stays in a corner: the given values of a calculation, a mini player.
//!   Its content is the app's (a [`Disclosure`](super::disclosure::Disclosure), a list); it
//!   scrolls inside when it is taller than the room. `label` names the region (a built-in text
//!   without it).
//!
//! Use few of them: one floating button and one dock per side. The maud twins are
//! `aba_kit::ui::FloatingButton` and `aba_kit::ui::Dock`.

use leptos::prelude::*;

use super::common::class_attr;
use crate::icon::{Icon, icon as draw};
use crate::lang::text_or;

/// The corner a floating button or a dock stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DockSide {
    /// The end of the line (right, in a left-to-right language): where the thumb is.
    #[default]
    End,
    /// The start of the line: beside the side navigation from 900 px.
    Start,
}

impl DockSide {
    /// The class that goes with `.fab` or `.dock`; empty for the end corner.
    pub const fn class(self) -> &'static str {
        match self {
            DockSide::End => "",
            DockSide::Start => "start",
        }
    }
}

/// The classes of a floating button: `fab`, then `extended` and `start` as they apply.
pub(crate) fn fab_classes(extended: bool, side: DockSide) -> String {
    ["fab", if extended { "extended" } else { "" }, side.class()]
        .into_iter()
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The classes of a dock: `dock`, then `start` when it is the start corner.
pub(crate) fn dock_classes(side: DockSide) -> String {
    ["dock", side.class()]
        .into_iter()
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A round button over the page's corner, the main action of the page.
///
/// ```ignore
/// <FloatingButton label="New recipe" icon=Icon::Plus on_click=add />
/// // With its label beside the icon, and as a link:
/// <FloatingButton label="New recipe" icon=Icon::Plus extended=true href="/recipes/new" />
/// ```
#[component]
pub fn FloatingButton(
    /// What it does. The accessible name and the tooltip of the icon-only button; the visible
    /// text when `extended`.
    #[prop(into)]
    label: Signal<String>,
    /// The drawing.
    icon: Icon,
    /// The label shows beside the icon (it follows a signal).
    #[prop(optional, into)]
    extended: Signal<bool>,
    /// The corner.
    #[prop(optional)]
    side: DockSide,
    /// A link to `href` instead of a button.
    #[prop(optional, into)]
    href: MaybeProp<String>,
    /// `type="submit"`: the button sends its form (`type="button"` otherwise). A link has no type.
    #[prop(optional)]
    submit: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] id: MaybeProp<String>,
    /// Extra classes, for layout only.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let own = fab_classes(extended.get(), side);
        match class.get() {
            Some(extra) if !extra.trim().is_empty() => format!("{own} {}", extra.trim()),
            _ => own,
        }
    };
    // The text names the button when it shows; without it the label is the name and the tooltip.
    let name = move || (!extended.get()).then(|| label.get());
    let words = move || {
        extended
            .get()
            .then(|| view! { <span>{move || label.get()}</span> })
    };
    let click = move |_| {
        if let Some(callback) = on_click {
            callback.run(());
        }
    };
    move || match href.get() {
        Some(href) => view! {
            <a
                id=move || id.get()
                class=classes
                href=href
                aria-label=name
                title=name
                aria-disabled=move || disabled.get().then_some("true")
                tabindex=move || disabled.get().then_some("-1")
                on:click=move |ev: leptos::ev::MouseEvent| {
                    // A disabled link does not navigate and does nothing.
                    if disabled.get_untracked() {
                        ev.prevent_default();
                    } else {
                        click(ev);
                    }
                }
            >
                {draw(icon)}
                {words}
            </a>
        }
        .into_any(),
        None => view! {
            <button
                id=move || id.get()
                class=classes
                type=if submit { "submit" } else { "button" }
                aria-label=name
                title=name
                disabled=move || disabled.get()
                on:click=click
            >
                {draw(icon)}
                {words}
            </button>
        }
        .into_any(),
    }
}

/// A panel that stays in a corner of the window while the page scrolls. It is a named region.
///
/// ```ignore
/// <Dock label="Given values">
///     <Disclosure title="Given values" open=true>{values}</Disclosure>
/// </Dock>
/// <Dock side=DockSide::Start>"Now playing: ..."</Dock>
/// ```
#[component]
pub fn Dock(
    /// The region's name for a screen reader (`aria-label`); "Pinned panel" without it.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// The corner.
    #[prop(optional)]
    side: DockSide,
    #[prop(optional, into)] id: MaybeProp<String>,
    /// Extra classes, for layout only.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let name = text_or(label, |t| t.widgets.dock_label);
    view! {
        <section
            id=move || id.get()
            class=class_attr(dock_classes(side), class)
            aria-label=move || name.get()
        >
            {children()}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_classes_follow_the_state_and_the_side() {
        assert_eq!(fab_classes(false, DockSide::End), "fab");
        assert_eq!(fab_classes(true, DockSide::End), "fab extended");
        assert_eq!(fab_classes(false, DockSide::Start), "fab start");
        assert_eq!(fab_classes(true, DockSide::Start), "fab extended start");
        assert_eq!(dock_classes(DockSide::End), "dock");
        assert_eq!(dock_classes(DockSide::Start), "dock start");
    }
}

//! Owner: W3. The app frame: everything an app's root needs, once. It provides the app's
//! language, its theme and its toasts, draws the shell (skip link, navigation, main) and the
//! toast area, and sets up the page-wide keyboard listeners ([`crate::flows::keys::install`]).
//! The shell keeps `document.title` and `<html lang>` in step and moves the focus to `main`
//! after a navigation (a screen reader starts reading the new page).
//!
//! ```ignore
//! let lang = RwSignal::new(Lang::English);
//! view! {
//!     <AppFrame app="Planner" nav=links path=location.pathname lang title=page_title
//!               palette=Palette::Ocean>
//!         <Routes fallback=|| view! { <MessagePage /> }>...</Routes>
//!     </AppFrame>
//! }
//! ```
//!
//! The person's theme is the `aba_theme` cookie (docs/themes.md): aba-kit's `aba-boot.js` puts
//! it on `<html>` before the first paint, and the frame provides the app's
//! [`ThemeState`](crate::theme::ThemeState) with [`provide_theme`](crate::theme::provide_theme):
//! the person's choice over the app's default look (`palette` and `scheme`).
//!
//! Markup: the shell's (docs/markup-contract.md, section 1, Leptos Shell) and the toast area's.

use aba_core::theme::{Look, Palette, Scheme};
use leptos::prelude::*;

use crate::icon::Icon;
use crate::lang::{Lang, provide_lang};
use crate::shell::{NavLink, Shell, nav_active};
use crate::theme::provide_theme;
use crate::toast::{ToastArea, ToastPlace, Toasts};
use crate::util::in_browser;

/// The frame of a Leptos app (module doc). `path` is the current path (with a router,
/// `use_location().pathname`); a change of it counts as a navigation.
#[component]
pub fn AppFrame(
    /// The app's name: the brand of the navigation and the end of the document's title.
    #[prop(into)]
    app: Signal<String>,
    /// The navigation's entries.
    #[prop(into)]
    nav: Signal<Vec<NavLink>>,
    /// The current path.
    #[prop(into)]
    path: Signal<String>,
    /// The app's language: a constant, or the signal a language switch changes; German without.
    #[prop(optional, into)]
    lang: Signal<Lang>,
    /// The current page's title; the document's title is `<title> · <app>`, the app's name
    /// alone for an empty one. Without the prop the frame leaves the document's title alone
    /// (the page's own `<title>`, or what a page sets itself).
    #[prop(optional, into)]
    title: MaybeProp<String>,
    /// The app's palette while the person has chosen none.
    #[prop(optional)]
    palette: Palette,
    /// The app's scheme while the person has chosen none (the system's by default).
    #[prop(optional)]
    scheme: Scheme,
    /// The app's toasts, when it made them itself (with other times); new ones otherwise.
    #[prop(optional)]
    toasts: Option<Toasts>,
    /// Where the toasts show.
    #[prop(optional)]
    toast_place: ToastPlace,
    /// The app's sign before its name in the side navigation.
    #[prop(optional)]
    brand_icon: Option<Icon>,
    /// The app's own rule for the current navigation entry.
    #[prop(optional)]
    current: Option<fn(&str, &str) -> bool>,
    /// More classes on the shell (a state the app's stylesheet reads).
    #[prop(optional, into)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    provide_lang(lang);
    let toasts = toasts.unwrap_or_default();
    provide_context(toasts);
    provide_theme(Look::new(scheme, palette));
    if in_browser() {
        crate::flows::keys::install();
    }
    // The shell writes `<title> · <app>`, the app's name alone for an empty title; without a
    // title (None) it leaves the document's title alone, so it is passed on as it is.
    let current = current.unwrap_or(nav_active);
    let shell = match brand_icon {
        Some(brand_icon) => view! {
            <Shell app nav path current brand_icon class title>
                {children()}
            </Shell>
        }
        .into_any(),
        None => view! {
            <Shell app nav path current class title>
                {children()}
            </Shell>
        }
        .into_any(),
    };
    view! {
        {shell}
        <ToastArea place=toast_place />
    }
}

//! The app frame: everything an app's root needs, once. It provides the app's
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
//! The toasts: the frame shows the [`Toasts`] the app passes (`toasts`), else the ones an app
//! provided above it (`provide_context(Toasts::new())` before its own services, which then
//! reach them with `use_toasts` although they are set up before the frame), else new ones.
//!
//! ```ignore
//! // A service made before the frame that shows toasts:
//! provide_context(Toasts::new());
//! provide_context(Sync::new(use_toasts()));
//! view! { <AppFrame app="Planner" nav=links path=location.pathname>...</AppFrame> }
//! ```
//!
//! A view with its own composer (a chat) sets `full_screen`: on a phone the tab bar goes, the
//! shell is one screen high (`100dvh`) and the document does not scroll; `main` is that high
//! and scrolls by itself, so the view fills it (`height: 100%`) and keeps its composer at the
//! bottom. The shell carries `.full-screen` then (rules in `20-shell.css`).
//!
//! `density: Density::Compact` (0.6.0) is the data apps' spacing: the frame puts
//! `data-density="compact"` on `<html>` (as it does `lang`), and the stylesheet makes the text
//! 14 px, the table rows and chips tighter and the side navigation narrower.
//!
//! `strip` (0.10.0) is a row that stays at the top of the window on every page: a
//! [`StatusStrip`](crate::StatusStrip) of live values. The frame writes its height to `--strip-h` on
//! `<html>`, which the stylesheet reads for the scroll padding, the toasts at the top and what sticks
//! to the top of a page.
//!
//! Markup: the shell's (docs/markup-contract.md, section 1, Leptos Shell) and the toast area's;
//! `flows/app-frame-full-screen` (0.5.0) is the frame in full-screen mode.

use aba_core::theme::{Look, Palette, Scheme};
use leptos::prelude::*;

use crate::icon::Icon;
use crate::lang::{Lang, provide_lang};
use crate::shell::{NavLink, Shell, current_label, nav_active};
use crate::theme::provide_theme;
use crate::toast::{ToastArea, ToastPlace, Toasts};
use crate::util::{in_browser, root_element};
use crate::widgets::data::Density;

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
    /// alone for an empty one. Without the prop the title is the label of the current navigation
    /// entry (0.6.0), and the document's own when no entry is current. An explicit title wins.
    #[prop(optional, into)]
    title: MaybeProp<String>,
    /// The app's palette while the person has chosen none.
    #[prop(optional)]
    palette: Palette,
    /// The app's scheme while the person has chosen none (the system's by default).
    #[prop(optional)]
    scheme: Scheme,
    /// The app's toasts, when it made them itself (with other times); without it the ones an
    /// app provided above the frame (`provide_context`), else new ones.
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
    /// A view with its own composer (a chat): no tab bar on a phone, the shell one screen high
    /// and no document scroll (module doc). The shell carries `.full-screen` while true.
    #[prop(optional, into)]
    full_screen: Signal<bool>,
    /// How much a page shows per screen: [`Density::Compact`] writes `data-density="compact"`
    /// on `<html>` (smaller text, tighter rows and chips, a narrower side navigation; 44 px
    /// targets stay on a touch screen). A constant or a signal; comfortable by default.
    #[prop(optional, into)]
    density: Signal<Density>,
    /// What stays at the top of the window on every page (0.10.0): a
    /// [`StatusStrip`](crate::StatusStrip) of the values that must always be in view. It sits in
    /// the shell, over `main`, so a navigation does not build it again.
    #[prop(optional, into)]
    strip: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    provide_lang(lang);
    // The density is an attribute of the document, as `lang` is.
    Effect::new(move |_| {
        if let Some(root) = root_element() {
            match density.get().attribute() {
                Some(value) => {
                    let _ = root.set_attribute("data-density", value);
                }
                None => {
                    let _ = root.remove_attribute("data-density");
                }
            }
        }
    });
    let toasts = frame_toasts(toasts, use_context::<Toasts>());
    provide_context(toasts);
    let class = Signal::derive(move || {
        class.with(|more| shell_classes(more.as_deref(), full_screen.get()))
    });
    provide_theme(Look::new(scheme, palette));
    if in_browser() {
        crate::flows::keys::install();
    }
    // The shell writes `<title> · <app>`, the app's name alone for an empty title; without a
    // title (None) it leaves the document's title alone, so it is passed on as it is. Without
    // the app's title the current entry's label is the page's (0.6.0); with no current entry
    // there is none either.
    let current = current.unwrap_or(nav_active);
    let title: MaybeProp<String> = Signal::derive(move || {
        title
            .get()
            .or_else(|| nav.with(|links| current_label(links, current, &path.get())))
    })
    .into();
    let shell = match brand_icon {
        Some(brand_icon) => view! {
            <Shell app nav path current brand_icon class title strip>
                {children()}
            </Shell>
        }
        .into_any(),
        None => view! {
            <Shell app nav path current class title strip>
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

/// The toasts the frame shows: the app's own (the prop), else the ones provided above the frame,
/// else new ones. Provided toasts that are disposed do not count: a page that draws its own
/// frame is drawn again on a client-side navigation to another such page, in the same owner, whose
/// context still holds the toasts of the frame before (disposed with it); taking those would give
/// the new frame's area a dead signal to read.
fn frame_toasts(own: Option<Toasts>, provided: Option<Toasts>) -> Toasts {
    own.or(provided.filter(|toasts| toasts.is_alive()))
        .unwrap_or_default()
}

/// The app's classes for the shell, with `full-screen` while the view fills the screen; `None`
/// when there are none (the shell then writes its own class alone).
fn shell_classes(more: Option<&str>, full_screen: bool) -> Option<String> {
    let more = more.map(str::trim).filter(|m| !m.is_empty());
    match (more, full_screen) {
        (Some(more), true) => Some(format!("{more} full-screen")),
        (Some(more), false) => Some(more.to_string()),
        (None, true) => Some("full-screen".to_string()),
        (None, false) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use leptos::reactive::owner::Owner;

    #[test]
    fn disposed_provided_toasts_are_not_taken_by_the_next_frame() {
        let root = Owner::new();
        root.with(|| {
            let old_frame = Owner::new();
            let dead = old_frame.with(Toasts::new);
            let live = Toasts::new();
            let own = Toasts::new();
            assert!(dead.is_alive());
            old_frame.cleanup();
            assert!(!dead.is_alive(), "the frame's toasts die with its owner");
            // The next frame finds the dead ones in the context: it makes new ones.
            let next = frame_toasts(None, Some(dead));
            assert!(next.is_alive());
            assert!(!next.same(dead));
            // Provided toasts that live are kept, the app's own come first.
            assert!(frame_toasts(None, Some(live)).same(live));
            assert!(frame_toasts(Some(own), Some(live)).same(own));
            assert!(frame_toasts(Some(own), Some(dead)).same(own));
        });
    }

    #[test]
    fn full_screen_is_a_class_of_the_shell() {
        assert_eq!(shell_classes(None, false), None);
        assert_eq!(shell_classes(None, true).as_deref(), Some("full-screen"));
        assert_eq!(
            shell_classes(Some(" in-chat "), true).as_deref(),
            Some("in-chat full-screen")
        );
        assert_eq!(
            shell_classes(Some("in-chat"), false).as_deref(),
            Some("in-chat")
        );
        assert_eq!(shell_classes(Some(" "), false), None);
    }
}

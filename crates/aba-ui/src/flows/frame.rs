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
//! `one_screen` (0.13.0) is a page exactly one screen high that keeps the bar: a live dashboard that
//! never scrolls. On a phone held upright (below 900 px wide, at least 480 px high) strip, `main` and
//! bar share what is in view by their real heights, and only `main` scrolls, when its content is
//! higher; in every other window the prop changes nothing. The last child of `main` fills the room and
//! grows with its content, so a [`Page`](crate::Page) that is the only child is as high as the room and
//! what is in it may say `height: 100%`. An app with a wrapper of its own round its pages passes the
//! height on (`display: flex; flex-direction: column` on the wrapper, `flex: 1 0 auto` on the page). The
//! shell carries `.one-screen` (rules in `21-one-screen.css`); with `full_screen` on as well, only that
//! counts.
//!
//! `offline_note` (0.13.0) keeps a line of 44 px at the top of every page, in place of `main`'s top
//! padding, and says there that the device is offline
//! ([`OfflineNote`](crate::OfflineNote) with `one_line`). Nothing moves when it comes and goes. In a
//! `full_screen` view the frame does not draw it: a chat or a player places an `OfflineNote` where it has
//! room.
//!
//! The start (0.13.0) has two halves. Until the bundle runs, the app's `index.html` shows this in its
//! body; it appears after 300 ms, so a fast start does not flash, and the frame removes it when it is
//! mounted. A loader that fails writes its message into it.
//!
//! ```html
//! <div id="aba-start" class="frame-start" role="status">
//!   <span class="spinner" aria-hidden="true"></span><span>Loading …</span>
//! </div>
//! ```
//!
//! Then, until the app has what it needs, `ready=signal`: `main` holds the kit's spinner in place of
//! the pages, and the navigation is already there. The first `true` is final; a page's own loading is
//! [`LoadView`](crate::LoadView).
//!
//! The usage log (0.13.0, docs/ui-log.md) starts here, before the pages are built: `ui_routes`, `ui_log` and
//! `ui_log_asks`. On a device that is not switched on it does nothing.
//!
//! Markup: the shell's (docs/markup-contract.md, section 1, Leptos Shell) and the toast area's;
//! `flows/app-frame-full-screen` (0.5.0) is the frame in full-screen mode; section 5n has
//! `flows/offline-line-frame` and `flows/app-frame-one-screen` (0.13.0).

use std::sync::{Arc, Mutex};

use aba_core::theme::{Look, Palette, Scheme};
use aba_core::uilog::UiRoutes;
use leptos::prelude::*;

use crate::feedback::Spinner;
use crate::flows::offline::{Retries, offline_line, watch_connection};
use crate::icon::Icon;
use crate::lang::{Lang, provide_lang};
use crate::shell::{NavLink, Shell, current_label, nav_active};
use crate::theme::provide_theme;
use crate::toast::{ToastArea, ToastPlace, Toasts};
use crate::uilog::UiLog;
use crate::util::{element_by_id, in_browser, root_element};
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
    /// A page exactly one screen high that keeps the bar on a phone (0.13.0, module doc): `true`,
    /// or a signal that is true on the dashboard's path only.
    #[prop(optional, into)]
    one_screen: Signal<bool>,
    /// Says at the top of every page that the device is offline, on a line that keeps its place
    /// (0.13.0, module doc). Without it the markup is what it was.
    #[prop(optional)]
    offline_note: bool,
    /// With `offline_note`: the app's own state beside the device's (its server does not answer).
    #[prop(optional, into)]
    offline: Signal<bool>,
    /// With `offline_note`: the line; "You are offline." by default. An app that keeps changes
    /// says so here.
    #[prop(optional, into)]
    offline_text: MaybeProp<String>,
    /// With `offline_note`: loads again. It runs once each time the device comes back online, also
    /// in a `full_screen` view, and when the line's "Try now" is pressed; without it the line has no
    /// button.
    #[prop(optional)]
    on_reconnect: Option<Callback<()>>,
    /// False while the app still fetches what every page needs (0.13.0): `main` holds the kit's
    /// spinner until this is true for the first time, then the children for good.
    #[prop(optional, into)]
    ready: Option<Signal<bool>>,
    /// The app's route patterns (0.13.0), so that a line of the usage log names a page `/recipes/:`:
    /// `UiRoutes::new(&["/", "/recipes/:id"])`. Without them a page is the number of its entry in
    /// `nav`. An id is never written.
    #[prop(optional)]
    ui_routes: Option<UiRoutes>,
    /// How much the usage log may record in this app (0.13.0, docs/ui-log.md); everything it knows by
    /// default. It records nothing on a device that is not switched on.
    #[prop(optional)]
    ui_log: UiLog,
    /// The app may ask its own server, once per start, whether this device records by itself (0.13.0).
    /// Right only where every visitor is somebody the server knows: behind a sign-on, or on the
    /// person's own computer. On an address that strangers can open it stays `false`: there a page
    /// without the device's mark sends nothing and stores nothing.
    #[prop(optional)]
    ui_log_asks: bool,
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
        class.with(|more| shell_classes(more.as_deref(), full_screen.get(), one_screen.get()))
    });
    provide_theme(Look::new(scheme, palette));
    if in_browser() {
        crate::flows::keys::install();
        // Before the children: a widget that is built earlier tells the log nothing.
        crate::uilog::start_when(ui_routes, ui_log, ui_log_asks, path, nav, ready);
        // The frame is in the page now: the static start of index.html goes.
        Effect::new(|_| {
            if let Some(start) = element_by_id("aba-start") {
                start.remove();
            }
        });
        // The router scrolls the window only: a page one screen high scrolls in main.
        Effect::new(move |before: Option<String>| {
            let now = path.get();
            if before.is_some_and(|before| before != now)
                && one_screen.get_untracked()
                && let Some(main) = element_by_id("main")
            {
                main.set_scroll_top(0);
            }
            now
        });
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
    let children = match ready {
        Some(ready) => once_ready(ready, children),
        None => children,
    };
    let children = if offline_note {
        let shown = watch_connection(
            offline,
            Retries {
                on_retry: on_reconnect,
                once_per_return: true,
                ..Retries::default()
            },
        );
        let has_room = Memo::new(move |_| !full_screen.get());
        let note = move || {
            has_room.get().then(|| {
                let line = offline_line(shown, offline_text, MaybeProp::default(), on_reconnect);
                view! { <div class="frame-note">{line}</div> }
            })
        };
        Box::new(move || {
            view! {
                {note}
                {children()}
            }
            .into_any()
        })
    } else {
        children
    };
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

/// `children` behind the kit's spinner until `ready` is true for the first time. They are built once,
/// in the caller's owner, so nothing that `ready` does later touches them.
fn once_ready(ready: Signal<bool>, children: Children) -> Children {
    let owner = Owner::current();
    let started = Memo::new(move |before: Option<&bool>| before == Some(&true) || ready.get());
    let waiting = Arc::new(Mutex::new(Some(children)));
    let content = move || {
        if !started.get() {
            return view! { <Spinner /> }.into_any();
        }
        let children = waiting.lock().ok().and_then(|mut waiting| waiting.take());
        // Untracked: a signal the app reads while it builds its pages must not run this again.
        untrack(|| match (&owner, children) {
            (Some(owner), Some(children)) => owner.with(children),
            (None, Some(children)) => children(),
            (_, None) => ().into_any(),
        })
    };
    Box::new(move || view! { {content} }.into_any())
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

/// The app's classes for the shell, with `full-screen` while the view fills the screen, else
/// `one-screen` while the page is one screen high with the bar; `None` when there are none (the
/// shell then writes its own class alone).
fn shell_classes(more: Option<&str>, full_screen: bool, one_screen: bool) -> Option<String> {
    let more = more.map(str::trim).filter(|m| !m.is_empty());
    let mode = match (full_screen, one_screen) {
        (true, _) => Some("full-screen"),
        (false, true) => Some("one-screen"),
        (false, false) => None,
    };
    match (more, mode) {
        (Some(more), Some(mode)) => Some(format!("{more} {mode}")),
        (Some(class), None) | (None, Some(class)) => Some(class.to_string()),
        (None, None) => None,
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
        let classes = |more, full| shell_classes(more, full, false);
        assert_eq!(classes(None, false), None);
        assert_eq!(classes(None, true).as_deref(), Some("full-screen"));
        assert_eq!(
            classes(Some(" in-chat "), true).as_deref(),
            Some("in-chat full-screen")
        );
        assert_eq!(classes(Some("in-chat"), false).as_deref(), Some("in-chat"));
        assert_eq!(classes(Some(" "), false), None);
    }

    #[test]
    fn one_screen_is_a_class_that_gives_way_to_full_screen() {
        assert_eq!(
            shell_classes(None, false, true).as_deref(),
            Some("one-screen")
        );
        assert_eq!(
            shell_classes(Some("plant"), false, true).as_deref(),
            Some("plant one-screen")
        );
        assert_eq!(
            shell_classes(Some("plant"), true, true).as_deref(),
            Some("plant full-screen")
        );
    }

    #[test]
    fn the_children_come_with_the_first_ready_and_are_built_once() {
        let root = Owner::new();
        root.with(|| {
            let ready = RwSignal::new(false);
            let built = Arc::new(std::sync::atomic::AtomicU32::new(0));
            let count = built.clone();
            let children: Children = Box::new(move || {
                count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                view! { <p>"A page"</p> }.into_any()
            });
            let html = once_ready(ready.into(), children)().to_html();
            assert!(
                html.contains("spinner") && !html.contains("A page"),
                "{html}"
            );
            assert_eq!(built.load(std::sync::atomic::Ordering::Relaxed), 0);
            let count = built.clone();
            let children: Children = Box::new(move || {
                count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                view! { <p>"A page"</p> }.into_any()
            });
            let html = once_ready(true.into(), children)().to_html();
            assert!(
                !html.contains("spinner") && html.contains("A page"),
                "{html}"
            );
            assert_eq!(built.load(std::sync::atomic::Ordering::Relaxed), 1);
        });
    }
}

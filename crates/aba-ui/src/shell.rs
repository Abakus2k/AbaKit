//! The Leptos twin of aba-kit's maud page shell (`aba_kit::theme::Shell`): the same markup and
//! classes, so a Leptos app and a maud app look and behave the same. `<head>` is the app's
//! `index.html`; this is the body: the skip link, the navigation (bottom tab bar on a phone,
//! side navigation from 900 px) and the main element. Markup: docs/markup-contract.md section 1
//! ("Leptos Shell").
//!
//! What the maud shell does on the server, this one does in the browser: `<html lang>` follows
//! the app's language, `document.title` is `<title> · <app>` (with `title`), and after a
//! navigation the focus goes to `main#main`, so a keyboard or screen-reader user starts at the
//! new page's content instead of on the link they left.
//!
//! The side navigation may group its entries: a section heading before an entry
//! ([`NavLink::with_heading`]) and a line between groups ([`NavLink::with_separator`]); the
//! phone's tab bar shows neither.
//!
//! More tabs than a phone's bar holds (0.6.0): an entry marked [`NavLink::in_more`] sits behind a
//! last tab, "More", on a phone (a native `<details>` that opens a list above the bar; no
//! script) and is an ordinary entry of the side navigation from 900 px, so a wide screen lists
//! every entry. Without such an entry the markup is what it was.
//!
//! Settings and at most five places (0.13.0): [`NavLink::settings`] is the entry for the app's
//! settings, with the kit's word, the gear and `/settings`; it is always drawn last.
//! [`five_places`] puts what does not fit a phone's bar behind More. Where each entry goes is
//! decided by `aba_core::nav`, for both twins.
//!
//! The maud shell wraps the content in `<div class="page">`; here each page does that itself with
//! [`Page`], because a Leptos app swaps pages inside `<main>` and some page needs its own frame.
//! `<Shell ..><Page>{content}</Page></Shell>` is the maud shell's body, element for element.

use aba_core::nav::{Entry, Place, SETTINGS_PATH, places};
use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::{Lang, LangContext, text_or, use_lang};
use crate::util::{document_of_page, on_size, root_element};

/// One entry of the navigation.
#[derive(Clone)]
pub struct NavLink {
    /// Where it leads, for example `/tasks`.
    pub href: String,
    /// The text of the tab. Empty on the settings entry, whose word the shell writes.
    pub label: Signal<String>,
    /// A sign above the text on a phone, before it on a wide screen.
    pub icon: Option<Icon>,
    /// A section heading before this entry, in the side navigation only.
    pub heading: Option<Signal<String>>,
    /// A line before this entry, in the side navigation only: it sets a group apart.
    pub separator: bool,
    /// The entry sits behind the "More" tab on a phone ([`NavLink::in_more`]).
    pub more: bool,
    /// Paths below which the entry is the current one as well ([`NavLink::current_under`]).
    pub under: Vec<String>,
    /// The entry's own rule for being the current one ([`NavLink::current_when`]); it wins over
    /// the shell's rule and over `under`.
    pub current: Option<fn(&str) -> bool>,
    /// The settings entry ([`NavLink::settings`], 0.13.0): the shell writes its word in the app's
    /// language and draws it last.
    pub settings: bool,
}

impl NavLink {
    pub fn new(href: impl Into<String>, label: impl Into<Signal<String>>) -> Self {
        NavLink {
            href: href.into(),
            label: label.into(),
            icon: None,
            heading: None,
            separator: false,
            more: false,
            under: Vec::new(),
            current: None,
            settings: false,
        }
    }

    /// The entry for the app's settings (0.13.0): "Settings" or "Einstellungen" (the language of
    /// the frame, also after a switch), the gear, `/settings`, current also below it. It is drawn
    /// last wherever it stands in the list, with a line above it in the side navigation; on a
    /// phone it is the last tab, or the last line behind "More". Of two the first counts.
    ///
    /// ```
    /// use aba_ui::{Icon, NavLink, five_places};
    /// use leptos::prelude::*;
    ///
    /// Owner::new().with(|| {
    ///     let nav = five_places(vec![
    ///         NavLink::new("/", "Today").with_icon(Icon::Calendar),
    ///         NavLink::settings(),
    ///     ]);
    ///     assert_eq!(nav[1].href, "/settings");
    /// });
    /// ```
    pub fn settings() -> Self {
        NavLink {
            icon: Some(Icon::Gear),
            settings: true,
            ..NavLink::new(SETTINGS_PATH, String::new())
        }
    }

    /// The same entry behind the "More" tab on a phone (0.6.0); on a wide screen it is listed
    /// like any other entry. Put these entries last: the "More" tab ends the bar.
    pub fn in_more(mut self) -> Self {
        self.more = true;
        self
    }

    /// The same entry, also the current one on `path` and below it (0.6.0): a sub-page that marks
    /// its parent tab. May be called more than once.
    pub fn current_under(mut self, path: impl Into<String>) -> Self {
        self.under.push(path.into());
        self
    }

    /// The same entry with its own rule for being the current one (0.6.0), given the shell's
    /// `path`: a nav that keeps its query passes the path with the query and matches on it. The
    /// rule replaces [`nav_active`], the shell's `current` and [`NavLink::current_under`] for
    /// this entry.
    pub fn current_when(mut self, rule: fn(&str) -> bool) -> Self {
        self.current = Some(rule);
        self
    }

    /// The same entry with a sign.
    pub fn with_icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The same entry with a section heading before it (side navigation only).
    pub fn with_heading(mut self, heading: impl Into<Signal<String>>) -> Self {
        self.heading = Some(heading.into());
        self
    }

    /// The same entry with a line before it (side navigation only).
    pub fn with_separator(mut self) -> Self {
        self.separator = true;
        self
    }
}

/// Whether the tab `href` is the current one for `path`: on its path and below it, `/` only on
/// `/` itself. The rule of the maud shell.
pub fn nav_active(href: &str, path: &str) -> bool {
    if href == "/" {
        return path == "/";
    }
    path.strip_prefix(href)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Whether `link` is the current entry for `path`: its own rule when it has one, else the
/// shell's `rule` on its `href`, else a path of [`NavLink::current_under`].
pub(crate) fn entry_active(link: &NavLink, rule: fn(&str, &str) -> bool, path: &str) -> bool {
    if let Some(own) = link.current {
        return own(path);
    }
    rule(&link.href, path) || link.under.iter().any(|under| nav_active(under, path))
}

/// What `aba_core::nav` needs to know of each entry.
fn entries(links: &[NavLink]) -> Vec<Entry> {
    links
        .iter()
        .map(|link| Entry {
            more: link.more,
            settings: link.settings,
        })
        .collect()
}

/// The same entries with at most five places in a phone's bar (0.13.0): with more than five, the
/// first four stay and every other one goes behind "More" ([`NavLink::in_more`]), the settings
/// entry as its last line. An entry the app marked itself stays behind More. The side navigation
/// lists all of them as before. Up to five places nothing changes, so five entries stay five tabs.
///
/// It is a call, not a default, so no app loses a tab unasked: `nav=five_places(links)`; with a
/// signal, `Signal::derive(move || five_places(links.get()))`.
pub fn five_places(mut links: Vec<NavLink>) -> Vec<NavLink> {
    for place in places(&entries(&links), true) {
        links[place.index].more = place.more;
    }
    links
}

/// The text of an entry: its label, or for the settings entry the kit's word in `lang`. Every
/// place that reads a label goes through this.
fn entry_label(link: &NavLink, lang: impl FnOnce() -> Lang) -> String {
    if link.settings {
        aba_core::texts(lang()).existing.nav_settings.to_string()
    } else {
        link.label.get()
    }
}

/// The label of the first entry that is the current one for `path`: the document's title when the
/// app gives none ([`AppFrame`](crate::AppFrame)).
pub(crate) fn current_label(
    nav: &[NavLink],
    rule: fn(&str, &str) -> bool,
    path: &str,
) -> Option<String> {
    // The frame provides the language above the shell; the settings entry's word follows it.
    let lang = || use_context::<LangContext>().map_or_else(Lang::default, |c| c.0.get());
    nav.iter()
        .find(|link| entry_active(link, rule, path))
        .map(|link| entry_label(link, lang))
}

/// The document's title for a page: `<title> · <app>` as the maud shell writes it, or the app's
/// name alone for an empty title.
pub fn page_title(title: &str, app: &str) -> String {
    let title = title.trim();
    if title.is_empty() {
        app.to_string()
    } else {
        format!("{title} · {app}")
    }
}

/// The page shell: skip link, navigation, main. `path` is the current path (with a router,
/// `use_location().pathname`); the entry it belongs to carries `aria-current="page"`. When
/// `path` changes, the focus goes to `main`.
#[component]
pub fn Shell(
    /// The app's name, the brand of the navigation and the end of the document's title.
    #[prop(into)]
    app: Signal<String>,
    /// The entries; a signal when they change (a section switched off).
    #[prop(into)]
    nav: Signal<Vec<NavLink>>,
    #[prop(into)] path: Signal<String>,
    /// The app's own rule for the current entry (a tab that also stands for other paths);
    /// [`nav_active`] by default.
    #[prop(optional)]
    current: Option<fn(&str, &str) -> bool>,
    /// The app's sign before its name in the side navigation.
    #[prop(optional)]
    brand_icon: Option<Icon>,
    /// More classes on the shell: a state of the page that the app's own stylesheet reads (a
    /// full-screen view that hides the tab bar on a phone).
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The current page's title: `document.title` becomes `<title> · <app>`. Without it the
    /// shell leaves the document's title alone.
    #[prop(optional, into)]
    title: MaybeProp<String>,
    /// The skip link's text; the built-in `existing.skip_to_content` by default.
    #[prop(optional, into)]
    skip_label: MaybeProp<String>,
    /// The navigation's accessible name; the built-in `existing.main_navigation` by default.
    #[prop(optional, into)]
    nav_label: MaybeProp<String>,
    /// The text of the "More" tab (entries marked [`NavLink::in_more`]); the built-in
    /// `existing.nav_more` by default.
    #[prop(optional, into)]
    more_label: MaybeProp<String>,
    /// What stays at the top of the window over every page (a [`StatusStrip`](crate::StatusStrip)),
    /// 0.10.0. Without it the markup is what it was.
    #[prop(optional_no_strip)]
    strip: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let current = current.unwrap_or(nav_active);
    let skip_label = text_or(skip_label, |t| t.existing.skip_to_content);
    let nav_label = text_or(nav_label, |t| t.existing.main_navigation);
    let more_label = text_or(more_label, |t| t.existing.nav_more);
    // The "More" list on a phone: open while the person has it open, closed again after a
    // navigation and on Escape (a native `<details>`, so the tab works without a script too).
    let more_open = RwSignal::new(false);
    let more_summary = NodeRef::<leptos::html::Summary>::new();
    Effect::new(move |before: Option<String>| {
        let now = path.get();
        if before.is_some_and(|b| b != now) {
            more_open.set(false);
        }
        now
    });
    let lang = use_lang();
    let main = NodeRef::<leptos::html::Main>::new();
    // <html lang> follows the app's language.
    Effect::new(move |_| {
        let code = lang.get().code();
        if let Some(root) = root_element() {
            let _ = root.set_attribute("lang", code);
        }
    });
    // The document's title follows the page's.
    Effect::new(move |_| {
        if let Some(page) = title.get()
            && let Some(doc) = document_of_page()
        {
            doc.set_title(&page_title(&page, &app.get()));
        }
    });
    // After a navigation the focus goes to the new page's content.
    Effect::new(move |before: Option<String>| {
        let now = path.get();
        if before.is_some_and(|b| b != now)
            && let Some(m) = main.get_untracked()
        {
            let _ = m.focus();
        }
        now
    });
    let shell_class = move || match class.get().filter(|c| !c.trim().is_empty()) {
        Some(more) => format!("shell {more}"),
        None => "shell".to_string(),
    };
    let content = view! {
        <main node_ref=main id="main" class="main" tabindex="-1">
            {children()}
        </main>
    };
    let content = match strip {
        Some(strip) => {
            let bar = NodeRef::<leptos::html::Div>::new();
            on_size(bar, |_, height| write_strip_height(Some(height)));
            on_cleanup(|| write_strip_height(None));
            view! {
                <div class="shell-body">
                    <div class="shell-strip" node_ref=bar>
                        {move || strip.run()}
                    </div>
                    {content}
                </div>
            }
            .into_any()
        }
        None => content.into_any(),
    };
    let entries = move || {
        let links = nav.get();
        // The entries in the order they are drawn, each in the bar or behind More.
        let drawn: Vec<(NavLink, Place)> = places(&entries(&links), false)
            .into_iter()
            .map(|place| (links[place.index].clone(), place))
            .collect();
        let more_links: Vec<NavLink> = drawn
            .iter()
            .filter(|(_, place)| place.more)
            .map(|(link, _)| link.clone())
            .collect();
        let with_icons = drawn.iter().any(|(link, _)| link.icon.is_some());
        let items = drawn
            .into_iter()
            .map(|(link, place)| {
                let separator = (link.separator || place.line).then(|| {
                    view! { <li class="nav-sep" role="separator" aria-hidden="true"></li> }
                });
                let heading = link.heading.map(|heading| {
                    view! {
                        <li class="nav-section">
                            <span class="nav-heading">{move || heading.get()}</span>
                        </li>
                    }
                });
                // An entry behind "More" is listed here as well, for the side navigation; the
                // phone's stylesheet hides it there.
                let more = place.more;
                let anchor = nav_anchor(link, current, path, lang);
                let item = if more {
                    view! { <li class="nav-extra">{anchor}</li> }.into_any()
                } else {
                    view! { <li>{anchor}</li> }.into_any()
                };
                view! {
                    {separator}
                    {heading}
                    {item}
                }
            })
            .collect_view();
        let more_tab = (!more_links.is_empty()).then(|| {
            let any_current = {
                let more_links = more_links.clone();
                move || {
                    let now = path.get();
                    more_links
                        .iter()
                        .any(|link| entry_active(link, current, &now))
                        .then_some("true")
                }
            };
            let panel = more_links
                .into_iter()
                .map(|link| view! { <li>{nav_anchor(link, current, path, lang)}</li> })
                .collect_view();
            let sign = with_icons.then(|| icon(Icon::DotsHorizontal));
            let on_toggle = move |ev: leptos::ev::Event| {
                use leptos::wasm_bindgen::JsCast;
                let open = ev
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::HtmlDetailsElement>().ok())
                    .is_some_and(|d| d.open());
                more_open.set(open);
            };
            let on_key = move |ev: leptos::ev::KeyboardEvent| {
                if ev.key() == "Escape" && more_open.get_untracked() {
                    more_open.set(false);
                    if let Some(summary) = more_summary.get_untracked() {
                        let _ = summary.focus();
                    }
                }
            };
            view! {
                <li class="nav-more">
                    <details
                        class="nav-more-menu"
                        open=move || more_open.get()
                        on:toggle=on_toggle
                        on:keydown=on_key
                    >
                        <summary class="nav-link" node_ref=more_summary aria-current=any_current>
                            {sign}
                            <span class="nav-label">{move || more_label.get()}</span>
                        </summary>
                        <ul class="nav-more-list">{panel}</ul>
                    </details>
                </li>
            }
            .into_any()
        });
        view! {
            {items}
            {more_tab}
        }
        .into_any()
    };
    // The skip link moves the focus itself: a client-side router takes the click on `#main`
    // over (it changes the address and leaves the focus on the link).
    let skip = move |ev: leptos::ev::MouseEvent| {
        if let Some(m) = main.get_untracked() {
            ev.prevent_default();
            let _ = m.focus();
        }
    };
    view! {
        <a class="skip-link" href="#main" on:click=skip>
            {move || skip_label.get()}
        </a>
        <div class=shell_class>
            <nav class="nav" aria-label=move || nav_label.get()>
                <a class="brand" href="/">
                    {brand_icon.map(icon)}
                    <span>{move || app.get()}</span>
                </a>
                <ul class="nav-list">{entries}</ul>
            </nav>
            {content}
        </div>
    }
}

/// Writes the height of the strip over the pages to `--strip-h` on `<html>` (the stylesheet keeps
/// a focused control and what sticks to a page's top out from under it), or removes it.
fn write_strip_height(height: Option<f64>) {
    use leptos::wasm_bindgen::JsCast;
    let Some(root) = root_element().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) else {
        return;
    };
    let style = root.style();
    match height {
        Some(height) => {
            let _ = style.set_property("--strip-h", &format!("{}px", height.ceil()));
        }
        None => {
            let _ = style.remove_property("--strip-h");
            // No empty `style=""` left behind on <html>.
            if style.length() == 0 {
                let _ = root.remove_attribute("style");
            }
        }
    }
}

/// One entry's link: `a.nav-link` with its sign and label, `aria-current="page"` while it is the
/// current entry for the shell's `path`.
fn nav_anchor(
    link: NavLink,
    rule: fn(&str, &str) -> bool,
    path: Signal<String>,
    lang: Signal<Lang>,
) -> impl IntoView + use<> {
    let sign = link.icon.map(icon);
    let href = link.href.clone();
    let label = {
        let link = link.clone();
        move || entry_label(&link, || lang.get())
    };
    let is_current = move || entry_active(&link, rule, &path.get()).then_some("page");
    view! {
        <a class="nav-link" href=href aria-current=is_current>
            {sign}
            <span class="nav-label">{label}</span>
        </a>
    }
}

/// The frame of a page's content inside the shell's main element (its width). `class` adds the
/// app's classes for one screen's own styles (`<Page class="recipes">`: `div.page.recipes`);
/// `wide` (0.6.0) gives a tool page with a large view the room of a wide screen
/// (`div.page.wide`).
#[component]
pub fn Page(
    /// More classes on the page, for the screen's own styles.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// A larger maximum width, for a page whose content wants it (a 3D view, a wide table).
    #[prop(optional, into)]
    wide: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let page_class = move || {
        let base = if wide.get() { "page wide" } else { "page" };
        match class.get().filter(|c| !c.trim().is_empty()) {
            Some(more) => format!("{base} {more}"),
            None => base.to_string(),
        }
    };
    view! { <div class=page_class>{children()}</div> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_current_entry_follows_the_maud_rule() {
        assert!(nav_active("/", "/"));
        assert!(!nav_active("/", "/tasks"));
        assert!(nav_active("/tasks", "/tasks"));
        assert!(nav_active("/tasks", "/tasks/42"));
        assert!(!nav_active("/tasks", "/taskslist"));
        assert!(!nav_active("/tasks", "/"));
    }

    #[test]
    fn the_title_is_the_maud_shells() {
        assert_eq!(page_title("Tasks", "Planner"), "Tasks · Planner");
        assert_eq!(page_title("  ", "Planner"), "Planner");
        assert_eq!(page_title("", "Planner"), "Planner");
    }

    #[test]
    fn an_entry_takes_a_heading_and_a_line() {
        let owner = Owner::new();
        owner.with(|| {
            let plain = NavLink::new("/a", "A");
            assert!(plain.heading.is_none() && !plain.separator);
            let grouped = NavLink::new("/b", "B")
                .with_icon(Icon::Pot)
                .with_heading("Lists")
                .with_separator();
            assert_eq!(
                grouped.heading.map(|h| h.get_untracked()).as_deref(),
                Some("Lists")
            );
            assert!(grouped.separator);
            assert_eq!(grouped.icon, Some(Icon::Pot));
        });
    }

    #[test]
    fn an_entry_is_current_by_its_own_rule_a_parent_path_or_the_shells_rule() {
        fn only_b(path: &str) -> bool {
            path == "/x?view=b"
        }
        let plain = NavLink::new("/tasks", "Tasks");
        assert!(entry_active(&plain, nav_active, "/tasks/4"));
        assert!(!entry_active(&plain, nav_active, "/archive"));
        let parent = NavLink::new("/tasks", "Tasks")
            .current_under("/archive")
            .current_under("/done");
        assert!(entry_active(&parent, nav_active, "/archive"));
        assert!(entry_active(&parent, nav_active, "/done/7"));
        assert!(entry_active(&parent, nav_active, "/tasks"));
        assert!(!entry_active(&parent, nav_active, "/archived"));
        let own = NavLink::new("/x?view=b", "B")
            .current_under("/tasks")
            .current_when(only_b);
        assert!(entry_active(&own, nav_active, "/x?view=b"));
        // The rule of one entry replaces the shell's and the parent path.
        assert!(!entry_active(&own, nav_active, "/x?view=a"));
        assert!(!entry_active(&own, nav_active, "/tasks"));
        // The shell's rule is the entry's when it has none of its own.
        fn never(_: &str, _: &str) -> bool {
            false
        }
        assert!(!entry_active(&plain, never, "/tasks"));
    }

    #[test]
    fn the_title_without_one_of_the_apps_is_the_current_entrys_label() {
        let owner = Owner::new();
        owner.with(|| {
            let nav = vec![
                NavLink::new("/", "Today"),
                NavLink::new("/tasks", "Tasks").current_under("/archive"),
                NavLink::new("/notes", "Notes").in_more(),
            ];
            let label = |path: &str| current_label(&nav, nav_active, path);
            assert_eq!(label("/").as_deref(), Some("Today"));
            assert_eq!(label("/tasks/3").as_deref(), Some("Tasks"));
            assert_eq!(label("/archive").as_deref(), Some("Tasks"));
            // An entry behind More names the page as well.
            assert_eq!(label("/notes").as_deref(), Some("Notes"));
            // No entry is current: no title (the document keeps its own).
            assert_eq!(label("/elsewhere"), None);
            assert_eq!(current_label(&[], nav_active, "/"), None);
        });
    }

    #[test]
    fn the_settings_entry_names_its_page_in_the_frames_language() {
        let owner = Owner::new();
        owner.with(|| {
            let nav = vec![NavLink::new("/", "Today"), NavLink::settings()];
            // Without a provider the language is German, as everywhere in the kit.
            let title = current_label(&nav, nav_active, "/settings/theme");
            assert_eq!(title.as_deref(), Some("Einstellungen"));
            let lang = RwSignal::new(Lang::English);
            crate::lang::provide_lang(lang);
            let title = current_label(&nav, nav_active, "/settings");
            assert_eq!(title.as_deref(), Some("Settings"));
        });
    }

    #[test]
    fn an_entry_takes_more_a_parent_path_and_a_rule() {
        let owner = Owner::new();
        owner.with(|| {
            let plain = NavLink::new("/a", "A");
            assert!(!plain.more && plain.under.is_empty() && plain.current.is_none());
            let tab = NavLink::new("/b", "B").in_more().current_under("/c");
            assert!(tab.more);
            assert_eq!(tab.under, vec!["/c".to_string()]);
        });
    }
}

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
//! The maud shell wraps the content in `<div class="page">`; here each page does that itself with
//! [`Page`], because a Leptos app swaps pages inside `<main>` and some page needs its own frame.
//! `<Shell ..><Page>{content}</Page></Shell>` is the maud shell's body, element for element.

use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::{text_or, use_lang};
use crate::util::{document_of_page, root_element};

/// One entry of the navigation.
#[derive(Clone)]
pub struct NavLink {
    /// Where it leads, for example `/tasks`.
    pub href: String,
    /// The text of the tab.
    pub label: Signal<String>,
    /// A sign above the text on a phone, before it on a wide screen; the maud shell has none.
    pub icon: Option<Icon>,
    /// A section heading before this entry, in the side navigation only.
    pub heading: Option<Signal<String>>,
    /// A line before this entry, in the side navigation only: it sets a group apart.
    pub separator: bool,
}

impl NavLink {
    pub fn new(href: impl Into<String>, label: impl Into<Signal<String>>) -> Self {
        NavLink {
            href: href.into(),
            label: label.into(),
            icon: None,
            heading: None,
            separator: false,
        }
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
    children: Children,
) -> impl IntoView {
    let current = current.unwrap_or(nav_active);
    let skip_label = text_or(skip_label, |t| t.existing.skip_to_content);
    let nav_label = text_or(nav_label, |t| t.existing.main_navigation);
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
    let entries = move || {
        nav.get()
            .into_iter()
            .map(|link| {
                let href = link.href.clone();
                let label = link.label;
                let is_current = move || current(&href, &path.get()).then_some("page");
                let separator = link.separator.then(|| {
                    view! { <li class="nav-sep" role="separator" aria-hidden="true"></li> }
                });
                let heading = link.heading.map(|heading| {
                    view! {
                        <li class="nav-section">
                            <span class="nav-heading">{move || heading.get()}</span>
                        </li>
                    }
                });
                view! {
                    {separator}
                    {heading}
                    <li>
                        <a class="nav-link" href=link.href aria-current=is_current>
                            {link.icon.map(icon)}
                            <span class="nav-label">{move || label.get()}</span>
                        </a>
                    </li>
                }
            })
            .collect_view()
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
            <main node_ref=main id="main" class="main" tabindex="-1">
                {children()}
            </main>
        </div>
    }
}

/// The frame of a page's content inside the shell's main element (its width). `class` adds the
/// app's classes for one screen's own styles (`<Page class="recipes">`: `div.page.recipes`).
#[component]
pub fn Page(
    /// More classes on the page, for the screen's own styles.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let page_class = move || match class.get().filter(|c| !c.trim().is_empty()) {
        Some(more) => format!("page {more}"),
        None => "page".to_string(),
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
}

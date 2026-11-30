//! The Leptos twin of aba-kit's maud page shell (`aba_kit::theme::Shell`): the same markup and
//! classes, so a Leptos app and a maud app look and behave the same. `<head>` is the app's
//! `index.html`; this is the body: the skip link, the navigation (bottom tab bar on a phone,
//! side navigation from 900 px) and the main element.
//!
//! The maud shell wraps the content in `<div class="page">`; here each page does that itself with
//! [`Page`], because a Leptos app swaps pages inside `<main>` and some page needs its own frame.
//! `<Shell ..><Page>{content}</Page></Shell>` is the maud shell's body, element for element.

use leptos::prelude::*;

use crate::icon::{Icon, icon};

/// One entry of the navigation.
#[derive(Clone)]
pub struct NavLink {
    /// Where it leads, for example `/tasks`.
    pub href: String,
    /// The text of the tab.
    pub label: Signal<String>,
    /// A sign above the text on a phone, before it on a wide screen; the maud shell has none.
    pub icon: Option<Icon>,
}

impl NavLink {
    pub fn new(href: impl Into<String>, label: impl Into<Signal<String>>) -> Self {
        NavLink {
            href: href.into(),
            label: label.into(),
            icon: None,
        }
    }

    /// The same entry with a sign.
    pub fn with_icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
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

/// The page shell: skip link, navigation, main. `path` is the current path (with a router,
/// `use_location().pathname`); the entry it belongs to carries `aria-current="page"`.
#[component]
pub fn Shell(
    /// The app's name, the brand of the navigation.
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
    #[prop(into, default = "Skip to content".into())] skip_label: Signal<String>,
    /// The navigation's accessible name.
    #[prop(into, default = "Main navigation".into())]
    nav_label: Signal<String>,
    children: Children,
) -> impl IntoView {
    let current = current.unwrap_or(nav_active);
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
                view! {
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
    view! {
        <a class="skip-link" href="#main">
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
            <main id="main" class="main" tabindex="-1">
                {children()}
            </main>
        </div>
    }
}

/// The frame of a page's content inside the shell's main element (its width).
#[component]
pub fn Page(children: Children) -> impl IntoView {
    view! { <div class="page">{children()}</div> }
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
}

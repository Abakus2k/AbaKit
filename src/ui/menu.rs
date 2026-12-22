//! A menu of actions behind an icon button (markup contract, section 5d; 0.9.0): the twin of
//! aba-ui's `ActionMenu`, which a server-rendered page cannot copy (it needs a script).
//!
//! The twin is a native `details`: `details.menu > summary.icon-btn.menu-trigger + div.menu-list`
//! holding plain links ([`MenuItem::link`]) and one-button forms ([`MenuItem::post`]). The browser
//! opens and closes it, the keyboard reaches the summary and every item with Tab, and the list
//! stands under the trigger by CSS alone. It has no `role=menu` on purpose: that role promises the
//! arrow keys, Home, End and Escape, which only a script gives, and a list that makes the promise
//! and does not keep it is worse than a list of links. It does not close on an outside tap or on
//! Escape either (the summary toggles it); a page that follows an item reloads anyway.
//!
//! An item that is one choice of several ([`MenuItem::checked`], 0.11.0) carries a check mark
//! and, when it is the chosen one, `aria-current`: without `role=menu` there is no
//! `menuitemradio`.
//!
//! The list opens towards the start of the line, aligned to the trigger's end edge, for a trigger
//! at the end of a row (the place of a "more" button); [`ActionMenu::at_start`] opens it towards
//! the end for a trigger at the start of the row.

use aba_core::{Icon, Lang, texts};
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::class_list;

/// What choosing an item does.
#[derive(Debug, Clone)]
enum Act {
    /// Goes to a page (`a.menu-item`).
    Link(String),
    /// Posts a form (`form.btn-form > button.menu-item`), with its hidden fields.
    Post {
        action: String,
        hidden: Vec<(String, String)>,
    },
}

/// One entry of an [`ActionMenu`]: a link to a page or a button that posts a form.
///
/// ```
/// use aba_kit::ui::{Icon, MenuItem};
///
/// let edit = MenuItem::link("Edit", "/recipes/7/edit").icon(Icon::Edit);
/// let delete = MenuItem::post("Delete", "/recipes/7/delete").hidden("back", "/recipes").danger();
/// # let _ = (edit, delete);
/// ```
#[derive(Debug, Clone)]
pub struct MenuItem {
    label: String,
    act: Act,
    icon: Option<Icon>,
    danger: bool,
    disabled: bool,
    checked: Option<bool>,
}

impl MenuItem {
    /// An entry that goes to `href`.
    pub fn link(label: impl Into<String>, href: impl Into<String>) -> MenuItem {
        MenuItem {
            label: label.into(),
            act: Act::Link(href.into()),
            icon: None,
            danger: false,
            disabled: false,
            checked: None,
        }
    }

    /// An entry that posts `action` (a one-button form, as `button_form`).
    pub fn post(label: impl Into<String>, action: impl Into<String>) -> MenuItem {
        MenuItem {
            label: label.into(),
            act: Act::Post {
                action: action.into(),
                hidden: Vec::new(),
            },
            icon: None,
            danger: false,
            disabled: false,
            checked: None,
        }
    }

    /// A hidden field of the form of a [`MenuItem::post`] (often where to go back to); a link has
    /// no form and ignores it.
    pub fn hidden(mut self, name: impl Into<String>, value: impl Into<String>) -> MenuItem {
        if let Act::Post { hidden, .. } = &mut self.act {
            hidden.push((name.into(), value.into()));
        }
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: Icon) -> MenuItem {
        self.icon = Some(icon);
        self
    }

    /// An action that deletes or cannot be undone: the danger colour (the label still says what it
    /// does).
    pub fn danger(mut self) -> MenuItem {
        self.danger = true;
        self
    }

    /// One choice of several (0.11.0): a check mark, and `aria-current="true"` on the chosen one.
    pub fn checked(mut self, on: bool) -> MenuItem {
        self.checked = Some(on);
        self
    }

    /// The action is not available now: the button is disabled; a link becomes plain text with
    /// `aria-disabled`, as nothing can go to its page.
    pub fn disabled(mut self) -> MenuItem {
        self.disabled = true;
        self
    }
}

impl Render for MenuItem {
    fn render(&self) -> Markup {
        let class = class_list("menu-item", &[self.danger.then_some("danger")]);
        let inside = html! {
            @if let Some(which) = self.icon { (icon(which)) }
            span { (self.label) }
            @if let Some(on) = self.checked {
                span class="menu-check" aria-hidden="true" {
                    @if on { (icon(Icon::Check)) }
                }
            }
        };
        let current = (self.checked == Some(true)).then_some("true");
        match &self.act {
            Act::Link(_) if self.disabled => html! {
                span class=(class) aria-current=[current] aria-disabled="true" { (inside) }
            },
            Act::Link(href) => html! {
                a class=(class) href=(href) aria-current=[current] { (inside) }
            },
            Act::Post { action, hidden } => html! {
                form class="btn-form" method="post" action=(action) {
                    @for (name, value) in hidden {
                        input type="hidden" name=(name) value=(value);
                    }
                    button class=(class) type="submit" aria-current=[current]
                        disabled[self.disabled] { (inside) }
                }
            },
        }
    }
}

/// A menu of actions behind an icon button, as a native `details`.
///
/// ```
/// use aba_kit::Lang;
/// use aba_kit::ui::{ActionMenu, Icon, MenuItem};
/// use maud::Render;
///
/// let menu = ActionMenu::new(Lang::English)
///     .trigger_label("More actions for Tomato soup")
///     .item(MenuItem::link("Edit", "/recipes/7/edit").icon(Icon::Edit))
///     .item(MenuItem::post("Delete", "/recipes/7/delete").danger())
///     .render()
///     .into_string();
/// assert!(menu.starts_with(r#"<details class="menu"><summary class="icon-btn menu-trigger""#));
/// assert!(menu.contains(r#"aria-label="More actions for Tomato soup""#));
/// ```
#[derive(Debug, Clone)]
pub struct ActionMenu {
    lang: Lang,
    trigger_label: Option<String>,
    icon: Icon,
    items: Vec<MenuItem>,
    at_start: bool,
    class: Option<String>,
}

impl ActionMenu {
    /// A menu whose built-in trigger name ("More actions") is in `lang`.
    pub fn new(lang: Lang) -> ActionMenu {
        ActionMenu {
            lang,
            trigger_label: None,
            icon: Icon::DotsVertical,
            items: Vec::new(),
            at_start: false,
            class: None,
        }
    }

    /// The trigger's accessible name and tooltip: name what the menu is for ("More actions for
    /// Tomato soup") when several menus stand on one page.
    pub fn trigger_label(mut self, label: impl Into<String>) -> ActionMenu {
        self.trigger_label = Some(label.into());
        self
    }

    /// The trigger's drawing (three dots, upright, by default).
    pub fn icon(mut self, icon: Icon) -> ActionMenu {
        self.icon = icon;
        self
    }

    /// Adds an entry.
    pub fn item(mut self, item: MenuItem) -> ActionMenu {
        self.items.push(item);
        self
    }

    /// The trigger stands at the start of its row: the list opens towards the end.
    pub fn at_start(mut self) -> ActionMenu {
        self.at_start = true;
        self
    }

    /// Extra classes of the app, for layout only, never to restyle.
    pub fn class(mut self, class: impl Into<String>) -> ActionMenu {
        self.class = Some(class.into());
        self
    }
}

impl Render for ActionMenu {
    fn render(&self) -> Markup {
        let class = class_list(
            "menu",
            &[self.at_start.then_some("start"), self.class.as_deref()],
        );
        let name = self
            .trigger_label
            .as_deref()
            .unwrap_or_else(|| texts(self.lang).widgets.more_actions);
        html! {
            details class=(class) {
                summary class="icon-btn menu-trigger" aria-label=(name) title=(name) {
                    (icon(self.icon))
                }
                div class="menu-list" {
                    @for item in &self.items { (item) }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trigger_is_named_in_the_pages_language_unless_the_app_names_it() {
        let en = ActionMenu::new(Lang::English).render().into_string();
        assert!(
            en.contains(r#"aria-label="More actions" title="More actions""#),
            "{en}"
        );
        let de = ActionMenu::new(Lang::German).render().into_string();
        assert!(
            de.contains(r#"aria-label="Weitere Aktionen" title="Weitere Aktionen""#),
            "{de}"
        );
        let own = ActionMenu::new(Lang::German)
            .trigger_label("Mehr zu Linsensuppe")
            .render()
            .into_string();
        assert!(own.contains(r#"aria-label="Mehr zu Linsensuppe""#), "{own}");
    }

    #[test]
    fn a_menu_is_a_details_without_a_menu_role() {
        let html = ActionMenu::new(Lang::English)
            .item(MenuItem::link("Edit", "/e"))
            .render()
            .into_string();
        assert!(html.starts_with("<details"), "{html}");
        assert!(!html.contains("role="), "no role it cannot keep: {html}");
    }

    #[test]
    fn a_link_a_post_and_a_disabled_entry_render_as_what_they_are() {
        let link = MenuItem::link("Edit", "/e")
            .icon(Icon::Edit)
            .render()
            .into_string();
        assert!(
            link.starts_with(r#"<a class="menu-item" href="/e">"#),
            "{link}"
        );
        let post = MenuItem::post("Delete", "/d")
            .hidden("back", "/list")
            .danger()
            .render()
            .into_string();
        assert!(
            post.starts_with(r#"<form class="btn-form" method="post" action="/d">"#)
                && post.contains(r#"<input type="hidden" name="back" value="/list">"#)
                && post.contains(r#"<button class="menu-item danger" type="submit">"#),
            "{post}"
        );
        let off_button = MenuItem::post("Delete", "/d")
            .disabled()
            .render()
            .into_string();
        assert!(off_button.contains(" disabled"), "{off_button}");
        let off_link = MenuItem::link("Edit", "/e")
            .disabled()
            .render()
            .into_string();
        assert!(
            off_link.starts_with(r#"<span class="menu-item" aria-disabled="true">"#)
                && !off_link.contains("href"),
            "{off_link}"
        );
    }

    #[test]
    fn a_hidden_field_on_a_link_is_ignored_and_labels_are_escaped() {
        let html = MenuItem::link("<b>", "/x")
            .hidden("a", "b")
            .render()
            .into_string();
        assert!(
            !html.contains("hidden") && html.contains("&lt;b&gt;"),
            "{html}"
        );
    }

    #[test]
    fn the_start_and_the_apps_class_follow_the_menu_class() {
        let html = ActionMenu::new(Lang::English)
            .at_start()
            .class("row-menu")
            .render()
            .into_string();
        assert!(
            html.starts_with(r#"<details class="menu start row-menu">"#),
            "{html}"
        );
    }
}

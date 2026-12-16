//! A floating action button and a docked panel (markup contract, section 2: FloatingButton and
//! Dock; 0.7.0): the twins of aba-ui's `FloatingButton` and `Dock`, with the same markup, so the
//! theme's placement (above the tab bar on a phone, beside the side navigation from 900 px, under
//! the toasts) is the same on a server-rendered page.
//!
//! A page without a script has no click handler: a [`FloatingButton`] is a link
//! ([`FloatingButton::href`]: to the page that adds a recipe) or a button that submits the form
//! it sits in ([`FloatingButton::submit`]). A [`Dock`] is static markup the page renders; what it
//! holds is the page's own (a native `details`, [`Disclosure`](super::Disclosure), a list).
//!
//! The corner is [`DockSide`]: the end of the line by default, [`DockSide::Start`] for the other
//! one (beside the side navigation from 900 px).

use aba_core::{Icon, Lang};
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::class_list;

/// The corner a floating button or a dock stands in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DockSide {
    /// The end of the line (right, in a left-to-right language): where the thumb is.
    #[default]
    End,
    /// The start of the line: beside the side navigation from 900 px.
    Start,
}

impl DockSide {
    /// The class that follows `fab` or `dock` (none for the end corner).
    pub const fn class(self) -> Option<&'static str> {
        match self {
            DockSide::End => None,
            DockSide::Start => Some("start"),
        }
    }
}

/// A round button over the page's corner: the page's main action, always at hand. Icon only it is
/// named by its label (`aria-label` and tooltip); [`FloatingButton::extended`] shows the label
/// beside the icon.
///
/// ```
/// use aba_kit::ui::{FloatingButton, Icon};
/// use maud::Render;
///
/// let add = FloatingButton::new("New recipe", Icon::Plus).href("/recipes/new").render();
/// assert!(add.into_string().starts_with(
///     r#"<a class="fab" href="/recipes/new" aria-label="New recipe" title="New recipe">"#));
/// ```
#[derive(Debug, Clone)]
pub struct FloatingButton {
    label: String,
    icon: Icon,
    extended: bool,
    side: DockSide,
    href: Option<String>,
    submit: bool,
    disabled: bool,
    id: Option<String>,
    class: Option<String>,
}

impl FloatingButton {
    /// A floating button named `label` with `icon` (a button that does nothing until it is a
    /// link or a submit).
    pub fn new(label: impl Into<String>, icon: Icon) -> FloatingButton {
        FloatingButton {
            label: label.into(),
            icon,
            extended: false,
            side: DockSide::End,
            href: None,
            submit: false,
            disabled: false,
            id: None,
            class: None,
        }
    }

    /// The label shows beside the icon.
    pub fn extended(mut self) -> FloatingButton {
        self.extended = true;
        self
    }

    /// The corner.
    pub fn side(mut self, side: DockSide) -> FloatingButton {
        self.side = side;
        self
    }

    /// The start corner (beside the side navigation from 900 px).
    pub fn start(self) -> FloatingButton {
        self.side(DockSide::Start)
    }

    /// Makes it a link (`a.fab`) to `href`.
    pub fn href(mut self, href: impl Into<String>) -> FloatingButton {
        self.href = Some(href.into());
        self
    }

    /// The button submits its form (`type="submit"`).
    pub fn submit(mut self) -> FloatingButton {
        self.submit = true;
        self
    }

    pub fn disabled(mut self) -> FloatingButton {
        self.disabled = true;
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> FloatingButton {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> FloatingButton {
        self.class = Some(class.into());
        self
    }
}

impl Render for FloatingButton {
    fn render(&self) -> Markup {
        let class = class_list(
            "fab",
            &[
                self.extended.then_some("extended"),
                self.side.class(),
                self.class.as_deref(),
            ],
        );
        // The text names the button when it shows; without it the label is the name and tooltip.
        let name = (!self.extended).then_some(self.label.as_str());
        let inside = html! {
            (icon(self.icon))
            @if self.extended { span { (self.label) } }
        };
        match &self.href {
            Some(href) => html! {
                a id=[self.id.as_deref()] class=(class) href=(href) aria-label=[name] title=[name]
                    aria-disabled=[self.disabled.then_some("true")]
                    tabindex=[self.disabled.then_some("-1")] { (inside) }
            },
            None => html! {
                button id=[self.id.as_deref()] class=(class)
                    type=(if self.submit { "submit" } else { "button" })
                    aria-label=[name] title=[name] disabled[self.disabled] { (inside) }
            },
        }
    }
}

/// A panel that stays in a corner of the window while the page scrolls: a named region
/// (`section.dock`). Its name is the page's `label`, or the built-in "Pinned panel" in the page's
/// language.
///
/// ```
/// use aba_kit::{Lang, ui::{Dock, DockSide}};
/// use maud::{Render, html};
///
/// let dock = Dock::new(Lang::English, html! { p { "x = 3" } }).label("Given values").render();
/// assert_eq!(dock.into_string(),
///     r#"<section class="dock" aria-label="Given values"><p>x = 3</p></section>"#);
/// ```
#[derive(Debug, Clone)]
pub struct Dock {
    lang: Lang,
    body: Markup,
    label: Option<String>,
    side: DockSide,
    id: Option<String>,
    class: Option<String>,
}

impl Dock {
    /// A dock holding `body`, its built-in name in `lang`.
    pub fn new(lang: Lang, body: impl Render) -> Dock {
        Dock {
            lang,
            body: body.render(),
            label: None,
            side: DockSide::End,
            id: None,
            class: None,
        }
    }

    /// The region's name for a screen reader.
    pub fn label(mut self, label: impl Into<String>) -> Dock {
        self.label = Some(label.into());
        self
    }

    /// The corner.
    pub fn side(mut self, side: DockSide) -> Dock {
        self.side = side;
        self
    }

    /// The start corner (beside the side navigation from 900 px).
    pub fn start(self) -> Dock {
        self.side(DockSide::Start)
    }

    pub fn id(mut self, id: impl Into<String>) -> Dock {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Dock {
        self.class = Some(class.into());
        self
    }
}

impl Render for Dock {
    fn render(&self) -> Markup {
        let class = class_list("dock", &[self.side.class(), self.class.as_deref()]);
        let name = match self.label.as_deref().filter(|name| !name.trim().is_empty()) {
            Some(name) => name,
            None => aba_core::texts(self.lang).widgets.dock_label,
        };
        html! {
            section id=[self.id.as_deref()] class=(class) aria-label=(name) { (self.body) }
        }
    }
}

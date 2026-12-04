//! Owner: flows (the 0.5.0 wave; docs/conventions.md, section 13). What a page says about its own
//! state: the spinner, the error box, the empty state and the message page (markup contract,
//! sections 1, 2 and 3). The notice moved to `notice.rs` in 0.5.0 (its path
//! `aba_kit::ui::Notice` is the same). Built-in texts come from
//! `aba_core::texts(lang)`, the table aba-ui reads, so both sides say the same words.

use aba_core::{Icon, Lang, texts};
use maud::{Markup, Render, html};

use super::button::Button;
use super::icon::icon;
use super::util::class_list;

// ---- spinner ----------------------------------------------------------------------------------

/// "Loading …" with a spinner (`div.loading[role=status]`): the built-in text of `lang`.
pub fn spinner(lang: Lang) -> Markup {
    spinner_text(texts(lang).existing.loading)
}

/// The spinner with the app's own text.
pub fn spinner_text(text: impl Render) -> Markup {
    html! {
        div class="loading" role="status" {
            span class="spinner" aria-hidden="true" {}
            span { (text) }
        }
    }
}

// ---- error box --------------------------------------------------------------------------------

/// An error in the page (`div.error-box[role=alert]`): the message with a warning sign, the
/// details as a list, a retry as a link (a page has no script to retry with) and whatever else
/// the app offers (a link to a page that exists).
///
/// ```
/// use aba_kit::{Lang, ui::ErrorBox};
/// use maud::Render;
///
/// let html = ErrorBox::new("The list could not be loaded.")
///     .retry(Lang::English, "/tasks")
///     .render()
///     .into_string();
/// assert!(html.contains(r#"<a class="btn" href="/tasks">"#) && html.contains("Try again"));
/// ```
#[derive(Debug, Clone)]
pub struct ErrorBox {
    message: String,
    details: Vec<String>,
    retry: Option<(String, String)>,
    extra: Option<Markup>,
    class: Option<String>,
}

impl ErrorBox {
    pub fn new(message: impl Into<String>) -> ErrorBox {
        ErrorBox {
            message: message.into(),
            details: Vec::new(),
            retry: None,
            extra: None,
            class: None,
        }
    }

    /// Lines under the message, often none.
    pub fn details<S: Into<String>>(mut self, lines: impl IntoIterator<Item = S>) -> ErrorBox {
        self.details = lines.into_iter().map(Into::into).collect();
        self
    }

    /// A "Try again" link (the built-in text of `lang`) to `href`, the page to load again.
    pub fn retry(self, lang: Lang, href: impl Into<String>) -> ErrorBox {
        self.retry_as(texts(lang).existing.retry, href)
    }

    /// The retry link with the app's own text.
    pub fn retry_as(mut self, label: impl Into<String>, href: impl Into<String>) -> ErrorBox {
        self.retry = Some((label.into(), href.into()));
        self
    }

    /// More content after the retry (a link to somewhere that works).
    pub fn extra(mut self, content: Markup) -> ErrorBox {
        self.extra = Some(content);
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> ErrorBox {
        self.class = Some(class.into());
        self
    }
}

impl Render for ErrorBox {
    fn render(&self) -> Markup {
        html! {
            div class=(class_list("error-box", &[self.class.as_deref()])) role="alert" {
                p class="error-title" {
                    (icon(Icon::Warning))
                    span { (self.message) }
                }
                @if !self.details.is_empty() {
                    ul class="error-details" {
                        @for line in &self.details { li { (line) } }
                    }
                }
                @if let Some((label, href)) = &self.retry {
                    (Button::new(label.as_str()).icon(Icon::Refresh).href(href.as_str()))
                }
                @if let Some(extra) = &self.extra { (extra) }
            }
        }
    }
}

/// An error box with a message only.
pub fn error_box(message: impl Into<String>) -> Markup {
    ErrorBox::new(message).render()
}

// ---- empty state ------------------------------------------------------------------------------

/// A list or page with nothing in it yet (`div.empty`): an icon, a title, a line, and the action
/// that fills it.
///
/// ```
/// use aba_kit::ui::{Button, EmptyState, Icon};
/// use maud::Render;
///
/// let html = EmptyState::new("No recipes yet")
///     .icon(Icon::Book)
///     .text("Add the first one with the plus.")
///     .action(Button::new("Add a recipe").primary().href("/new").render())
///     .render()
///     .into_string();
/// assert!(html.starts_with(r#"<div class="empty">"#) && html.contains(r#"href="/new""#));
/// ```
#[derive(Debug, Clone)]
pub struct EmptyState {
    title: String,
    text: Option<String>,
    icon: Option<Icon>,
    action: Option<Markup>,
    class: Option<String>,
}

impl EmptyState {
    pub fn new(title: impl Into<String>) -> EmptyState {
        EmptyState {
            title: title.into(),
            text: None,
            icon: None,
            action: None,
            class: None,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> EmptyState {
        self.text = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> EmptyState {
        self.icon = Some(icon);
        self
    }

    /// The action that fills the page (a link button).
    pub fn action(mut self, action: Markup) -> EmptyState {
        self.action = Some(action);
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> EmptyState {
        self.class = Some(class.into());
        self
    }
}

impl Render for EmptyState {
    fn render(&self) -> Markup {
        html! {
            div class=(class_list("empty", &[self.class.as_deref()])) {
                @if let Some(which) = self.icon { (icon(which)) }
                p class="empty-title" { (self.title) }
                @if let Some(text) = &self.text { p class="empty-text" { (text) } }
                @if let Some(action) = &self.action { (action) }
            }
        }
    }
}

// ---- message page -----------------------------------------------------------------------------

/// Which page this is: what the person asked for is not there, something broke, or it is not
/// theirs to see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    NotFound,
    Fault,
    NoAccess,
}

impl MessageKind {
    /// The class that follows `message-page`.
    pub const fn class(self) -> &'static str {
        match self {
            MessageKind::NotFound => "not-found",
            MessageKind::Fault => "fault",
            MessageKind::NoAccess => "no-access",
        }
    }

    /// Its icon: a magnifier, a warning sign, a person.
    pub const fn icon(self) -> Icon {
        match self {
            MessageKind::NotFound => Icon::Search,
            MessageKind::Fault => Icon::Warning,
            MessageKind::NoAccess => Icon::Person,
        }
    }
}

/// A page that is a heading, a sentence and a way out (`div.message-page.<kind>`): not found,
/// a fault, no access. The texts are built in (the language of the page); an app may say its own
/// words ([`MessagePage::title`], [`MessagePage::text`]) and lead somewhere else than `/`.
/// Since 0.5.0 it may offer a second way out ([`MessagePage::secondary`]) or none to the start
/// page ([`MessagePage::no_home`], for a page that is itself the start page), say more than one
/// sentence ([`MessagePage::extra`]) and draw another icon than the kind's
/// ([`MessagePage::icon`], an information page that is no fault).
///
/// Answer it with the status that fits: 404, 500 or 403; the page does not set one.
///
/// ```
/// use aba_kit::{Lang, ui::{Icon, MessageKind, MessagePage}};
/// use maud::{Render, html};
///
/// let html = MessagePage::new(Lang::English, MessageKind::NotFound).render().into_string();
/// assert!(html.contains("<h1>Not found</h1>") && html.contains("To the start page"));
///
/// // The start page itself, while it has nothing to show: no link to itself.
/// let off = MessagePage::new(Lang::English, MessageKind::NotFound)
///     .icon(Icon::Info)
///     .title("Personal data is off")
///     .text("This server keeps no personal data.")
///     .extra(html! { p class="hint" { "The app on the phone keeps every entry." } })
///     .no_home()
///     .render()
///     .into_string();
/// assert!(!off.contains("btn") && off.contains(r#"<p class="hint">"#));
/// ```
#[derive(Debug, Clone)]
pub struct MessagePage {
    lang: Lang,
    kind: MessageKind,
    title: Option<String>,
    text: Option<String>,
    home: String,
    home_label: Option<String>,
    no_home: bool,
    secondary: Option<(String, String)>,
    extra: Option<Markup>,
    icon: Option<Icon>,
}

impl MessagePage {
    pub fn new(lang: Lang, kind: MessageKind) -> MessagePage {
        MessagePage {
            lang,
            kind,
            title: None,
            text: None,
            home: "/".to_string(),
            home_label: None,
            no_home: false,
            secondary: None,
            extra: None,
            icon: None,
        }
    }

    /// No way out to the start page: for a page that is itself the start page (the link would
    /// lead to itself). Without a [`MessagePage::secondary`] the row of ways out is left out.
    pub fn no_home(mut self) -> MessagePage {
        self.no_home = true;
        self
    }

    /// A second way out after the start page's (`a.btn`, not primary): "Back to today" next to
    /// "Open on the server".
    pub fn secondary(mut self, href: impl Into<String>, label: impl Into<String>) -> MessagePage {
        self.secondary = Some((href.into(), label.into()));
        self
    }

    /// More content under the sentence (a second line, a list), as it is.
    pub fn extra(mut self, content: Markup) -> MessagePage {
        self.extra = Some(content);
        self
    }

    /// Another icon than the kind's (an information page that is no fault: [`Icon::Info`]).
    pub fn icon(mut self, which: Icon) -> MessagePage {
        self.icon = Some(which);
        self
    }

    /// The heading, instead of the built-in one.
    pub fn title(mut self, title: impl Into<String>) -> MessagePage {
        self.title = Some(title.into());
        self
    }

    /// The sentence, instead of the built-in one.
    pub fn text(mut self, text: impl Into<String>) -> MessagePage {
        self.text = Some(text.into());
        self
    }

    /// Where the way out leads (the start page, `/`, by default) and what it says.
    pub fn home(mut self, href: impl Into<String>, label: impl Into<String>) -> MessagePage {
        self.home = href.into();
        self.home_label = Some(label.into());
        self
    }
}

impl Render for MessagePage {
    fn render(&self) -> Markup {
        let t = texts(self.lang);
        let (title, text) = match self.kind {
            MessageKind::NotFound => (t.flows.not_found_title, t.flows.not_found_text),
            MessageKind::Fault => (t.flows.fault_title, t.flows.fault_text),
            MessageKind::NoAccess => (t.flows.no_access_title, t.flows.no_access_text),
        };
        let title = self.title.as_deref().unwrap_or(title);
        let text = self.text.as_deref().unwrap_or(text);
        let label = self.home_label.as_deref().unwrap_or(t.flows.to_start);
        let row = !self.no_home || self.secondary.is_some();
        html! {
            div class=(class_list("message-page", &[Some(self.kind.class())])) {
                (icon(self.icon.unwrap_or(self.kind.icon())))
                h1 { (title) }
                p { (text) }
                @if let Some(extra) = &self.extra { (extra) }
                @if row {
                    div class="btn-row" {
                        @if !self.no_home {
                            (Button::new(label).primary().href(self.home.as_str()))
                        }
                        @if let Some((href, label)) = &self.secondary {
                            (Button::new(label.as_str()).href(href.as_str()))
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spinner_speaks_the_pages_language() {
        assert!(spinner(Lang::English).into_string().contains("Loading …"));
        assert!(spinner(Lang::German).into_string().contains("Lädt …"));
    }

    #[test]
    fn an_error_box_without_a_retry_has_no_button() {
        let html = error_box("Not saved.").into_string();
        assert!(
            !html.contains("btn") && html.contains(r#"role="alert""#),
            "{html}"
        );
    }

    #[test]
    fn details_and_the_extra_follow_the_message_in_order() {
        let html = ErrorBox::new("Failed")
            .details(["One", "Two"])
            .retry_as("Again", "/x")
            .extra(html! { a href="/home" { "Home" } })
            .render()
            .into_string();
        let order = ["Failed", "<li>One</li>", "<li>Two</li>", "Again", "Home"];
        let mut at = 0;
        for part in order {
            let found = html[at..]
                .find(part)
                .unwrap_or_else(|| panic!("{part} in {html}"));
            at += found + part.len();
        }
    }

    #[test]
    fn an_empty_state_needs_only_a_title() {
        let html = EmptyState::new("Nothing").render().into_string();
        assert_eq!(
            html,
            r#"<div class="empty"><p class="empty-title">Nothing</p></div>"#
        );
    }

    #[test]
    fn a_message_page_can_say_its_own_words_and_lead_elsewhere() {
        let html = MessagePage::new(Lang::German, MessageKind::NoAccess)
            .title("Nur für Mitglieder")
            .text("Bitte melde dich an.")
            .home("/login", "Zur Anmeldung")
            .render()
            .into_string();
        assert!(html.contains("<h1>Nur für Mitglieder</h1>"), "{html}");
        assert!(
            html.contains(r#"href="/login""#) && html.contains("Zur Anmeldung"),
            "{html}"
        );
        assert!(html.contains("no-access"), "{html}");
    }

    #[test]
    fn every_message_kind_has_built_in_words_in_both_languages() {
        for lang in Lang::ALL {
            for kind in [
                MessageKind::NotFound,
                MessageKind::Fault,
                MessageKind::NoAccess,
            ] {
                let html = MessagePage::new(lang, kind).render().into_string();
                assert!(html.contains("<h1>") && html.contains("<p>"), "{html}");
                assert!(html.contains(texts(lang).flows.to_start), "{html}");
            }
        }
    }
}

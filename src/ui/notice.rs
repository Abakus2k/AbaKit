//! Owner: blocks (the 0.5.0 wave; docs/conventions.md, section 13). The notice (markup contract,
//! section 2): an inline note with a kind, an icon, an optional title, the text and actions.
//! Moved here from `feedback.rs` in 0.5.0, unchanged.

use aba_core::Icon;
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::{class_list, rendered};

// ---- notice -----------------------------------------------------------------------------------

/// What a notice is about.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NoticeKind {
    #[default]
    Info,
    Ok,
    Warn,
    Error,
}

impl NoticeKind {
    /// The class that follows `notice`.
    pub const fn class(self) -> &'static str {
        match self {
            NoticeKind::Info => "info",
            NoticeKind::Ok => "ok",
            NoticeKind::Warn => "warn",
            NoticeKind::Error => "error",
        }
    }

    /// Its icon: a speech bubble, a check, a warning sign (twice: a warning and an error differ
    /// by colour and by their words).
    pub const fn icon(self) -> Icon {
        match self {
            NoticeKind::Info => Icon::MessageCircle,
            NoticeKind::Ok => Icon::Check,
            NoticeKind::Warn | NoticeKind::Error => Icon::Warning,
        }
    }
}

/// A notice (`div.notice.<kind>`): an icon, an optional title, the text and optional actions.
/// Static by default, as a page's own text is; [`Notice::announced`] makes it a live region
/// (`role="status"`, or `role="alert"` for an error) for one that appears after the page loaded.
///
/// ```
/// use aba_kit::ui::{Notice, NoticeKind};
/// use maud::Render;
///
/// let html = Notice::new(NoticeKind::Error, "Not saved.").announced().render().into_string();
/// assert!(html.starts_with(r#"<div class="notice error" role="alert">"#));
/// ```
#[derive(Debug, Clone)]
pub struct Notice {
    kind: NoticeKind,
    title: Option<String>,
    text: Markup,
    actions: Option<Markup>,
    announced: bool,
    class: Option<String>,
}

impl Notice {
    /// A notice of `kind` with `text` (one paragraph; the app's own words or markup).
    pub fn new(kind: NoticeKind, text: impl Render) -> Notice {
        Notice {
            kind,
            title: None,
            text: rendered(text),
            actions: None,
            announced: false,
            class: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Notice {
        self.title = Some(title.into());
        self
    }

    /// Buttons or links beside the text (`div.notice-actions`).
    pub fn actions(mut self, actions: Markup) -> Notice {
        self.actions = Some(actions);
        self
    }

    /// A live region: a screen reader says it when it appears.
    pub fn announced(mut self) -> Notice {
        self.announced = true;
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Notice {
        self.class = Some(class.into());
        self
    }
}

impl Render for Notice {
    fn render(&self) -> Markup {
        let role = self.announced.then_some(match self.kind {
            NoticeKind::Error => "alert",
            _ => "status",
        });
        let class = class_list("notice", &[Some(self.kind.class()), self.class.as_deref()]);
        html! {
            div class=(class) role=[role] {
                (icon(self.kind.icon()))
                div class="notice-body" {
                    @if let Some(title) = &self.title { p class="notice-title" { (title) } }
                    p { (self.text) }
                }
                @if let Some(actions) = &self.actions {
                    div class="notice-actions" { (actions) }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_is_static_unless_announced() {
        let quiet = Notice::new(NoticeKind::Warn, "x").render().into_string();
        assert!(!quiet.contains("role"), "{quiet}");
        for (kind, role) in [
            (NoticeKind::Info, "status"),
            (NoticeKind::Ok, "status"),
            (NoticeKind::Warn, "status"),
            (NoticeKind::Error, "alert"),
        ] {
            let html = Notice::new(kind, "x").announced().render().into_string();
            assert!(html.contains(&format!(r#"role="{role}""#)), "{html}");
        }
    }
}

//! Owner: W3. A message page: not found, fault, no access. The whole page says one thing and
//! offers one way on (to the start page by default).
//!
//! Markup: docs/markup-contract.md, section 3 (MessagePage; fixtures `flows/message-not-found`,
//! `flows/message-fault`, `flows/message-no-access`). aba-kit's maud twin (W4) renders the same
//! markup with the same texts and icons.

use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::text_or;

/// What the page says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessageKind {
    /// The address leads nowhere (404).
    #[default]
    NotFound,
    /// The app failed (500, a broken answer).
    Fault,
    /// The person may not see it (403).
    NoAccess,
}

impl MessageKind {
    pub const ALL: [MessageKind; 3] = [
        MessageKind::NotFound,
        MessageKind::Fault,
        MessageKind::NoAccess,
    ];

    /// The class next to `message-page`: `not-found`, `fault`, `no-access`.
    pub const fn class(self) -> &'static str {
        match self {
            MessageKind::NotFound => "not-found",
            MessageKind::Fault => "fault",
            MessageKind::NoAccess => "no-access",
        }
    }

    /// The icon above the heading (the maud twin draws the same).
    pub const fn icon(self) -> Icon {
        match self {
            MessageKind::NotFound => Icon::Search,
            MessageKind::Fault => Icon::Warning,
            MessageKind::NoAccess => Icon::Person,
        }
    }

    /// The built-in heading and line.
    pub fn texts(self, t: &'static aba_core::Texts) -> (&'static str, &'static str) {
        let f = t.flows;
        match self {
            MessageKind::NotFound => (f.not_found_title, f.not_found_text),
            MessageKind::Fault => (f.fault_title, f.fault_text),
            MessageKind::NoAccess => (f.no_access_title, f.no_access_text),
        }
    }
}

/// A page that only says something: a heading, a line and a link on (the start page). For the
/// app's own 404 route, a page that failed, a page the person may not open.
#[component]
pub fn MessagePage(
    #[prop(optional)] kind: MessageKind,
    /// The heading; the kind's built-in one by default.
    #[prop(optional, into)]
    title: MaybeProp<String>,
    /// The line under it; the kind's built-in one by default.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    /// Where the link leads: `/` by default.
    #[prop(optional, into)]
    href: MaybeProp<String>,
    /// The link's text: "To the start page" by default.
    #[prop(optional, into)]
    link_label: MaybeProp<String>,
    /// More actions after the link (a retry button), in the same row.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let title = match kind {
        MessageKind::NotFound => text_or(title, |t| t.flows.not_found_title),
        MessageKind::Fault => text_or(title, |t| t.flows.fault_title),
        MessageKind::NoAccess => text_or(title, |t| t.flows.no_access_title),
    };
    let line = match kind {
        MessageKind::NotFound => text_or(text, |t| t.flows.not_found_text),
        MessageKind::Fault => text_or(text, |t| t.flows.fault_text),
        MessageKind::NoAccess => text_or(text, |t| t.flows.no_access_text),
    };
    let link = text_or(link_label, |t| t.flows.to_start);
    let href = move || href.get().unwrap_or_else(|| "/".to_string());
    view! {
        <div class=format!("message-page {}", kind.class())>
            {icon(kind.icon())}
            <h1>{move || title.get()}</h1>
            <p>{move || line.get()}</p>
            <div class="btn-row">
                <a class="btn primary" href=href>
                    <span>{move || link.get()}</span>
                </a>
                {children.map(|c| c())}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_its_class_icon_and_texts() {
        let classes: Vec<&str> = MessageKind::ALL.iter().map(|k| k.class()).collect();
        assert_eq!(classes, ["not-found", "fault", "no-access"]);
        for kind in MessageKind::ALL {
            let (en_title, en_text) = kind.texts(aba_core::texts(aba_core::Lang::English));
            let (de_title, de_text) = kind.texts(aba_core::texts(aba_core::Lang::German));
            assert!(!en_title.is_empty() && !en_text.is_empty());
            assert_ne!(en_title, de_title);
            assert_ne!(en_text, de_text);
        }
        assert_eq!(MessageKind::Fault.icon(), Icon::Warning);
    }
}

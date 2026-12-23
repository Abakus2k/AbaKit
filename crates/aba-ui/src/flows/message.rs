//! A message page: not found, fault, no access. The whole page says
//! one thing and offers one way on (to the start page by default), a second way (0.5.0:
//! `secondary_href` and `secondary_label`), or none (`no_home`, for a page that is itself the
//! start page); more than one sentence goes into `extra`, and `icon` draws another icon than the
//! kind's (an information page that is no fault).
//!
//! Markup: docs/markup-contract.md, section 3 (MessagePage; fixtures `flows/message-not-found`,
//! `flows/message-fault`, `flows/message-no-access`, `flows/message-secondary`,
//! `flows/message-no-home-extra`). aba-kit's maud twin renders the same markup with the same
//! texts and icons.

use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::uilog::told;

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

/// Whether a message page has a row of ways out: the start page's link, a second link or the
/// app's own actions. Without any (`no_home` and nothing else) the row is left out.
fn message_has_row(home: bool, secondary: bool, actions: bool) -> bool {
    home || secondary || actions
}

/// A page that only says something: a heading, a line and a link on (the start page). For the
/// app's own 404 route, a page that failed, a page the person may not open. When it is shown, the
/// usage log notes a refusal for [`MessageKind::NoAccess`] and an error for the others (0.13.0).
///
/// ```ignore
/// <MessagePage kind=MessageKind::NotFound icon=Icon::Info title="Personal data is off"
///     text="This server keeps no personal data." no_home=true
///     extra=|| view! { <p class="hint">"The app on the phone keeps every entry."</p> } />
/// <MessagePage kind=MessageKind::NoAccess secondary_href="/today" secondary_label="Back to today" />
/// ```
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
    /// No link to the start page: for a page that is itself the start page (it would lead to
    /// itself). Without a second link and without actions the row of ways out is left out.
    #[prop(optional)]
    no_home: bool,
    /// A second way out after the start page's (`a.btn`, not primary), with `secondary_label`;
    /// shown while both are set.
    #[prop(optional, into)]
    secondary_href: MaybeProp<String>,
    /// The second link's text.
    #[prop(optional, into)]
    secondary_label: MaybeProp<String>,
    /// Another icon than the kind's (an information page that is no fault: `Icon::Info`).
    #[prop(optional)]
    icon: Option<Icon>,
    /// More content under the line (a second sentence, a list), as it is.
    #[prop(optional, into)]
    extra: Option<ViewFn>,
    /// More actions after the links (a retry button), in the same row.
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
    let secondary = move || {
        let (Some(to), Some(label)) = (secondary_href.get(), secondary_label.get()) else {
            return None;
        };
        Some(view! {
            <a class="btn" href=to>
                <span>{label}</span>
            </a>
        })
    };
    let has_secondary =
        secondary_href.get_untracked().is_some() && secondary_label.get_untracked().is_some();
    let actions = children.map(|c| c());
    let row = message_has_row(!no_home, has_secondary, actions.is_some()).then(|| {
        let home = (!no_home).then(|| {
            view! {
                <a class="btn primary" href=href>
                    <span>{move || link.get()}</span>
                </a>
            }
        });
        view! { <div class="btn-row">{home}{secondary}{actions}</div> }
    });
    let at = told::At::new();
    if at.listens() {
        told::shown(told::message_note(kind), move || at.get());
    }
    view! {
        <div class=format!("message-page {}", kind.class()) node_ref=at>
            {icon_of(icon.unwrap_or(kind.icon()))}
            <h1>{move || title.get()}</h1>
            <p>{move || line.get()}</p>
            {extra.map(|extra| extra.run())}
            {row}
        </div>
    }
}

/// The icon drawing (a name of its own: the component's `icon` prop shadows [`icon`]).
fn icon_of(which: Icon) -> AnyView {
    icon(which).into_any()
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

    #[test]
    fn the_row_of_ways_out_is_left_out_only_when_it_would_be_empty() {
        assert!(message_has_row(true, false, false));
        assert!(message_has_row(false, true, false));
        assert!(message_has_row(false, false, true));
        assert!(
            !message_has_row(false, false, false),
            "no_home and nothing else"
        );
    }
}

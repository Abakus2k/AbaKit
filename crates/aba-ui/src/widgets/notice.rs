//! Owner: W2. An inline note with a kind (info, ok, warn, error) and actions.
//!
//! Markup: docs/markup-contract.md, section 2 (Notice): `div.notice.<kind> > ICON +
//! div.notice-body (p.notice-title?, p, more) + div.notice-actions?`. A notice is static by
//! default (it is in the page when the page is read); one that appears while the person is on the
//! page is announced: `role="status"`, or `role="alert"` for an error.

use leptos::prelude::*;

use super::common::class_attr;
use crate::icon::{Icon, icon as draw};

/// What a notice says about itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoticeKind {
    /// Something worth knowing.
    #[default]
    Info,
    /// It worked, or it is fine.
    Ok,
    /// Take care: the thing still works.
    Warn,
    /// It did not work.
    Error,
}

impl NoticeKind {
    /// The class that goes with `.notice`.
    pub const fn class(self) -> &'static str {
        match self {
            NoticeKind::Info => "info",
            NoticeKind::Ok => "ok",
            NoticeKind::Warn => "warn",
            NoticeKind::Error => "error",
        }
    }

    /// The icon that goes with the kind, so the kind is never told by colour alone.
    pub const fn icon(self) -> Icon {
        match self {
            NoticeKind::Info => Icon::MessageCircle,
            NoticeKind::Ok => Icon::Check,
            NoticeKind::Warn | NoticeKind::Error => Icon::Warning,
        }
    }

    /// The live region role of an announced notice: `alert` for an error, `status` otherwise.
    pub const fn role(self) -> &'static str {
        match self {
            NoticeKind::Error => "alert",
            _ => "status",
        }
    }
}

/// An inline note: a kind, an optional title, a line of text, more content and actions.
///
/// ```ignore
/// <Notice kind=NoticeKind::Warn title="Offline copy" text="Changes are kept on this device."
///     actions=|| view! { <Button label="Reload" /> } />
/// <Notice kind=NoticeKind::Error text="Not saved." announce=true />
/// ```
#[component]
pub fn Notice(
    #[prop(optional)] kind: NoticeKind,
    #[prop(optional, into)] title: MaybeProp<String>,
    /// The note's line of text.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    /// Announce it to a screen reader when it appears (`role="status"`, `"alert"` for an error).
    /// Leave it off for a notice that is in the page from the start.
    #[prop(optional)]
    announce: bool,
    /// Another icon than the kind's.
    #[prop(optional)]
    icon: Option<Icon>,
    /// More content in the body, below the text (a list, a link).
    #[prop(optional)]
    children: Option<Children>,
    /// Buttons or links at the end: a closure that builds them.
    #[prop(optional, into)]
    actions: Option<ViewFn>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let own = format!("notice {}", kind.class());
    view! {
        <div class=class_attr(own, class) role=announce.then(|| kind.role())>
            {draw(icon.unwrap_or(kind.icon()))}
            <div class="notice-body">
                {move || title.get().map(|line| view! { <p class="notice-title">{line}</p> })}
                {move || text.get().map(|line| view! { <p>{line}</p> })}
                {children.map(|children| children())}
            </div>
            {actions.map(|actions| view! { <div class="notice-actions">{actions.run()}</div> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_is_an_alert_and_the_rest_are_status() {
        assert_eq!(NoticeKind::Error.role(), "alert");
        for kind in [NoticeKind::Info, NoticeKind::Ok, NoticeKind::Warn] {
            assert_eq!(kind.role(), "status");
        }
    }

    #[test]
    fn every_kind_has_a_class_and_an_icon() {
        let classes: Vec<_> = [
            NoticeKind::Info,
            NoticeKind::Ok,
            NoticeKind::Warn,
            NoticeKind::Error,
        ]
        .map(NoticeKind::class)
        .to_vec();
        assert_eq!(classes, ["info", "ok", "warn", "error"]);
        assert_eq!(NoticeKind::Ok.icon(), Icon::Check);
    }
}

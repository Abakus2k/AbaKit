//! Owner: choice (the 0.5.0 wave; docs/conventions.md, section 13). The badge (markup contract,
//! section 2): a short word in a pill. Moved here from `blocks.rs` in 0.5.0, unchanged.

use aba_core::Icon;
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::class_list;

// ---- badge ------------------------------------------------------------------------------------

/// What a badge says about its subject.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BadgeKind {
    #[default]
    Neutral,
    Ok,
    Warn,
    Danger,
    Info,
}

impl BadgeKind {
    /// The class that follows `badge` (none for the neutral one).
    pub const fn class(self) -> Option<&'static str> {
        match self {
            BadgeKind::Neutral => None,
            BadgeKind::Ok => Some("ok"),
            BadgeKind::Warn => Some("warn"),
            BadgeKind::Danger => Some("danger"),
            BadgeKind::Info => Some("info"),
        }
    }
}

/// A short word in a pill (`span.badge`), with an optional icon before it. Colour is never the
/// only sign: the word says it too.
///
/// ```
/// use aba_kit::ui::{BadgeKind, Icon, badge};
///
/// assert_eq!(badge(BadgeKind::Neutral, None, "New").into_string(), r#"<span class="badge">New</span>"#);
/// let done = badge(BadgeKind::Ok, Some(Icon::Check), "Done").into_string();
/// assert!(done.starts_with(r#"<span class="badge ok"><svg"#) && done.ends_with("Done</span>"));
/// ```
pub fn badge(kind: BadgeKind, icon_before: Option<Icon>, text: impl Render) -> Markup {
    html! {
        span class=(class_list("badge", &[kind.class()])) {
            @if let Some(which) = icon_before { (icon(which)) " " }
            (text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_badge_kind_has_its_class() {
        for (kind, class) in [
            (BadgeKind::Ok, "badge ok"),
            (BadgeKind::Warn, "badge warn"),
            (BadgeKind::Danger, "badge danger"),
            (BadgeKind::Info, "badge info"),
        ] {
            assert!(badge(kind, None, "x").into_string().contains(class));
        }
    }
}

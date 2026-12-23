//! The badge (markup contract,
//! section 2): a short word in a pill. Moved here from `blocks.rs` in 0.5.0; [`badge`] is
//! unchanged, and the builder [`Badge`] (0.5.0) adds a tooltip (`title`) and a layout class.

use aba_core::Icon;
use aba_core::kept::kept_words;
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
    Badge::new(text).kind(kind).icon_opt(icon_before).render()
}

/// A badge with more than [`badge`] takes (0.5.0): a tooltip ([`Badge::title`]: what the word
/// or number means) and the app's layout class, beside the kind and the icon. The same markup as
/// [`badge`] and aba-ui's `Badge`.
///
/// ```
/// use aba_kit::ui::{Badge, BadgeKind};
/// use maud::Render;
///
/// let score = Badge::new("72").kind(BadgeKind::Info).title("Health score from 0 to 100");
/// assert_eq!(
///     score.render().into_string(),
///     r#"<span class="badge info" title="Health score from 0 to 100">72</span>"#
/// );
/// ```
#[derive(Debug, Clone)]
pub struct Badge {
    text: Markup,
    kind: BadgeKind,
    icon: Option<Icon>,
    title: Option<String>,
    class: Option<String>,
    breaks: bool,
    widest_of: Vec<String>,
}

impl Badge {
    /// A neutral badge saying `text`.
    pub fn new(text: impl Render) -> Badge {
        Badge {
            text: text.render(),
            kind: BadgeKind::Neutral,
            icon: None,
            title: None,
            class: None,
            breaks: false,
            widest_of: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: BadgeKind) -> Badge {
        self.kind = kind;
        self
    }

    /// An icon before the text.
    pub fn icon(self, icon: Icon) -> Badge {
        self.icon_opt(Some(icon))
    }

    fn icon_opt(mut self, icon: Option<Icon>) -> Badge {
        self.icon = icon;
        self
    }

    /// A tooltip (`title`): what the word or number means. Only a pointer shows it; what a
    /// person must know belongs in the text.
    pub fn title(mut self, title: impl Into<String>) -> Badge {
        self.title = Some(title.into());
        self
    }

    /// Extra classes of the app, for layout only (a margin), never to restyle.
    pub fn class(mut self, class: impl Into<String>) -> Badge {
        self.class = Some(class.into());
        self
    }

    /// The text may hold one word wider than the badge's place (an address, an e-mail, a long
    /// tag; 0.5.2): it breaks anywhere (`.badge.breaks`) instead of being cut at the badge's
    /// edge. In an app's own flex row such a badge can be squeezed to a few letters per line,
    /// so the default keeps its words whole.
    pub fn breaks(mut self) -> Badge {
        self.breaks = true;
        self
    }

    /// Every word the badge can say: it is as wide and high as the widest, the present word
    /// centred, as aba-ui's `widest_of`. Empty and blank words are skipped; without a word the
    /// badge is drawn as without this call.
    ///
    /// ```
    /// use aba_kit::ui::Badge;
    /// use maud::Render;
    ///
    /// let state = Badge::new("ok").widest_of(["ok", "caution"]).render().into_string();
    /// assert!(state.contains(r#"<span class="kept-size" aria-hidden="true">caution</span>"#));
    /// assert!(state.contains(r#"<span class="kept-now">ok</span>"#));
    /// ```
    pub fn widest_of(mut self, words: impl IntoIterator<Item = impl Into<String>>) -> Badge {
        self.widest_of = kept_words(words);
        self
    }
}

impl Render for Badge {
    fn render(&self) -> Markup {
        html! {
            span class=(class_list(
                "badge",
                &[self.kind.class(), self.breaks.then_some("breaks"), self.class.as_deref()],
            ))
                title=[self.title.as_deref()] {
                @if let Some(which) = self.icon { (icon(which)) " " }
                @if self.widest_of.is_empty() {
                    (self.text)
                } @else {
                    span class="kept" {
                        (kept_sizes(&self.widest_of)) span class="kept-now" { (self.text) }
                    }
                }
            }
        }
    }
}

/// The hidden words of a kept place (`widest_of`) of a badge or a button.
pub(crate) fn kept_sizes(words: &[String]) -> Markup {
    html! {
        @for word in words { span class="kept-size" aria-hidden="true" { (word) } }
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

    #[test]
    fn the_builder_draws_what_the_function_draws_and_a_title() {
        for (kind, icon_before) in [
            (BadgeKind::Neutral, None),
            (BadgeKind::Ok, Some(Icon::Check)),
            (BadgeKind::Danger, Some(Icon::Warning)),
        ] {
            let mut built = Badge::new("Done").kind(kind);
            if let Some(which) = icon_before {
                built = built.icon(which);
            }
            assert_eq!(
                built.render().into_string(),
                badge(kind, icon_before, "Done").into_string()
            );
        }
        let titled = Badge::new("72")
            .title("Score from 0 to 100")
            .class("wide")
            .render()
            .into_string();
        assert_eq!(
            titled,
            r#"<span class="badge wide" title="Score from 0 to 100">72</span>"#
        );
    }
}

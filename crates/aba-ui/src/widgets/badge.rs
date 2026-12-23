//! A badge: a short status word, with a kind and an optional icon.
//!
//! Markup: docs/markup-contract.md, section 2 (Badge): `span.badge` plus a kind class (`ok`,
//! `warn`, `danger`, `info`), an optional icon before the text; several in `div.badges`. The kind
//! is never told by colour alone: the word says it, and an icon can too. A `title` (0.5.0) is the
//! badge's tooltip.
//!
//! `widest_of` keeps the room of the widest of the words the badge can say, so a status that changes
//! moves nothing around it: the words lie hidden under the shown one (in `span.kept`, each in a
//! `span.kept-size`, the shown one in `span.kept-now`), all in one grid place, the present one
//! centred. A screen reader has only the present one. A word that is not in the list and is wider is shown whole and takes its room. A
//! badge's icons all have one size.

use aba_core::kept::kept_words;
use leptos::prelude::*;

use super::common::class_attr;
use crate::icon::{Icon, icon as draw};

/// What a badge says about itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeKind {
    /// A plain word.
    #[default]
    Default,
    /// Fine, done.
    Ok,
    /// Take care.
    Warn,
    /// Wrong, late, over.
    Danger,
    /// Something to know.
    Info,
}

impl BadgeKind {
    /// The class that goes with `.badge`; empty for the plain badge.
    pub const fn class(self) -> &'static str {
        match self {
            BadgeKind::Default => "",
            BadgeKind::Ok => "ok",
            BadgeKind::Warn => "warn",
            BadgeKind::Danger => "danger",
            BadgeKind::Info => "info",
        }
    }
}

/// A short status word in a pill.
///
/// ```ignore
/// <Badge>"New"</Badge>
/// <Badge kind=BadgeKind::Ok icon=Icon::Check>"Done"</Badge>
/// <Badge title="Health score from 0 to 100">"72"</Badge>
/// <Badge breaks=true>{address}</Badge>
/// // The room of the widest word, whatever it says now:
/// <Badge kind=kind widest_of=vec!["ok".into(), "caution".into(), "warning".into()]>{word}</Badge>
/// ```
#[component]
pub fn Badge(
    #[prop(optional)] kind: BadgeKind,
    #[prop(optional)] icon: Option<Icon>,
    children: Children,
    /// A tooltip (`title`, 0.5.0): what the word or number means ("Health score from 0 to
    /// 100"). Only a pointer shows it; what a person must know belongs in the text.
    #[prop(optional, into)]
    title: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
    /// The text may hold one word wider than the badge's place (an address, an e-mail, a long
    /// tag; 0.5.2): it breaks anywhere (`.badge.breaks`) instead of being cut at the badge's
    /// edge. In an app's own flex row such a badge can be squeezed to a few letters per line,
    /// so the default keeps its words whole.
    #[prop(optional)]
    breaks: bool,
    /// Every word the badge can say: it is as wide and high as the widest, the present word
    /// centred. Empty and blank words are skipped; without a word the badge is drawn as it is
    /// without the prop. Whether it keeps room is decided when the badge is made (its children are
    /// built once); the words follow the signal, so a language switch resizes it.
    #[prop(optional, into)]
    widest_of: Signal<Vec<String>>,
) -> impl IntoView {
    let mut own = match kind.class() {
        "" => "badge".to_string(),
        kind => format!("badge {kind}"),
    };
    if breaks {
        own.push_str(" breaks");
    }
    let words = Memo::new(move |_| kept_words(widest_of.get()));
    let text = if words.with_untracked(Vec::is_empty) {
        children()
    } else {
        view! {
            <span class="kept">
                {kept_sizes(words)}<span class="kept-now">{children()}</span>
            </span>
        }
        .into_any()
    };
    view! { <span class=class_attr(own, class) title=move || title.get()>{icon.map(draw)} {text}</span> }
}

/// The hidden words that keep the room of a [`Badge`] and a `Button` with `widest_of`: each in a
/// `span.kept-size` of the kept place, out of the accessibility tree.
pub(crate) fn kept_sizes(words: Memo<Vec<String>>) -> impl IntoView {
    move || {
        words
            .get()
            .into_iter()
            .map(|word| view! { <span class="kept-size" aria-hidden="true">{word}</span> })
            .collect_view()
    }
}

/// Several badges in a row that wraps.
#[component]
pub fn Badges(
    children: Children,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! { <div class=class_attr("badges", class)>{children()}</div> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_has_its_class() {
        assert_eq!(BadgeKind::Default.class(), "");
        assert_eq!(BadgeKind::Danger.class(), "danger");
    }
}

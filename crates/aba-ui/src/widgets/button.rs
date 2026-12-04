//! Owner: W2. Buttons: a button, an icon-only button and a link that looks like a button.
//!
//! Markup: docs/markup-contract.md, section 2 (Button, IconButton, LinkButton). The classes are
//! `.btn` with a kind (`primary`, `danger`, `ghost`, `danger-text`) and a size (`big`), and
//! `.icon-btn`, all in `assets/theme/30-blocks.css`.
//!
//! - [`Button`]: the label in a `span`, an optional icon before it. While `busy` it is disabled,
//!   says so (`aria-busy`) and shows a small spinner in place of the icon. With `pressed` it is a
//!   toggle (`aria-pressed`). `aria_label` (0.5.0) gives it a longer accessible name than its
//!   text ("Replace Tomato soup" for a row's "Replace"), written only when it differs from the
//!   text; `title` a tooltip.
//! - [`IconButton`]: only an icon; the name is `aria-label` and the same text is the tooltip.
//! - [`LinkButton`]: an `<a href>` that looks like a button, for going somewhere. Its `on_click`
//!   (0.5.0) runs before the navigation and does not stop it (a link that closes its sheet
//!   first); it takes `aria_label` and `title` as a `Button` does.

use leptos::prelude::*;

use super::common::class_attr;
use crate::icon::{Icon, icon as draw};

/// How a button looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonKind {
    /// The plain bordered button.
    #[default]
    Default,
    /// The main action of a page or a form.
    Primary,
    /// An action that deletes or cannot be undone.
    Danger,
    /// No border or fill, in the accent colour: a quiet action.
    Ghost,
    /// No border or fill, in the danger colour.
    DangerText,
}

impl ButtonKind {
    /// The class that goes with `.btn`; empty for the plain button.
    pub const fn class(self) -> &'static str {
        match self {
            ButtonKind::Default => "",
            ButtonKind::Primary => "primary",
            ButtonKind::Danger => "danger",
            ButtonKind::Ghost => "ghost",
            ButtonKind::DangerText => "danger-text",
        }
    }
}

/// How large a button is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    /// 44 px high, as wide as its content.
    #[default]
    Normal,
    /// 52 px high and as wide as its container: the one action of a form.
    Big,
}

impl ButtonSize {
    /// The class that goes with `.btn`; empty for the normal size.
    pub const fn class(self) -> &'static str {
        match self {
            ButtonSize::Normal => "",
            ButtonSize::Big => "big",
        }
    }
}

/// `btn` and the kind and size classes, in the order the markup contract writes them.
fn btn_classes(kind: ButtonKind, size: ButtonSize) -> String {
    ["btn", kind.class(), size.class()]
        .into_iter()
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The `aria-label` of a control with a visible text: the app's name for it, or none when there
/// is none or it says the same as the text (the text names the control then).
pub(crate) fn name_beyond_text(name: Option<String>, text: &str) -> Option<String> {
    name.filter(|name| !name.trim().is_empty() && name != text)
}

/// A button with a text label.
///
/// ```ignore
/// <Button label="Save" kind=ButtonKind::Primary icon=Icon::Check busy=saving on_click=save />
/// <Button label="Bold" pressed=bold on_click=toggle_bold />
/// <Button label="Replace" aria_label="Replace Tomato soup" title="Put another dish here" />
/// ```
#[component]
pub fn Button(
    /// The button's text (and its accessible name, unless `aria_label` gives another).
    #[prop(into)]
    label: Signal<String>,
    #[prop(optional)] kind: ButtonKind,
    #[prop(optional)] size: ButtonSize,
    /// An icon before the label.
    #[prop(optional)]
    icon: Option<Icon>,
    /// `type="submit"`: the button sends its form (`type="button"` otherwise).
    #[prop(optional)]
    submit: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// The action runs: the button is disabled, `aria-busy`, and a small spinner replaces the icon.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// A toggle: `aria-pressed` with this value. Without it the button is no toggle.
    #[prop(optional, into)]
    pressed: MaybeProp<bool>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    /// The accessible name when the text alone does not say enough (0.5.0): a row's "Replace"
    /// that names its item, "Replace Tomato soup". It should start with the visible text (what a
    /// person says to a speech input). Written as `aria-label` only when it differs from `label`.
    #[prop(optional, into)]
    aria_label: MaybeProp<String>,
    /// A tooltip (`title`, 0.5.0): more about what the button does. Not a name; a touch screen
    /// never shows it.
    #[prop(optional, into)]
    title: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let lead = move || {
        if busy.get() {
            Some(view! { <span class="spinner small" aria-hidden="true"></span> }.into_any())
        } else {
            icon.map(|which| draw(which).into_any())
        }
    };
    view! {
        <button
            id=move || id.get()
            class=class_attr(btn_classes(kind, size), class)
            type=if submit { "submit" } else { "button" }
            aria-label=move || name_beyond_text(aria_label.get(), &label.get())
            title=move || title.get()
            disabled=move || disabled.get() || busy.get()
            aria-busy=move || busy.get().then_some("true")
            aria-pressed=move || pressed.get().map(|on| on.to_string())
            on:click=move |_| {
                if let Some(callback) = on_click {
                    callback.run(());
                }
            }
        >
            {lead}
            <span>{move || label.get()}</span>
        </button>
    }
}

/// A button that shows only an icon. `label` is its accessible name and its tooltip.
///
/// ```ignore
/// <IconButton icon=Icon::Edit label="Edit" on_click=edit />
/// ```
#[component]
pub fn IconButton(
    icon: Icon,
    /// The accessible name (`aria-label`) and the same text as the tooltip (`title`).
    #[prop(into)]
    label: Signal<String>,
    #[prop(optional)] submit: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// A toggle: `aria-pressed` with this value.
    #[prop(optional, into)]
    pressed: MaybeProp<bool>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <button
            id=move || id.get()
            class=class_attr("icon-btn", class)
            type=if submit { "submit" } else { "button" }
            aria-label=move || label.get()
            title=move || label.get()
            disabled=move || disabled.get()
            aria-pressed=move || pressed.get().map(|on| on.to_string())
            on:click=move |_| {
                if let Some(callback) = on_click {
                    callback.run(());
                }
            }
        >
            {draw(icon)}
        </button>
    }
}

/// A link that looks like a button: it goes somewhere (`href`) where a [`Button`] does something.
///
/// ```ignore
/// <LinkButton href="/recipes" label="All recipes" kind=ButtonKind::Ghost icon=Icon::ChevronRight />
/// <LinkButton href="/plan" label="To the plan" on_click=Callback::new(move |()| open.set(false)) />
/// ```
#[component]
pub fn LinkButton(
    #[prop(into)] href: Signal<String>,
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] kind: ButtonKind,
    #[prop(optional)] size: ButtonSize,
    #[prop(optional)] icon: Option<Icon>,
    /// Opens in a new tab (`target="_blank"`, `rel="noopener noreferrer"`).
    #[prop(optional)]
    external: bool,
    /// Runs on a click (a tap, Enter), before the browser or the router follows the link; it
    /// does not stop the navigation (0.5.0). For what must happen on the way: close the sheet the
    /// link sits in, remember where the person came from.
    #[prop(optional)]
    on_click: Option<Callback<()>>,
    /// The accessible name when the text alone does not say enough (0.5.0), as on [`Button`];
    /// written only when it differs from `label`.
    #[prop(optional, into)]
    aria_label: MaybeProp<String>,
    /// A tooltip (`title`, 0.5.0).
    #[prop(optional, into)]
    title: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <a
            id=move || id.get()
            class=class_attr(btn_classes(kind, size), class)
            href=move || href.get()
            target=external.then_some("_blank")
            rel=external.then_some("noopener noreferrer")
            aria-label=move || name_beyond_text(aria_label.get(), &label.get())
            title=move || title.get()
            on:click=move |_| {
                if let Some(callback) = on_click {
                    callback.run(());
                }
            }
        >
            {icon.map(draw)}
            <span>{move || label.get()}</span>
        </a>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_classes_follow_the_kind_and_the_size() {
        assert_eq!(btn_classes(ButtonKind::Default, ButtonSize::Normal), "btn");
        assert_eq!(
            btn_classes(ButtonKind::Primary, ButtonSize::Normal),
            "btn primary"
        );
        assert_eq!(
            btn_classes(ButtonKind::DangerText, ButtonSize::Big),
            "btn danger-text big"
        );
    }

    #[test]
    fn an_aria_label_is_written_only_when_it_says_more_than_the_text() {
        let name = |n: &str| name_beyond_text(Some(n.to_string()), "Replace");
        assert_eq!(name("Replace Soup").as_deref(), Some("Replace Soup"));
        assert_eq!(name("Replace"), None);
        assert_eq!(name("  "), None);
        assert_eq!(name_beyond_text(None, "Replace"), None);
    }
}

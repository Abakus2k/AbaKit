//! Buttons: a button, an icon-only button and a link that looks like a button.
//!
//! Markup: docs/markup-contract.md, section 2 (Button, IconButton, LinkButton). The classes are
//! `.btn` with a kind (`primary`, `danger`, `ghost`, `danger-text`, `practice`) and a size (`big`,
//! `huge`), and
//! `.icon-btn`, all in `assets/theme/30-blocks.css`.
//!
//! - [`Button`]: the label in a `span`, an optional icon before it. While `busy` it is disabled,
//!   says so (`aria-busy`) and shows a small spinner in place of the icon. With `pressed` it is a
//!   toggle (`aria-pressed`). `aria_label` (0.5.0) gives it a longer accessible name than its
//!   text ("Replace Tomato soup" for a row's "Replace"), written only when it differs from the
//!   text; `title` a tooltip. From 0.7.0 `icon` is a [`MaybeProp`]: a signal swaps the icon of
//!   one button (a pause and resume toggle is one button, not two that take turns), and the
//!   children are the button's face (a thumbnail of a pose): they replace the text, `label`
//!   becomes the accessible name and `pressed` says which face is chosen. `autofocus` puts the
//!   focus on the button when the page loads (one per page).
//! - [`IconButton`]: only an icon (from 0.7.0 a [`MaybeProp`] too); the name is `aria-label` and
//!   the same text is the tooltip.
//! - [`LinkButton`]: an `<a href>` that looks like a button, for going somewhere. Its `on_click`
//!   (0.5.0) runs before the navigation and does not stop it (a link that closes its sheet
//!   first); it takes `aria_label` and `title` as a `Button` does.
//! - [`IconLinkButton`] (0.9.0): an `<a href>` that looks like an `IconButton`: an icon, an
//!   accessible name and the same text as its tooltip.
//!
//! 0.9.0: `Button` and `IconButton` take `expanded` (`aria-expanded`) and `haspopup`
//! ([`Haspopup`], `aria-haspopup`), written only when set: the trigger of a menu, a picker or a
//! panel says that it opens something and whether it is open. Both belong to the page: the widget
//! writes what it is told.
//!
//! 0.10.0: both take `on_long_press`, which opens more than the click does (a menu, a sheet): a
//! finger held for half a second, a right click, the menu key or Shift+F10 runs it, unless the
//! button is disabled or busy. The rules are in `press.rs`; without the prop nothing changes.

use leptos::prelude::*;

use super::common::class_attr;
use crate::form::focus_when_mounted;
use crate::icon::{Icon, icon as draw};
use crate::press::LongPress;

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
    /// A rehearsal (0.11.0): the same steps as the real action, and nothing happens. Stripes at both
    /// ends and a dashed edge, so it is told from the danger button without colour too. The area
    /// around it takes the class `practice-area`.
    Practice,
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
            ButtonKind::Practice => "practice",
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
    /// At least 72 px high and as wide as its container (0.11.0): the one urgent action of a screen,
    /// read and hit from arm's length. The container gives the width.
    Huge,
}

impl ButtonSize {
    /// The class that goes with `.btn`; empty for the normal size.
    pub const fn class(self) -> &'static str {
        match self {
            ButtonSize::Normal => "",
            ButtonSize::Big => "big",
            ButtonSize::Huge => "huge",
        }
    }
}

/// What a control opens (`aria-haspopup`, 0.9.0): a trigger that opens a menu, a list to choose
/// from or a dialog says so, and with `expanded` whether it is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Haspopup {
    /// A menu of actions ([`ActionMenu`](super::menu::ActionMenu)).
    Menu,
    /// A list to choose one value from.
    Listbox,
    /// A dialog or another panel of its own.
    Dialog,
}

impl Haspopup {
    /// The value of `aria-haspopup`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Haspopup::Menu => "menu",
            Haspopup::Listbox => "listbox",
            Haspopup::Dialog => "dialog",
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

/// The `aria-label` of a [`Button`] (0.7.0). With a visible text it is [`name_beyond_text`]. With
/// children as the face there is no text to name the button, so the name is always written: the
/// app's `aria_label`, else the `label`.
fn button_name(face: bool, name: Option<String>, text: &str) -> Option<String> {
    if !face {
        return name_beyond_text(name, text);
    }
    name.filter(|name| !name.trim().is_empty())
        .or_else(|| Some(text.to_string()))
        .filter(|name| !name.trim().is_empty())
}

/// A button with a text label.
///
/// ```ignore
/// <Button label="Save" kind=ButtonKind::Primary icon=Icon::Check busy=saving on_click=save />
/// <Button label="Bold" pressed=bold on_click=toggle_bold />
/// <Button label="Replace" aria_label="Replace Tomato soup" title="Put another dish here" />
///
/// // One toggle, its icon follows the state (0.7.0):
/// <Button label=pause_text icon=Signal::derive(move || if paused.get() { Icon::Play } else { Icon::Pause })
///     on_click=toggle />
/// // A pressed toggle whose face is the app's own content (0.7.0):
/// <Button label="Squat" pressed=is_squat on_click=pick_squat>
///     <img src="/squat.png" alt="" />
/// </Button>
/// ```
#[component]
pub fn Button(
    /// The button's text (and its accessible name, unless `aria_label` gives another). With
    /// children as the face it is only the accessible name.
    #[prop(into)]
    label: Signal<String>,
    #[prop(optional)] kind: ButtonKind,
    #[prop(optional)] size: ButtonSize,
    /// An icon before the label (0.7.0: a [`MaybeProp`], so a signal can change it, and `None`
    /// shows none).
    #[prop(optional, into)]
    icon: MaybeProp<Icon>,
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
    /// The button opens something it controls (0.9.0): `aria-expanded` with this value, written
    /// only when set. Pair it with `haspopup` for a popup; a button that shows and hides a panel
    /// of the page needs only this.
    #[prop(optional, into)]
    expanded: MaybeProp<bool>,
    /// What the button opens (`aria-haspopup`, 0.9.0): a menu, a list to choose from or a dialog.
    /// Written only when set.
    #[prop(optional)]
    haspopup: Option<Haspopup>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    /// Opens more than the click does (0.10.0), as a menu or a sheet: runs when a finger rests on
    /// the button for half a second, on a right click, the menu key and Shift+F10. The click stays
    /// what a short press does. Say what opens with `haspopup`.
    #[prop(optional, into)]
    on_long_press: Option<Callback<()>>,
    /// The accessible name when the text alone does not say enough (0.5.0): a row's "Replace"
    /// that names its item, "Replace Tomato soup". It should start with the visible text (what a
    /// person says to a speech input). Written as `aria-label` only when it differs from `label`.
    #[prop(optional, into)]
    aria_label: MaybeProp<String>,
    /// A tooltip (`title`, 0.5.0): more about what the button does. Not a name; a touch screen
    /// never shows it.
    #[prop(optional, into)]
    title: MaybeProp<String>,
    /// The focus is on this button when the page loads (`autofocus`, 0.7.0; one per page). A
    /// button that a client-side app adds later takes the focus once it is in the page, as the
    /// fields do (the browser honours the attribute only for the page it loads).
    #[prop(optional)]
    autofocus: bool,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
    /// The button's face (0.7.0): content of the app's own (a thumbnail of a pose) in the place of
    /// the text. Without children the face is the `label`. `label` is then the accessible name
    /// (always written as `aria-label`) and `pressed` marks the chosen face.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Button>::new();
    let long = LongPress::new(on_long_press);
    focus_when_mounted!(autofocus, node);
    let lead = move || {
        if busy.get() {
            Some(view! { <span class="spinner small" aria-hidden="true"></span> }.into_any())
        } else {
            icon.get().map(|which| draw(which).into_any())
        }
    };
    let face = children.map(|children| children());
    let has_face = face.is_some();
    let classes = if has_face {
        format!("{} face", btn_classes(kind, size))
    } else {
        btn_classes(kind, size)
    };
    let classes = long.class(&classes);
    let inside = match face {
        Some(face) => view! { <span>{face}</span> }.into_any(),
        None => view! { <span>{move || label.get()}</span> }.into_any(),
    };
    view! {
        <button
            node_ref=node
            id=move || id.get()
            class=class_attr(classes, class)
            type=if submit { "submit" } else { "button" }
            autofocus=autofocus
            aria-label=move || button_name(has_face, aria_label.get(), &label.get())
            title=move || title.get()
            disabled=move || disabled.get() || busy.get()
            aria-busy=move || busy.get().then_some("true")
            aria-pressed=move || pressed.get().map(|on| on.to_string())
            aria-haspopup=haspopup.map(Haspopup::as_str)
            aria-expanded=move || expanded.get().map(|on| on.to_string())
            aria-keyshortcuts=long.shortcut()
            on:pointerdown=move |ev| long.pointer_down(&ev)
            on:mousedown=move |ev| long.mouse_down(&ev)
            on:pointermove=move |ev| long.pointer_move(&ev)
            on:pointerup=move |_| long.pointer_gone()
            on:pointercancel=move |_| long.pointer_gone()
            on:pointerleave=move |_| long.pointer_gone()
            on:keydown=move |ev| long.key_down(&ev)
            on:contextmenu=move |ev| long.context_menu(&ev)
            on:click=move |ev| {
                if long.swallows(&ev) {
                    return;
                }
                if let Some(callback) = on_click {
                    callback.run(());
                }
            }
        >
            {lead}
            {inside}
        </button>
    }
}

/// A button that shows only an icon. `label` is its accessible name and its tooltip.
///
/// ```ignore
/// <IconButton icon=Icon::Edit label="Edit" on_click=edit />
/// // The icon may follow a signal (0.7.0):
/// <IconButton icon=Signal::derive(move || if on.get() { Icon::Pause } else { Icon::Play }) label="Play or pause" />
/// ```
#[component]
pub fn IconButton(
    /// The drawing (0.7.0: a [`MaybeProp`], so a signal can change it).
    #[prop(into)]
    icon: MaybeProp<Icon>,
    /// The accessible name (`aria-label`) and the same text as the tooltip (`title`).
    #[prop(into)]
    label: Signal<String>,
    #[prop(optional)] submit: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// A toggle: `aria-pressed` with this value.
    #[prop(optional, into)]
    pressed: MaybeProp<bool>,
    /// The button opens something it controls (0.9.0): `aria-expanded`, written only when set.
    #[prop(optional, into)]
    expanded: MaybeProp<bool>,
    /// What the button opens (`aria-haspopup`, 0.9.0), written only when set.
    #[prop(optional)]
    haspopup: Option<Haspopup>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    /// Opens more than the click does (0.10.0), as on [`Button`].
    #[prop(optional, into)]
    on_long_press: Option<Callback<()>>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let long = LongPress::new(on_long_press);
    view! {
        <button
            id=move || id.get()
            class=class_attr(long.class("icon-btn"), class)
            type=if submit { "submit" } else { "button" }
            aria-label=move || label.get()
            title=move || label.get()
            disabled=move || disabled.get()
            aria-pressed=move || pressed.get().map(|on| on.to_string())
            aria-haspopup=haspopup.map(Haspopup::as_str)
            aria-expanded=move || expanded.get().map(|on| on.to_string())
            aria-keyshortcuts=long.shortcut()
            on:pointerdown=move |ev| long.pointer_down(&ev)
            on:mousedown=move |ev| long.mouse_down(&ev)
            on:pointermove=move |ev| long.pointer_move(&ev)
            on:pointerup=move |_| long.pointer_gone()
            on:pointercancel=move |_| long.pointer_gone()
            on:pointerleave=move |_| long.pointer_gone()
            on:keydown=move |ev| long.key_down(&ev)
            on:contextmenu=move |ev| long.context_menu(&ev)
            on:click=move |ev| {
                if long.swallows(&ev) {
                    return;
                }
                if let Some(callback) = on_click {
                    callback.run(());
                }
            }
        >
            {move || icon.get().map(|which| draw(which).into_any())}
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
    #[prop(optional, into)] icon: MaybeProp<Icon>,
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
    /// The link saves what it points at under this file name (`download`; an empty text keeps
    /// the server's name), written only when set.
    #[prop(optional, into)]
    download: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <a
            id=move || id.get()
            class=class_attr(btn_classes(kind, size), class)
            href=move || href.get()
            download=move || download.get()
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
            {move || icon.get().map(|which| draw(which).into_any())}
            <span>{move || label.get()}</span>
        </a>
    }
}

/// A link that looks like an [`IconButton`] (0.9.0): only an icon, for going somewhere (the way
/// back in a page header, a plus that opens a page of its own). `label` is its accessible name
/// and the same text is the tooltip, as on the icon button.
///
/// ```ignore
/// <IconLinkButton href="/recipes" icon=Icon::Back label="All recipes" />
/// <IconLinkButton href="/recipes/new" icon=Icon::Plus label="New recipe" />
/// ```
#[component]
pub fn IconLinkButton(
    #[prop(into)] href: Signal<String>,
    /// The drawing; like the icon button's it may be a signal.
    #[prop(into)]
    icon: MaybeProp<Icon>,
    /// The accessible name (`aria-label`) and the same text as the tooltip (`title`).
    #[prop(into)]
    label: Signal<String>,
    /// Runs on a click (a tap, Enter), before the browser or the router follows the link; it does
    /// not stop the navigation (as on [`LinkButton`]).
    #[prop(optional)]
    on_click: Option<Callback<()>>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <a
            id=move || id.get()
            class=class_attr("icon-btn", class)
            href=move || href.get()
            aria-label=move || label.get()
            title=move || label.get()
            on:click=move |_| {
                if let Some(callback) = on_click {
                    callback.run(());
                }
            }
        >
            {move || icon.get().map(|which| draw(which).into_any())}
        </a>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_popup_kind_is_written_as_the_aria_value() {
        assert_eq!(Haspopup::Menu.as_str(), "menu");
        assert_eq!(Haspopup::Listbox.as_str(), "listbox");
        assert_eq!(Haspopup::Dialog.as_str(), "dialog");
    }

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

    #[test]
    fn a_face_is_always_named_a_text_only_beyond_its_text() {
        let name = |face, name: Option<&str>, text| button_name(face, name.map(String::from), text);
        // A text button: as before.
        assert_eq!(name(false, None, "Save"), None);
        assert_eq!(name(false, Some("Save"), "Save"), None);
        assert_eq!(
            name(false, Some("Save it"), "Save").as_deref(),
            Some("Save it")
        );
        // A face has no text of its own: the label names it, the app's name wins.
        assert_eq!(name(true, None, "Squat").as_deref(), Some("Squat"));
        assert_eq!(name(true, Some("Squat"), "Squat").as_deref(), Some("Squat"));
        assert_eq!(
            name(true, Some("Squat, back"), "Squat").as_deref(),
            Some("Squat, back")
        );
        assert_eq!(name(true, Some(" "), "Squat").as_deref(), Some("Squat"));
        assert_eq!(name(true, None, " "), None);
    }
}

//! Buttons: a button, an icon-only button and a link that looks like a button.
//!
//! Markup: docs/markup-contract.md, section 2 (Button, IconButton, LinkButton). The classes are
//! `.btn` with a kind (`primary`, `danger`, `ghost`, `danger-text`, `practice`) and a size (`big`,
//! `huge`), and
//! `.icon-btn`, all in `assets/theme/30-blocks.css`.
//!
//! - [`Button`]: the label in a `span`, an optional icon before it. While `busy` it takes no press,
//!   says so (`aria-busy`, and from 0.11.0 `aria-disabled` in place of `disabled`, so the focus
//!   stays on it) and shows a small spinner in place of the icon. With `pressed` it is a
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
//!
//! 0.11.0: `IconButton` takes `busy`, a count `badge` (with `badge_label`, its words in the name)
//! and a `description`; `LinkButton` takes its face as children.
//!
//! A [`Button`] with `widest_of` keeps the room of the widest of the words it can say ("Copy",
//! "Copied"), so it moves nothing when its word changes: the label's `span` is the kept place of a
//! [`Badge`](super::badge::Badge) with the same prop. The busy spinner takes the icon's place; a
//! button without an icon would grow by it, so with `widest_of` the spinner stands in the middle of
//! the word's place and the word is see-through (it still names the button). An icon that comes and
//! goes changes the width, so give every state its own icon. A word that is not in the list and is
//! wider is shown whole: an action is never cut. A face of the app's own (children) keeps no room.
//!
//! All four take `ui` (0.13.0), a name for the usage log made with [`ui_name!`](crate::ui_name):
//! `data-ui` on the button or link. A `Button` and an `IconButton` that are `busy` tell the log that
//! the person waits (`uilog`), which changes nothing on the page.

use aba_core::count::{badge_text, counted_name};
use aba_core::kept::kept_words;
use aba_core::uilog::{UiName, Wait};
use leptos::prelude::*;

use super::badge::kept_sizes;
use super::common::class_attr;
use crate::form::focus_when_mounted;
use crate::icon::{Icon, icon as draw};
use crate::lang::{text_or, use_lang};
use crate::press::{LongPress, busy_disabled, refuses_press};
use crate::uilog::told;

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
/// // A label that changes, and nothing around it moves:
/// <Button label=copy_or_copied widest_of=vec!["Copy".into(), "Copied".into()] on_click=copy />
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
    /// The action runs: the button takes no press, says `aria-busy` and `aria-disabled` (0.11.0:
    /// not `disabled`, so the focus stays on it), and a small spinner replaces the icon.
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
    /// Every word the `label` can be: the button is as wide and high as the widest, the present
    /// word centred. Empty and blank words are skipped; without a word the button is drawn as it is
    /// without the prop. With children as the face it does nothing.
    #[prop(optional, into)]
    widest_of: Signal<Vec<String>>,
    /// The button's name in the usage log (0.13.0): `data-ui`, written only when set.
    #[prop(optional)]
    ui: Option<UiName>,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Button>::new();
    let long = LongPress::new(on_long_press);
    focus_when_mounted!(autofocus, node);
    if told::on() {
        told::waits(Wait::Button, busy, move || {
            node.try_get_untracked().flatten().map(Into::into)
        });
    }
    let face = children.map(|children| children());
    let has_face = face.is_some();
    let words = Memo::new(move |_| kept_words(widest_of.get()));
    let keeps = Memo::new(move |_| !has_face && words.with(|words| !words.is_empty()));
    // Without an icon the spinner would widen the button: it stands in the word's place then.
    let spins_in_word = Memo::new(move |_| keeps.get() && busy.get() && icon.get().is_none());
    let spinner = || view! { <span class="spinner small" aria-hidden="true"></span> };
    let lead = move || {
        if busy.get() {
            (!spins_in_word.get()).then(|| spinner().into_any())
        } else {
            icon.get().map(|which| draw(which).into_any())
        }
    };
    let classes = if has_face {
        format!("{} face", btn_classes(kind, size))
    } else {
        btn_classes(kind, size)
    };
    let classes = long.class(&classes);
    let inside = match face {
        Some(face) => view! { <span>{face}</span> }.into_any(),
        // The label's span stays in place, whatever is in it: a button that is drawn again (in a
        // row of a live table) changes this element rather than putting a new one there.
        None => view! {
            <span class=move || {
                keeps
                    .get()
                    .then(|| if spins_in_word.get() { "kept kept-busy" } else { "kept" })
            }>
                {move || {
                    if keeps.get() {
                        view! {
                            {kept_sizes(words)}
                            <span class="kept-now">{move || label.get()}</span>
                            {move || spins_in_word.get().then(spinner)}
                        }
                            .into_any()
                    } else {
                        (move || label.get()).into_any()
                    }
                }}
            </span>
        }
        .into_any(),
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
            disabled=move || disabled.get()
            aria-disabled=move || busy_disabled(busy.get(), disabled.get())
            aria-busy=move || busy.get().then_some("true")
            aria-pressed=move || pressed.get().map(|on| on.to_string())
            aria-haspopup=haspopup.map(Haspopup::as_str)
            aria-expanded=move || expanded.get().map(|on| on.to_string())
            aria-keyshortcuts=long.shortcut()
            data-ui=ui.map(UiName::mark)
            on:pointerdown=move |ev| long.pointer_down(&ev)
            on:mousedown=move |ev| long.mouse_down(&ev)
            on:pointermove=move |ev| long.pointer_move(&ev)
            on:pointerup=move |_| long.pointer_gone()
            on:pointercancel=move |_| long.pointer_gone()
            on:pointerleave=move |_| long.pointer_gone()
            on:keydown=move |ev| long.key_down(&ev)
            on:contextmenu=move |ev| long.context_menu(&ev)
            on:click=move |ev| {
                if long.swallows(&ev) || refuses_press(&ev, busy) {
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
/// With a `badge` (0.11.0) a small count stands in its upper corner and the name says it too
/// ("Make a picture, 3 waiting"). A `description` is a second sentence, what a long press does for
/// instance: it is the tooltip then, and what a screen reader reads after the name.
///
/// ```ignore
/// <IconButton icon=Icon::Edit label="Edit" on_click=edit />
/// <IconButton icon=Icon::Image label="Make a picture" badge=waiting
///     description="Hold for the settings." on_long_press=open_settings on_click=make />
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
    /// The action runs (0.11.0), as on [`Button`]: no press, `aria-busy` and `aria-disabled`, the
    /// focus stays, and a small spinner replaces the icon.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// A count in the button's upper corner (0.11.0): nothing at 0 or without one, "99+" above 99.
    #[prop(optional, into)]
    badge: MaybeProp<u32>,
    /// The words of the count in the button's name (0.11.0), with `{n}` for the number:
    /// "{n} pictures to come". "{n} waiting" / "{n} wartend" by default.
    #[prop(optional, into)]
    badge_label: MaybeProp<String>,
    /// A second sentence about the button (0.11.0), apart from its name: its accessible
    /// description and its tooltip.
    #[prop(optional, into)]
    description: MaybeProp<String>,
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
    /// The button's name in the usage log (0.13.0), as on [`Button`].
    #[prop(optional)]
    ui: Option<UiName>,
) -> impl IntoView {
    let long = LongPress::new(on_long_press);
    let at = told::At::new();
    if at.listens() {
        told::waits(Wait::Button, busy, move || at.get());
    }
    let lang = use_lang();
    let name = Signal::derive(move || {
        let count = badge.get().unwrap_or(0);
        let words = badge_label.get().unwrap_or_else(|| {
            aba_core::texts(lang.get())
                .widgets
                .badge_waiting
                .to_string()
        });
        counted_name(&label.get(), &words, count)
    });
    let about = move || description.get().filter(|text| !text.trim().is_empty());
    view! {
        <button
            node_ref=at
            id=move || id.get()
            class=class_attr(long.class("icon-btn"), class)
            type=if submit { "submit" } else { "button" }
            aria-label=move || name.get()
            title=move || about().unwrap_or_else(|| name.get())
            disabled=move || disabled.get()
            aria-disabled=move || busy_disabled(busy.get(), disabled.get())
            aria-busy=move || busy.get().then_some("true")
            aria-pressed=move || pressed.get().map(|on| on.to_string())
            aria-haspopup=haspopup.map(Haspopup::as_str)
            aria-expanded=move || expanded.get().map(|on| on.to_string())
            aria-keyshortcuts=long.shortcut()
            data-ui=ui.map(UiName::mark)
            on:pointerdown=move |ev| long.pointer_down(&ev)
            on:mousedown=move |ev| long.mouse_down(&ev)
            on:pointermove=move |ev| long.pointer_move(&ev)
            on:pointerup=move |_| long.pointer_gone()
            on:pointercancel=move |_| long.pointer_gone()
            on:pointerleave=move |_| long.pointer_gone()
            on:keydown=move |ev| long.key_down(&ev)
            on:contextmenu=move |ev| long.context_menu(&ev)
            on:click=move |ev| {
                if long.swallows(&ev) || refuses_press(&ev, busy) {
                    return;
                }
                if let Some(callback) = on_click {
                    callback.run(());
                }
            }
        >
            {move || {
                if busy.get() {
                    Some(view! { <span class="spinner small" aria-hidden="true"></span> }.into_any())
                } else {
                    icon.get().map(|which| draw(which).into_any())
                }
            }}
            {move || {
                badge
                    .get()
                    .and_then(badge_text)
                    .map(|text| view! { <span class="icon-badge" aria-hidden="true">{text}</span> })
            }}
        </button>
    }
}

/// A link that looks like a button: it goes somewhere (`href`) where a [`Button`] does something.
///
/// ```ignore
/// <LinkButton href="/recipes" label="All recipes" kind=ButtonKind::Ghost icon=Icon::ChevronRight />
/// <LinkButton href="/plan" label="To the plan" on_click=Callback::new(move |()| open.set(false)) />
/// // A face with markup (0.11.0): the label is then only the accessible name.
/// <LinkButton href="/calc/3" label="Centre of mass l SP">
///     "Centre of mass l" <sub>"SP"</sub>
/// </LinkButton>
/// ```
#[component]
pub fn LinkButton(
    #[prop(into)] href: Signal<String>,
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] kind: ButtonKind,
    #[prop(optional)] size: ButtonSize,
    #[prop(optional, into)] icon: MaybeProp<Icon>,
    /// Opens in a new tab (`target="_blank"`, `rel="noopener noreferrer"`); its accessible name
    /// ends with the built-in "(opens in a new tab)" (0.11.0).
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
    /// The link's face (0.11.0): markup of the app's own in the place of the text (a symbol with
    /// an index, a thumbnail). It is laid out as running text and wraps. `label` is then the
    /// accessible name and always written as `aria-label`.
    #[prop(optional)]
    children: Option<Children>,
    /// The link's name in the usage log (0.13.0), as on [`Button`].
    #[prop(optional)]
    ui: Option<UiName>,
) -> impl IntoView {
    let face = children.map(|children| children());
    let has_face = face.is_some();
    let new_tab = text_or(MaybeProp::<String>::default(), |t| t.flows.opens_in_new_tab);
    let classes = if has_face {
        format!("{} face", btn_classes(kind, size))
    } else {
        btn_classes(kind, size)
    };
    let inside = match face {
        Some(face) => view! { <span>{face}</span> }.into_any(),
        None => view! { <span>{move || label.get()}</span> }.into_any(),
    };
    view! {
        <a
            id=move || id.get()
            class=class_attr(classes, class)
            href=move || href.get()
            download=move || download.get()
            target=external.then_some("_blank")
            rel=external.then_some("noopener noreferrer")
            aria-label=move || {
                let name = button_name(has_face, aria_label.get(), &label.get());
                name.map(|name| {
                    if external { format!("{name} {}", new_tab.get()) } else { name }
                })
            }
            title=move || title.get()
            data-ui=ui.map(UiName::mark)
            on:click=move |_| {
                if let Some(callback) = on_click {
                    callback.run(());
                }
            }
        >
            {move || icon.get().map(|which| draw(which).into_any())}
            {inside}
            // With a name of its own (`aria-label`) that name carries the hint.
            {move || {
                (external && button_name(has_face, aria_label.get(), &label.get()).is_none())
                    .then(|| view! { <span class="sr-only">{format!(" {}", new_tab.get())}</span> })
            }}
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
    /// The link's name in the usage log (0.13.0), as on [`Button`].
    #[prop(optional)]
    ui: Option<UiName>,
) -> impl IntoView {
    view! {
        <a
            id=move || id.get()
            class=class_attr("icon-btn", class)
            href=move || href.get()
            aria-label=move || label.get()
            title=move || label.get()
            data-ui=ui.map(UiName::mark)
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

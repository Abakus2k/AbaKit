//! Owner: W3. Keyboard shortcuts for a screen, and the line that names them.
//!
//! The rules come from the app that had them first and hold for every app:
//! - a key never fires while the focus is in a text field, a text area, a select or an editable
//!   element (its keys are typing), never with Ctrl, Alt or Meta held (Ctrl+F stays the
//!   browser's find), never while a sheet (a modal `dialog`) is open, never on a held-down key's
//!   repeats;
//! - Enter on a button, link or summary that the keyboard reached (Tab) is that control's own
//!   (Submit stays Submit); after a click, the focus a button keeps does not count, so Enter
//!   goes on as Space does;
//! - how the focus arrived is taken when it arrives (`focusin`), never at the keydown: Chrome
//!   turns `:focus-visible` on for a clicked button at the next keydown, before a listener runs;
//! - a Space the screen used on keydown does not also press the focused button on keyup.
//!
//! [`install`] sets up the page-wide listeners once (AppFrame calls it at the start, so the
//! focus is known before the first screen with keys); [`KeyboardShortcuts`] listens while it is
//! mounted and can show the list of keys; [`KeyHint`] is the one-line hint.
//!
//! Markup: docs/markup-contract.md, section 3 (KeyboardShortcuts / KeyHint; fixtures
//! `flows/shortcuts`, `flows/key-hint`).

use std::cell::Cell;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::lang::{Texts, use_lang};
use crate::util::in_browser;

/// The keys a shortcut answers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keys {
    /// One key by its `KeyboardEvent.key` value (`"n"`, `"?"`, `"/"`); a letter answers in both
    /// cases (Shift+N is N).
    Key(&'static str),
    /// The digits `from` to `to` (1 to 9): the action gets the index from 0 (`1` is 0).
    Digits(u8, u8),
    /// Space or Enter: "go on" (check, show, next), with Enter's rule for a focused control.
    Go,
}

impl Keys {
    /// What the key caps say: `["N"]`, `["1", "4"]` (a range), `["Space", "Enter"]`.
    pub fn caps(self, t: &'static Texts) -> Vec<String> {
        match self {
            Keys::Key(" ") => vec![t.flows.key_space.to_string()],
            Keys::Key("Enter") => vec![t.flows.key_enter.to_string()],
            Keys::Key(k) if k.chars().count() == 1 => vec![k.to_uppercase()],
            Keys::Key(k) => vec![k.to_string()],
            Keys::Digits(from, to) if from == to => vec![from.to_string()],
            Keys::Digits(from, to) => vec![from.to_string(), to.to_string()],
            Keys::Go => vec![t.flows.key_space.to_string(), t.flows.key_enter.to_string()],
        }
    }

    /// The text between two caps: a dash for a range, a slash for two keys.
    fn joiner(self) -> &'static str {
        match self {
            Keys::Digits(..) => " – ",
            _ => " / ",
        }
    }
}

/// Where the focus is when a key goes down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    /// The page, or a button that was clicked.
    Page,
    /// A text field, a text area, a select or an editable element: its keys are typing.
    Field,
    /// A button, link or summary the keyboard reached.
    Control,
}

/// One shortcut: its keys, what it does (the help list and the hint), and the action, which
/// gets the digit's index (0 for other keys) and answers whether it used the key (then the
/// browser's own action, a page scroll or a press of the focused button, is held back).
#[derive(Clone)]
pub struct Shortcut {
    pub keys: Keys,
    pub label: Signal<String>,
    pub action: Callback<usize, bool>,
}

impl Shortcut {
    /// A shortcut on one key (`"n"`).
    pub fn key(
        key: &'static str,
        label: impl Into<Signal<String>>,
        action: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Self {
        Shortcut {
            keys: Keys::Key(key),
            label: label.into(),
            action: Callback::new(move |_: usize| action()),
        }
    }

    /// A shortcut on the digits `from` to `to`; the action gets the index from 0.
    pub fn digits(
        from: u8,
        to: u8,
        label: impl Into<Signal<String>>,
        action: impl Fn(usize) -> bool + Send + Sync + 'static,
    ) -> Self {
        Shortcut {
            keys: Keys::Digits(from, to),
            label: label.into(),
            action: Callback::new(action),
        }
    }

    /// The "go on" shortcut on Space and Enter.
    pub fn go(
        label: impl Into<Signal<String>>,
        action: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Self {
        Shortcut {
            keys: Keys::Go,
            label: label.into(),
            action: Callback::new(move |_: usize| action()),
        }
    }

    /// The keys and the label, for a [`KeyHint`].
    pub fn hint(&self) -> (Keys, Signal<String>) {
        (self.keys, self.label)
    }
}

/// Space, also under its legacy name "Spacebar".
pub fn is_space(key: &str) -> bool {
    matches!(key, " " | "Spacebar")
}

/// Whether `pressed` (a `KeyboardEvent.key`) is one of `keys`; the index for a digit.
pub fn matches(keys: Keys, pressed: &str, focus: Focus) -> Option<usize> {
    match keys {
        Keys::Go if is_space(pressed) => Some(0),
        Keys::Go if pressed == "Enter" && focus != Focus::Control => Some(0),
        Keys::Go => None,
        Keys::Key(k) if k == pressed => Some(0),
        Keys::Key(k) if k.len() == 1 && k.chars().all(|c| c.is_ascii_alphabetic()) => {
            k.eq_ignore_ascii_case(pressed).then_some(0)
        }
        Keys::Key(_) => None,
        Keys::Digits(from, to) => {
            let mut chars = pressed.chars();
            let (Some(c), None) = (chars.next(), chars.next()) else {
                return None;
            };
            let d = c.to_digit(10)? as u8;
            (from..=to).contains(&d).then(|| usize::from(d - from))
        }
    }
}

/// The shortcut a keydown means (its position in `all` and the digit's index), or `None` when
/// the browser keeps the key.
pub fn decode(
    all: &[Keys],
    pressed: &str,
    modified: bool,
    repeat: bool,
    focus: Focus,
) -> Option<(usize, usize)> {
    if modified || repeat || focus == Focus::Field {
        return None;
    }
    if pressed == "Enter" && focus == Focus::Control {
        return None;
    }
    all.iter()
        .enumerate()
        .find_map(|(i, keys)| matches(*keys, pressed, focus).map(|arg| (i, arg)))
}

/// Elements whose keys are typing, not commands.
pub fn is_field(tag: &str, editable: bool) -> bool {
    editable
        || matches!(
            tag.to_ascii_uppercase().as_str(),
            "INPUT" | "TEXTAREA" | "SELECT"
        )
}

/// Controls whose Enter has an action of its own.
pub fn is_control(tag: &str) -> bool {
    matches!(
        tag.to_ascii_uppercase().as_str(),
        "BUTTON" | "A" | "SUMMARY"
    )
}

/// Whether a focus that just arrived is the keyboard's: no pointer was pressed since the last
/// key, and the browser shows it as keyboard focus (`:focus-visible` at the `focusin`).
pub fn keyboard_focus(pointer_since_key: bool, focus_visible: bool) -> bool {
    !pointer_since_key && focus_visible
}

thread_local! {
    /// The page-wide listeners are in place.
    static INSTALLED: Cell<bool> = const { Cell::new(false) };
    /// A Space a screen used on keydown; its keyup must not press the focused button as well.
    static SPACE_USED: Cell<bool> = const { Cell::new(false) };
    /// A pointer (mouse, touch, pen) was pressed since the last key.
    static POINTER: Cell<bool> = const { Cell::new(false) };
    /// The focused element got its focus from the keyboard (`keyboard_focus` at its `focusin`).
    static KEY_FOCUS: Cell<bool> = const { Cell::new(false) };
}

fn focus_of(ev: &web_sys::KeyboardEvent) -> Focus {
    let Some(el) = ev
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    else {
        return Focus::Page;
    };
    let editable = el
        .dyn_ref::<web_sys::HtmlElement>()
        .is_some_and(|h| h.is_content_editable());
    if is_field(&el.tag_name(), editable) {
        Focus::Field
    } else if is_control(&el.tag_name()) && KEY_FOCUS.with(Cell::get) {
        Focus::Control
    } else {
        Focus::Page
    }
}

fn sheet_open() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector("dialog[open]").ok().flatten())
        .is_some()
}

/// The page-wide listeners, once per page and before any screen's: how the focus arrived, and
/// the Space whose keydown a screen used. AppFrame calls it at the start; [`KeyboardShortcuts`]
/// calls it too (a second call does nothing). Nothing on the host.
pub fn install() {
    if !in_browser() || INSTALLED.with(|i| i.replace(true)) {
        return;
    }
    // Dropped handles keep their listeners: these stay for the page's whole life.
    let _ = window_event_listener(leptos::ev::keydown, |ev| {
        POINTER.with(|p| p.set(false));
        if is_space(&ev.key()) && !ev.repeat() {
            SPACE_USED.with(|s| s.set(false));
        }
    });
    let _ = window_event_listener(leptos::ev::keyup, |ev| {
        if is_space(&ev.key()) && SPACE_USED.with(|s| s.replace(false)) {
            ev.prevent_default();
        }
    });
    // A pointer press: the focus that follows it, or that stays on a control pressed again,
    // is the pointer's (a press on the focused control fires no focusin).
    let _ = window_event_listener(leptos::ev::pointerdown, |_| {
        POINTER.with(|p| p.set(true));
        KEY_FOCUS.with(|k| k.set(false));
    });
    let _ = window_event_listener(leptos::ev::focusin, |ev| {
        let visible = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|el| el.matches(":focus-visible").unwrap_or(false));
        let by_key = keyboard_focus(POINTER.with(Cell::get), visible);
        KEY_FOCUS.with(|k| k.set(by_key));
    });
}

/// Listens to `shortcuts` while the calling view lives and `enabled` is true (the lower-level
/// form of [`KeyboardShortcuts`]).
pub fn listen(shortcuts: Vec<Shortcut>, enabled: Signal<bool>) {
    if !in_browser() {
        return;
    }
    install();
    let keys: Vec<Keys> = shortcuts.iter().map(|s| s.keys).collect();
    let down = window_event_listener(leptos::ev::keydown, move |ev| {
        // Switched off (the person's setting): every key is the browser's again.
        if !enabled.try_get_untracked().unwrap_or(false) {
            return;
        }
        let modified = ev.ctrl_key() || ev.alt_key() || ev.meta_key();
        let Some((which, arg)) = decode(&keys, &ev.key(), modified, ev.repeat(), focus_of(&ev))
        else {
            return;
        };
        if sheet_open() {
            return;
        }
        if shortcuts[which].action.run(arg) {
            // Also keeps a focused button from being pressed by the same Enter.
            ev.prevent_default();
            if is_space(&ev.key()) {
                SPACE_USED.with(|s| s.set(true));
            }
        }
    });
    on_cleanup(move || down.remove());
}

/// The key caps of `keys`: `<kbd>N</kbd>`, `<kbd>1</kbd> – <kbd>4</kbd>`.
fn caps_view(keys: Keys, t: &'static Texts) -> impl IntoView + use<> {
    keys.caps(t)
        .into_iter()
        .enumerate()
        .map(|(i, cap)| {
            view! {
                {(i > 0).then_some(keys.joiner())}
                <kbd>{cap}</kbd>
            }
        })
        .collect_view()
}

/// A screen's keyboard shortcuts: they work while this is mounted and `enabled` (with the rules
/// of the module doc). With `help` it also shows the list of keys (`dl.shortcuts`), for a help
/// sheet or a settings page.
///
/// A letter, digit, `?` or Space shortcut fires on one key, which speech input can press by
/// accident (WCAG 2.1.4): an app with such keys offers a setting that switches them off and
/// passes it as `enabled` (docs/conventions.md, section 5).
#[component]
pub fn KeyboardShortcuts(
    shortcuts: Vec<Shortcut>,
    /// Shows the list of keys and what they do.
    #[prop(optional, into)]
    help: Signal<bool>,
    /// The keys work only while this is true (the person's setting); on by default.
    #[prop(into, default = Signal::stored(true))]
    enabled: Signal<bool>,
) -> impl IntoView {
    let list: Vec<(Keys, Signal<String>)> = shortcuts.iter().map(Shortcut::hint).collect();
    listen(shortcuts, enabled);
    let lang = use_lang();
    move || {
        help.get().then(|| {
            let t = aba_core::texts(lang.get());
            let rows = list
                .iter()
                .map(|(keys, label)| {
                    let label = *label;
                    view! {
                        <div>
                            <dt>{caps_view(*keys, t)}</dt>
                            <dd>{move || label.get()}</dd>
                        </div>
                    }
                })
                .collect_view();
            view! { <dl class="shortcuts">{rows}</dl> }
        })
    }
}

/// The keys of a screen in one line: "Keys: 1 – 4 pick · F flag". Hidden by the theme where
/// there is no keyboard (a touch screen without a fine pointer).
#[component]
pub fn KeyHint(
    /// The keys and what they do, in order (`Shortcut::hint`, or written out).
    keys: Vec<(Keys, Signal<String>)>,
    /// The word before them: "Keys:" by default.
    #[prop(optional, into)]
    lead: MaybeProp<String>,
) -> impl IntoView {
    let lead = crate::lang::text_or(lead, |t| t.flows.keys);
    let lang = use_lang();
    view! {
        <p class="key-hint">
            {move || lead.get()}
            " "
            {move || {
                let t = aba_core::texts(lang.get());
                keys.iter()
                    .enumerate()
                    .map(|(i, (k, what))| {
                        let what = *what;
                        view! {
                            {(i > 0).then_some(" · ")}
                            {caps_view(*k, t)}
                            " "
                            {move || what.get()}
                        }
                    })
                    .collect_view()
            }}
        </p>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: [Keys; 3] = [Keys::Digits(1, 4), Keys::Go, Keys::Key("f")];

    #[test]
    fn keys_as_the_screen_has_them() {
        assert_eq!(
            decode(&SCREEN, "1", false, false, Focus::Page),
            Some((0, 0))
        );
        assert_eq!(
            decode(&SCREEN, "4", false, false, Focus::Page),
            Some((0, 3))
        );
        assert_eq!(
            decode(&SCREEN, " ", false, false, Focus::Page),
            Some((1, 0))
        );
        assert_eq!(
            decode(&SCREEN, "Enter", false, false, Focus::Page),
            Some((1, 0)),
            "Enter is next"
        );
        assert_eq!(
            decode(&SCREEN, "f", false, false, Focus::Page),
            Some((2, 0))
        );
        assert_eq!(
            decode(&SCREEN, "F", false, false, Focus::Page),
            Some((2, 0))
        );
    }

    #[test]
    fn the_browser_keeps_the_rest() {
        assert_eq!(
            decode(&SCREEN, "f", true, false, Focus::Page),
            None,
            "Ctrl+F is find"
        );
        assert_eq!(
            decode(&SCREEN, "1", false, false, Focus::Field),
            None,
            "typing"
        );
        assert_eq!(
            decode(&SCREEN, " ", false, true, Focus::Page),
            None,
            "a held key"
        );
        assert_eq!(decode(&SCREEN, "0", false, false, Focus::Page), None);
        assert_eq!(decode(&SCREEN, "5", false, false, Focus::Page), None);
        assert_eq!(decode(&SCREEN, "10", false, false, Focus::Page), None);
        assert_eq!(decode(&SCREEN, "Enter", false, false, Focus::Field), None);
        assert_eq!(decode(&SCREEN, "Enter", true, false, Focus::Page), None);
        assert_eq!(decode(&SCREEN, "g", false, false, Focus::Page), None);
        assert_eq!(
            decode(&[Keys::Key("?")], "?", false, false, Focus::Page),
            Some((0, 0)),
            "Shift is no modifier"
        );
        assert_eq!(
            decode(&[Keys::Key("?")], "/", false, false, Focus::Page),
            None
        );
    }

    /// Enter on a control the keyboard reached presses it; the other keys still work there.
    #[test]
    fn enter_on_a_keyboard_focused_control_is_the_control_s() {
        assert_eq!(decode(&SCREEN, "Enter", false, false, Focus::Control), None);
        assert_eq!(
            decode(&[Keys::Key("Enter")], "Enter", false, false, Focus::Control),
            None
        );
        assert_eq!(
            decode(&SCREEN, " ", false, false, Focus::Control),
            Some((1, 0))
        );
        assert_eq!(
            decode(&SCREEN, "2", false, false, Focus::Control),
            Some((0, 1))
        );
        assert!(is_control("BUTTON") && is_control("a") && is_control("SUMMARY"));
        assert!(!is_control("DIV") && !is_control("BODY"));
    }

    #[test]
    fn a_focus_after_a_pointer_press_is_not_the_keyboard_s() {
        assert!(keyboard_focus(false, true), "Tab");
        assert!(!keyboard_focus(true, false), "a click");
        assert!(
            !keyboard_focus(true, true),
            "a click shown as focus-visible"
        );
        assert!(!keyboard_focus(false, false));
        assert!(is_space(" ") && is_space("Spacebar") && !is_space("Enter"));
    }

    #[test]
    fn fields() {
        assert!(is_field("INPUT", false));
        assert!(is_field("textarea", false));
        assert!(is_field("SELECT", false));
        assert!(is_field("DIV", true));
        assert!(!is_field("BUTTON", false));
        assert!(!is_field("BODY", false));
    }

    #[test]
    fn caps_name_the_keys() {
        let en = aba_core::texts(aba_core::Lang::English);
        let de = aba_core::texts(aba_core::Lang::German);
        assert_eq!(Keys::Key("n").caps(en), ["N"]);
        assert_eq!(Keys::Key("?").caps(en), ["?"]);
        assert_eq!(Keys::Digits(1, 4).caps(en), ["1", "4"]);
        assert_eq!(Keys::Digits(3, 3).caps(en), ["3"]);
        assert_eq!(Keys::Go.caps(en), ["Space", "Enter"]);
        assert_eq!(Keys::Key(" ").caps(de), ["Leertaste"]);
        assert_eq!(Keys::Digits(1, 4).joiner(), " – ");
    }
}

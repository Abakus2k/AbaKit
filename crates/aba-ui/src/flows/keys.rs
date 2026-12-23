//! Keyboard shortcuts for a screen, and the line that names them.
//!
//! The rules come from the app that had them first and hold for every app:
//! - a key never fires while the focus is in a text entry (a field that takes text, a text area, a
//!   select, an editable element: its keys are typing; a checkbox, a radio and a slider keep only
//!   the keys they use themselves, 0.11.0), never with Ctrl, Alt or Meta held (Ctrl+F stays the
//!   browser's find), never while a sheet (a modal `dialog`) is open, never on a held-down key's
//!   repeats;
//! - a shortcut with [`Shortcut::over_sheets`] also works while a dialog of the kit is open (0.13.0),
//!   with a key that no dialog uses itself: a letter, 1 to 9, F1 to F24;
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

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::lang::{Texts, use_lang};
use crate::over;
use crate::util::{active_element, capture_for_good, document_of_page, in_browser};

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
    /// A text entry: its keys are typing. Also a checkbox, a radio or a slider for a key it uses
    /// itself (Space, the arrows).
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
    /// It also works while a dialog of the kit is open ([`Shortcut::over_sheets`], 0.13.0).
    pub over_sheets: bool,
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
            over_sheets: false,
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
            over_sheets: false,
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
            over_sheets: false,
        }
    }

    /// The shortcut also works while a sheet is open (0.13.0), one or several over each other: every
    /// dialog the kit opened itself, a question too. Give it only to what matters more than anything
    /// a sheet can ask.
    ///
    /// Only a letter, a digit from 1 to 9 and F1 to F24 pass a sheet. Escape, Space, Enter, Tab, the
    /// arrows, Home, End, `+`, `-` and `0` stay the sheet's: Escape closes it and runs no shortcut, so
    /// give "stop" a letter of its own. A text field with the focus keeps every key, and so does
    /// whatever in the sheet has used the key (`prevent_default`). An app's own modal `<dialog>` stops
    /// the shortcut: make it a [`Sheet`](crate::Sheet).
    ///
    /// Nothing says by itself that the shortcut ran: show what it did above the sheet (a toast, a
    /// [`Notice`](crate::Notice) with `over`).
    ///
    /// ```ignore
    /// Shortcut::key("s", "stop", stop).over_sheets()
    /// ```
    #[must_use]
    pub fn over_sheets(mut self) -> Self {
        self.over_sheets = true;
        self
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

/// Whether a key may pass an open sheet, for a shortcut that asks for it and for the `hold_key` of a
/// held button: the letters, 1 to 9 and F1 to F24. `key` is what the key types or its name.
///
/// Every other key is used by a dialog of the kit or by the control in it that has the focus: Escape
/// closes, Space and Enter press, Tab and the arrows move, and the full screen of the pictures zooms
/// with `+`, `-` and `0`. A new control in a sheet that uses a letter takes it with `prevent_default`
/// and is named here: there is none yet.
pub(crate) fn passes_sheets(key: &str) -> bool {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(one), None) => one.is_alphabetic() || ('1'..='9').contains(&one),
        (Some('F'), Some(_)) => key[1..]
            .parse::<u8>()
            .is_ok_and(|n| (1..=24).contains(&n) && key[1..] == n.to_string()),
        _ => false,
    }
}

/// Elements whose keys are typing, not commands. An `input` counts whatever its type is; where the
/// type is known, [`is_text_entry`] is the better question.
pub fn is_field(tag: &str, editable: bool) -> bool {
    is_text_entry(tag, "text", editable)
}

/// Whether the keys of a focused element are typing (0.11.0): a text area, a select, an editable
/// element, or an `input` that takes text (also a number, a date or a time). A checkbox, a radio, a
/// slider, a colour, a file and a button take none.
pub fn is_text_entry(tag: &str, input_type: &str, editable: bool) -> bool {
    editable
        || match tag.to_ascii_uppercase().as_str() {
            "TEXTAREA" | "SELECT" => true,
            "INPUT" => !matches!(
                input_type.to_ascii_lowercase().as_str(),
                "checkbox"
                    | "radio"
                    | "range"
                    | "button"
                    | "submit"
                    | "reset"
                    | "image"
                    | "file"
                    | "color"
                    | "hidden"
            ),
            _ => false,
        }
}

/// Whether Enter or Space on a focused element press it, as on a button: a control
/// ([`is_control`]), or an `input` that is a button.
fn is_pressed_by_keys(tag: &str, input_type: &str) -> bool {
    is_control(tag)
        || (tag.eq_ignore_ascii_case("INPUT")
            && matches!(
                input_type.to_ascii_lowercase().as_str(),
                "button" | "submit" | "reset" | "image"
            ))
}

/// Whether a focused `input` without text uses `key` itself: the arrows of a slider and of a radio
/// group always, and the Space that ticks a box while the keyboard brought the focus there (after a
/// click the Space is the page's, as on a button).
fn input_uses(input_type: &str, key: &str, by_keyboard: bool) -> bool {
    let arrow = matches!(key, "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown");
    match input_type {
        "range" => arrow || matches!(key, "Home" | "End" | "PageUp" | "PageDown"),
        "radio" => arrow || (by_keyboard && is_space(key)),
        "checkbox" => by_keyboard && is_space(key),
        "file" | "color" => by_keyboard && (is_space(key) || key == "Enter"),
        _ => false,
    }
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

/// The type of an `input` (`""` for another element).
fn input_type(el: &web_sys::Element) -> String {
    el.dyn_ref::<web_sys::HtmlInputElement>()
        .map(|input| input.type_())
        .unwrap_or_default()
}

/// Whether the key went to a text entry ([`is_text_entry`]): the focus is where a person types.
pub(crate) fn typing(ev: &web_sys::Event) -> bool {
    let Some(el) = ev
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    else {
        return false;
    };
    let editable = el
        .dyn_ref::<web_sys::HtmlElement>()
        .is_some_and(|h| h.is_content_editable());
    is_text_entry(&el.tag_name(), &input_type(&el), editable)
}

fn focus_of(ev: &web_sys::KeyboardEvent) -> Focus {
    if typing(ev) {
        return Focus::Field;
    }
    let Some(el) = ev
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    else {
        return Focus::Page;
    };
    let by_keyboard = KEY_FOCUS.with(Cell::get);
    let kind = input_type(&el);
    if input_uses(&kind, &ev.key(), by_keyboard) {
        // The key is the input's, as a letter is a text field's.
        Focus::Field
    } else if is_pressed_by_keys(&el.tag_name(), &kind) && by_keyboard {
        Focus::Control
    } else {
        Focus::Page
    }
}

/// What lies over the page and keeps its keys away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cover {
    Nothing,
    /// Dialogs that the kit opened, and no other: the keys that ask for it pass them.
    Kit,
    /// A dialog of the app's own is among them: no key passes.
    Other,
}

pub(crate) fn cover() -> Cover {
    match over::open_dialogs() {
        Some(open) if open.is_empty() => Cover::Nothing,
        Some(_) => Cover::Kit,
        None => Cover::Other,
    }
}

/// A key by its place on the keyboard (`KeyboardEvent.code`), and by what it types where a
/// keyboard gives no place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HeldKey {
    code: String,
    key: String,
}

impl HeldKey {
    pub(crate) fn of(ev: &web_sys::KeyboardEvent) -> HeldKey {
        HeldKey {
            code: ev.code(),
            key: ev.key(),
        }
    }

    pub(crate) fn is(&self, other: &HeldKey) -> bool {
        if self.code.is_empty() || other.code.is_empty() {
            self.key == other.key
        } else {
            self.code == other.code
        }
    }
}

thread_local! {
    /// The keys that are down and did something already, each with whether the page may see them.
    static SPENT: RefCell<Vec<(HeldKey, bool)>> = const { RefCell::new(Vec::new()) };
    static SPENT_WATCHED: Cell<bool> = const { Cell::new(false) };
}

/// Watches for the keys of [`spend`], once per page. Called before the first key can go down.
pub(crate) fn watch_spent_keys() {
    if !in_browser() || SPENT_WATCHED.with(|w| w.replace(true)) {
        return;
    }
    capture_for_good("keydown", |ev| {
        let Ok(ev) = ev.dyn_into::<web_sys::KeyboardEvent>() else {
            return;
        };
        let key = HeldKey::of(&ev);
        if !ev.repeat() {
            // A new press: its last `keyup` was lost (the window had no focus).
            SPENT.with_borrow_mut(|all| all.retain(|(k, _)| !k.is(&key)));
            return;
        }
        let spent = SPENT.with_borrow(|all| all.iter().find(|(k, _)| k.is(&key)).map(|s| s.1));
        if let Some(hidden) = spent {
            ev.prevent_default();
            if hidden {
                ev.stop_propagation();
            }
        }
    });
    capture_for_good("keyup", |ev| {
        let Ok(ev) = ev.dyn_into::<web_sys::KeyboardEvent>() else {
            return;
        };
        let key = HeldKey::of(&ev);
        let was = SPENT.with_borrow_mut(|all| {
            let at = all.iter().position(|(k, _)| k.is(&key))?;
            Some(all.remove(at).1)
        });
        if let Some(hidden) = was {
            // A Space presses the focused button when it goes up.
            ev.prevent_default();
            if hidden {
                ev.stop_immediate_propagation();
            }
        }
    });
}

/// The key that just went down is used up: until it goes up, its repeats press nothing, whatever
/// has the focus by then and whether the view that used it is still there. `hidden`: nothing in
/// the page gets to see it any more either (the window's other capture listeners still do, so a
/// second held button ends with the same Escape).
pub(crate) fn spend(ev: &web_sys::KeyboardEvent, hidden: bool) {
    ev.prevent_default();
    if hidden {
        ev.stop_propagation();
    }
    let key = HeldKey::of(ev);
    SPENT.with_borrow_mut(|all| {
        all.retain(|(k, _)| !k.is(&key));
        all.push((key, hidden));
    });
}

/// Whether this press of the key did something already ([`spend`]).
pub(crate) fn is_spent(ev: &web_sys::KeyboardEvent) -> bool {
    let key = HeldKey::of(ev);
    SPENT.with_borrow(|all| all.iter().any(|(k, _)| k.is(&key)))
}

/// What [`watch_reach`] knows.
#[derive(Clone)]
struct Reach {
    /// For the page's own keys ([`use_keys_reach`]).
    page: ArcRwSignal<bool>,
    /// For the keys that pass a sheet ([`use_keys_reach_over_sheets`]).
    over: ArcRwSignal<bool>,
    /// Counts the times a dialog opened or closed ([`dialogs_changed`]).
    dialogs: ArcRwSignal<u32>,
}

/// Whether the page's own keys reach it, and whether those that pass a sheet do.
fn reaches(focused: bool, cover: Cover) -> (bool, bool) {
    (
        focused && cover == Cover::Nothing,
        focused && cover != Cover::Other,
    )
}

thread_local! {
    /// Once somebody asked.
    static REACH: RefCell<Option<Reach>> = const { RefCell::new(None) };
}

/// The page's one watch over its focus and its dialogs. Only in a browser.
fn reach() -> Reach {
    let known = REACH.with_borrow(Clone::clone);
    known.unwrap_or_else(|| {
        let reach = watch_reach();
        REACH.with_borrow_mut(|r| *r = Some(reach.clone()));
        reach
    })
}

/// A number that is another one after a dialog opened or closed, whoever's it is.
pub(crate) fn dialogs_changed() -> Signal<u32> {
    if !in_browser() {
        return Signal::stored(0);
    }
    let dialogs = reach().dialogs;
    Signal::derive(move || dialogs.get())
}

/// Whether a key pressed now reaches the page's own keys (0.11.0): false while the window lacks the
/// focus (another program, the address bar, a frame inside the page) and while a sheet is open. For
/// a page whose keys matter: "Click here, or the key does nothing". A text field that has the focus
/// is not counted, as the person sees where they type. True on the host. For the keys that pass a
/// sheet it is [`use_keys_reach_over_sheets`].
///
/// ```ignore
/// let reach = use_keys_reach();
/// view! { <Show when=move || !reach.get()><p>"The key E does not work now: click here."</p></Show> }
/// ```
pub fn use_keys_reach() -> Signal<bool> {
    if !in_browser() {
        return Signal::stored(true);
    }
    let page = reach().page;
    Signal::derive(move || page.get())
}

/// [`use_keys_reach`] for the keys that pass a sheet (0.13.0: `hold_key_over_sheets` of a
/// [`HoldButton`](crate::HoldButton), [`Shortcut::over_sheets`]): also true while dialogs of the kit
/// are open, false while the window lacks the focus and behind an app's own modal `<dialog>`, which
/// no key passes. True on the host.
pub fn use_keys_reach_over_sheets() -> Signal<bool> {
    if !in_browser() {
        return Signal::stored(true);
    }
    let over = reach().over;
    Signal::derive(move || over.get())
}

/// Every open dialog of the page, the app's own too.
fn all_dialogs() -> Vec<web_sys::Node> {
    let open = document_of_page().and_then(|d| d.query_selector_all("dialog[open]").ok());
    open.map_or_else(Vec::new, |open| {
        (0..open.length()).filter_map(|i| open.get(i)).collect()
    })
}

/// The listeners behind [`reach`], for the page's whole life.
fn watch_reach() -> Reach {
    let document = document_of_page();
    let focused = Rc::new(Cell::new(document.as_ref().is_some_and(|d| {
        let in_frame = active_element().is_some_and(|el| el.tag_name() == "IFRAME");
        d.has_focus().unwrap_or(true) && !in_frame
    })));
    let (page, over) = reaches(focused.get(), cover());
    let reach = Reach {
        page: ArcRwSignal::new(page),
        over: ArcRwSignal::new(over),
        dialogs: ArcRwSignal::new(0),
    };
    let look = {
        let (reach, focused) = (reach.clone(), focused.clone());
        let before = Rc::new(RefCell::new(all_dialogs()));
        move || {
            let open = all_dialogs();
            // Most of what changes in a page is no dialog.
            let cover = if open.is_empty() {
                Cover::Nothing
            } else {
                cover()
            };
            let (page, over) = reaches(focused.get(), cover);
            for (signal, now) in [(&reach.page, page), (&reach.over, over)] {
                if signal.get_untracked() != now {
                    signal.set(now);
                }
            }
            if *before.borrow() != open {
                before.replace(open);
                reach.dialogs.update(|n| *n = n.wrapping_add(1));
            }
        }
    };
    for (event, on) in [("focus", true), ("blur", false)] {
        let (look, focused) = (look.clone(), focused.clone());
        // Neither bubbles: only the window's own arrive here.
        let _ = window_event_listener_untyped(event, move |_| {
            focused.set(on);
            look();
        });
    }
    // A dialog says nothing when it opens, so its `open` attribute is watched; `child_list` for one
    // that is taken out of the page while it is open.
    let changed = Closure::<dyn FnMut()>::new(look);
    if let Ok(observer) = web_sys::MutationObserver::new(changed.as_ref().unchecked_ref())
        && let Some(document) = document
    {
        let what = web_sys::MutationObserverInit::new();
        what.set_attributes(true);
        what.set_attribute_filter(&js_sys::Array::of1(&"open".into()));
        what.set_child_list(true);
        what.set_subtree(true);
        let _ = observer.observe_with_options(&document, &what);
        // The browser keeps an observer as long as what it observes.
    }
    changed.forget();
    reach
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
    let over: Vec<usize> = (0..shortcuts.len())
        .filter(|i| shortcuts[*i].over_sheets)
        .collect();
    let over_keys: Vec<Keys> = over.iter().map(|i| keys[*i]).collect();
    let down = window_event_listener(leptos::ev::keydown, move |ev| {
        // Switched off (the person's setting): every key is the browser's again.
        if !enabled.try_get_untracked().unwrap_or(false) {
            return;
        }
        let modified = ev.ctrl_key() || ev.alt_key() || ev.meta_key();
        let focus = focus_of(&ev);
        let Some((mut which, mut arg)) = decode(&keys, &ev.key(), modified, ev.repeat(), focus)
        else {
            return;
        };
        match cover() {
            Cover::Nothing => {}
            Cover::Kit if passes_sheets(&ev.key()) && !ev.default_prevented() => {
                // Another shortcut on the same key may come first and stay behind the sheet.
                let Some((at, digit)) = decode(&over_keys, &ev.key(), modified, ev.repeat(), focus)
                else {
                    return;
                };
                (which, arg) = (over[at], digit);
            }
            Cover::Kit | Cover::Other => return,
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
/// passes it as `enabled`.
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
    fn only_what_takes_text_is_a_text_entry() {
        for text in [
            "text", "search", "password", "number", "date", "time", "nonsense",
        ] {
            assert!(is_text_entry("INPUT", text, false), "{text}");
        }
        for other in [
            "checkbox", "radio", "range", "button", "submit", "file", "color",
        ] {
            assert!(!is_text_entry("input", other, false), "{other}");
        }
        assert!(is_text_entry("select", "", false) && is_text_entry("TEXTAREA", "", false));
        assert!(is_text_entry("P", "", true) && !is_text_entry("BUTTON", "", false));
    }

    #[test]
    fn an_input_that_is_a_button_is_pressed_by_enter_as_a_button_is() {
        for kind in ["button", "submit", "reset", "image"] {
            assert!(is_pressed_by_keys("INPUT", kind), "{kind}");
        }
        assert!(is_pressed_by_keys("BUTTON", "") && is_pressed_by_keys("a", ""));
        for kind in ["text", "checkbox", "radio", "range"] {
            assert!(!is_pressed_by_keys("INPUT", kind), "{kind}");
        }
    }

    /// Space ticks a box the keyboard reached, the arrows move a slider: those keys stay theirs.
    #[test]
    fn an_input_without_text_keeps_the_keys_it_uses() {
        assert!(input_uses("checkbox", " ", true) && !input_uses("checkbox", " ", false));
        assert!(input_uses("radio", "ArrowDown", false) && input_uses("range", "Home", false));
        assert!(!input_uses("checkbox", "1", true) && !input_uses("radio", "Enter", true));
        assert!(!input_uses("range", "e", true) && !input_uses("", " ", true));
    }

    #[test]
    fn a_key_is_known_by_its_place() {
        let key = |code: &str, key: &str| HeldKey {
            code: code.into(),
            key: key.into(),
        };
        assert!(key("KeyE", "e").is(&key("KeyE", "E")), "Shift");
        assert!(!key("KeyY", "z").is(&key("KeyZ", "z")), "another place");
        assert!(key("", "Enter").is(&key("Enter", "Enter")), "no place");
    }

    /// The keys that pass a sheet are those that no dialog and no control in one uses.
    #[test]
    fn only_letters_digits_and_function_keys_pass_a_sheet() {
        for key in ["e", "E", "ö", "1", "9", "F1", "F9", "F10", "F24"] {
            assert!(passes_sheets(key), "{key}");
        }
        for key in [
            "Escape",
            " ",
            "Spacebar",
            "Space",
            "Enter",
            "Tab",
            "ArrowLeft",
            "ArrowDown",
            "Home",
            "End",
            "PageUp",
            "+",
            "-",
            "0",
            "?",
            "/",
            "",
            "F0",
            "F25",
            "F01",
            "F+1",
            "Fn",
            "NumpadAdd",
            "Delete",
            "ee",
        ] {
            assert!(!passes_sheets(key), "{key}");
        }
    }

    #[test]
    fn the_keys_that_pass_sheets_reach_behind_the_kit_s_own_only() {
        assert_eq!(reaches(true, Cover::Nothing), (true, true));
        assert_eq!(reaches(true, Cover::Kit), (false, true));
        assert_eq!(reaches(true, Cover::Other), (false, false));
        for cover in [Cover::Nothing, Cover::Kit, Cover::Other] {
            assert_eq!(reaches(false, cover), (false, false), "{cover:?}");
        }
    }

    #[test]
    fn a_shortcut_stays_behind_a_sheet_unless_it_asks() {
        let quiet = || true;
        assert!(!Shortcut::key("s", "stop", quiet).over_sheets);
        assert!(!Shortcut::digits(1, 4, "pick", |_| true).over_sheets);
        assert!(Shortcut::key("s", "stop", quiet).over_sheets().over_sheets);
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

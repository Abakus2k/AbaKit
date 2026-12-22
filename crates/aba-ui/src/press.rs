//! What a press that is held means (0.10.0): the long press of a `Button` or an `IconButton`,
//! which opens more than its click does.
//!
//! The rules, for every button with `on_long_press`:
//!
//! - A finger or a pen held still for [`LONG_PRESS_MS`] runs the callback. Moving further than
//!   [`SLOP_PX`], a scroll and letting go before that end it, and a short press stays a click.
//! - The mouse press and the click that a browser may send when the finger goes up after a long
//!   press are swallowed: the focus stays in what the long press opened.
//! - The browser's own menu of a long press or a right click never opens; a right click, the menu
//!   key and Shift+F10 run the callback instead, so a mouse and a keyboard reach the same thing.
//! - A button that is off (`disabled`, `busy`, or in a disabled `fieldset`) runs nothing: pointers and
//!   right clicks reach it all the same, so each way asks first, and the timer again when it ends.
//! - The class `long-press` (assets/theme/59-live.css) stops the text selection.
//!
//! # Busy (0.11.0)
//!
//! A control that is only busy is not `disabled`: the browser would take the focus away from it,
//! and the person who just pressed Save with the keyboard would be back at the top of the page. It
//! says `aria-disabled` (and `aria-busy`), keeps the focus and refuses its presses here
//! ([`refuses_press`]); [`busy_disabled`] is the attribute. A press that is refused also sends no
//! form and opens no file chooser. `Button`, `IconButton`, `FilePicker`, `FileButton` and
//! `FileDrop` use it.

use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::util::{after, after_cancellable, is_off, now_ms};

/// `aria-disabled` of a control that is busy: not when it is `disabled`, which says it already.
pub(crate) fn busy_disabled(busy: bool, disabled: bool) -> Option<&'static str> {
    (busy && !disabled).then_some("true")
}

/// Whether a busy control refuses this press; the press goes no further then: no callback, no
/// form sent, no file chooser.
pub(crate) fn refuses_press(ev: &web_sys::Event, busy: Signal<bool>) -> bool {
    let busy = busy.try_get_untracked().unwrap_or(false);
    if busy {
        ev.prevent_default();
        ev.stop_propagation();
    }
    busy
}

/// How long a finger rests before it is a long press, in milliseconds: as long as Android's.
pub(crate) const LONG_PRESS_MS: f64 = 500.0;
/// How far a resting finger may move, in CSS pixels.
const SLOP_PX: f64 = 10.0;
/// One press runs the callback once: the browser's `contextmenu` for the same press comes within
/// this time.
const SAME_PRESS_MS: f64 = 1000.0;
/// The click after a long press comes within this time of the finger going up.
const LATE_CLICK_MS: u64 = 400;

#[derive(Clone, Copy)]
struct Parts {
    run: Callback<()>,
    timer: StoredValue<Option<TimeoutHandle>>,
    /// Where the finger went down, while it is down.
    down: StoredValue<Option<(f64, f64)>>,
    ran_at: StoredValue<f64>,
    swallow: StoredValue<bool>,
}

/// The long press of one button; without a callback every method does nothing.
#[derive(Clone, Copy)]
pub(crate) struct LongPress(Option<Parts>);

/// Whether a finger that went down at `from` and is at `to` still rests.
fn rests(from: (f64, f64), to: (f64, f64)) -> bool {
    (from.0 - to.0).hypot(from.1 - to.1) <= SLOP_PX
}

/// The button an event is handled on.
fn button_of(ev: &web_sys::Event) -> Option<web_sys::Element> {
    ev.current_target()?.dyn_into().ok()
}

/// Whether a key press asks for the context menu.
fn asks_for_menu(key: &str, shift: bool) -> bool {
    key == "ContextMenu" || (shift && key == "F10")
}

impl LongPress {
    pub(crate) fn new(run: Option<Callback<()>>) -> LongPress {
        let press = LongPress(run.map(|run| Parts {
            run,
            timer: StoredValue::new(None),
            down: StoredValue::new(None),
            ran_at: StoredValue::new(f64::MIN),
            swallow: StoredValue::new(false),
        }));
        if press.0.is_some() {
            on_cleanup(move || press.end());
        }
        press
    }

    /// The class of the button, after its own.
    pub(crate) fn class(self, own: &str) -> String {
        match self.0 {
            Some(_) => format!("{own} long-press"),
            None => own.to_string(),
        }
    }

    /// `aria-keyshortcuts`.
    pub(crate) fn shortcut(self) -> Option<&'static str> {
        self.0.map(|_| "Shift+F10")
    }

    fn act(self) {
        if let Some(p) = self.0 {
            self.end();
            p.ran_at.try_set_value(now_ms());
            p.run.run(());
        }
    }

    /// The finger no longer rests on the button.
    fn end(self) {
        if let Some(p) = self.0 {
            p.down.try_set_value(None);
            if let Some(Some(timer)) = p.timer.try_update_value(Option::take) {
                timer.clear();
            }
        }
    }

    pub(crate) fn pointer_down(self, ev: &web_sys::PointerEvent) {
        let Some(p) = self.0 else { return };
        self.end();
        p.swallow.set_value(false);
        p.ran_at.set_value(f64::MIN);
        // A mouse has its right button for this.
        if !ev.is_primary() || ev.button() != 0 || ev.pointer_type() == "mouse" {
            return;
        }
        let button = button_of(ev);
        if button.as_ref().is_some_and(is_off) {
            return;
        }
        p.down
            .set_value(Some((f64::from(ev.client_x()), f64::from(ev.client_y()))));
        p.timer.set_value(after_cancellable(LONG_PRESS_MS, move || {
            // It may have become busy meanwhile.
            if button.as_ref().is_some_and(is_off) {
                self.end();
            } else if p.down.try_get_value().flatten().is_some() {
                p.swallow.set_value(true);
                self.act();
            }
        }));
    }

    pub(crate) fn pointer_move(self, ev: &web_sys::PointerEvent) {
        let Some(p) = self.0 else { return };
        let to = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        if p.down.get_value().is_some_and(|from| !rests(from, to)) {
            self.end();
        }
    }

    /// `pointerup`, `pointercancel` (the browser scrolls) and `pointerleave`.
    pub(crate) fn pointer_gone(self) {
        let Some(p) = self.0 else { return };
        self.end();
        if p.swallow.get_value() {
            after(LATE_CLICK_MS, move || {
                p.swallow.try_set_value(false);
            });
        }
    }

    /// The mouse press that a browser makes up when the finger goes up: it would take the focus
    /// from what the long press opened.
    pub(crate) fn mouse_down(self, ev: &web_sys::MouseEvent) {
        if self.0.is_some_and(|p| p.swallow.get_value()) {
            ev.prevent_default();
        }
    }

    pub(crate) fn key_down(self, ev: &web_sys::KeyboardEvent) {
        let Some(p) = self.0 else { return };
        p.swallow.set_value(false);
        if asks_for_menu(&ev.key(), ev.shift_key()) {
            ev.prevent_default();
            if !ev.repeat() && !button_of(ev).as_ref().is_some_and(is_off) {
                self.act();
            }
        }
    }

    pub(crate) fn context_menu(self, ev: &web_sys::MouseEvent) {
        let Some(p) = self.0 else { return };
        ev.prevent_default();
        if button_of(ev).as_ref().is_some_and(is_off)
            || now_ms() - p.ran_at.get_value() < SAME_PRESS_MS
        {
            return;
        }
        if p.down.get_value().is_some() {
            p.swallow.set_value(true);
        }
        self.act();
    }

    /// Whether this click only ends a long press; it is stopped then.
    pub(crate) fn swallows(self, ev: &web_sys::MouseEvent) -> bool {
        let Some(p) = self.0 else { return false };
        let late = p.swallow.get_value();
        if late {
            p.swallow.set_value(false);
            ev.prevent_default();
            ev.stop_propagation();
        }
        late
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_rests_within_a_small_circle() {
        assert!(rests((100.0, 100.0), (107.0, 107.0)));
        assert!(!rests((100.0, 100.0), (108.0, 108.0)));
        assert!(!rests((100.0, 100.0), (100.0, 111.0)));
    }

    #[test]
    fn a_busy_control_says_aria_disabled_and_a_disabled_one_does_not() {
        assert_eq!(busy_disabled(true, false), Some("true"));
        assert_eq!(busy_disabled(true, true), None);
        assert_eq!(busy_disabled(false, false), None);
        assert_eq!(busy_disabled(false, true), None);
    }

    #[test]
    fn the_menu_key_and_shift_f10_ask_for_the_menu() {
        assert!(asks_for_menu("ContextMenu", false) && asks_for_menu("F10", true));
        assert!(!asks_for_menu("F10", false) && !asks_for_menu("Enter", true));
    }
}

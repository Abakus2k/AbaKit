//! Toasts: short messages over the page (a confirmation, the error of an action, "Deleted. Undo").
//! Markup: docs/markup-contract.md section 1 (`existing/toast-area`); a server-rendered page uses
//! aba-kit's CSS-only flash toast (`maud/toast-flash`).
//!
//! The app provides one [`Toasts`] as context and puts one [`ToastArea`] after its shell. Each
//! toast goes by itself after its time; its x, its action button and a sideways swipe dismiss it
//! earlier. The time stands still while the pointer is over a toast or the focus is in it (a
//! keyboard user on the way to "Undo" never loses it), and runs on afterwards with at least
//! [`rules::AFTER_HOLD_MS`] left. A toast of 0 ms stays until it is dismissed. An error toast is
//! an alert (announced at once), the others are polite status messages.
//!
//! While a [`crate::Sheet`] is open, the app-wide area hides and the sheet shows the same stack
//! inside itself: a modal `<dialog>` covers everything else, so a toast outside it would sit
//! behind the backdrop. No browser dialog anywhere.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::uilog::told;
use crate::util::{active_element, after_cancellable, now_ms};

/// What a toast's button does. A plain closure, not a `Callback`: a `Callback` belongs to the
/// component that made it and dies with it (the deleted row that an undo brings back).
pub type ToastAction = Arc<dyn Fn() + Send + Sync>;

/// One toast.
#[derive(Clone)]
pub struct Toast {
    pub id: u64,
    pub text: String,
    /// Lines under the text (an error's details), often none.
    pub details: Vec<String>,
    /// Shown in the danger colours and announced as an alert.
    pub error: bool,
    /// The button's label and what it does.
    pub action: Option<(String, ToastAction)>,
}

/// How long toasts stay and how many show at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToastConfig {
    /// A confirmation ([`Toasts::info`]), in milliseconds.
    pub info_ms: u64,
    /// An error ([`Toasts::error`]), in milliseconds.
    pub error_ms: u64,
    /// At most this many show; over it, the oldest toast without an action goes first.
    pub max_shown: usize,
}

impl Default for ToastConfig {
    fn default() -> Self {
        ToastConfig {
            info_ms: 4000,
            error_ms: 7000,
            max_shown: 4,
        }
    }
}

/// The pure rules of the stack, of the swipe and of the timer.
pub mod rules {
    /// A finger that moved this far sideways (and more sideways than up or down) dismisses a
    /// toast.
    pub const SWIPE_PX: f64 = 48.0;
    /// From this far sideways the toast follows the finger (below it a tap stays a tap).
    pub const DRAG_PX: f64 = 8.0;
    /// After a hold ends, a toast stays at least this long (time to read it again).
    pub const AFTER_HOLD_MS: f64 = 1500.0;
    /// The pointer is over the toast.
    pub const HOLD_POINTER: u8 = 1;
    /// The focus is in the toast.
    pub const HOLD_FOCUS: u8 = 2;

    /// Adds `item` at the end; the others keep their place. Over `max`, one that was there goes:
    /// the oldest without an action, or the oldest of all when every one has an action (an undo
    /// stays as long as it can). Returns what went.
    pub fn push<T>(
        list: &mut Vec<T>,
        item: T,
        max: usize,
        has_action: impl Fn(&T) -> bool,
    ) -> Vec<T> {
        list.push(item);
        let mut gone = Vec::new();
        while list.len() > max.max(1) {
            let before_new = list.len() - 1;
            let at = list[..before_new]
                .iter()
                .position(|t| !has_action(t))
                .unwrap_or(0);
            gone.push(list.remove(at));
        }
        gone
    }

    /// Whether a move of `(dx, dy)` CSS pixels dismisses a toast.
    pub fn dismisses(dx: f64, dy: f64) -> bool {
        dx.abs() >= SWIPE_PX && dx.abs() > dy.abs()
    }

    /// Whether a move of `(dx, dy)` drags the toast sideways.
    pub fn drags(dx: f64, dy: f64) -> bool {
        dx.abs() >= DRAG_PX && dx.abs() > dy.abs()
    }

    /// A toast's time: what is left, since when it runs (`None` while held) and what holds it.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Countdown {
        pub left_ms: f64,
        pub since: Option<f64>,
        pub holds: u8,
    }

    impl Countdown {
        /// `ms` milliseconds, running from `now`.
        pub fn start(ms: f64, now: f64) -> Countdown {
            Countdown {
                left_ms: ms,
                since: Some(now),
                holds: 0,
            }
        }

        /// Holds it for `reason` ([`HOLD_POINTER`], [`HOLD_FOCUS`]); true when it stopped now
        /// (its timer must be cancelled).
        pub fn hold(&mut self, reason: u8, now: f64) -> bool {
            let was_running = self.holds == 0;
            self.holds |= reason;
            if was_running && let Some(since) = self.since.take() {
                self.left_ms = (self.left_ms - (now - since)).max(0.0);
                return true;
            }
            false
        }

        /// Lets go of `reason`; when nothing holds it any more it runs again from `now`, and the
        /// result is the time to wait (at least [`AFTER_HOLD_MS`]).
        pub fn release(&mut self, reason: u8, now: f64) -> Option<f64> {
            if self.holds & reason == 0 {
                return None;
            }
            self.holds &= !reason;
            if self.holds != 0 {
                return None;
            }
            self.left_ms = self.left_ms.max(AFTER_HOLD_MS);
            self.since = Some(now);
            Some(self.left_ms)
        }
    }
}

/// A toast's countdown and the browser timer that ends it.
#[derive(Debug, Clone, Copy)]
struct Timer {
    countdown: rules::Countdown,
    handle: Option<TimeoutHandle>,
}

/// The app's toasts: provide one as context (`provide_context(Toasts::new())`), read it with
/// [`use_toasts`].
#[derive(Clone, Copy)]
pub struct Toasts {
    list: RwSignal<Vec<Toast>>,
    /// Open sheets: while there is one, the app-wide area hides.
    sheets: RwSignal<u32>,
    config: ToastConfig,
    /// The app's name for each toast's x; the built-in `existing.dismiss` without one.
    dismiss_label: Option<Signal<String>>,
    timers: StoredValue<BTreeMap<u64, Timer>>,
}

impl Default for Toasts {
    fn default() -> Self {
        Self::new()
    }
}

impl Toasts {
    /// With the [`ToastConfig`] defaults; each toast's x is named with the built-in "Dismiss"
    /// in the app's language.
    pub fn new() -> Self {
        Toasts {
            list: RwSignal::new(Vec::new()),
            sheets: RwSignal::new(0),
            config: ToastConfig::default(),
            dismiss_label: None,
            timers: StoredValue::new(BTreeMap::new()),
        }
    }

    /// Other times or another number of toasts at once.
    pub fn with_config(mut self, config: ToastConfig) -> Self {
        self.config = config;
        self
    }

    /// The accessible name of each toast's x, when the built-in one does not fit.
    pub fn with_dismiss_label(mut self, label: impl Into<Signal<String>>) -> Self {
        self.dismiss_label = Some(label.into());
        self
    }

    /// Shows a toast for `ms` milliseconds (0: until it is dismissed) and returns its id. The
    /// other methods are shorthands.
    pub fn show(
        self,
        text: impl Into<String>,
        details: Vec<String>,
        error: bool,
        action: Option<(String, ToastAction)>,
        ms: u64,
    ) -> u64 {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let toast = Toast {
            id,
            text: text.into(),
            details,
            error,
            action,
        };
        let max = self.config.max_shown;
        let mut gone = Vec::new();
        self.list.update(|list| {
            gone = rules::push(list, toast, max, |t| t.action.is_some());
        });
        for toast in gone {
            self.forget_timer(toast.id);
        }
        // The usage log hears that something was shown, never its words.
        told::note(told::toast_note(error), None);
        if ms > 0 {
            let ms = ms as f64;
            let handle = self.arm(id, ms);
            self.timers.update_value(|timers| {
                timers.insert(
                    id,
                    Timer {
                        countdown: rules::Countdown::start(ms, now_ms()),
                        handle,
                    },
                );
            });
        }
        id
    }

    /// A confirmation, for [`ToastConfig::info_ms`].
    pub fn info(self, text: impl Into<String>) -> u64 {
        self.show(text, Vec::new(), false, None, self.config.info_ms)
    }

    /// An error, for [`ToastConfig::error_ms`].
    pub fn error(self, text: impl Into<String>) -> u64 {
        self.show(text, Vec::new(), true, None, self.config.error_ms)
    }

    /// An error with lines under it (a server's details), for [`ToastConfig::error_ms`].
    pub fn error_with_details(self, text: impl Into<String>, details: Vec<String>) -> u64 {
        self.show(text, details, true, None, self.config.error_ms)
    }

    /// A confirmation with one button ("Deleted." with "Undo") that stays `ms` milliseconds.
    /// The button dismisses the toast, then runs `action`.
    pub fn with_action(
        self,
        text: impl Into<String>,
        label: impl Into<String>,
        action: impl Fn() + Send + Sync + 'static,
        ms: u64,
    ) -> u64 {
        let action: ToastAction = Arc::new(action);
        self.show(text, Vec::new(), false, Some((label.into(), action)), ms)
    }

    /// Takes the toast away (nothing when it is gone already).
    pub fn dismiss(self, id: u64) {
        self.list.try_update(|list| list.retain(|t| t.id != id));
        self.forget_timer(id);
    }

    /// The toasts that show now, oldest first.
    pub fn current(self) -> Vec<Toast> {
        self.list.get_untracked()
    }

    /// Whether these toasts still live. The context of an owner that runs again (a route's page
    /// that is drawn again) still holds the toasts of the run before, which were disposed with it.
    pub(crate) fn is_alive(self) -> bool {
        !self.list.is_disposed() && !self.sheets.is_disposed() && !self.timers.is_disposed()
    }

    /// Whether both are the same toasts (tests).
    #[cfg(test)]
    pub(crate) fn same(self, other: Toasts) -> bool {
        self.list == other.list
    }

    /// A sheet opened or closed (the sheets count themselves).
    pub(crate) fn sheet_opened(self, open: bool) {
        self.sheets.try_update(|n| {
            *n = if open { *n + 1 } else { n.saturating_sub(1) };
        });
    }

    /// The browser timer that dismisses `id` after `ms`.
    fn arm(self, id: u64, ms: f64) -> Option<TimeoutHandle> {
        after_cancellable(ms, move || self.dismiss(id))
    }

    fn forget_timer(self, id: u64) {
        let timer = self
            .timers
            .try_update_value(|timers| timers.remove(&id))
            .flatten();
        if let Some(handle) = timer.and_then(|t| t.handle) {
            handle.clear();
        }
    }

    /// Stops the time of `id` for `reason` (the pointer is over it, the focus is in it).
    fn hold(self, id: u64, reason: u8) {
        let now = now_ms();
        let cancel = self
            .timers
            .try_update_value(|timers| {
                let timer = timers.get_mut(&id)?;
                timer
                    .countdown
                    .hold(reason, now)
                    .then(|| timer.handle.take())
                    .flatten()
            })
            .flatten();
        if let Some(handle) = cancel {
            handle.clear();
        }
    }

    /// Lets go of `reason`; the time runs on when nothing else holds it.
    fn release(self, id: u64, reason: u8) {
        let now = now_ms();
        let wait = self
            .timers
            .try_update_value(|timers| timers.get_mut(&id)?.countdown.release(reason, now))
            .flatten();
        if let Some(ms) = wait {
            let handle = self.arm(id, ms);
            self.timers.try_update_value(|timers| {
                if let Some(timer) = timers.get_mut(&id) {
                    timer.handle = handle;
                }
            });
        }
    }
}

/// The app's [`Toasts`] (panics without one, like `expect_context`).
pub fn use_toasts() -> Toasts {
    expect_context::<Toasts>()
}

/// Where the app-wide area sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastPlace {
    /// At the bottom, above the tab bar on a phone, bottom right on a wide screen.
    #[default]
    Bottom,
    /// At the top of the screen, for an app whose bottom holds its controls.
    Top,
}

/// The stack of toasts. Put one after the shell; each open [`crate::Sheet`] has its own
/// (`in_sheet`). The area takes no taps itself, its toasts do.
#[component]
pub fn ToastArea(
    /// The area inside an open sheet (the sheet sets it).
    #[prop(optional)]
    in_sheet: bool,
    /// Where the app-wide area sits.
    #[prop(optional)]
    place: ToastPlace,
) -> impl IntoView {
    let toasts = use_toasts();
    // `try_get`: when the frame that owns these toasts is replaced by another page's frame, a
    // run that was already queued must read nothing rather than a disposed signal.
    let shown = move || {
        if in_sheet || toasts.sheets.try_get() == Some(0) {
            toasts.list.try_get().unwrap_or_default()
        } else {
            Vec::new()
        }
    };
    let area_class = if in_sheet {
        "toasts in-sheet"
    } else if place == ToastPlace::Top {
        "toasts top"
    } else {
        "toasts"
    };
    view! {
        <div class=area_class role="status" aria-live="polite">
            <For
                each=shown
                key=|toast| toast.id
                children=move |toast| view! { <ToastView toast=toast toasts=toasts /> }
            />
        </div>
    }
}

/// One toast: text and details, its button, its x; it follows a sideways finger once the move
/// is clearly sideways (so a tap on its button stays a tap) and goes when the swipe is long
/// enough. Its time stands still while the pointer is over it or the focus is in it.
#[component]
fn ToastView(toast: Toast, toasts: Toasts) -> impl IntoView {
    let id = toast.id;
    let node = NodeRef::<leptos::html::Div>::new();
    // Where the finger went down (x, y, pointer id), and whether the toast follows it.
    let start = StoredValue::new(None::<(f64, f64, i32)>);
    let dragging = RwSignal::new(false);
    let offset = RwSignal::new(0.0_f64);
    let reset = move || {
        start.set_value(None);
        dragging.set(false);
        offset.set(0.0);
    };
    let on_down = move |ev: leptos::ev::PointerEvent| {
        if ev.is_primary() {
            let at = (f64::from(ev.client_x()), f64::from(ev.client_y()));
            start.set_value(Some((at.0, at.1, ev.pointer_id())));
        }
    };
    let on_move = move |ev: leptos::ev::PointerEvent| {
        let Some((x, y, pointer)) = start.get_value() else {
            return;
        };
        if pointer != ev.pointer_id() {
            return;
        }
        let (dx, dy) = (f64::from(ev.client_x()) - x, f64::from(ev.client_y()) - y);
        if !dragging.get_untracked() && rules::drags(dx, dy) {
            dragging.set(true);
            // The moves keep coming here when the finger leaves the toast.
            if let Some(el) = ev
                .current_target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            {
                let _ = el.set_pointer_capture(pointer);
            }
        }
        if dragging.get_untracked() {
            offset.set(dx);
        }
    };
    let on_up = move |ev: leptos::ev::PointerEvent| {
        let Some((x, y, pointer)) = start.get_value() else {
            return;
        };
        if pointer != ev.pointer_id() {
            return;
        }
        let (dx, dy) = (f64::from(ev.client_x()) - x, f64::from(ev.client_y()) - y);
        let was_dragging = dragging.get_untracked();
        reset();
        if was_dragging && rules::dismisses(dx, dy) {
            toasts.dismiss(id);
        }
    };
    // A toast that goes while the focus is in it (its x or its action pressed with a key) hands
    // the focus to the next toast's x, else the one before. A mouse click hands nothing on (the
    // next toast would hold its time while it has the focus).
    let hand_off = move |ev: &leptos::ev::MouseEvent| {
        if ev.detail() != 0 {
            return;
        }
        let Some(el) = node.get_untracked() else {
            return;
        };
        let el: &web_sys::Element = &el;
        let inside = active_element().is_some_and(|a| {
            let a: &web_sys::Node = &a;
            el.contains(Some(a))
        });
        if !inside {
            return;
        }
        let neighbour = el
            .next_element_sibling()
            .or_else(|| el.previous_element_sibling())
            .and_then(|n| n.query_selector(".icon-btn").ok().flatten())
            .and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(button) = neighbour {
            let _ = button.focus();
        }
    };
    on_cleanup(move || toasts.release(id, rules::HOLD_POINTER | rules::HOLD_FOCUS));
    let details = (!toast.details.is_empty()).then(|| {
        let lines = toast.details.clone();
        view! { <ul>{lines.into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}</ul> }
    });
    let action = toast.action.clone().map(|(label, run)| {
        view! {
            <button
                class="toast-action"
                type="button"
                on:click=move |ev| {
                    hand_off(&ev);
                    toasts.dismiss(id);
                    run();
                }
            >
                {label}
            </button>
        }
    });
    let label = text_or(
        toasts
            .dismiss_label
            .map(MaybeProp::from)
            .unwrap_or_default(),
        |t| t.existing.dismiss,
    );
    // The drag moves the toast through CSSOM (style properties), which the apps' CSP allows; a
    // style attribute it would refuse.
    view! {
        <div
            node_ref=node
            class="toast"
            class:error=toast.error
            class:dragging=move || dragging.get()
            role=toast.error.then_some("alert")
            style:transform=move || {
                dragging.get().then(|| format!("translateX({}px)", offset.get().round()))
            }
            style:opacity=move || {
                dragging
                    .get()
                    .then(|| format!("{:.2}", (1.0 - offset.get().abs() / 240.0).clamp(0.3, 1.0)))
            }
            on:pointerdown=on_down
            on:pointermove=on_move
            on:pointerup=on_up
            on:pointercancel=move |_| reset()
            on:pointerenter=move |_| toasts.hold(id, rules::HOLD_POINTER)
            on:pointerleave=move |_| toasts.release(id, rules::HOLD_POINTER)
            on:focusin=move |_| toasts.hold(id, rules::HOLD_FOCUS)
            on:focusout=move |ev: leptos::ev::FocusEvent| {
                // Only when the focus leaves the toast, not when it moves inside it.
                let stays = ev
                    .related_target()
                    .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                    .zip(node.get_untracked())
                    .is_some_and(|(to, el)| {
                        let el: &web_sys::Node = &el;
                        el.contains(Some(&to))
                    });
                if !stays {
                    toasts.release(id, rules::HOLD_FOCUS);
                }
            }
        >
            <div class="toast-text">
                <p>{toast.text.clone()}</p>
                {details}
            </div>
            {action}
            <button
                class="icon-btn"
                type="button"
                aria-label=move || label.get()
                title=move || label.get()
                on:click=move |ev| {
                    hand_off(&ev);
                    toasts.dismiss(id);
                }
            >
                {icon(Icon::Close)}
            </button>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::rules::*;

    fn ids(list: &[(u32, bool)]) -> Vec<u32> {
        list.iter().map(|t| t.0).collect()
    }

    #[test]
    fn a_new_toast_goes_to_the_end() {
        let mut list = vec![(1, false), (2, true)];
        assert!(push(&mut list, (3, false), 4, |t| t.1).is_empty());
        assert_eq!(ids(&list), [1, 2, 3]);
    }

    #[test]
    fn over_the_limit_a_plain_toast_makes_room_before_one_with_an_action() {
        let mut list = vec![(1, true), (2, false), (3, true)];
        let gone = push(&mut list, (4, false), 3, |t| t.1);
        assert_eq!(ids(&gone), [2]);
        assert_eq!(ids(&list), [1, 3, 4]);
        // The new one is never the one that goes.
        let gone = push(&mut list, (5, false), 3, |t| t.1);
        assert_eq!(ids(&gone), [4]);
        assert_eq!(ids(&list), [1, 3, 5]);
    }

    #[test]
    fn when_every_toast_has_an_action_the_oldest_goes() {
        let mut list = vec![(1, true), (2, true)];
        let gone = push(&mut list, (3, true), 2, |t| t.1);
        assert_eq!(ids(&gone), [1]);
        assert_eq!(ids(&list), [2, 3]);
        // A limit of 0 still shows the newest.
        let gone = push(&mut list, (4, false), 0, |t| t.1);
        assert_eq!(ids(&gone), [2, 3]);
        assert_eq!(ids(&list), [4]);
    }

    #[test]
    fn only_a_clearly_sideways_move_drags_and_dismisses() {
        assert!(drags(9.0, 1.0) && !drags(5.0, 0.0) && !drags(12.0, 20.0));
        assert!(dismisses(-48.0, 10.0) && dismisses(70.0, 0.0));
        assert!(!dismisses(47.0, 0.0), "too short");
        assert!(!dismisses(60.0, 61.0), "more down than sideways");
    }

    #[test]
    fn a_hold_stops_the_time_and_a_release_runs_it_on() {
        let mut c = Countdown::start(4000.0, 1000.0);
        // The pointer comes after one second: three are left, the timer is cancelled.
        assert!(c.hold(HOLD_POINTER, 2000.0));
        assert_eq!(c.left_ms, 3000.0);
        assert_eq!(c.since, None);
        // The focus comes too: nothing more to cancel; the pointer leaves: the focus still holds.
        assert!(!c.hold(HOLD_FOCUS, 2500.0));
        assert_eq!(c.release(HOLD_POINTER, 9000.0), None);
        assert_eq!(c.left_ms, 3000.0, "no time passed while held");
        // The focus leaves: the three seconds run from now.
        assert_eq!(c.release(HOLD_FOCUS, 9500.0), Some(3000.0));
        assert_eq!(c.since, Some(9500.0));
        // A release of something that did not hold changes nothing.
        assert_eq!(c.release(HOLD_FOCUS, 9600.0), None);
    }

    #[test]
    fn after_a_hold_a_toast_stays_long_enough_to_read_again() {
        let mut c = Countdown::start(1000.0, 0.0);
        assert!(c.hold(HOLD_POINTER, 990.0));
        assert!((c.left_ms - 10.0).abs() < 1e-9);
        assert_eq!(c.release(HOLD_POINTER, 5000.0), Some(AFTER_HOLD_MS));
        // Held long after its time ran out: still the minimum.
        let mut late = Countdown::start(100.0, 0.0);
        late.hold(HOLD_FOCUS, 500.0);
        assert_eq!(late.left_ms, 0.0);
        assert_eq!(late.release(HOLD_FOCUS, 600.0), Some(AFTER_HOLD_MS));
    }
}

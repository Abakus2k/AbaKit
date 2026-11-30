//! Toasts: short messages over the page (a confirmation, the error of an action, "Deleted. Undo").
//!
//! The app provides one [`Toasts`] as context and puts one [`ToastArea`] after its shell. Each
//! toast goes by itself after its time; its x, its action button and a sideways swipe dismiss it
//! earlier. While a [`crate::Sheet`] is open, the app-wide area hides and the sheet shows the same
//! stack inside itself: a modal `<dialog>` covers everything else, so a toast outside it would sit
//! behind the backdrop. No browser dialog anywhere.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::icon::{Icon, icon};
use crate::util::after;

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
    /// Shown in the danger colours.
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

/// The pure rules of the stack and of the swipe.
pub mod rules {
    /// A finger that moved this far sideways (and more sideways than up or down) dismisses a
    /// toast.
    pub const SWIPE_PX: f64 = 48.0;
    /// From this far sideways the toast follows the finger (below it a tap stays a tap).
    pub const DRAG_PX: f64 = 8.0;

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
}

/// The app's toasts: provide one as context (`provide_context(Toasts::new())`), read it with
/// [`use_toasts`].
#[derive(Clone, Copy)]
pub struct Toasts {
    list: RwSignal<Vec<Toast>>,
    /// Open sheets: while there is one, the app-wide area hides.
    sheets: RwSignal<u32>,
    config: ToastConfig,
    dismiss_label: Signal<String>,
}

impl Default for Toasts {
    fn default() -> Self {
        Self::new()
    }
}

impl Toasts {
    /// With the [`ToastConfig`] defaults and the English label "Dismiss" on each toast's x.
    pub fn new() -> Self {
        Toasts {
            list: RwSignal::new(Vec::new()),
            sheets: RwSignal::new(0),
            config: ToastConfig::default(),
            dismiss_label: Signal::stored("Dismiss".to_string()),
        }
    }

    /// Other times or another number of toasts at once.
    pub fn with_config(mut self, config: ToastConfig) -> Self {
        self.config = config;
        self
    }

    /// The accessible name of each toast's x, in the app's language.
    pub fn with_dismiss_label(mut self, label: impl Into<Signal<String>>) -> Self {
        self.dismiss_label = label.into();
        self
    }

    /// Shows a toast for `ms` milliseconds and returns its id. The other methods are shorthands.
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
        self.list.update(|list| {
            rules::push(list, toast, max, |t| t.action.is_some());
        });
        after(ms, move || self.dismiss(id));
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
    }

    /// The toasts that show now, oldest first.
    pub fn current(self) -> Vec<Toast> {
        self.list.get_untracked()
    }

    /// A sheet opened or closed (the sheets count themselves).
    pub(crate) fn sheet_opened(self, open: bool) {
        self.sheets.try_update(|n| {
            *n = if open { *n + 1 } else { n.saturating_sub(1) };
        });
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
    let shown = move || {
        if in_sheet || toasts.sheets.get() == 0 {
            toasts.list.get()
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
/// enough.
#[component]
fn ToastView(toast: Toast, toasts: Toasts) -> impl IntoView {
    let id = toast.id;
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
    let details = (!toast.details.is_empty()).then(|| {
        let lines = toast.details.clone();
        view! { <ul>{lines.into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}</ul> }
    });
    let action = toast.action.clone().map(|(label, run)| {
        view! {
            <button
                class="toast-action"
                type="button"
                on:click=move |_| {
                    toasts.dismiss(id);
                    run();
                }
            >
                {label}
            </button>
        }
    });
    let label = toasts.dismiss_label;
    // The drag moves the toast through CSSOM (style properties), which the apps' CSP allows; a
    // style attribute it would refuse.
    view! {
        <div
            class="toast"
            class:error=toast.error
            class:dragging=move || dragging.get()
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
                on:click=move |_| toasts.dismiss(id)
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
}

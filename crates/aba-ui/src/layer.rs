//! The phone's back gesture closes what is open on top of the page (a sheet, a menu, an editor)
//! instead of leaving the page.
//!
//! Opening a layer pushes a history entry with the same URL that names the layer; going back
//! pops it and closes the layers above the entry it lands on. Closing a layer from the page (its
//! close button) goes back one entry when the layer is the top one, so an open layer below it (an
//! editor with unsaved text under a menu) stays open. A [`BackGuard`] can hold a layer open (a
//! form with unsaved changes), and [`close_then`] closes a layer and runs a navigation once the
//! browser has taken its step back.
//!
//! While a layer is open the page's history entry leaves the scrolling alone (0.11.0), so the step
//! back does not move a page that was scrolled behind the layer.
//!
//! The router of the app sees these entries as popstate events on an unchanged URL; an app whose
//! own popstate code must ignore them asks [`is_layer_state`].

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

use leptos::prelude::*;

use crate::util::{after, in_browser};

/// The history state of a layer's entry: this prefix and the layer's id.
const LAYER_STATE: &str = "aba-layer:";

/// The page's open layers and their history entries.
#[derive(Default)]
struct LayerStack {
    /// The last id given out. Ids only grow, also across reloads: they start at the clock.
    last: u64,
    /// The layers that are open and whose entry is in the history.
    open: BTreeSet<u64>,
    /// Entries of layers that closed while a layer above them was open: the history cannot drop
    /// an entry in the middle, so a step back onto one goes on by itself.
    dead: BTreeSet<u64>,
    /// The listener that skips dead entries is installed.
    listening: bool,
    /// The page's history entry was told to leave the scrolling alone.
    scroll_held: bool,
}

thread_local! {
    static LAYERS: RefCell<LayerStack> = RefCell::new(LayerStack::default());
}

/// Whether a history entry's state belongs to a layer, not to a page.
pub fn is_layer_state(state: &wasm_bindgen::JsValue) -> bool {
    layer_of_state(state) != 0
}

/// The layer id in a history entry's state; 0 for a page's entry.
fn layer_of_state(state: &wasm_bindgen::JsValue) -> u64 {
    state.as_string().map_or(0, |s| layer_of(&s))
}

/// The layer id in a state text; 0 when it is none.
fn layer_of(state: &str) -> u64 {
    state
        .strip_prefix(LAYER_STATE)
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// The pure rules of the layer stack.
pub mod rules {
    use std::collections::BTreeSet;

    /// What closing a layer from the page does to the history.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Close {
        /// The layer's entry is the top one: one step back.
        Back,
        /// A layer above it is open: the entry stays and is skipped later.
        Leave,
    }

    /// Closing layer `id` from the page, with `open` the open layers (`id` among them).
    pub fn close(open: &BTreeSet<u64>, id: u64) -> Close {
        if open.iter().next_back().is_none_or(|top| *top <= id) {
            Close::Back
        } else {
            Close::Leave
        }
    }

    /// After a step back that landed on the entry of layer `current` (0: a page's entry): the
    /// open layers above it, which close.
    pub fn closed_by_pop(open: &BTreeSet<u64>, current: u64) -> Vec<u64> {
        open.iter().copied().filter(|id| *id > current).collect()
    }

    /// What a step back that landed on `current` does to layer `mine`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum OnPop {
        /// It landed on the layer's own entry or one above it: nothing.
        Stay,
        /// The layer closes.
        Close,
        /// The layer would close, but its guard holds it: its entry goes back into the history.
        Keep,
    }

    /// The rule for layer `mine` after a step back; `held` asks its guard (only when needed).
    pub fn on_pop(
        open: &BTreeSet<u64>,
        current: u64,
        mine: u64,
        held: impl FnOnce() -> bool,
    ) -> OnPop {
        if !closed_by_pop(open, current).contains(&mine) {
            OnPop::Stay
        } else if held() {
            OnPop::Keep
        } else {
            OnPop::Close
        }
    }
}

type Keep = Arc<dyn Fn() -> bool + Send + Sync>;
type OnKept = Arc<dyn Fn() + Send + Sync>;

/// Holds a layer open against every way out (back, Escape, the backdrop, the close button)
/// while its content says so, such as a form with unsaved changes. A [`crate::Sheet`] provides
/// one to its content as context; a form reads it with `use_context::<BackGuard>()` and sets
/// it while it is mounted. A form that never sets it changes nothing.
#[derive(Clone, Copy)]
pub struct BackGuard {
    slot: StoredValue<Option<(Keep, OnKept)>>,
}

impl Default for BackGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl BackGuard {
    pub fn new() -> Self {
        BackGuard {
            slot: StoredValue::new(None),
        }
    }

    /// While `keep()` is true, a way out leaves the layer open and runs `on_kept` (which shows
    /// why, for example a bar with "Discard changes").
    pub fn set(
        &self,
        keep: impl Fn() -> bool + Send + Sync + 'static,
        on_kept: impl Fn() + Send + Sync + 'static,
    ) {
        self.slot
            .try_set_value(Some((Arc::new(keep), Arc::new(on_kept))));
    }

    /// Lets the layer close again.
    pub fn clear(&self) {
        self.slot.try_set_value(None);
    }

    /// Whether the layer stays; tells the content when it does.
    pub fn holds(&self) -> bool {
        let Some((keep, on_kept)) = self.slot.try_get_value().flatten() else {
            return false;
        };
        let held = keep();
        if held {
            on_kept();
        }
        held
    }
}

/// Makes the back gesture close what `open` shows. Call it once, in the component that owns
/// `open`.
pub fn back_closes(open: RwSignal<bool>) {
    back_closes_with(open, None);
}

/// [`back_closes`] with a [`BackGuard`] that can hold the layer open; provide it as context to
/// the content that sets it.
pub fn back_closes_guarded(open: RwSignal<bool>) -> BackGuard {
    let guard = BackGuard::new();
    back_closes_with(open, Some(guard));
    guard
}

fn layer_state(id: u64) -> wasm_bindgen::JsValue {
    wasm_bindgen::JsValue::from_str(&format!("{LAYER_STATE}{id}"))
}

fn back_closes_with(open: RwSignal<bool>, guard: Option<BackGuard>) {
    if !in_browser() {
        return;
    }
    install_skip_listener();
    // This layer's id while its entry is in the history (0: none).
    let id = StoredValue::new(0_u64);
    // The layer closed because of a step back: no second step back.
    let popped = StoredValue::new(false);
    Effect::new(move |_| {
        let is_open = open.get();
        let history = window().history().ok();
        let mine = id.get_value();
        if is_open && mine == 0 {
            let new_id = LAYERS.with_borrow_mut(|l| {
                l.last = (l.last + 1).max(js_sys::Date::now() as u64);
                l.open.insert(l.last);
                l.last
            });
            if let Some(h) = &history {
                hold_scroll();
                let _ = h.push_state_with_url(&layer_state(new_id), "", None);
            }
            id.set_value(new_id);
        } else if !is_open && mine != 0 {
            id.set_value(0);
            let was_popped = popped.get_value();
            let step = LAYERS.with_borrow_mut(|l| {
                let step = rules::close(&l.open, mine);
                l.open.remove(&mine);
                if step == rules::Close::Leave && !was_popped {
                    l.dead.insert(mine);
                }
                step
            });
            if !was_popped
                && step == rules::Close::Back
                && let Some(h) = &history
            {
                let _ = h.back();
            }
            popped.set_value(false);
        }
    });
    let listener = window_event_listener(leptos::ev::popstate, move |ev| {
        let mine = id.get_value();
        if mine == 0 || !open.get_untracked() {
            return;
        }
        let current = layer_of_state(&ev.state());
        let open_now = LAYERS.with_borrow(|l| l.open.clone());
        let held = || guard.is_some_and(|g| g.holds());
        match rules::on_pop(&open_now, current, mine, held) {
            rules::OnPop::Stay => {}
            rules::OnPop::Close => {
                popped.set_value(true);
                open.set(false);
            }
            rules::OnPop::Keep => {
                // Its entry is gone: put it back, so the next step back reaches this layer again.
                if let Ok(h) = window().history() {
                    hold_scroll();
                    let _ = h.push_state_with_url(&layer_state(mine), "", None);
                }
            }
        }
    });
    // Unmounted while open (a link inside navigated away): the extra entry stays, and a step
    // back over it lands on the same page, which is harmless.
    on_cleanup(move || {
        listener.remove();
        let mine = id.get_value();
        if mine != 0 {
            let last = LAYERS.with_borrow_mut(|l| {
                l.open.remove(&mine);
                l.open.is_empty()
            });
            if last {
                give_scroll_back();
            }
        }
    });
}

/// Sets `history.scrollRestoration` to `to` when it is `from`; whether it was.
fn swap_restoration(from: &str, to: &str) -> bool {
    let Ok(history) = window().history() else {
        return false;
    };
    let key = wasm_bindgen::JsValue::from_str("scrollRestoration");
    let is = js_sys::Reflect::get(&history, &key).ok();
    is.and_then(|v| v.as_string()).as_deref() == Some(from)
        && js_sys::Reflect::set(&history, &key, &to.into()).unwrap_or(false)
}

/// The page scrolls on behind a sheet or beside a menu, and the step back over the layer's entry
/// would put it where it was when the layer opened. So before an entry goes on top of the page's,
/// the page's is told to leave the scrolling alone.
fn hold_scroll() {
    if swap_restoration("auto", "manual") {
        LAYERS.with_borrow_mut(|l| l.scroll_held = true);
    }
}

/// Back on a page's own entry, or the last layer gone another way: the browser scrolls again.
fn give_scroll_back() {
    if LAYERS.with_borrow_mut(|l| std::mem::take(&mut l.scroll_held)) {
        swap_restoration("manual", "auto");
    }
}

/// Once per page: a step back onto the entry of a layer that closed out of order goes on by
/// one more entry (that layer is not there to close any more).
fn install_skip_listener() {
    let first = LAYERS.with_borrow_mut(|l| !std::mem::replace(&mut l.listening, true));
    if !first {
        return;
    }
    let handle = window_event_listener(leptos::ev::popstate, |ev| {
        let current = layer_of_state(&ev.state());
        if current == 0 {
            give_scroll_back();
        }
        let skip = current != 0 && LAYERS.with_borrow_mut(|l| l.dead.remove(&current));
        if skip && let Ok(h) = window().history() {
            let _ = h.back();
        }
    });
    // For the page's whole life.
    std::mem::forget(handle);
}

/// Closes a layer that [`back_closes`] manages and runs `then` once the browser has taken the
/// step back that closing makes. A navigation at the same moment would race with that step and
/// land on the wrong page. Without a step back (the layer was not open, or the host) `then`
/// runs at once; a timer of 400 ms runs it when no popstate comes.
pub fn close_then(open: RwSignal<bool>, then: impl FnOnce() + 'static) {
    if !open.get_untracked() || !in_browser() {
        open.set(false);
        then();
        return;
    }
    let slot = Rc::new(RefCell::new(Some(then)));
    let handle = Rc::new(RefCell::new(None::<WindowListenerHandle>));
    let fire = {
        let (slot, handle) = (slot.clone(), handle.clone());
        Rc::new(move || {
            if let Some(h) = handle.borrow_mut().take() {
                // Not from inside its own callback.
                after(0, move || h.remove());
            }
            // Taken first: `then` may come back here (a step back while it runs).
            let then = slot.borrow_mut().take();
            if let Some(f) = then {
                f();
            }
        })
    };
    let on_pop = fire.clone();
    *handle.borrow_mut() = Some(window_event_listener(leptos::ev::popstate, move |_| {
        on_pop()
    }));
    after(400, move || fire());
    open.set(false);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::rules::*;
    use super::*;

    #[test]
    fn a_state_names_its_layer() {
        assert_eq!(layer_of("aba-layer:1764500000000"), 1_764_500_000_000);
        assert_eq!(layer_of("aba-layer:x"), 0);
        assert_eq!(layer_of("/some/page"), 0);
        assert_eq!(layer_of(""), 0);
    }

    #[test]
    fn the_top_layer_steps_back_and_one_below_leaves_its_entry() {
        // A panel (10) is open, a picker (20) opened above it.
        let open: BTreeSet<u64> = [10, 20].into();
        assert_eq!(close(&open, 20), Close::Back);
        assert_eq!(close(&open, 10), Close::Leave);
        assert_eq!(close(&BTreeSet::new(), 7), Close::Back);
        // Back with both open closes the picker only; back to a page's entry closes both.
        assert_eq!(closed_by_pop(&open, 10), [20]);
        assert_eq!(closed_by_pop(&open, 0), [10, 20]);
        // After the picker's own step back, landing on the panel's entry closes nothing.
        assert!(closed_by_pop(&[10].into(), 10).is_empty());
    }

    #[test]
    fn a_guard_holds_only_the_layer_that_would_close() {
        let open: BTreeSet<u64> = [10, 20].into();
        // Back onto the panel's entry: the picker closes (its guard is asked and says no) ...
        assert_eq!(on_pop(&open, 10, 20, || false), OnPop::Close);
        // ... and the panel is not even asked.
        assert_eq!(on_pop(&open, 10, 10, || panic!("asked")), OnPop::Stay);
        // Back onto the page: a held panel stays, a free one closes.
        let panel: BTreeSet<u64> = [10].into();
        assert_eq!(on_pop(&panel, 0, 10, || true), OnPop::Keep);
        assert_eq!(on_pop(&panel, 0, 10, || false), OnPop::Close);
    }

    #[test]
    fn a_guard_holds_while_its_content_says_so() {
        let owner = Owner::new();
        owner.with(|| {
            let guard = BackGuard::new();
            assert!(!guard.holds(), "an unset guard lets go");
            let dirty = Arc::new(std::sync::atomic::AtomicBool::new(true));
            let told = Arc::new(std::sync::atomic::AtomicU32::new(0));
            let (d, t) = (dirty.clone(), told.clone());
            guard.set(
                move || d.load(std::sync::atomic::Ordering::Relaxed),
                move || {
                    t.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                },
            );
            assert!(guard.holds());
            assert_eq!(told.load(std::sync::atomic::Ordering::Relaxed), 1);
            dirty.store(false, std::sync::atomic::Ordering::Relaxed);
            assert!(!guard.holds());
            assert_eq!(told.load(std::sync::atomic::Ordering::Relaxed), 1);
            guard.set(|| true, || {});
            guard.clear();
            assert!(!guard.holds());
        });
    }

    #[test]
    fn close_then_on_the_host_closes_and_runs_at_once() {
        let owner = Owner::new();
        owner.with(|| {
            let open = RwSignal::new(true);
            let ran = Rc::new(RefCell::new(false));
            let r = ran.clone();
            close_then(open, move || *r.borrow_mut() = true);
            assert!(!open.get_untracked());
            assert!(*ran.borrow());
        });
    }
}

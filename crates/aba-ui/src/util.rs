//! Small helpers the widgets share, and two an app uses next to them: [`uid`] and [`Load`].
//!
//! The crate-private ones touch the document, timers and the focus only in a browser, so every
//! widget renders to HTML on the host (the markup tests) as well.

use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

/// A page-wide unique id for `for`, `aria-labelledby` and `aria-describedby`: `prefix-N`.
pub fn uid(prefix: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("{prefix}-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// What a screen shows while it waits for data: the app names its error type
/// (`type Load<T> = aba_ui::Load<T, ApiError>;`).
#[derive(Debug, Clone, PartialEq)]
pub enum Load<T, E> {
    Loading,
    Ready(T),
    Failed(E),
}

impl<T, E> From<Result<T, E>> for Load<T, E> {
    fn from(result: Result<T, E>) -> Self {
        match result {
            Ok(value) => Load::Ready(value),
            Err(error) => Load::Failed(error),
        }
    }
}

/// Runs `fut` and stores its result in `target` (which the caller set to [`Load::Loading`]).
pub fn spawn_load<T, E, F>(target: RwSignal<Load<T, E>>, fut: F)
where
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    F: Future<Output = Result<T, E>> + 'static,
{
    spawn_local(async move {
        let result = fut.await;
        target.try_set(result.into());
    });
}

/// Whether this runs in a browser. The widgets touch the document, the history, timers and
/// storage only there, so the same components render to HTML on the host (the markup tests).
pub(crate) const fn in_browser() -> bool {
    cfg!(all(target_arch = "wasm32", target_os = "unknown"))
}

/// `setTimeout` in a browser; nothing on the host.
pub(crate) fn after(ms: u64, f: impl FnOnce() + 'static) {
    if in_browser() {
        set_timeout(f, Duration::from_millis(ms));
    }
}

/// `setTimeout` with a handle that cancels it; `None` on the host (nothing runs there).
pub(crate) fn after_cancellable(ms: f64, f: impl FnOnce() + 'static) -> Option<TimeoutHandle> {
    if !in_browser() {
        return None;
    }
    let ms = if ms.is_finite() { ms.max(0.0) } else { 0.0 };
    set_timeout_with_handle(f, Duration::from_millis(ms.round() as u64)).ok()
}

/// The clock in milliseconds (`Date.now()`); 0 on the host.
pub(crate) fn now_ms() -> f64 {
    if in_browser() {
        js_sys::Date::now()
    } else {
        0.0
    }
}

/// The page's document, in a browser.
pub(crate) fn document_of_page() -> Option<web_sys::Document> {
    if !in_browser() {
        return None;
    }
    web_sys::window()?.document()
}

/// The `<html>` element, in a browser.
pub(crate) fn root_element() -> Option<web_sys::Element> {
    document_of_page()?.document_element()
}

/// The element with `id`, in a browser.
pub(crate) fn element_by_id(id: &str) -> Option<web_sys::HtmlElement> {
    document_of_page()?
        .get_element_by_id(id)?
        .dyn_into::<web_sys::HtmlElement>()
        .ok()
}

/// Puts the focus on the element with `id` (nothing when there is none).
pub(crate) fn focus_id(id: &str) {
    if let Some(el) = element_by_id(id) {
        let _ = el.focus();
    }
}

/// The element that has the focus, in a browser.
pub(crate) fn active_element() -> Option<web_sys::Element> {
    document_of_page()?.active_element()
}

/// The index of the item a roving-focus key leads to in a row of `len` items (tabs, a segmented
/// control): `ArrowRight`/`ArrowDown` the next one, `ArrowLeft`/`ArrowUp` the previous one, both
/// wrapping, `Home` the first, `End` the last; `None` for any other key. `vertical` says whether
/// the up and down arrows move too (a tablist moves with left and right only, so up and down
/// still scroll the page).
pub fn roving_target(key: &str, current: usize, len: usize, vertical: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let current = current.min(len - 1);
    match key {
        "ArrowRight" => Some((current + 1) % len),
        "ArrowLeft" => Some((current + len - 1) % len),
        "ArrowDown" if vertical => Some((current + 1) % len),
        "ArrowUp" if vertical => Some((current + len - 1) % len),
        "Home" => Some(0),
        "End" => Some(len - 1),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_keep_their_prefix() {
        let (a, b) = (uid("f"), uid("f"));
        assert_ne!(a, b);
        assert!(a.starts_with("f-") && b.starts_with("f-"), "{a} {b}");
    }

    #[test]
    fn a_result_becomes_a_load_state() {
        assert_eq!(Load::<u8, String>::from(Ok(3)), Load::Ready(3));
        assert_eq!(
            Load::<u8, String>::from(Err("gone".into())),
            Load::Failed("gone".into())
        );
    }

    #[test]
    fn the_host_is_no_browser() {
        assert!(!in_browser());
        assert!(root_element().is_none());
        assert!(element_by_id("main").is_none());
        assert!(active_element().is_none());
        assert_eq!(now_ms(), 0.0);
        assert!(after_cancellable(10.0, || {}).is_none());
    }

    #[test]
    fn the_arrow_keys_rove_and_wrap() {
        assert_eq!(roving_target("ArrowRight", 0, 3, false), Some(1));
        assert_eq!(roving_target("ArrowRight", 2, 3, false), Some(0), "wraps");
        assert_eq!(roving_target("ArrowLeft", 0, 3, false), Some(2), "wraps");
        assert_eq!(roving_target("Home", 2, 3, false), Some(0));
        assert_eq!(roving_target("End", 0, 3, false), Some(2));
        assert_eq!(roving_target("ArrowDown", 0, 3, false), None, "a tablist");
        assert_eq!(roving_target("ArrowDown", 0, 3, true), Some(1));
        assert_eq!(roving_target("ArrowUp", 0, 3, true), Some(2));
        assert_eq!(roving_target("Enter", 0, 3, true), None);
        assert_eq!(
            roving_target("ArrowRight", 0, 0, false),
            None,
            "nothing to move to"
        );
        assert_eq!(
            roving_target("ArrowRight", 9, 3, false),
            Some(0),
            "a lost index"
        );
    }
}

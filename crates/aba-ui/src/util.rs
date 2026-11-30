//! Small helpers the widgets share, and two an app uses next to them: [`uid`] and [`Load`].

use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;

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

/// The `<html>` element, in a browser.
pub(crate) fn root_element() -> Option<web_sys::Element> {
    if !in_browser() {
        return None;
    }
    web_sys::window()?.document()?.document_element()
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
    }
}

//! Small helpers the widgets share, and two an app uses next to them: [`uid`] and [`Load`].
//!
//! The crate-private ones touch the document, timers and the focus only in a browser, so every
//! widget renders to HTML on the host (the markup tests) as well.

use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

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

/// A number that moves after something `track` reads changed, but at most once in `ms`; the last
/// change is always followed by one. What a widget redraws by when its data come faster than
/// anyone can look. It stands still on the host.
pub(crate) fn throttled(ms: f64, track: impl Fn() + 'static) -> Signal<u32> {
    let turn = RwSignal::new(0_u32);
    if in_browser() {
        let last = StoredValue::new(f64::NEG_INFINITY);
        let waiting = StoredValue::new(false);
        let step = move || {
            waiting.try_set_value(false);
            last.try_set_value(now_ms());
            turn.try_update(|n| *n = n.wrapping_add(1));
        };
        Effect::new(move |_| {
            track();
            if waiting.get_value() {
                return;
            }
            let left = last.get_value() + ms - now_ms();
            if left <= 0.0 {
                step();
            } else {
                waiting.set_value(true);
                after(left.ceil() as u64, step);
            }
        });
    }
    turn.into()
}

/// Offers `blob` as a file download named `file_name`: a link with `download` that is clicked
/// (the CSP allows it). `true` once the link was clicked, `false` when the browser refused
/// (no document, no address for the `Blob`) and on the host.
pub(crate) fn offer_blob(file_name: &str, blob: &web_sys::Blob) -> bool {
    if !in_browser() {
        return false;
    }
    let Some(document) = document_of_page() else {
        return false;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(blob) else {
        return false;
    };
    let Ok(a) = document
        .create_element("a")
        .map(|e| e.unchecked_into::<web_sys::HtmlAnchorElement>())
    else {
        let _ = web_sys::Url::revoke_object_url(&url);
        return false;
    };
    a.set_href(&url);
    a.set_download(file_name);
    a.click();
    // The download has its own copy once it started.
    after(10_000, move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    true
}

/// Offers `bytes` as a file download named `file_name` of type `mime` (an STL file, a ZIP, a
/// bank's cp1252 export): the bytes arrive in the file as they are. The twin of `download_text`
/// for what is no text. Nothing on the host. An app that must tell a refused download (a toast)
/// calls [`try_download_bytes`].
pub fn download_bytes(file_name: &str, mime: &str, bytes: &[u8]) {
    let _ = try_download_bytes(file_name, mime, bytes);
}

/// [`download_bytes`] that tells whether the browser got the file: `true` once the download link
/// was clicked, `false` when the browser refused it (no document, the `Blob` or its address
/// failed) and on the host.
pub fn try_download_bytes(file_name: &str, mime: &str, bytes: &[u8]) -> bool {
    if !in_browser() {
        return false;
    }
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    match web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options) {
        Ok(blob) => offer_blob(file_name, &blob),
        Err(_) => false,
    }
}

/// The clock in milliseconds (`Date.now()`); 0 on the host.
pub(crate) fn now_ms() -> f64 {
    if in_browser() {
        js_sys::Date::now()
    } else {
        0.0
    }
}

/// Milliseconds since the page was loaded (`performance.now()`), for measuring how long something
/// took: unlike [`now_ms`] it never jumps when the computer's clock is set. 0 on the host.
pub(crate) fn monotonic_ms() -> f64 {
    if !in_browser() {
        return 0.0;
    }
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or_else(now_ms, |p| p.now())
}

/// Whether a button takes no press now: `disabled`, in a disabled `fieldset` (pointers reach such a
/// button all the same), or `aria-disabled` (busy, and it keeps the focus).
pub(crate) fn is_off(button: &web_sys::Element) -> bool {
    button
        .matches(":disabled, [aria-disabled='true']")
        .unwrap_or(false)
}

/// A listener on the window that hears an event before every element does.
type Capture = Closure<dyn FnMut(web_sys::Event)>;

thread_local! {
    /// The capture listeners of mounted views, by id (as `SIZE_WATCHES`).
    static CAPTURES: RefCell<HashMap<String, (&'static str, Capture)>> = RefCell::new(HashMap::new());
}

/// Listens to `event` on the window in the capture phase, so before the page's elements and its
/// other listeners, and also to events that do not bubble (`scroll`). For the page's whole life.
pub(crate) fn capture_for_good(event: &'static str, f: impl FnMut(web_sys::Event) + 'static) {
    if let Some(w) = in_browser().then(web_sys::window).flatten() {
        let f = Capture::new(f);
        let _ =
            w.add_event_listener_with_callback_and_bool(event, f.as_ref().unchecked_ref(), true);
        f.forget();
    }
}

/// [`capture_for_good`] on `target`, and passive: the browser never waits for it before it scrolls.
/// Gives what takes the listener off again.
pub(crate) fn capture_passive(
    target: &web_sys::EventTarget,
    event: &'static str,
    f: impl FnMut(web_sys::Event) + 'static,
) -> Result<impl FnOnce() + 'static, wasm_bindgen::JsValue> {
    // The browser keeps the closure as long as anything can call it: it may end itself.
    let f = Capture::new(f).into_js_value();
    let how = web_sys::AddEventListenerOptions::new();
    how.set_capture(true);
    how.set_passive(true);
    target.add_event_listener_with_callback_and_add_event_listener_options(
        event,
        f.unchecked_ref(),
        &how,
    )?;
    let target = target.clone();
    Ok(move || {
        let _ = target.remove_event_listener_with_callback_and_bool(event, f.unchecked_ref(), true);
    })
}

/// [`capture_for_good`], until the calling view goes.
pub(crate) fn capture(event: &'static str, f: impl FnMut(web_sys::Event) + 'static) {
    // Asked in this order: off the browser there is no window to ask for.
    let Some(w) = in_browser().then(web_sys::window).flatten() else {
        return;
    };
    let f = Capture::new(f);
    let _ = w.add_event_listener_with_callback_and_bool(event, f.as_ref().unchecked_ref(), true);
    let id = uid("capture");
    CAPTURES.with_borrow_mut(|m| m.insert(id.clone(), (event, f)));
    on_cleanup(move || {
        if let Some((event, f)) = CAPTURES.with_borrow_mut(|m| m.remove(&id))
            && let Some(w) = web_sys::window()
        {
            let _ = w.remove_event_listener_with_callback_and_bool(
                event,
                f.as_ref().unchecked_ref(),
                true,
            );
        }
    });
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

/// A size observer and its callback.
type SizeWatch = (web_sys::ResizeObserver, Closure<dyn FnMut()>);

thread_local! {
    /// The size observers of mounted elements, by id (a `Closure` cannot be in a view's cleanup,
    /// which must be `Send`).
    static SIZE_WATCHES: RefCell<HashMap<String, SizeWatch>> = RefCell::new(HashMap::new());
}

/// Calls `told` with the element's box (width, height) in px when it appears and whenever its size
/// changes, until the calling view goes. Nothing on the host.
pub(crate) fn on_size(node: NodeRef<leptos::html::Div>, told: impl Fn(f64, f64) + Clone + 'static) {
    if !in_browser() {
        return;
    }
    let id = uid("size");
    let mine = id.clone();
    Effect::new(move |_| {
        let Some(el) = node.get() else {
            return;
        };
        let el: web_sys::Element = el.into();
        let watched = el.clone();
        let told = told.clone();
        let read = Closure::<dyn FnMut()>::new(move || {
            let area = watched.get_bounding_client_rect();
            told(area.width(), area.height());
        });
        let Ok(observer) = web_sys::ResizeObserver::new(read.as_ref().unchecked_ref()) else {
            return;
        };
        // The first observation reports the size at once.
        observer.observe(&el);
        let before = SIZE_WATCHES.with_borrow_mut(|m| m.insert(mine.clone(), (observer, read)));
        if let Some((observer, _)) = before {
            observer.disconnect();
        }
    });
    on_cleanup(move || {
        if let Some((observer, _)) = SIZE_WATCHES.with_borrow_mut(|m| m.remove(&id)) {
            observer.disconnect();
        }
    });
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
    fn a_download_of_bytes_is_refused_on_the_host() {
        assert!(!try_download_bytes(
            "a.bin",
            "application/octet-stream",
            &[0, 255]
        ));
        download_bytes("a.bin", "application/octet-stream", &[]);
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

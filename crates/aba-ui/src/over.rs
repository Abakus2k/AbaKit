//! What lies over everything: one layer per page for the notices with `over` (0.12.0), above the
//! page and above an open modal dialog.
//!
//! A sheet is a modal `<dialog>`: it lies in the browser's top layer, and everything outside its
//! own element can be neither pressed nor heard. So the layer (`div.over-layer`, a manual popover)
//! is moved into the topmost open dialog and shown after it, which puts it above. It holds the
//! notices themselves, moved there from their place in the page, and two live regions that are
//! there before their text is.
//!
//! [`crate::Sheet`] and the full screen of the pictures tell this module when they open and close
//! ([`modal_opened`], [`modal_closed`]). Every new way to open or to close a modal dialog of the
//! kit must do the same. A close that nobody reported is seen from the dialog's `open` attribute.
//! The same list says which dialogs a key may pass ([`open_dialogs`], 0.13.0): one that is not on it
//! stops every key.
//!
//! Nothing here runs inside a borrow of the state while it changes the document: moving or
//! removing an element that has the focus sends its events at once, and they come back in here.

use std::cell::RefCell;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::js;
use crate::util::{
    active_element, after, capture_for_good, document_of_page, in_browser, monotonic_ms,
};

/// How long the layer stands in its place before something is said there: a live region that comes
/// into the page together with its text is often not read.
const SETTLE_MS: f64 = 150.0;
/// A text that stood for a shorter time than this was perhaps not heard.
const HEARD_MS: f64 = 500.0;
/// How long a said text stays in its region: the same sentence later is then a new one.
const CLEAR_MS: u64 = 8_000;

/// What a notice says to a screen reader: its title and its text as one sentence each. `None`
/// when there is neither.
pub(crate) fn sentence(title: Option<&str>, text: Option<&str>) -> Option<String> {
    fn part(part: Option<&str>) -> Option<&str> {
        part.map(str::trim).filter(|p| !p.is_empty())
    }
    match (part(title), part(text)) {
        (Some(title), Some(text)) if title.ends_with(['.', '!', '?', ':', '…']) => {
            Some(format!("{title} {text}"))
        }
        (Some(title), Some(text)) => Some(format!("{title}. {text}")),
        (Some(one), None) | (None, Some(one)) => Some(one.to_string()),
        (None, None) => None,
    }
}

/// Something to say, and whose it is.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Said {
    id: u64,
    /// In the region with `role=alert`, else in the one with `role=status`.
    urgent: bool,
    text: String,
}

/// What waits to be said and what was said last.
#[derive(Debug)]
struct Speech {
    waiting: Vec<Said>,
    last: Vec<Said>,
    last_at: f64,
}

impl Speech {
    const fn new() -> Speech {
        Speech {
            waiting: Vec::new(),
            last: Vec::new(),
            last_at: f64::NEG_INFINITY,
        }
    }

    /// The newest sentence of a notice replaces the one of it that still waits.
    fn add(&mut self, said: Said) {
        self.waiting.retain(|w| w.id != said.id);
        self.waiting.push(said);
    }

    /// The notice is gone: what it had to say is no longer true.
    fn forget(&mut self, id: u64) {
        self.waiting.retain(|w| w.id != id);
        self.last.retain(|w| w.id != id);
    }

    /// Whether the last text stood long enough to be heard.
    fn was_heard(&self, now: f64) -> bool {
        now - self.last_at >= HEARD_MS
    }

    /// The layer moves and its regions are emptied: a text that was perhaps not heard is said
    /// again in the new place, unless its notice has something newer to say.
    fn interrupted(&mut self, now: f64) {
        if !self.was_heard(now) {
            let mut again = std::mem::take(&mut self.last);
            again.retain(|old| !self.waiting.iter().any(|w| w.id == old.id));
            again.append(&mut self.waiting);
            self.waiting = again;
        }
        self.last.clear();
        self.last_at = f64::NEG_INFINITY;
    }

    /// In how many ms the waiting sentences are said; none when nothing waits.
    fn due_in(&self, now: f64) -> Option<f64> {
        (!self.waiting.is_empty()).then(|| SETTLE_MS.max(self.last_at + HEARD_MS - now))
    }

    /// The texts of the two regions (alert, status), now that they are written.
    fn write(&mut self, now: f64) -> (String, String) {
        self.last = std::mem::take(&mut self.waiting);
        self.last_at = now;
        let of = |urgent: bool| {
            let texts: Vec<&str> = self
                .last
                .iter()
                .filter(|s| s.urgent == urgent)
                .map(|s| s.text.as_str())
                .collect();
            texts.join(" ")
        };
        (of(true), of(false))
    }
}

type FocusListener = Closure<dyn FnMut(web_sys::FocusEvent)>;

/// The layer's elements (handles: a clone is the same element).
#[derive(Clone)]
struct Layer {
    root: web_sys::HtmlElement,
    alert: web_sys::Element,
    status: web_sys::Element,
}

impl Layer {
    /// Empties both live regions.
    fn hush(&self) {
        self.alert.set_text_content(None);
        self.status.set_text_content(None);
    }
}

/// A notice in the layer.
struct Held {
    id: u64,
    element: web_sys::HtmlElement,
    /// Whether it was written inside `.legible`.
    legible: bool,
    said: Option<String>,
}

struct Over {
    /// The open modal dialogs of the kit, the last opened one at the end.
    dialogs: Vec<web_sys::HtmlDialogElement>,
    layer: Option<Layer>,
    /// The layer's focus listeners, for as long as it is there.
    listeners: Vec<FocusListener>,
    notices: Vec<Held>,
    speech: Speech,
    /// The control the focus came from when it went into the layer.
    came_from: Option<web_sys::HtmlElement>,
    /// The button that lost the focus because something went full screen over the layer.
    dropped: Option<web_sys::HtmlElement>,
    /// The number of the timer that says what waits; none while no timer runs.
    timer: Option<u32>,
    /// Counts the timers and the writes, so an old timer does nothing.
    turn: u32,
    next_id: u64,
    /// Whether this page's full screen changes are listened to.
    watches: bool,
}

thread_local! {
    static OVER: RefCell<Over> = const {
        RefCell::new(Over {
            dialogs: Vec::new(),
            layer: None,
            listeners: Vec::new(),
            notices: Vec::new(),
            speech: Speech::new(),
            came_from: None,
            dropped: None,
            timer: None,
            turn: 0,
            next_id: 0,
            watches: false,
        })
    };
}

/// Reads or changes the state. Nothing in `f` may touch the document (see the module's text).
fn with<R>(f: impl FnOnce(&mut Over) -> R) -> R {
    OVER.with_borrow_mut(f)
}

fn layer() -> Option<Layer> {
    with(|o| o.layer.clone())
}

// ---- the dialogs ------------------------------------------------------------------------------

/// A modal dialog of the kit was shown (`showModal`), for the first time or again: it is the
/// topmost one now, and the layer goes into it and above it.
pub(crate) fn modal_opened(dialog: &web_sys::HtmlDialogElement) {
    if !in_browser() {
        return;
    }
    with(|o| {
        o.dialogs.retain(|d| d != dialog);
        o.dialogs.push(dialog.clone());
    });
    watch_closing(dialog);
    place(true);
}

/// A modal dialog of the kit was closed, or goes with its view: the layer goes to the one below
/// it, or back to the page.
pub(crate) fn modal_closed(dialog: &web_sys::HtmlDialogElement) {
    if !in_browser() {
        return;
    }
    let known = with(|o| {
        let before = o.dialogs.len();
        o.dialogs.retain(|d| d != dialog);
        o.dialogs.len() != before
    });
    if known {
        place(false);
    }
}

/// The open dialogs of the page, the lowest first, when the kit itself opened every one of them;
/// `None` when one is somebody else's, whose keys and whose place in the top layer nobody here knows.
pub(crate) fn open_dialogs() -> Option<Vec<web_sys::HtmlDialogElement>> {
    let open = document_of_page().and_then(|d| d.query_selector_all("dialog[open]").ok());
    let Some(open) = open.filter(|open| open.length() > 0) else {
        return Some(Vec::new());
    };
    let mut known = with(|o| o.dialogs.clone());
    known.retain(|d| d.is_connected() && d.open());
    let is_known = |one: web_sys::Node| {
        known.iter().any(|d| {
            let d: &web_sys::Node = d;
            *d == one
        })
    };
    let all = (0..open.length()).filter_map(|i| open.get(i)).all(is_known);
    all.then_some(known)
}

/// Watches the `open` attribute of a dialog. The browser takes it away at once when it closes one
/// (Escape, the back gesture, a form's `method=dialog`), while the `close` event comes a task later,
/// after a frame may have been drawn, and the widget's own `open` may be false by then, so that it
/// reports nothing.
fn watch_closing(dialog: &web_sys::HtmlDialogElement) {
    thread_local! {
        static CLOSING: Option<web_sys::MutationObserver> = closing_observer();
    }
    CLOSING.with(|observer| {
        if let Some(observer) = observer {
            let what = web_sys::MutationObserverInit::new();
            what.set_attributes(true);
            what.set_attribute_filter(&js_sys::Array::of1(&"open".into()));
            // Observing the same element again replaces what was asked before.
            let _ = observer.observe_with_options(dialog, &what);
        }
    });
}

/// The one observer of the page, for as long as the page lasts.
fn closing_observer() -> Option<web_sys::MutationObserver> {
    let changed = Closure::<dyn FnMut()>::new(|| {
        let shut: Vec<web_sys::HtmlDialogElement> =
            with(|o| o.dialogs.iter().filter(|d| !d.open()).cloned().collect());
        for dialog in &shut {
            modal_closed(dialog);
        }
    });
    let observer = web_sys::MutationObserver::new(changed.as_ref().unchecked_ref()).ok()?;
    changed.forget();
    Some(observer)
}

/// Elements that show no children, so the layer cannot go into them.
const CHILDLESS: &str = "video, audio, img, canvas, iframe, object, embed, svg";

/// The element that is full screen, when the layer can go into it. Without an open modal dialog
/// everything outside it takes no press, as with a dialog.
fn full_screen(document: &web_sys::Document) -> Option<web_sys::Element> {
    let element = document.fullscreen_element()?;
    let page = document
        .body()
        .is_some_and(|body| element.contains(Some(&body)));
    (!page && !element.matches(CHILDLESS).unwrap_or(true)).then_some(element)
}

/// Where the layer belongs: in the topmost open dialog, else in what is full screen, else in the
/// page.
fn host() -> Option<web_sys::Element> {
    let dialogs = with(|o| o.dialogs.clone());
    dialogs
        .into_iter()
        .rev()
        .find(|d| d.is_connected() && d.open())
        .map(web_sys::Element::from)
        .or_else(|| {
            let document = document_of_page()?;
            full_screen(&document).or_else(|| document.body().map(web_sys::Element::from))
        })
}

// ---- the layer --------------------------------------------------------------------------------

/// Whether the layer can be seen: its popover is open, or it has none (an old browser, where the
/// stylesheet fixes it over its host).
fn is_shown(root: &web_sys::HtmlElement) -> bool {
    !root.has_attribute("popover") || root.matches(":popover-open").unwrap_or(false)
}

/// Shows the layer above everything that is in the top layer now.
fn show(root: &web_sys::HtmlElement) {
    // Showing a popover would put the focus on an element that asks for it; the notice never
    // takes the focus by itself.
    if let Ok(asking) = root.query_selector_all("[autofocus]") {
        for i in 0..asking.length() {
            if let Some(el) = asking
                .item(i)
                .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
            {
                let _ = el.remove_attribute("autofocus");
            }
        }
    }
    if js::get(root, "showPopover").is_none() {
        return;
    }
    if !root.has_attribute("popover") {
        let _ = root.set_attribute("popover", "manual");
    }
    js::call(root, "hidePopover", &[]);
    js::call(root, "showPopover", &[]);
    if !is_shown(root) {
        // The browser refused: fixed over its host, as without popovers.
        let _ = root.remove_attribute("popover");
    }
}

/// Puts the layer where it belongs; `again` shows it anew even when it is there already, because
/// something came into the top layer above it.
fn place(again: bool) {
    let (Some(layer), Some(host)) = (layer(), host()) else {
        return;
    };
    let root: &web_sys::Element = &layer.root;
    // Only something new in the top layer asks for the layer to be the last child. Without one, an
    // element the app put after it (another portal in `body`) is no reason to move it, which would
    // take the focus off a button of a notice and say a fresh sentence again.
    let there = if again {
        host.last_element_child().as_ref() == Some(root)
    } else {
        root.parent_element().as_ref() == Some(&host)
    };
    if there && !again && is_shown(&layer.root) {
        return;
    }
    // Emptied first: a region that moves with its text would be read again.
    with(|o| o.speech.interrupted(monotonic_ms()));
    layer.hush();
    // A move takes the focus off a button of a notice; where it came from stays known.
    let came_from = with(|o| o.came_from.clone());
    if !there {
        let _ = host.append_child(root);
    }
    show(&layer.root);
    with(|o| o.came_from = came_from);
    say_soon(true);
}

/// Whether something is full screen that the layer can go into and has not gone into yet.
fn covered(root: &web_sys::HtmlElement) -> bool {
    document_of_page()
        .and_then(|document| full_screen(&document))
        .is_some_and(|element| !element.contains(Some(root)))
}

/// Makes the layer with its two live regions, not in the page yet.
fn build() -> Option<(Layer, Vec<FocusListener>)> {
    let document = document_of_page()?;
    let root: web_sys::HtmlElement = document.create_element("div").ok()?.dyn_into().ok()?;
    root.set_class_name("over-layer");
    let region = |role: &str| {
        let region = document.create_element("span").ok()?;
        region.set_class_name("sr-only");
        let _ = region.set_attribute("role", role);
        let _ = root.append_child(&region);
        Some(region)
    };
    let (alert, status) = (region("alert")?, region("status")?);
    let related = |ev: &web_sys::FocusEvent| {
        ev.related_target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
    };
    // Where the focus came from, until it goes on to somewhere else, which includes nothing at all
    // (a press on a blank part of the page). Without the window's own focus it is the window that
    // lost it (the person is in another one), and that changes nothing.
    let inside = root.clone();
    let focus_in = FocusListener::new(move |ev: web_sys::FocusEvent| {
        if let Some(from) = related(&ev).filter(|el| !inside.contains(Some(el))) {
            with(|o| o.came_from = Some(from));
        }
    });
    let inside = root.clone();
    let focus_out = FocusListener::new(move |ev: web_sys::FocusEvent| {
        let left = match related(&ev) {
            Some(to) => !inside.contains(Some(&to)),
            // Something went full screen over the notices: the browser may take the focus off
            // their button before `fullscreenchange` says so, which then gives it back.
            None if covered(&inside) => {
                let button = ev
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok());
                with(|o| o.dropped = button);
                false
            }
            None => document_of_page().is_some_and(|d| d.has_focus().unwrap_or(false)),
        };
        if left {
            with(|o| o.came_from = None);
        }
    });
    let _ = root.add_event_listener_with_callback("focusin", focus_in.as_ref().unchecked_ref());
    let _ = root.add_event_listener_with_callback("focusout", focus_out.as_ref().unchecked_ref());
    let layer = Layer {
        root,
        alert,
        status,
    };
    Some((layer, vec![focus_in, focus_out]))
}

/// The legible look on the layer when one of its notices was written inside it.
fn dress(layer: &Layer) {
    let legible = with(|o| o.notices.iter().any(|n| n.legible));
    let _ = layer
        .root
        .class_list()
        .toggle_with_force("legible", legible);
}

// ---- the notices ------------------------------------------------------------------------------

/// A number for a new notice, for [`put`] and [`take`].
pub(crate) fn ticket() -> u64 {
    with(|o| {
        o.next_id += 1;
        o.next_id
    })
}

/// Moves `element` from its place in the page into the layer (once) and says its sentence; later
/// calls say the sentence when it is another one.
pub(crate) fn put(id: u64, element: &web_sys::HtmlElement, urgent: bool, sentence: Option<String>) {
    if !in_browser() {
        return;
    }
    let before = with(|o| {
        o.notices
            .iter_mut()
            .find(|n| n.id == id)
            .map(|held| std::mem::replace(&mut held.said, sentence.clone()))
    });
    if before.as_ref() == Some(&sentence) {
        return;
    }
    if before.is_none() {
        let layer = match layer() {
            Some(layer) => layer,
            None => {
                let Some((layer, listeners)) = build() else {
                    return;
                };
                with(|o| {
                    o.layer = Some(layer.clone());
                    o.listeners = listeners;
                });
                layer
            }
        };
        let legible = element.closest(".legible").ok().flatten().is_some();
        with(|o| {
            o.notices.push(Held {
                id,
                element: element.clone(),
                legible,
                said: sentence.clone(),
            });
        });
        let _ = layer.root.append_child(element);
        dress(&layer);
        watch_full_screen();
        place(false);
    }
    match sentence {
        Some(text) => say(Said { id, urgent, text }),
        None => with(|o| o.speech.forget(id)),
    }
}

/// The notice goes with its view: out of the layer, and the layer with the last one. The focus
/// goes back to where it came from when it was in the notice.
pub(crate) fn take(id: u64) {
    if !in_browser() {
        return;
    }
    let held = with(|o| {
        o.speech.forget(id);
        let at = o.notices.iter().position(|n| n.id == id)?;
        Some(o.notices.remove(at))
    });
    let Some(held) = held else {
        return;
    };
    let focused = active_element().is_some_and(|el| held.element.contains(Some(&el)));
    let back = if focused {
        with(|o| o.came_from.take())
    } else {
        None
    };
    held.element.remove();
    let last = with(|o| {
        if !o.notices.is_empty() {
            return None;
        }
        o.speech = Speech::new();
        o.timer = None;
        o.came_from = None;
        o.turn = o.turn.wrapping_add(1);
        Some((o.layer.take(), std::mem::take(&mut o.listeners)))
    });
    match last {
        // The listeners go after the element does.
        Some((layer, listeners)) => {
            if let Some(layer) = layer {
                layer.root.remove();
            }
            drop(listeners);
        }
        None => {
            if let Some(layer) = layer() {
                dress(&layer);
            }
        }
    }
    if let Some(back) = back {
        after(0, move || focus_again(&back));
    }
}

/// Puts the focus on `element` without scrolling the page, unless it went somewhere on purpose
/// meanwhile.
fn focus_again(element: &web_sys::HtmlElement) {
    let lost = active_element().is_none_or(|a| a.tag_name().eq_ignore_ascii_case("body"));
    if lost && element.is_connected() {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = element.focus_with_options(&options);
    }
}

/// What goes full screen comes into the top layer above the notices: they go into it, or are shown
/// again; and back when it ends.
fn watch_full_screen() {
    if !with(|o| std::mem::replace(&mut o.watches, true)) {
        capture_for_good("fullscreenchange", |_| {
            // A move takes the focus off a button of the notice. (When a dialog opens or closes,
            // the dialog says where the focus goes.)
            let held = layer()
                .zip(active_element())
                .filter(|(layer, el)| layer.root.contains(Some(el)))
                .and_then(|(_, el)| el.dyn_into::<web_sys::HtmlElement>().ok());
            let dropped = with(|o| o.dropped.take());
            let held = held.or(dropped);
            place(true);
            if let Some(held) = held {
                focus_again(&held);
            }
        });
    }
}

// ---- what is said -----------------------------------------------------------------------------

fn say(said: Said) {
    let old = with(|o| {
        o.speech.add(said);
        // What stands there was heard: away with it, so the new text comes into an empty region
        // even when it is the same.
        o.speech.was_heard(monotonic_ms())
    });
    if old && let Some(layer) = layer() {
        layer.hush();
    }
    say_soon(false);
}

/// Starts the timer that says what waits. One that runs already goes on, so words that change all
/// the time are said too; `anew` starts it over (the layer has just moved).
fn say_soon(anew: bool) {
    let wait = with(|o| {
        if o.timer.is_some() && !anew {
            return None;
        }
        o.timer = None;
        let ms = o.speech.due_in(monotonic_ms())?;
        o.turn = o.turn.wrapping_add(1);
        o.timer = Some(o.turn);
        Some((ms, o.turn))
    });
    let Some((ms, mine)) = wait else {
        return;
    };
    after(ms.ceil() as u64, move || {
        let texts = with(|o| {
            if o.timer != Some(mine) {
                return None;
            }
            o.timer = None;
            Some(o.speech.write(monotonic_ms()))
        });
        let (Some((alert, status)), Some(layer)) = (texts, layer()) else {
            return;
        };
        layer.alert.set_text_content(Some(&alert));
        layer.status.set_text_content(Some(&status));
        after(CLEAR_MS, move || {
            // Unless something else was said, or waits to be, meanwhile.
            if with(|o| o.turn == mine)
                && let Some(layer) = self::layer()
            {
                layer.hush();
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(id: u64, urgent: bool, text: &str) -> Said {
        Said {
            id,
            urgent,
            text: text.into(),
        }
    }

    #[test]
    fn a_sentence_is_the_title_and_the_text() {
        assert_eq!(
            sentence(Some("Take cover"), Some("The gate falls.")).as_deref(),
            Some("Take cover. The gate falls.")
        );
        assert_eq!(
            sentence(Some("Take cover!"), Some("Now")).as_deref(),
            Some("Take cover! Now")
        );
        assert_eq!(
            sentence(Some(" Alone "), Some("  ")).as_deref(),
            Some("Alone")
        );
        assert_eq!(sentence(None, Some("Text")).as_deref(), Some("Text"));
        assert_eq!(sentence(None, None), None);
        assert_eq!(sentence(Some(""), None), None);
    }

    #[test]
    fn a_text_is_said_after_the_layer_settled_and_goes_to_its_region() {
        let mut speech = Speech::new();
        assert_eq!(speech.due_in(0.0), None, "nothing waits");
        speech.add(said(1, true, "A."));
        speech.add(said(2, false, "B."));
        speech.add(said(3, true, "C."));
        assert_eq!(speech.due_in(1000.0), Some(SETTLE_MS));
        assert_eq!(speech.write(1150.0), ("A. C.".into(), "B.".into()));
        assert_eq!(speech.due_in(1150.0), None);
    }

    #[test]
    fn a_newer_sentence_of_a_notice_replaces_the_waiting_one() {
        let mut speech = Speech::new();
        speech.add(said(1, true, "40 m"));
        speech.add(said(1, true, "39 m"));
        assert_eq!(speech.write(0.0).0, "39 m");
        // The next one waits until this one was heard.
        speech.add(said(1, true, "38 m"));
        assert_eq!(speech.due_in(100.0), Some(HEARD_MS - 100.0));
        assert_eq!(speech.due_in(2000.0), Some(SETTLE_MS));
    }

    #[test]
    fn only_a_text_that_was_perhaps_not_heard_is_said_again_after_a_move() {
        let mut speech = Speech::new();
        speech.add(said(1, true, "A."));
        speech.write(1000.0);
        speech.interrupted(1000.0 + HEARD_MS);
        assert_eq!(speech.due_in(1500.0), None, "it was heard");

        speech.add(said(1, true, "A."));
        speech.write(3000.0);
        speech.add(said(2, true, "B."));
        speech.interrupted(3200.0);
        assert_eq!(speech.due_in(3200.0), Some(SETTLE_MS));
        assert_eq!(speech.write(3350.0).0, "A. B.", "in the order they came");

        // Its notice has something newer to say, or is gone.
        speech.add(said(1, true, "A2."));
        speech.interrupted(3400.0);
        assert_eq!(speech.write(3550.0).0, "B. A2.");
        speech.forget(1);
        speech.interrupted(3600.0);
        assert_eq!(speech.write(3750.0).0, "B.");
        speech.forget(2);
        speech.interrupted(3800.0);
        assert_eq!(speech.due_in(3800.0), None);
    }

    #[test]
    fn the_host_has_no_layer() {
        let (a, b) = (ticket(), ticket());
        assert_ne!(a, b);
        take(a);
        assert!(layer().is_none() && host().is_none());
        assert_eq!(open_dialogs().map(|all| all.len()), Some(0));
    }
}

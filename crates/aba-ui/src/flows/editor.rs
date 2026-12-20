//! The editor frame and its discard bar: the unsaved-changes guard.
//!
//! While a form holds changes that are not saved, [`DiscardBar`] shows at its end (sticky, so it
//! stays in sight) with Discard and Save, and every way out asks first:
//! - a link in the page: the click is held back and the bar asks ("Leave without saving?");
//!   Discard then throws the changes away and follows the link;
//! - the back gesture, Escape, a sheet's x or backdrop: through the [`BackGuard`] of the layer
//!   the form sits in (a [`crate::Sheet`] provides one, a page opened as a layer with
//!   [`crate::back_closes_guarded`] provides its own); the layer stays open and the bar asks;
//!   Discard then throws the changes away (the app resets the form or closes the layer), and
//!   the next way out goes through;
//! - closing the tab or reloading: the browser's own question (`beforeunload`).
//!
//! After Discard nothing is held until the form has changes again.
//!
//! A form with its own Save and Cancel sets `bar_when=BarWhen::Asking` (0.5.0): the guard is the
//! same, but the bar shows only once a way out was held back, as the question.
//!
//! An editor on a page that is not a layer has no history entry of its own, so the back gesture
//! there leaves without asking; open such an editor as a layer to guard it too.
//!
//! Markup: docs/markup-contract.md, section 3 (EditorFrame / DiscardBar; fixtures
//! `flows/editor-dirty`, `flows/discard-bar`, `flows/editor-asking-quiet`).

use std::cell::RefCell;
use std::collections::HashMap;

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

use crate::lang::{text, text_or};
use crate::layer::BackGuard;
use crate::util::in_browser;

/// A way out that was held back while there were unsaved changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leaving {
    /// A link: its address.
    Link(String),
    /// The back gesture, Escape or a sheet's close: the layer's way out; also the app's own way
    /// out that asked through [`LeaveGuard::ask_leave`] (0.9.0).
    Back,
}

/// Whether a click on a link leaves the page in this tab (so the guard must ask): a plain left
/// click on a link with an address that is not only a fragment and opens in this tab.
pub fn click_leaves(
    href: Option<&str>,
    target: Option<&str>,
    download: bool,
    plain_left_click: bool,
) -> bool {
    let Some(href) = href.map(str::trim) else {
        return false;
    };
    plain_left_click
        && !download
        && !href.is_empty()
        && !href.starts_with('#')
        && target.is_none_or(|t| t.is_empty() || t == "_self")
}

/// A click listener in the capture phase.
type ClickListener = Closure<dyn FnMut(web_sys::MouseEvent)>;

/// What watches a mounted discard bar's size: the observer, its callback and the bar.
type BarWatch = (
    web_sys::ResizeObserver,
    Closure<dyn FnMut()>,
    web_sys::Element,
);

thread_local! {
    /// The capture listeners of the mounted guards, by id (a `Closure` cannot be in a view's
    /// cleanup, which must be `Send`).
    static CAPTURES: RefCell<HashMap<String, ClickListener>> = RefCell::new(HashMap::new());
    /// The size watchers of the mounted discard bars, by id (as `CAPTURES`).
    static BAR_WATCHES: RefCell<HashMap<String, BarWatch>> = RefCell::new(HashMap::new());
}

/// The custom property on `<html>` that holds the discard bar's height (0.5.2). The theme adds it
/// to the document's scroll padding while a bar is in the page (60-flows.css), so a control that
/// gets the focus ends above the sticky bar instead of behind it; it never declares it.
const BAR_HEIGHT: &str = "--discard-h";

/// Writes the height of the tallest discard bar in the page to [`BAR_HEIGHT`] on `<html>`, not
/// counting `leaving` (a bar that goes); removes it when no bar is left. Through CSSOM, which the
/// apps' CSP allows (a style attribute in the markup it would refuse).
fn write_bar_height(leaving: Option<&web_sys::Element>) {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Some(root) = document
        .document_element()
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return;
    };
    let mut tallest: Option<f64> = None;
    if let Ok(bars) = document.query_selector_all(".discard-bar") {
        for at in 0..bars.length() {
            let Some(bar) = bars
                .item(at)
                .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
            else {
                continue;
            };
            if leaving == Some(&bar) {
                continue;
            }
            let height = bar.get_bounding_client_rect().height();
            tallest = Some(tallest.map_or(height, |t| t.max(height)));
        }
    }
    let style = root.style();
    match tallest {
        Some(height) => {
            let _ = style.set_property(BAR_HEIGHT, &format!("{}px", height.ceil()));
        }
        None => {
            let _ = style.remove_property(BAR_HEIGHT);
            // No empty `style=""` left behind on <html>.
            if style.length() == 0 {
                let _ = root.remove_attribute("style");
            }
        }
    }
}

/// Keeps [`BAR_HEIGHT`] up to date while the bar at `bar` is in the page: written when it
/// appears and whenever its size changes (the question "Leave without saving?", a line that wraps
/// on a narrow phone), and without it once it goes.
fn watch_bar_height(bar: NodeRef<leptos::html::Div>) {
    if !in_browser() {
        return;
    }
    let id = crate::util::uid("discard-bar");
    let watch_id = id.clone();
    Effect::new(move |_| {
        let Some(el) = bar.get() else {
            return;
        };
        let el: web_sys::Element = el.into();
        if BAR_WATCHES.with_borrow(|m| m.contains_key(&watch_id)) {
            return;
        }
        let on_resize = Closure::<dyn FnMut()>::new(|| write_bar_height(None));
        let Ok(observer) = web_sys::ResizeObserver::new(on_resize.as_ref().unchecked_ref()) else {
            return;
        };
        // The first observation reports the bar's size at once.
        observer.observe(&el);
        BAR_WATCHES.with_borrow_mut(|m| m.insert(watch_id.clone(), (observer, on_resize, el)));
    });
    on_cleanup(move || {
        if let Some((observer, _, el)) = BAR_WATCHES.with_borrow_mut(|m| m.remove(&id)) {
            observer.disconnect();
            write_bar_height(Some(&el));
        }
    });
}

/// The guard of a form with unsaved changes (the module doc lists the ways out it covers).
/// `dirty` says whether there are changes; [`LeaveGuard::leaving`] is the way out that is held
/// back, for the bar to ask. [`EditorFrame`] makes one; a form of an app's own with a
/// [`DiscardBar`] makes one too.
#[derive(Clone, Copy)]
pub struct LeaveGuard {
    /// The way out held back, while the bar asks.
    pub leaving: RwSignal<Option<Leaving>>,
    /// Discard was chosen: nothing is held until the form has changes again.
    released: StoredValue<bool>,
    /// Whether the form holds changes (0.9.0, for [`LeaveGuard::ask_leave`]).
    dirty: Signal<bool>,
    /// What the app's own way out ([`LeaveGuard::ask_leave`]) does once Discard is chosen.
    pending: StoredValue<Option<Callback<()>>>,
}

impl LeaveGuard {
    /// Guards while `dirty`; ends with the calling view.
    pub fn new(dirty: Signal<bool>) -> Self {
        let guard = LeaveGuard {
            leaving: RwSignal::new(None),
            released: StoredValue::new(false),
            dirty,
            pending: StoredValue::new(None),
        };
        let keep = move || guard.holds();
        // A clean form asks nothing; new changes after a Discard are guarded again.
        Effect::new(move |before: Option<bool>| {
            let now = dirty.get();
            if !now {
                guard.clear();
            } else if before == Some(false) {
                guard.released.set_value(false);
            }
            now
        });
        // The layer's ways out (back, Escape, the sheet's x and backdrop).
        if let Some(layer) = use_context::<BackGuard>() {
            layer.set(keep, move || {
                guard.pending.try_set_value(None);
                guard.leaving.try_set(Some(Leaving::Back));
            });
            on_cleanup(move || layer.clear());
        }
        if !in_browser() {
            return guard;
        }
        // Closing the tab or reloading: the browser asks.
        let unload = window_event_listener_untyped("beforeunload", move |ev| {
            if keep() {
                ev.prevent_default();
                let _ = js_sys::Reflect::set(&ev, &"returnValue".into(), &"".into());
            }
        });
        on_cleanup(move || unload.remove());
        // Links: before the app's router sees the click (capture on the window; the router
        // leaves a click alone whose default was prevented).
        let id = crate::util::uid("leave-guard");
        let on_click = ClickListener::new(move |ev: web_sys::MouseEvent| {
            if ev.default_prevented() || !keep() {
                return;
            }
            let Some(a) = ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .and_then(|el| el.closest("a[href]").ok().flatten())
            else {
                return;
            };
            let plain = ev.button() == 0
                && !(ev.ctrl_key() || ev.meta_key() || ev.shift_key() || ev.alt_key());
            let href = a.get_attribute("href");
            let target = a.get_attribute("target");
            let download = a.has_attribute("download");
            if !click_leaves(href.as_deref(), target.as_deref(), download, plain) {
                return;
            }
            ev.prevent_default();
            let link = a
                .dyn_ref::<web_sys::HtmlAnchorElement>()
                .map(|a| a.href())
                .unwrap_or_default();
            guard.pending.try_set_value(None);
            guard.leaving.try_set(Some(Leaving::Link(link)));
        });
        if let Some(w) = web_sys::window() {
            let _ = w.add_event_listener_with_callback_and_bool(
                "click",
                on_click.as_ref().unchecked_ref(),
                true,
            );
        }
        CAPTURES.with_borrow_mut(|m| m.insert(id.clone(), on_click));
        on_cleanup(move || {
            if let Some(c) = CAPTURES.with_borrow_mut(|m| m.remove(&id))
                && let Some(w) = web_sys::window()
            {
                let _ = w.remove_event_listener_with_callback_and_bool(
                    "click",
                    c.as_ref().unchecked_ref(),
                    true,
                );
            }
        });
        guard
    }

    /// Whether a way out is held back now: the form has changes and Discard was not chosen.
    pub fn holds(self) -> bool {
        self.dirty.try_get_untracked().unwrap_or(false)
            && !self.released.try_get_value().unwrap_or(true)
    }

    /// Forgets the way out that was held back (the form was saved, or is clean).
    pub(crate) fn clear(self) {
        self.pending.try_set_value(None);
        self.leaving.try_set(None);
    }

    /// The app's own way out (a Cancel of its own in the header, 0.9.0) asks the same question
    /// as a link or the back gesture does. With unsaved changes the way out is held back, the
    /// discard bar asks "Leave without saving?" and `on_leave` runs once Discard is chosen
    /// (after the app's `on_discard`); `true` is returned. Without unsaved changes `on_leave`
    /// runs at once and `false` is returned. Saving, or a way out of another kind held back
    /// meanwhile, forgets `on_leave`.
    pub fn ask_leave(self, on_leave: Callback<()>) -> bool {
        if !self.holds() {
            on_leave.run(());
            return false;
        }
        self.pending.try_set_value(Some(on_leave));
        self.leaving.try_set(Some(Leaving::Back));
        true
    }

    /// Discard was chosen: nothing is held until the form has changes again, and a link that
    /// was held back is followed (a click on a link to the same address, so the app's router
    /// handles it as any other). After a held-back step back the person goes back again.
    pub fn release(self) {
        self.released.try_set_value(true);
        let pending = self.pending.try_update_value(|p| p.take()).flatten();
        let Some(leaving) = self.leaving.try_get_untracked().flatten() else {
            return;
        };
        self.leaving.try_set(None);
        let href = match leaving {
            Leaving::Link(href) => href,
            Leaving::Back => {
                // The app's own way out ([`LeaveGuard::ask_leave`]) goes now.
                if let Some(on_leave) = pending {
                    super::next_tick(move || on_leave.run(()));
                }
                return;
            }
        };
        super::next_tick(move || {
            let Some(document) = web_sys::window().and_then(|w| w.document()) else {
                return;
            };
            let (Ok(a), Some(body)) = (document.create_element("a"), document.body()) else {
                return;
            };
            let _ = a.set_attribute("href", &href);
            let _ = body.append_child(&a);
            if let Some(el) = a.dyn_ref::<web_sys::HtmlElement>() {
                el.click();
            }
            a.remove();
        });
    }
}

/// The bar of a form with unsaved changes: "Unsaved changes", Discard and Save (the form's
/// submit). After a way out was held back it also asks "Leave without saving?" (an alert).
/// [`EditorFrame`] shows it while dirty; a form of an app's own puts it at its end.
#[component]
pub fn DiscardBar(
    /// Throws the changes away.
    on_discard: Callback<()>,
    /// The way out held back ([`LeaveGuard::leaving`]): the bar asks while it is set.
    #[prop(optional, into)]
    asking: Signal<bool>,
    /// While true Save is disabled and busy.
    #[prop(optional, into)]
    saving: Signal<bool>,
    /// The bar's name and line: "Unsaved changes" by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    #[prop(optional, into)] discard_label: MaybeProp<String>,
    #[prop(optional, into)] save_label: MaybeProp<String>,
    /// While `false` Save is held (0.9.0): the button is `aria-disabled` (it stays in the Tab
    /// order, so the reason can be reached) and a press does nothing. `true` without it.
    #[prop(optional, into)]
    can_save: MaybeProp<bool>,
    /// Why Save is held (see `can_save`): a status line in the bar, named by the Save
    /// button (`aria-describedby`), shown while Save is held.
    #[prop(optional, into)]
    save_hold: MaybeProp<String>,
) -> impl IntoView {
    let label = text_or(label, |t| t.flows.unsaved);
    let discard = text_or(discard_label, |t| t.flows.discard);
    let save = text_or(save_label, |t| t.flows.save);
    let question = text(|t| t.flows.leave_first);
    let held = move || !can_save.get().unwrap_or(true);
    let hold_id = crate::util::uid("save-hold");
    let hold_text = move || {
        save_hold
            .get()
            .filter(|t| !t.trim().is_empty())
            .filter(|_| held())
    };
    let described = {
        let hold_id = hold_id.clone();
        move || hold_text().map(|_| hold_id.clone())
    };
    let bar = NodeRef::<leptos::html::Div>::new();
    watch_bar_height(bar);
    Effect::new(move |_| {
        if asking.get()
            && let Some(el) = bar.get_untracked()
        {
            let options = web_sys::ScrollIntoViewOptions::new();
            options.set_block(web_sys::ScrollLogicalPosition::Nearest);
            el.scroll_into_view_with_scroll_into_view_options(&options);
        }
    });
    view! {
        <div node_ref=bar class="discard-bar" role="region" aria-label=move || label.get()>
            <p>{move || label.get()}</p>
            {move || {
                asking
                    .get()
                    .then(|| {
                        view! {
                            <p class="discard-ask" role="alert">
                                {move || question.get()}
                            </p>
                        }
                    })
            }}
            {move || {
                hold_text()
                    .map(|why| {
                        view! {
                            <p id=hold_id.clone() class="discard-hold" role="status">
                                {why}
                            </p>
                        }
                    })
            }}
            <div class="btn-row">
                <button class="btn" type="button" on:click=move |_| on_discard.run(())>
                    <span>{move || discard.get()}</span>
                </button>
                <button
                    class="btn primary"
                    type="submit"
                    disabled=move || saving.get()
                    aria-disabled=move || held().then_some("true")
                    aria-describedby=described
                    aria-busy=move || saving.get().then_some("true")
                    on:click=move |ev| {
                        if held() {
                            ev.prevent_default();
                        }
                    }
                >
                    <span>{move || save.get()}</span>
                </button>
            </div>
        </div>
    }
}

/// When [`EditorFrame`] shows its [`DiscardBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarWhen {
    /// The whole time the form holds unsaved changes (a form whose only Save is the bar's).
    #[default]
    Dirty,
    /// Only once a way out was held back: a form with its own Save and Cancel, where the bar
    /// is the question "Leave without saving?" and nothing more.
    Asking,
}

impl BarWhen {
    /// Whether the bar shows for a form that is `dirty` and `asking` (a way out held back).
    pub fn shows(self, dirty: bool, asking: bool) -> bool {
        dirty
            && match self {
                BarWhen::Dirty => true,
                BarWhen::Asking => asking,
            }
    }
}

/// A form with the unsaved-changes guard: the app's fields (children), and while `dirty` the
/// [`DiscardBar`] (with `bar_when=BarWhen::Asking` only once a way out was held back). Save (the
/// bar's button, Enter in a field) runs `on_save`; Discard runs `on_discard` (the app resets the
/// form or closes the editor) and then goes a way out that was held back. The form is
/// `novalidate`: the app checks its values and shows the problems.
#[component]
pub fn EditorFrame(
    /// Whether the form holds changes that are not saved.
    #[prop(into)]
    dirty: Signal<bool>,
    /// Saves (the form's submit).
    on_save: Callback<()>,
    /// Throws the changes away.
    on_discard: Callback<()>,
    /// While true Save is disabled and busy.
    #[prop(optional, into)]
    saving: Signal<bool>,
    /// The bar's name: "Unsaved changes" by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// More classes on the form, for layout only.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// When the bar shows: while dirty (the default), or only once a way out was held back.
    #[prop(optional)]
    bar_when: BarWhen,
    /// While `false` Save is held (0.9.0), with the bar's Save and Enter in a field alike: a
    /// content check that is pending or failed. `true` without it. With `bar_when` set to
    /// `Asking` the bar (and so `save_hold`) shows only once a way out is held back, while the
    /// form's own Save and Enter are refused all the same: such a form shows its own reason.
    #[prop(optional, into)]
    can_save: MaybeProp<bool>,
    /// Why Save is held: a status line in the bar while `can_save` is `false`.
    #[prop(optional, into)]
    save_hold: MaybeProp<String>,
    /// The guard to use in place of one of the frame's own (0.9.0): made by the app with
    /// `LeaveGuard::new(dirty)` (the same `dirty`) where a Cancel of its own sits, so that
    /// `guard.ask_leave(..)` asks the same question as the bar. The frame also provides its
    /// guard to its children as context (`use_context::<LeaveGuard>()`).
    #[prop(optional)]
    guard: Option<LeaveGuard>,
    children: Children,
) -> impl IntoView {
    let guard = guard.unwrap_or_else(|| LeaveGuard::new(dirty));
    provide_context(guard);
    let asking = Signal::derive(move || guard.leaving.with(Option::is_some));
    let discard = Callback::new(move |()| {
        on_discard.run(());
        guard.release();
    });
    let class = move || match class.get().filter(|c| !c.trim().is_empty()) {
        Some(more) => format!("editor {more}"),
        None => "editor".to_string(),
    };
    view! {
        <form
            class=class
            novalidate
            on:submit=move |ev| {
                ev.prevent_default();
                if !saving.get_untracked() && can_save.get_untracked().unwrap_or(true) {
                    guard.clear();
                    on_save.run(());
                }
            }
        >
            {children()}
            {move || {
                bar_when
                    .shows(dirty.get(), asking.get())
                    .then(|| {
                        view! {
                            <DiscardBar
                                on_discard=discard
                                asking
                                saving
                                label
                                can_save
                                save_hold
                            />
                        }
                    })
            }}
        </form>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_shows_while_dirty_or_only_when_asking() {
        assert!(BarWhen::default().shows(true, false));
        assert!(!BarWhen::Dirty.shows(false, false));
        assert!(
            !BarWhen::Asking.shows(true, false),
            "its own Save and Cancel"
        );
        assert!(BarWhen::Asking.shows(true, true), "a way out was held back");
        assert!(!BarWhen::Asking.shows(false, true));
    }

    #[test]
    fn only_a_plain_click_that_leaves_the_page_is_held() {
        assert!(click_leaves(Some("/list"), None, false, true));
        assert!(click_leaves(
            Some("https://example.org"),
            Some("_self"),
            false,
            true
        ));
        assert!(
            !click_leaves(Some("#steps"), None, false, true),
            "a fragment"
        );
        assert!(!click_leaves(Some(""), None, false, true));
        assert!(!click_leaves(None, None, false, true), "no address");
        assert!(
            !click_leaves(Some("/a"), Some("_blank"), false, true),
            "a new tab"
        );
        assert!(!click_leaves(Some("/a"), None, true, true), "a download");
        assert!(!click_leaves(Some("/a"), None, false, false), "Ctrl+click");
    }
}

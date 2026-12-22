//! Infinite scroll with a quiet button: [`ScrollMore`] (0.8.0).
//!
//! Markup: `div.scroll-more` > `button.btn.ghost.scroll-more-btn[type=button]` (the text, or
//! `span.spinner.small` and the loading text while a load runs; `aria-busy` then, and
//! `aria-disabled` instead of `disabled`, so a keyboard user who pressed it keeps the focus). Once
//! `done` is true nothing renders.
//!
//! An `IntersectionObserver` watches the `div`; it asks for the next page when the div comes
//! within `margin_px` of the viewport (800 px by default), once per approach and never while a load
//! runs. The button does the same by hand, so a keyboard, a screen reader and a browser without
//! the observer reach the end of the list too. After a load the observer looks again, so a page
//! that is still too short to push the div out of view asks for one more. The observer's root is
//! the window: inside a scrolling panel (a sheet body) the margin does not widen the panel's own
//! clip, so there the next page is asked for when the end is really visible, and the button is
//! the early way.
//!
//! The app flips `busy` while it loads and appends to its list *before* it sets `busy` back to
//! false; `done` says that nothing is left. `failed` (0.11.0) says that the load did not work:
//! while it is true nothing is asked for by itself (without it, a failed load appends nothing, the
//! end stays in view and it is asked for again at once, without end) and the button offers "Try
//! again". Set it before or together with `busy` going false, and clear it when the next load
//! starts.

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use super::common::class_attr;
use crate::lang::text_or;
use crate::util::in_browser;

/// How far before the viewport the next page is asked for, in px.
pub const DEFAULT_MARGIN_PX: u32 = 800;

/// The observer, its callback and the element it watches; dropped (and disconnected) with the
/// widget.
struct Watch {
    observer: web_sys::IntersectionObserver,
    _callback: Closure<dyn FnMut(js_sys::Array)>,
    element: web_sys::Element,
}

impl Watch {
    fn stop(&self) {
        self.observer.disconnect();
    }

    /// Looks again: a new observation reports the element's state at once, even when it did not
    /// change since the last one.
    fn look_again(&self) {
        self.observer.unobserve(&self.element);
        self.observer.observe(&self.element);
    }
}

/// Disconnects the observer, if there is one, and forgets it.
fn stop_watching(watch: StoredValue<Option<Watch>, LocalStorage>) {
    let old = watch.try_update_value(Option::take).flatten();
    if let Some(w) = old {
        w.stop();
    }
}

/// Whether the next page may be asked for: the element is in range, the earlier ask is over
/// (`armed`), and nothing is loading, failed or finished.
pub(crate) fn may_ask(in_range: bool, armed: bool, busy: bool, failed: bool, done: bool) -> bool {
    in_range && armed && !busy && !failed && !done
}

/// The end of a long list that loads the next page by itself.
///
/// ```ignore
/// <For each=move || items.get() key=|i| i.id children=row />
/// <ScrollMore on_more=Callback::new(move |()| load_next()) busy=loading failed=load_failed
///     done=all_loaded />
/// ```
#[component]
pub fn ScrollMore(
    /// Loads the next page: called when the list's end comes within `margin_px` of the viewport,
    /// or when the button is pressed.
    on_more: Callback<()>,
    /// A load runs: no second call, and a spinner shows.
    #[prop(into)]
    busy: Signal<bool>,
    /// Everything is loaded: nothing renders.
    #[prop(into)]
    done: Signal<bool>,
    /// The last load did not work (0.11.0): nothing is asked for by itself, and the button reads
    /// "Try again". The press calls `on_more`, as always.
    #[prop(optional, into)]
    failed: Signal<bool>,
    /// The button's text; the built-in `load_more` ("Load more") by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// How far before the viewport's end the next page is asked for, in px (800 by default).
    #[prop(optional)]
    margin_px: Option<u32>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let label = text_or(label, |t| t.widgets.load_more);
    let loading = text_or(MaybeProp::default(), |t| t.widgets.loading_more);
    let again = text_or(MaybeProp::default(), |t| t.existing.retry);
    let did_not = text_or(MaybeProp::default(), |t| t.widgets.load_more_failed);
    let margin = margin_px.unwrap_or(DEFAULT_MARGIN_PX);
    let place = NodeRef::<leptos::html::Div>::new();
    // The ask for this approach has not been made yet.
    let armed = StoredValue::new(true);
    let watch = StoredValue::new_local(None::<Watch>);

    let ask = move || {
        if may_ask(
            true,
            armed.get_value(),
            busy.get_untracked(),
            failed.get_untracked(),
            done.get_untracked(),
        ) {
            armed.set_value(false);
            on_more.run(());
        }
    };

    // Watch the element while it is in the page.
    Effect::new(move |_| {
        if !in_browser() || done.get() {
            // Finished: stop watching. The element goes away with `done`.
            stop_watching(watch);
            return;
        }
        let Some(el) = place.get() else {
            return;
        };
        if watch.with_value(Option::is_some) {
            return;
        }
        let element: web_sys::Element = el.into();
        let on_change = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            // The last entry is the newest.
            let Some(entry) = entries
                .iter()
                .last()
                .and_then(|e| e.dyn_into::<web_sys::IntersectionObserverEntry>().ok())
            else {
                return;
            };
            let now = entry.is_intersecting();
            if now {
                ask();
            } else {
                armed.set_value(true);
            }
        });
        let options = web_sys::IntersectionObserverInit::new();
        options.set_root_margin(&format!("{margin}px 0px {margin}px 0px"));
        let Ok(observer) = web_sys::IntersectionObserver::new_with_options(
            on_change.as_ref().unchecked_ref(),
            &options,
        ) else {
            // No observer in this browser: the button does it.
            return;
        };
        observer.observe(&element);
        watch.set_value(Some(Watch {
            observer,
            _callback: on_change,
            element,
        }));
    });

    // A load that ended: the next ask is allowed, and the observer looks again whether the end of
    // the list is still in range (a short page).
    Effect::new(move |was_busy: Option<bool>| {
        let now = busy.get();
        if was_busy == Some(true) && !now {
            armed.set_value(true);
            watch.try_with_value(|w| {
                if let Some(w) = w {
                    w.look_again();
                }
            });
        }
        now
    });

    // The app took back a failure without a load of its own: the end may be asked for again.
    Effect::new(move |had_failed: Option<bool>| {
        let now = failed.get();
        if had_failed == Some(true) && !now && !busy.get_untracked() {
            armed.set_value(true);
            watch.try_with_value(|w| {
                if let Some(w) = w {
                    w.look_again();
                }
            });
        }
        now
    });

    on_cleanup(move || {
        stop_watching(watch);
    });

    view! {
        <Show when=move || !done.get()>
            <div node_ref=place class=class_attr("scroll-more", class)>
                <button
                    class="btn ghost scroll-more-btn"
                    type="button"
                    aria-busy=move || busy.get().then_some("true")
                    aria-disabled=move || busy.get().then_some("true")
                    on:click=move |_| {
                        if !busy.get_untracked() {
                            armed.set_value(false);
                            on_more.run(());
                        }
                    }
                >
                    {move || {
                        busy.get().then(|| view! { <span class="spinner small" aria-hidden="true"></span> })
                    }}
                    <span>
                        {move || {
                            if busy.get() {
                                loading.get()
                            } else if failed.get() {
                                again.get()
                            } else {
                                label.get()
                            }
                        }}
                    </span>
                </button>
                // In the page before anything fails, so that the change is announced.
                <span class="sr-only" role="status">
                    {move || (failed.get() && !busy.get()).then(|| did_not.get())}
                </span>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_asks_only_in_range_once_and_not_while_busy_or_done() {
        assert!(may_ask(true, true, false, false, false));
        assert!(!may_ask(false, true, false, false, false), "out of range");
        assert!(!may_ask(true, false, false, false, false), "already asked");
        assert!(!may_ask(true, true, true, false, false), "a load runs");
        assert!(!may_ask(true, true, false, true, false), "the load failed");
        assert!(
            !may_ask(true, true, false, false, true),
            "everything is loaded"
        );
    }
}

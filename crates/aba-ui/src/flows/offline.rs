//! The offline note: a line that says the device is offline and what
//! happens to the changes, with "Try now"; when the connection comes back it runs the app's
//! retry by itself. Since 0.5.0 it can also retry when the page comes back to the front
//! (`retry_on_visible`) and every so often while the app cannot reach its server although the
//! device counts as online (`retry_every_ms`, the network down).
//!
//! The note is a status region that stays in the page (empty and without a box while online),
//! so a screen reader announces it when it fills.
//!
//! `one_line` (0.13.0) is the note as one line of 44 px that keeps its place while it is empty, with an
//! icon button for the retry; the app frame shows it above every page (`AppFrame offline_note`).
//!
//! Each time the line comes, the usage log notes that the person was offline (0.13.0).
//!
//! Markup: docs/markup-contract.md, section 3 (OfflineNote; fixture `flows/offline-note`) and section
//! 5n (`flows/offline-line`).

use std::time::Duration;

use aba_core::uilog::Note;
use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::uilog::told;
use crate::util::{active_element, after_cancellable, element_by_id, in_browser};

/// Whether the device says it is online (`navigator.onLine`); true on the host.
pub fn device_online() -> bool {
    if !in_browser() {
        return true;
    }
    web_sys::window().is_none_or(|w| w.navigator().on_line())
}

/// Whether the retry timer runs: a period is set, the note shows, and the device counts as
/// online. While the device is offline a retry cannot reach anything; its `online` event
/// retries then.
fn timer_runs(every_ms: u32, shown: bool, device_offline: bool) -> bool {
    every_ms > 0 && shown && !device_offline
}

/// Whether a `visibilitychange` retries: the app asked for it and the page is in front again.
fn retries_when(on_visible: bool, state: web_sys::VisibilityState) -> bool {
    on_visible && state == web_sys::VisibilityState::Visible
}

/// How long "You are online again." stays for a screen reader.
const AGAIN_MS: f64 = 5000.0;

/// What an offline note does besides showing: when it runs the app's retry by itself.
#[derive(Clone, Copy, Default)]
pub(crate) struct Retries {
    /// Runs it when the device comes back online, whether or not this page saw it go.
    pub(crate) on_retry: Option<Callback<()>>,
    /// Runs it only for a return from an offline time this page saw.
    pub(crate) once_per_return: bool,
    pub(crate) on_visible: bool,
    pub(crate) every_ms: u32,
}

/// Watches the connection until the calling view goes, and retries as `retries` says. What it gives
/// is true while a note shows: the device is offline, or the app says so.
pub(crate) fn watch_connection(offline: Signal<bool>, retries: Retries) -> Signal<bool> {
    let device_offline = RwSignal::new(!device_online());
    let shown = Signal::derive(move || device_offline.get() || offline.get());
    if !in_browser() {
        return shown;
    }
    let retry = move || {
        if let Some(retry) = retries.on_retry {
            retry.run(());
        }
    };
    let off = window_event_listener_untyped("offline", move |_| {
        device_offline.try_set(true);
    });
    let on = window_event_listener_untyped("online", move |_| {
        let was_offline = device_offline.try_get_untracked() == Some(true);
        device_offline.try_set(false);
        if was_offline || !retries.once_per_return {
            retry();
        }
    });
    // `visibilitychange` is fired at the document and bubbles to the window.
    let visible = retries.on_visible.then(|| {
        window_event_listener_untyped("visibilitychange", move |_| {
            let state = web_sys::window()
                .and_then(|w| w.document())
                .map(|d| d.visibility_state());
            if state.is_some_and(|s| retries_when(retries.on_visible, s)) {
                retry();
            }
        })
    });
    let every_ms = retries.every_ms;
    let timer = StoredValue::new(None::<IntervalHandle>);
    if every_ms > 0 {
        Effect::new(move |_| {
            let run = timer_runs(every_ms, shown.get(), device_offline.get());
            let running = timer.with_value(Option::is_some);
            if run && !running {
                let handle =
                    set_interval_with_handle(retry, Duration::from_millis(every_ms.into())).ok();
                timer.set_value(handle);
            } else if !run && let Some(handle) = timer.get_value() {
                handle.clear();
                timer.set_value(None);
            }
        });
    }
    on_cleanup(move || {
        off.remove();
        on.remove();
        if let Some(visible) = visible {
            visible.remove();
        }
        if let Some(handle) = timer.try_get_value().flatten() {
            handle.clear();
        }
    });
    shown
}

/// The note on one line. `shown` is [`watch_connection`]'s; without `on_retry` there is no button.
pub(crate) fn offline_line(
    shown: Signal<bool>,
    text: MaybeProp<String>,
    retry_label: MaybeProp<String>,
    on_retry: Option<Callback<()>>,
) -> impl IntoView {
    let text = text_or(text, |t| t.flows.offline_line);
    let again = text_or(MaybeProp::default(), |t| t.flows.online_again);
    let retry = text_or(retry_label, |t| t.flows.try_now);
    // A second reason to be offline is no second line.
    let shown = Memo::new(move |_| shown.get());
    // "You are online again.", for a while after the line went.
    let back = RwSignal::new(false);
    let ends = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(handle) = ends.try_get_value().flatten() {
            handle.clear();
        }
    };
    Effect::new(move |before: Option<bool>| {
        let now = shown.get();
        if before == Some(!now) {
            stop();
            back.set(!now);
            ends.set_value(if now {
                None
            } else {
                after_cancellable(AGAIN_MS, move || {
                    back.try_set(false);
                })
            });
        }
        now
    });
    on_cleanup(stop);
    let note = NodeRef::<leptos::html::Div>::new();
    if told::on() {
        told::each_time(Note::Offline, shown.into(), move || {
            note.try_get_untracked().flatten().map(Into::into)
        });
    }
    view! {
        <div class="offline-note one-line" role="status" node_ref=note>
            {move || {
                if shown.get() {
                    let button = on_retry
                        .map(|on_retry| {
                            view! {
                                <button
                                    class="icon-btn"
                                    type="button"
                                    aria-label=move || retry.get()
                                    title=move || retry.get()
                                    on:click=move |_| on_retry.run(())
                                >
                                    {icon(Icon::Refresh)}
                                </button>
                            }
                        });
                    view! {
                        {icon(Icon::CloudOff)}
                        <span title=move || text.get()>{move || text.get()}</span>
                        {button}
                    }
                    .into_any()
                } else {
                    // The button is still in the page here: its focus is handed on before it goes.
                    hand_focus_to_main(note);
                    back.get()
                        .then(|| view! { <span class="sr-only">{move || again.get()}</span> })
                        .into_any()
                }
            }}
        </div>
    }
}

/// Moves the focus from a control inside `note` to the page's `main`, without scrolling.
fn hand_focus_to_main(note: NodeRef<leptos::html::Div>) {
    let (Some(note), Some(focused)) = (note.get_untracked(), active_element()) else {
        return;
    };
    if note.contains(Some(&focused))
        && let Some(main) = element_by_id("main")
    {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = main.focus_with_options(&options);
    }
}

/// Shows itself while the device is offline (`navigator.onLine`, the `offline` and `online`
/// events) or while the app says so (`offline`, a server it cannot reach). When the device comes
/// back online it runs `on_retry` once; "Try now" runs it too.
///
/// ```ignore
/// <OfflineNote on_retry=reload offline=showing_stored_copy retry_on_visible=true
///     retry_every_ms=15_000 />
/// ```
///
/// With `one_line` (0.13.0) it is one line of 44 px whose place is there also while it is empty, so
/// nothing after it moves: the text is cut with an ellipsis and is whole in its `title`, the retry is
/// an icon button. A screen reader hears the line when it comes and "You are online again." when it
/// goes, and a focus on the retry goes to `main`. This is what `AppFrame offline_note` puts above every
/// page; a full-screen view (a chat) places it itself where it has room.
#[component]
pub fn OfflineNote(
    /// Sends what waits, loads again: the app's retry.
    on_retry: Callback<()>,
    /// The app's own state, next to the device's (a stored copy shown because the server did
    /// not answer).
    #[prop(optional, into)]
    offline: Signal<bool>,
    /// The line; the built-in "Offline. Changes are kept ..." by default, "You are offline." with
    /// `one_line`.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    #[prop(optional, into)] retry_label: MaybeProp<String>,
    /// Runs `on_retry` each time the page comes back to the front (`visibilitychange` to
    /// visible), offline or not: a stored copy is refreshed and another device's change shows.
    #[prop(optional)]
    retry_on_visible: bool,
    /// While the note shows and the device counts as online (the app's `offline`: its server
    /// does not answer), runs `on_retry` every so many milliseconds; 0, the default, never.
    #[prop(optional)]
    retry_every_ms: u32,
    /// One line that keeps its place (0.13.0).
    #[prop(optional)]
    one_line: bool,
) -> impl IntoView {
    let shown = watch_connection(
        offline,
        Retries {
            on_retry: Some(on_retry),
            once_per_return: false,
            on_visible: retry_on_visible,
            every_ms: retry_every_ms,
        },
    );
    if one_line {
        return offline_line(shown, text, retry_label, Some(on_retry)).into_any();
    }
    let text = text_or(text, |t| t.flows.offline);
    let retry = text_or(retry_label, |t| t.flows.try_now);
    let at = told::At::new();
    if at.listens() {
        told::each_time(Note::Offline, shown, move || at.get());
    }
    view! {
        <div class="offline-note" role="status" node_ref=at>
            {move || {
                shown
                    .get()
                    .then(|| {
                        view! {
                            {icon(Icon::CloudOff)}
                            <span>{move || text.get()}</span>
                            <button class="btn" type="button" on:click=move |_| on_retry.run(())>
                                <span>{move || retry.get()}</span>
                            </button>
                        }
                    })
            }}
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_host_counts_as_online() {
        assert!(device_online());
    }

    #[test]
    fn the_timer_runs_only_while_the_server_is_out_of_reach() {
        assert!(timer_runs(500, true, false), "the app says offline");
        assert!(!timer_runs(0, true, false), "no period");
        assert!(!timer_runs(500, false, false), "nothing shown");
        assert!(
            !timer_runs(500, true, true),
            "the device is offline: its online event retries"
        );
    }

    #[test]
    fn only_a_page_in_front_again_retries() {
        use web_sys::VisibilityState;
        assert!(retries_when(true, VisibilityState::Visible));
        assert!(!retries_when(true, VisibilityState::Hidden));
        assert!(!retries_when(false, VisibilityState::Visible));
    }
}

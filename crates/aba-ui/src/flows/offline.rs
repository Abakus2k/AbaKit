//! Owner: flows (W3 in 0.4.0). The offline note: a line that says the device is offline and what
//! happens to the changes, with "Try now"; when the connection comes back it runs the app's
//! retry by itself. Since 0.5.0 it can also retry when the page comes back to the front
//! (`retry_on_visible`) and every so often while the app cannot reach its server although the
//! device counts as online (`retry_every_ms`, the tailnet down).
//!
//! The note is a status region that stays in the page (empty and without a box while online),
//! so a screen reader announces it when it fills.
//!
//! Markup: docs/markup-contract.md, section 3 (OfflineNote; fixture `flows/offline-note`).

use std::time::Duration;

use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::util::in_browser;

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

/// Shows itself while the device is offline (`navigator.onLine`, the `offline` and `online`
/// events) or while the app says so (`offline`, a server it cannot reach). When the device comes
/// back online it runs `on_retry` once; "Try now" runs it too.
///
/// ```ignore
/// <OfflineNote on_retry=reload offline=showing_stored_copy retry_on_visible=true
///     retry_every_ms=15_000 />
/// ```
#[component]
pub fn OfflineNote(
    /// Sends what waits, loads again: the app's retry.
    on_retry: Callback<()>,
    /// The app's own state, next to the device's (a stored copy shown because the server did
    /// not answer).
    #[prop(optional, into)]
    offline: Signal<bool>,
    /// The line; the built-in "Offline. Changes are kept ..." by default.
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
) -> impl IntoView {
    let text = text_or(text, |t| t.flows.offline);
    let retry = text_or(retry_label, |t| t.flows.try_now);
    let device_offline = RwSignal::new(!device_online());
    let shown = move || device_offline.get() || offline.get();
    if in_browser() {
        let off = window_event_listener_untyped("offline", move |_| {
            device_offline.try_set(true);
        });
        let on = window_event_listener_untyped("online", move |_| {
            device_offline.try_set(false);
            on_retry.run(());
        });
        // `visibilitychange` is fired at the document and bubbles to the window.
        let visible = retry_on_visible.then(|| {
            window_event_listener_untyped("visibilitychange", move |_| {
                let state = web_sys::window()
                    .and_then(|w| w.document())
                    .map(|d| d.visibility_state());
                if state.is_some_and(|s| retries_when(retry_on_visible, s)) {
                    on_retry.run(());
                }
            })
        });
        let timer = StoredValue::new(None::<IntervalHandle>);
        if retry_every_ms > 0 {
            Effect::new(move |_| {
                let run = timer_runs(retry_every_ms, shown(), device_offline.get());
                let running = timer.with_value(Option::is_some);
                if run && !running {
                    let handle = set_interval_with_handle(
                        move || on_retry.run(()),
                        Duration::from_millis(retry_every_ms.into()),
                    )
                    .ok();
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
    }
    view! {
        <div class="offline-note" role="status">
            {move || {
                shown()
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

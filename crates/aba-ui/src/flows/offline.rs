//! Owner: W3. The offline note: a line that says the device is offline and what happens to the
//! changes, with "Try now"; when the connection comes back it runs the app's retry by itself.
//!
//! The note is a status region that stays in the page (empty and without a box while online),
//! so a screen reader announces it when it fills.
//!
//! Markup: docs/markup-contract.md, section 3 (OfflineNote; fixture `flows/offline-note`).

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

/// Shows itself while the device is offline (`navigator.onLine`, the `offline` and `online`
/// events) or while the app says so (`offline`, a server it cannot reach). When the device comes
/// back online it runs `on_retry` once; "Try now" runs it too.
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
) -> impl IntoView {
    let text = text_or(text, |t| t.flows.offline);
    let retry = text_or(retry_label, |t| t.flows.try_now);
    let device_offline = RwSignal::new(!device_online());
    if in_browser() {
        let off = window_event_listener_untyped("offline", move |_| {
            device_offline.try_set(true);
        });
        let on = window_event_listener_untyped("online", move |_| {
            device_offline.try_set(false);
            on_retry.run(());
        });
        on_cleanup(move || {
            off.remove();
            on.remove();
        });
    }
    let shown = move || device_offline.get() || offline.get();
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
}

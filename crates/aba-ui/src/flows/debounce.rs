//! Owner: W3. The debounce helper: a value that follows another one after a quiet time (the two
//! shapes the apps built: a debounced signal and a ticket that a newer call cancels).

use leptos::prelude::*;

/// Stub of the foundation: answers `value` itself. W3 builds the debounce (a signal that
/// follows `value` once it stayed the same for `ms` milliseconds).
pub fn debounce<T>(value: Signal<T>, ms: u64) -> Signal<T>
where
    T: Clone + Send + Sync + 'static,
{
    let _ = ms;
    value
}

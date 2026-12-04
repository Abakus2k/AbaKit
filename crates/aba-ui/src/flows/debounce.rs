//! Owner: W3. The debounce helper, in the two shapes the apps built:
//!
//! - [`debounced`]: a signal that follows another one once it stayed the same for a quiet time
//!   (a search field that filters after typing stops);
//! - [`Debounce`]: runs the last of a burst of calls after a pause, and hands out tickets so
//!   only the answer to the newest request is used (a request per keystroke whose answers may
//!   come back out of order).
//!
//! Both use the browser's timers; on the host (the markup tests) the signal is the value itself
//! and nothing is run later.

use std::time::Duration;

use leptos::prelude::*;

use crate::util::in_browser;

/// Tickets: each new one makes the older ones stale.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Generation(u64);

impl Generation {
    /// A new ticket; every earlier one stops being current.
    pub fn bump(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }

    /// Whether `ticket` is the newest one.
    pub fn is_current(&self, ticket: u64) -> bool {
        self.0 == ticket
    }
}

/// A signal that follows `value` once `value` stayed the same for `ms` milliseconds. It starts
/// with `value`'s current value; each change restarts the wait.
pub fn debounced<T>(value: Signal<T>, ms: u64) -> Signal<T>
where
    T: Clone + Send + Sync + 'static,
{
    if !in_browser() {
        return value;
    }
    let out = RwSignal::new(value.get_untracked());
    let generation = StoredValue::new(Generation::default());
    Effect::new(move |seen: Option<()>| {
        let next = value.get();
        if seen.is_none() {
            // The first run only subscribes: `out` starts with this value.
            return;
        }
        let Some(ticket) = generation.try_update_value(Generation::bump) else {
            return;
        };
        set_timeout(
            move || {
                if generation
                    .try_with_value(|g| g.is_current(ticket))
                    .unwrap_or(false)
                {
                    out.try_set(next);
                }
            },
            Duration::from_millis(ms),
        );
    });
    out.into()
}

/// Runs the last of a burst of calls after a pause; its tickets tell an answer to an older
/// request from the newest one's.
///
/// ```ignore
/// let search = Debounce::new(300);
/// // on each keystroke:
/// search.run(move |ticket| spawn_local(async move {
///     let found = api::search(&query).await;
///     if search.is_current(ticket) {
///         results.set(found);
///     }
/// }));
/// ```
#[derive(Clone, Copy)]
pub struct Debounce {
    generation: StoredValue<Generation>,
    ms: u64,
}

impl Debounce {
    /// A pause of `ms` milliseconds.
    pub fn new(ms: u64) -> Self {
        Debounce {
            generation: StoredValue::new(Generation::default()),
            ms,
        }
    }

    /// A new ticket; earlier tickets stop being current.
    pub fn ticket(self) -> u64 {
        self.generation
            .try_update_value(Generation::bump)
            .unwrap_or(0)
    }

    /// Whether `ticket` is still the newest one (false once the owner is gone).
    pub fn is_current(self, ticket: u64) -> bool {
        self.generation
            .try_with_value(|g| g.is_current(ticket))
            .unwrap_or(false)
    }

    /// Calls `f` with its ticket after the pause, unless `run` or [`ticket`](Self::ticket) was
    /// called again meanwhile.
    pub fn run(self, f: impl FnOnce(u64) + 'static) {
        let ticket = self.ticket();
        if !in_browser() {
            return;
        }
        set_timeout(
            move || {
                if self.is_current(ticket) {
                    f(ticket);
                }
            },
            Duration::from_millis(self.ms),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_ticket_counts() {
        let mut g = Generation::default();
        let a = g.bump();
        assert!(g.is_current(a));
        let b = g.bump();
        assert!(!g.is_current(a));
        assert!(g.is_current(b));
    }

    #[test]
    fn on_the_host_the_signal_is_the_value() {
        let owner = Owner::new();
        owner.with(|| {
            let source = RwSignal::new(3_i32);
            let quiet: Signal<i32> = debounced(source.into(), 200);
            assert_eq!(quiet.get_untracked(), 3);
            let d = Debounce::new(50);
            let first = d.ticket();
            let second = d.ticket();
            assert!(!d.is_current(first));
            assert!(d.is_current(second));
        });
    }
}

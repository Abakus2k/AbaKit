//! Owner: W3. A button that turns into "Sure?" with confirm and cancel in place: the
//! confirm-twice of a row's delete, without a sheet.
//!
//! Markup: docs/markup-contract.md, section 3 (ConfirmInline; fixtures `flows/confirm-inline`,
//! `flows/confirm-inline-armed`).

use std::time::Duration;

use leptos::prelude::*;

use super::{focus_el, next_tick};
use crate::lang::text_or;

/// How long a question the focus has left waits before it goes back by itself.
pub const DISARM_MS: u64 = 6_000;

/// The timer rule: a disarm timer started as `ticket` still counts when no newer arming started
/// one (`current`) and the question is still shown.
pub fn timer_counts(ticket: u64, current: u64, armed: bool) -> bool {
    armed && ticket == current
}

/// A button for an action that cannot be undone ("Delete"). The first tap asks in place:
/// "Sure?", the action again (danger) and Cancel, as a group named by the action; the focus
/// goes to Cancel. Cancel and Escape go back and return the focus to the first button; the action
/// button runs `on_confirm`. A question left alone goes back by itself 6 s after the focus left
/// it, never while the focus is in it, so its buttons never vanish under a keyboard or a screen
/// reader; `timeout_ms` 0 keeps it until it is answered.
#[component]
pub fn ConfirmInline(
    /// The action ("Delete"): the first button, the confirm button and the group's name.
    #[prop(into)]
    label: Signal<String>,
    /// Runs on the second tap.
    on_confirm: Callback<()>,
    /// The question; "Sure?" by default.
    #[prop(optional, into)]
    question: MaybeProp<String>,
    #[prop(optional, into)] cancel_label: MaybeProp<String>,
    /// The state: asking or not. An app passes its own to arm it from outside (the gallery
    /// shows the armed state so); else the widget keeps its own.
    #[prop(optional)]
    armed: Option<RwSignal<bool>>,
    /// The time before an unanswered question the focus has left goes back, in ms
    /// ([`DISARM_MS`]); 0: never by itself.
    #[prop(default = DISARM_MS)]
    timeout_ms: u64,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let armed = armed.unwrap_or_else(|| RwSignal::new(false));
    let question = text_or(question, |t| t.flows.sure);
    let cancel = text_or(cancel_label, |t| t.existing.cancel);
    let first = NodeRef::<leptos::html::Button>::new();
    let cancel_btn = NodeRef::<leptos::html::Button>::new();
    let group = NodeRef::<leptos::html::Span>::new();
    // The newest arming's timer.
    let ticket = StoredValue::new(0_u64);
    // Where the focus goes once the new buttons are in the document.
    let focus_first =
        move || next_tick(move || focus_el(first.try_get_untracked().flatten().map(Into::into)));
    let focus_cancel = move || {
        next_tick(move || focus_el(cancel_btn.try_get_untracked().flatten().map(Into::into)))
    };
    let focus_inside = move || {
        group.try_get_untracked().flatten().is_some_and(|g| {
            let g: web_sys::Element = g.into();
            web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.active_element())
                .is_some_and(|a| g.contains(Some(&a)))
        })
    };
    let disarm = move |give_focus: bool| {
        armed.set(false);
        if give_focus {
            focus_first();
        }
    };
    // Starts the time an unanswered question waits; a newer start replaces it. While the focus is
    // in the question the time does not count: it starts anew when the focus leaves (focusout).
    let start_timer = move || {
        let mine = ticket.try_update_value(|t| {
            *t += 1;
            *t
        });
        let Some(mine) = mine else { return };
        if timeout_ms == 0 || !crate::util::in_browser() {
            return;
        }
        set_timeout(
            move || {
                let (Some(current), Some(still)) =
                    (ticket.try_get_value(), armed.try_get_untracked())
                else {
                    return;
                };
                if timer_counts(mine, current, still) && !focus_inside() {
                    disarm(false);
                }
            },
            Duration::from_millis(timeout_ms),
        );
    };
    let arm = move || {
        armed.set(true);
        focus_cancel();
        start_timer();
    };
    // The focus left the question (to the page, or a click elsewhere): its time starts.
    let on_focus_out = move |_| {
        next_tick(move || {
            if armed.try_get_untracked() == Some(true) && !focus_inside() {
                start_timer();
            }
        })
    };
    let confirm = move || {
        ticket.update_value(|t| *t += 1);
        on_confirm.run(());
        // The row may be gone now; when it is not, the focus stays on this control.
        disarm(true);
    };
    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Escape" && armed.get_untracked() {
            ev.prevent_default();
            ev.stop_propagation();
            ticket.update_value(|t| *t += 1);
            disarm(true);
        }
    };
    view! {
        <span
            node_ref=group
            class="confirm-inline"
            class:armed=move || armed.get()
            role=move || armed.get().then_some("group")
            aria-label=move || armed.get().then(|| label.get())
            on:keydown=on_key
            on:focusout=on_focus_out
        >
            {move || {
                if armed.get() {
                    view! {
                        <span class="confirm-inline-q">{move || question.get()}</span>
                        <button
                            class="btn danger"
                            type="button"
                            disabled=move || disabled.get()
                            on:click=move |_| confirm()
                        >
                            <span>{move || label.get()}</span>
                        </button>
                        <button
                            node_ref=cancel_btn
                            class="btn"
                            type="button"
                            on:click=move |_| {
                                ticket.update_value(|t| *t += 1);
                                disarm(true);
                            }
                        >
                            <span>{move || cancel.get()}</span>
                        </button>
                    }
                        .into_any()
                } else {
                    view! {
                        <button
                            node_ref=first
                            class="btn danger-text"
                            type="button"
                            disabled=move || disabled.get()
                            on:click=move |_| arm()
                        >
                            <span>{move || label.get()}</span>
                        </button>
                    }
                        .into_any()
                }
            }}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_timer_disarms_and_only_while_asking() {
        assert!(timer_counts(3, 3, true));
        assert!(
            !timer_counts(2, 3, true),
            "a newer arming restarted the time"
        );
        assert!(!timer_counts(3, 3, false), "answered or cancelled already");
    }
}

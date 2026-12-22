//! A button that acts only after it was held (0.10.0): for what must not happen by a stray touch.
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `press/hold-button*`. It needs a
//! script, so there is no maud twin; a server-rendered page asks on a page of its own.
//!
//! - A finger, the mouse, Space or Enter held for `hold_ms` runs `on_hold`; a bar on the button
//!   shows how far it is. Letting go, leaving the button, Escape, a scroll and losing the focus
//!   end it, and nothing happens. The hint under the button says how long to hold, and stands out
//!   after a press that was too short.
//! - With `confirm` holding is the first step only: a sheet then names the effect and asks.
//! - A click without a press (a screen reader, a voice or switch control) cannot be held, so it
//!   opens the same sheet, also without `confirm`.

use leptos::ev;
use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;

use aba_core::fill;
use aba_core::format::number;

use super::button::{ButtonKind, ButtonSize};
use super::common::{class_attr, join_class};
use crate::icon::{Icon, icon as draw};
use crate::lang::{lang, texts};
use crate::sheet::ConfirmSheet;
use crate::util::{after, after_cancellable, in_browser, uid};

/// How long the hint stands out after a press that was too short.
const HINT_MS: u64 = 3000;
/// How far outside the button a held pointer may be, in CSS pixels.
const EDGE_PX: f64 = 8.0;

/// The time to hold: at least a fifth of a second (less is a click), at most ten seconds.
fn hold_time(ms: u32) -> u32 {
    ms.clamp(200, 10_000)
}

/// `1 s`, `1.5 s`.
fn seconds(lang: aba_core::Lang, ms: u32) -> String {
    let digits = u8::from(!ms.is_multiple_of(1000));
    format!("{} s", number(lang, f64::from(ms) / 1000.0, digits))
}

/// A button that acts after it was held for a set time.
///
/// ```ignore
/// <HoldButton label="Open the valve" on_hold=open_valve />
/// <HoldButton
///     label="Start the pump"
///     kind=ButtonKind::Danger
///     hold_ms=2000
///     confirm="The pump starts at once and fills the tank."
///     on_hold=start
/// />
/// ```
#[component]
pub fn HoldButton(
    /// What it does; the button's text and the sheet's title.
    #[prop(into)]
    label: Signal<String>,
    /// Runs once per hold (after the sheet's answer with `confirm`).
    #[prop(into)]
    on_hold: Callback<()>,
    /// How long to hold, in milliseconds (200 to 10000).
    #[prop(default = 1000)]
    hold_ms: u32,
    /// The second step: after the hold a sheet names this effect ("The pump starts at once.") and
    /// asks. Empty or absent: the hold acts.
    #[prop(optional, into)]
    confirm: MaybeProp<String>,
    #[prop(optional)] kind: ButtonKind,
    #[prop(optional)] size: ButtonSize,
    #[prop(optional, into)] icon: MaybeProp<Icon>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// The action runs: the button is disabled, `aria-busy`, and a small spinner replaces the icon.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// The back gesture closes the sheet (as on `ConfirmSheet`).
    #[prop(optional)]
    back_closes: bool,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let ms = hold_time(hold_ms);
    let node = NodeRef::<leptos::html::Button>::new();
    let bar = NodeRef::<leptos::html::Span>::new();
    let asking = RwSignal::new(false);
    let holding = RwSignal::new(false);
    let short = RwSignal::new(0_u32);
    let presses = StoredValue::new(0_u32);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    // The key that is down since a hold began, until it goes up: its repeats must not press what
    // has the focus by then (the sheet's button).
    let key = StoredValue::new(None::<String>);
    let off = move || disabled.get() || busy.get();

    let effect = move || confirm.get().filter(|text| !text.trim().is_empty());
    let ended = move || {
        if let Some(Some(timer)) = timer.try_update_value(Option::take) {
            timer.clear();
        }
        holding
            .try_maybe_update(|on| (std::mem::take(on), ()))
            .is_some()
    };
    let begin = move || {
        if untrack(off) || holding.get_untracked() {
            return;
        }
        presses.update_value(|n| *n += 1);
        short.set(0);
        holding.set(true);
        timer.set_value(after_cancellable(f64::from(ms), move || {
            if holding.try_get_untracked() != Some(true) {
                return;
            }
            ended();
            if untrack(effect).is_some() {
                asking.set(true);
            } else {
                on_hold.run(());
            }
        }));
    };
    let cancel = move || {
        if holding.try_get_untracked() != Some(true) {
            return;
        }
        ended();
        let press = presses.get_value();
        short.set(press);
        after(HINT_MS, move || {
            if short.try_get_untracked() == Some(press) {
                short.set(0);
            }
        });
    };

    if in_browser() {
        Effect::new(move |_| {
            if let Some(bar) = bar.get() {
                let style = web_sys::HtmlElement::style(&bar);
                let _ = style.set_property("--hold-time", &format!("{ms}ms"));
            }
        });
        // Switched off while it is held: nothing happens any more.
        Effect::new(move |_| {
            if off() {
                cancel();
            }
        });
        let repeats = window_event_listener(ev::keydown, move |ev| {
            if ev.repeat() && key.try_get_value().flatten().is_some_and(|k| k == ev.key()) {
                ev.prevent_default();
            }
        });
        let released = window_event_listener(ev::keyup, move |ev| {
            if key.try_get_value().flatten().is_some_and(|k| k == ev.key()) {
                key.set_value(None);
                cancel();
            }
        });
        on_cleanup(move || {
            ended();
            repeats.remove();
            released.remove();
        });
    }

    let outside = move |ev: &web_sys::PointerEvent| {
        node.get_untracked().is_some_and(|node| {
            let r = node.get_bounding_client_rect();
            let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
            x < r.left() - EDGE_PX
                || x > r.right() + EDGE_PX
                || y < r.top() - EDGE_PX
                || y > r.bottom() + EDGE_PX
        })
    };
    let lead = move || {
        if busy.get() {
            Some(view! { <span class="spinner small" aria-hidden="true"></span> }.into_any())
        } else {
            icon.get().map(|which| draw(which).into_any())
        }
    };
    let base = ["btn", kind.class(), size.class(), "hold-btn long-press"]
        .into_iter()
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let hint_id = uid("hold-hint");
    let described = hint_id.clone();
    let question =
        Signal::derive(move || effect().unwrap_or_else(|| texts().live.hold_question.to_string()));
    view! {
        <div class=class_attr("hold", class)>
            <button
                node_ref=node
                id=move || id.get()
                class=move || {
                    join_class(&base, holding.get().then(|| "holding".to_string()))
                }
                type="button"
                disabled=off
                aria-busy=move || busy.get().then_some("true")
                aria-describedby=described
                on:pointerdown=move |ev| {
                    if ev.is_primary() && ev.button() == 0 {
                        // The moves outside the button come here too, so leaving it is seen.
                        if let Some(node) = node.get_untracked() {
                            let _ = node.set_pointer_capture(ev.pointer_id());
                        }
                        begin();
                    }
                }
                on:pointermove=move |ev| {
                    if holding.get_untracked() && outside(&ev) {
                        cancel();
                    }
                }
                on:pointerup=move |_| cancel()
                on:pointercancel=move |_| cancel()
                on:blur=move |_| cancel()
                on:contextmenu=move |ev| ev.prevent_default()
                on:keydown=move |ev| {
                    let pressed = ev.key();
                    if pressed == "Escape" && holding.get_untracked() {
                        // Ends the hold, not the sheet or the page around it.
                        ev.prevent_default();
                        ev.stop_propagation();
                        cancel();
                    } else if pressed == " " || pressed == "Enter" {
                        ev.prevent_default();
                        if !ev.repeat() {
                            key.set_value(Some(pressed));
                            begin();
                        }
                    }
                }
                on:keyup=move |ev| {
                    if ev.key() == " " {
                        ev.prevent_default();
                    }
                }
                on:click=move |ev| {
                    // A press sends a count of 1 or more; a click without one was not a press.
                    if ev.detail() == 0 && !untrack(off) {
                        asking.set(true);
                    }
                }
            >
                {lead}
                <span>{move || label.get()}</span>
                <span class="hold-bar" aria-hidden="true" node_ref=bar></span>
            </button>
            <span
                id=hint_id
                class=move || { if short.get() > 0 { "hold-hint again" } else { "hold-hint" } }
            >
                {move || {
                    fill(texts().live.hold_for, &[("time", &seconds(lang(), ms))])
                }}
            </span>
            <ConfirmSheet
                open=asking
                title=label
                text=question
                confirm_label=label
                danger=kind == ButtonKind::Danger || kind == ButtonKind::DangerText
                back_closes=back_closes
                on_confirm=Callback::new(move |()| {
                    asking.set(false);
                    on_hold.run(());
                })
            />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aba_core::Lang;

    #[test]
    fn the_time_to_hold_has_bounds_and_is_written_in_seconds() {
        assert_eq!((hold_time(0), hold_time(1500)), (200, 1500));
        assert_eq!(hold_time(60_000), 10_000);
        assert_eq!(seconds(Lang::English, 1000), "1 s");
        assert_eq!(seconds(Lang::German, 1500), "1,5 s");
    }
}

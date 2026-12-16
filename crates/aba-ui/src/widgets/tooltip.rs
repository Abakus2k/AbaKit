//! A tooltip that a screen reader and a keyboard reach too, and a list of short facts (0.8.0).
//!
//! Markup: docs/markup-contract.md, section 2 (Tooltip, FactList) and the fixtures
//! `widgets/tooltip*` and `widgets/fact-list*`:
//!
//! - [`Tooltip`]: `span.tip-anchor` holding the trigger and `span.tip[role=tooltip]` with the tip.
//!   Without `focusable` the anchor adds nothing but the tip; with it the anchor takes
//!   `tabindex="0"` and `aria-describedby`, for a trigger that is text or an icon. When the
//!   trigger holds a control (a button, a link), the control gets `aria-describedby` at run time.
//! - [`FactList`]: `ul.fact-list > li.fact-item (+ tone-ok, tone-warn, tone-danger, tone-info) >
//!   icon, span.sr-only (the label and a colon), span.fact-text`; the label is also the item's
//!   `title`.
//!
//! The tip shows after 150 ms of hover (a mouse), at once on keyboard focus, and on a tap for a
//! trigger that is no control; Escape, a tap elsewhere or leaving hides it, and the pointer may
//! move onto it (WCAG 1.4.13: dismissible, hoverable, persistent). It stands above the trigger
//! (below with [`TipPlace::Below`]), flips when there is no room and is moved sideways into the
//! viewport with an 8 px margin: Rust measures it and writes the shift through the CSSOM
//! (`--tip-x`, never a style attribute: the apps' CSP). The tip holds no control: a tooltip is
//! not a place to click. What a person must know belongs in the page's text; the tip adds.
//!
//! The classes are in `assets/theme/51-tips.css`. The maud twins (`aba_kit::ui::Tooltip`,
//! `aba_kit::ui::FactList`) show the tip with CSS alone (hover and focus-within).

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::badge::BadgeKind;
use super::common::{class_attr, join_class};
use crate::icon::{Icon, icon as draw};
use crate::util::{after, after_cancellable, in_browser, root_element, uid};

/// How long the pointer rests on the trigger before the tip shows.
const HOVER_DELAY_MS: f64 = 150.0;
/// The room the tip keeps to the edge of the viewport.
const MARGIN: f64 = 8.0;
/// What takes the focus by itself inside a trigger.
const CONTROLS: &str =
    "a[href], button, input, select, textarea, summary, [tabindex]:not([tabindex='-1'])";

/// Where the tip stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TipPlace {
    /// Above the trigger; below it when there is no room above.
    #[default]
    Above,
    /// Below the trigger; above it when there is no room below.
    Below,
}

/// How far the tip (its left and right edge in the viewport) moves sideways so that it lies inside
/// `margin` and `viewport - margin`. A tip wider than the room starts at the margin.
pub(crate) fn shift_into_view(left: f64, right: f64, viewport: f64, margin: f64) -> f64 {
    if right - left > viewport - 2.0 * margin || left < margin {
        margin - left
    } else if right > viewport - margin {
        viewport - margin - right
    } else {
        0.0
    }
}

/// Whether the tip, placed as `place` asks, runs out of the viewport vertically and so flips.
pub(crate) fn must_flip(
    place: TipPlace,
    top: f64,
    bottom: f64,
    viewport: f64,
    margin: f64,
) -> bool {
    match place {
        TipPlace::Above => top < margin,
        TipPlace::Below => bottom > viewport - margin,
    }
}

/// Whether the tip is shown: the pointer rests on the trigger, the keyboard focus is in it, or a
/// tap opened it.
#[derive(Clone, Copy)]
struct Reasons {
    hover: RwSignal<bool>,
    focus: RwSignal<bool>,
    tap: RwSignal<bool>,
}

impl Reasons {
    fn new() -> Reasons {
        Reasons {
            hover: RwSignal::new(false),
            focus: RwSignal::new(false),
            tap: RwSignal::new(false),
        }
    }

    fn shown(&self) -> bool {
        self.hover.get() || self.focus.get() || self.tap.get()
    }

    fn clear(&self) {
        self.hover.try_set(false);
        self.focus.try_set(false);
        self.tap.try_set(false);
    }
}

/// A tip on a word, an icon or a control: shows after a short hover, on keyboard focus and on a
/// tap, and says itself to a screen reader.
///
/// ```ignore
/// <Tooltip tip=|| "Needs about 20 minutes" focusable=true>
///     <span>"Quick"</span>
/// </Tooltip>
/// // A control as the trigger: it needs no `focusable`.
/// <Tooltip tip=move || view! { <FactList facts=facts /> } place=TipPlace::Below>
///     <Button label="Details" />
/// </Tooltip>
/// ```
#[component]
pub fn Tooltip(
    /// What the tip says: text, a [`FactList`], badges; nothing interactive.
    #[prop(into)]
    tip: ViewFn,
    /// Above (the default) or below; flips when there is no room.
    #[prop(optional)]
    place: TipPlace,
    /// The trigger is not focusable by itself (text, an icon): the anchor takes `tabindex="0"`.
    #[prop(optional)]
    focusable: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let id = uid("tip");
    let reasons = Reasons::new();
    let flipped = RwSignal::new(false);
    // Between showing and measuring the tip is invisible, so it never jumps.
    let placing = RwSignal::new(false);
    let anchor = NodeRef::<html::Span>::new();
    let bubble = NodeRef::<html::Span>::new();
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    let listeners = StoredValue::new_local(Vec::<WindowListenerHandle>::new());

    let cancel_timer = move || {
        if let Some(handle) = timer.try_update_value(Option::take).flatten() {
            handle.clear();
        }
    };

    // The control inside the trigger is described by the tip.
    {
        let id = id.clone();
        Effect::new(move |_| {
            if focusable {
                return;
            }
            if let Some(control) = anchor
                .get_untracked()
                .and_then(|a| a.query_selector(CONTROLS).ok().flatten())
                && !control.has_attribute("aria-describedby")
            {
                let _ = control.set_attribute("aria-describedby", &id);
            }
        });
    }

    // On every showing: where the tip stands. It is measured in the place the stylesheet gives
    // it, at the shift 0, and then moved into the viewport.
    let measure = move || {
        let (Some(bubble), Some(root)) = (bubble.get_untracked(), root_element()) else {
            placing.try_set(false);
            return;
        };
        let style = web_sys::HtmlElement::style(&bubble);
        let _ = style.remove_property("--tip-x");
        // The root's client size is the layout viewport: on a phone `innerWidth` grows with a tip that
        // sticks out, which is what this fixes.
        let viewport_w = f64::from(root.client_width());
        let viewport_h = f64::from(root.client_height());
        let rect = bubble.get_bounding_client_rect();
        let flip = must_flip(place, rect.top(), rect.bottom(), viewport_h, MARGIN);
        flipped.try_set(flip);
        let shift = shift_into_view(rect.left(), rect.right(), viewport_w, MARGIN);
        if shift != 0.0 {
            let _ = style.set_property("--tip-x", &format!("{shift}px"));
        }
        placing.try_set(false);
    };

    let shown = Memo::new(move |_| reasons.shown());
    Effect::new(move |previous: Option<bool>| {
        let now = shown.get();
        if previous != Some(now) {
            // The listeners of a shown tip: Escape and a press anywhere else.
            for handle in listeners
                .try_update_value(std::mem::take)
                .unwrap_or_default()
            {
                handle.remove();
            }
            if now {
                flipped.set(false);
                placing.set(true);
                after(0, measure);
                let on_key = window_event_listener(ev::keydown, move |ev| {
                    if ev.key() == "Escape" && reasons.shown() {
                        // Only the tip: not the sheet or the field the focus is in.
                        ev.prevent_default();
                        ev.stop_propagation();
                        cancel_timer();
                        reasons.clear();
                    }
                });
                let on_press = window_event_listener(ev::pointerdown, move |ev| {
                    let inside = ev
                        .target()
                        .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                        .zip(anchor.get_untracked())
                        .is_some_and(|(target, anchor)| anchor.contains(Some(&target)));
                    if !inside {
                        cancel_timer();
                        reasons.clear();
                    }
                });
                listeners.update_value(|l| {
                    l.push(on_key);
                    l.push(on_press);
                });
            }
        }
        now
    });
    on_cleanup(move || {
        cancel_timer();
        for handle in listeners
            .try_update_value(std::mem::take)
            .unwrap_or_default()
        {
            handle.remove();
        }
    });

    let on_enter = move |ev: ev::PointerEvent| {
        if ev.pointer_type() != "mouse" {
            return;
        }
        cancel_timer();
        let handle = after_cancellable(HOVER_DELAY_MS, move || {
            reasons.hover.try_set(true);
        });
        timer.set_value(handle);
    };
    let on_leave = move |ev: ev::PointerEvent| {
        if ev.pointer_type() != "mouse" {
            return;
        }
        cancel_timer();
        reasons.hover.set(false);
    };
    let on_focus_in = move |ev: ev::FocusEvent| {
        // A key (or the keyboard's focus ring) opens the tip; a tap that focuses a control does not.
        let by_key = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|el| el.matches(":focus-visible").unwrap_or(false));
        if by_key {
            reasons.focus.set(true);
        }
    };
    let on_focus_out = move |ev: ev::FocusEvent| {
        let still_inside = ev
            .related_target()
            .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
            .zip(anchor.get_untracked())
            .is_some_and(|(next, anchor)| anchor.contains(Some(&next)));
        if !still_inside {
            reasons.focus.set(false);
        }
    };
    // A finger or a pen lifting on the trigger: the tap. (Not `click`: a tap on a page that scrolls
    // or zooms may end without one.) A press that moved is a `pointercancel`, never this.
    let on_up = move |ev: ev::PointerEvent| {
        if ev.pointer_type() == "mouse" {
            return;
        }
        // A tap on the tip itself leaves it open (it can be read and selected).
        let on_tip = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
            .zip(bubble.get_untracked())
            .is_some_and(|(target, bubble)| bubble.contains(Some(&target)));
        if on_tip {
            return;
        }
        // A control keeps its tap: it does what it does.
        let is_control = !focusable
            && anchor
                .get_untracked()
                .is_some_and(|a| a.query_selector(CONTROLS).ok().flatten().is_some());
        if !is_control {
            reasons.tap.update(|on| *on = !*on);
        }
    };

    let anchor_class = move || {
        let own = if flipped.get() != (place == TipPlace::Below) {
            "tip-anchor tip-below"
        } else {
            "tip-anchor"
        };
        join_class(own, class.get())
    };
    // `open` shows it whether or not the pointer is on the anchor (a tap, the keyboard).
    let tip_class = move || match (shown.get(), placing.get()) {
        (true, true) => "tip open placing",
        (true, false) => "tip open",
        _ => "tip",
    };

    view! {
        <span
            node_ref=anchor
            class=anchor_class
            tabindex=focusable.then_some("0")
            aria-describedby=focusable.then(|| id.clone())
            on:pointerenter=on_enter
            on:pointerleave=on_leave
            on:pointerup=on_up
            on:focusin=on_focus_in
            on:focusout=on_focus_out
        >
            {children()}
            <span node_ref=bubble class=tip_class role="tooltip" id=id.clone() hidden=move || in_browser() && !shown.get()>
                {tip.run()}
            </span>
        </span>
    }
}

/// One short fact of a [`FactList`]: a text, with an icon, a label and a tone.
///
/// The label says what the value is ("Time"): it is the tooltip of the item and what a screen
/// reader hears before the text. The tone (ok, warn, danger, info) colours the item; the icon or
/// the text carries the meaning as well, never the colour alone.
#[derive(Debug, Clone, PartialEq)]
pub struct Fact {
    text: String,
    icon: Option<Icon>,
    label: Option<String>,
    tone: BadgeKind,
}

impl Fact {
    /// A fact that says `text` ("25 min").
    pub fn new(text: impl Into<String>) -> Fact {
        Fact {
            text: text.into(),
            icon: None,
            label: None,
            tone: BadgeKind::Default,
        }
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: Icon) -> Fact {
        self.icon = Some(icon);
        self
    }

    /// What the value is: the tooltip and the screen reader's lead ("Time").
    pub fn label(mut self, label: impl Into<String>) -> Fact {
        self.label = Some(label.into());
        self
    }

    /// The tone: `Default` (none), `Ok`, `Warn`, `Danger` or `Info`.
    pub fn tone(mut self, tone: BadgeKind) -> Fact {
        self.tone = tone;
        self
    }
}

/// A row of short facts that wraps: a time, a count, a level, each with an icon. Put it in a card,
/// beside a title or inside a [`Tooltip`].
///
/// ```ignore
/// let facts = Signal::derive(move || vec![
///     Fact::new("25 min").icon(Icon::Clock).label("Time"),
///     Fact::new("Easy").label("Effort").tone(BadgeKind::Ok),
/// ]);
/// view! { <FactList facts=facts /> }
/// ```
#[component]
pub fn FactList(
    #[prop(into)] facts: Signal<Vec<Fact>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <ul class=class_attr("fact-list", class)>
            {move || {
                facts
                    .get()
                    .into_iter()
                    .map(|fact| {
                        let tone = fact.tone.class();
                        let class = if tone.is_empty() {
                            "fact-item".to_string()
                        } else {
                            format!("fact-item tone-{tone}")
                        };
                        let lead = fact
                            .label
                            .clone()
                            .map(|label| view! { <span class="sr-only">{format!("{label}: ")}</span> });
                        view! {
                            <li class=class title=fact.label.clone()>
                                {fact.icon.map(draw)}
                                {lead}
                                <span class="fact-text">{fact.text}</span>
                            </li>
                        }
                    })
                    .collect_view()
            }}
        </ul>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tip_inside_the_viewport_stays_where_it_is() {
        assert_eq!(shift_into_view(100.0, 300.0, 390.0, 8.0), 0.0);
        assert_eq!(
            shift_into_view(8.0, 382.0, 390.0, 8.0),
            0.0,
            "on the margin"
        );
    }

    #[test]
    fn a_tip_past_an_edge_moves_back_to_the_margin() {
        assert_eq!(
            shift_into_view(-30.0, 170.0, 320.0, 8.0),
            38.0,
            "past the start"
        );
        assert_eq!(
            shift_into_view(180.0, 380.0, 320.0, 8.0),
            -68.0,
            "past the end"
        );
        assert_eq!(
            shift_into_view(2.0, 150.0, 320.0, 8.0),
            6.0,
            "inside the margin"
        );
    }

    #[test]
    fn a_tip_wider_than_the_room_starts_at_the_margin() {
        assert_eq!(shift_into_view(-20.0, 330.0, 320.0, 8.0), 28.0);
        assert_eq!(shift_into_view(60.0, 400.0, 320.0, 8.0), -52.0);
    }

    #[test]
    fn a_tip_flips_when_its_side_has_no_room() {
        assert!(must_flip(TipPlace::Above, 3.0, 40.0, 600.0, 8.0));
        assert!(!must_flip(TipPlace::Above, 8.0, 40.0, 600.0, 8.0));
        assert!(must_flip(TipPlace::Below, 500.0, 595.0, 600.0, 8.0));
        assert!(!must_flip(TipPlace::Below, 500.0, 592.0, 600.0, 8.0));
    }

    #[test]
    fn a_fact_keeps_what_it_is_given() {
        let fact = Fact::new("25 min")
            .icon(Icon::Clock)
            .label("Time")
            .tone(BadgeKind::Ok);
        assert_eq!(fact.text, "25 min");
        assert_eq!(fact.icon, Some(Icon::Clock));
        assert_eq!(fact.label.as_deref(), Some("Time"));
        assert_eq!(fact.tone, BadgeKind::Ok);
        assert_eq!(Fact::new("x"), Fact::new("x"));
        assert_ne!(Fact::new("x"), Fact::new("y"));
    }
}

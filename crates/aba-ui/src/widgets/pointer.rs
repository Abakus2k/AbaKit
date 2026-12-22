//! An arrow that points along a bearing, with the direction and the distance in words (0.10.0).
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `live/pointer*`, which the maud
//! twin (`aba_kit::ui::BearingPointer`) matches.
//!
//! With the viewer's `heading` the arrow points where to go from the way the viewer looks, and the
//! small mark of north on the rim turns with it; without one north is up. The arrow turns the
//! short way round and smoothly (at once with reduced motion). The angles are
//! [`aba_core::bearing`]'s.

use aba_core::bearing::{
    DIAL_ARROW, DIAL_NORTH, DIAL_VIEW, compass, compass_word, degrees_text, dial_turn,
    distance_text, next_angle, normal, turn_text,
};
use aba_core::{fill, format};
use leptos::prelude::*;
use leptos::svg;
use wasm_bindgen::JsCast;

pub use aba_core::bearing::PointerState;

use super::common::join_class;
use super::live::{SETTLE_MS, settled};
use crate::icon::{Icon, icon as draw};
use crate::lang::{lang, texts};
use crate::util::uid;

fn known(value: Option<f64>) -> Option<f64> {
    value.filter(|v| v.is_finite())
}

/// A part of the dial that turns: its angle comes with the page as an attribute, later ones as a
/// CSS transform (written through the CSSOM), which the stylesheet moves smoothly.
fn turning(class: &'static str, d: &'static str, angle: Signal<f64>) -> impl IntoView {
    let node = NodeRef::<svg::G>::new();
    let shown = StoredValue::new(angle.get_untracked());
    Effect::new(move |_| {
        let target = angle.get();
        let Some(el) = node.get() else {
            return;
        };
        let el: &web_sys::SvgElement = el.unchecked_ref();
        let next = shown
            .try_update_value(|shown| {
                *shown = next_angle(*shown, target);
                *shown
            })
            .unwrap_or(target);
        let style = el.style();
        let first = style
            .get_property_value("transform")
            .is_ok_and(|now| now.is_empty());
        if !first {
            let _ = el.class_list().add_1("turns");
        }
        let _ = style.set_property(
            "transform",
            &format!("translate(50px, 50px) rotate({next}deg) translate(-50px, -50px)"),
        );
    });
    view! {
        <g class=class transform=dial_turn(normal(angle.get_untracked())) node_ref=node>
            <path d=d></path>
        </g>
    }
}

/// Where to go: an arrow along a bearing, with a compass word, the degrees and the distance.
///
/// ```ignore
/// view! {
///     <BearingPointer
///         label="Landing point"
///         from="from this phone"
///         bearing=bearing // degrees from north, Option<f64>
///         heading=heading // where the viewer looks; north is up without it
///         distance=metres
///         arrive_within=5.0
///         position_known=has_position
///     />
/// }
/// ```
#[component]
pub fn BearingPointer(
    /// What it points to; it names the group.
    #[prop(into)]
    label: Signal<String>,
    /// Where it points from ("from this phone"), under the label.
    #[prop(optional, into)]
    from: MaybeProp<String>,
    /// The direction in degrees clockwise from north. Without it there is no target.
    #[prop(optional, into)]
    bearing: MaybeProp<f64>,
    /// Where the viewer looks, in degrees from north. Without it north is up.
    #[prop(optional, into)]
    heading: MaybeProp<f64>,
    /// How far it is, in metres (or in `unit`).
    #[prop(optional, into)]
    distance: MaybeProp<f64>,
    /// The distance's unit. Without it the distance is in metres, and in kilometres from 1,000 on.
    #[prop(optional, into)]
    unit: MaybeProp<String>,
    /// The decimals of a distance with a `unit` of its own.
    #[prop(optional)]
    digits: u8,
    /// As near as this it says "Arrived" and points nowhere.
    #[prop(optional, into)]
    arrive_within: Option<f64>,
    /// The viewer's own position is known; while it is not the widget says so.
    #[prop(default = Signal::stored(true), into)]
    position_known: Signal<bool>,
    /// Tells a screen reader when it arrived and when the target or the position is lost or found
    /// (never each new direction).
    #[prop(optional)]
    announce: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = uid("pointer");
    let state = Memo::new(move |_| {
        PointerState::of(
            known(bearing.get()),
            known(distance.get()),
            arrive_within,
            position_known.get(),
        )
    });
    // The last ones known: a part that is about to go does not turn once more.
    let last = move |of: MaybeProp<f64>| -> Signal<f64> {
        Memo::new(move |before: Option<&f64>| {
            known(of.get()).unwrap_or_else(|| before.copied().unwrap_or(0.0))
        })
        .into()
    };
    let (to, looks) = (last(bearing), last(heading));
    let has_heading = Memo::new(move |_| known(heading.get()).is_some());
    let arrow = Signal::derive(move || {
        if has_heading.get() {
            normal(to.get() - looks.get())
        } else {
            to.get()
        }
    });
    let north = Signal::derive(move || {
        if has_heading.get() {
            normal(-looks.get())
        } else {
            0.0
        }
    });
    let far = move || {
        known(distance.get()).map(|far| match unit.get() {
            Some(unit) => format!("{} {unit}", format::number(lang(), far, digits)),
            None => distance_text(lang(), far),
        })
    };
    let way = move || {
        let to = to.get();
        let degrees = degrees_text(to);
        view! {
            <span class="pointer-way">
                <span aria-hidden="true">{compass(lang(), to)} " " {degrees.clone()}</span>
                <span class="sr-only">{compass_word(lang(), to)} ", " {degrees}</span>
            </span>
        }
    };
    let said = announce.then(|| {
        let change = Signal::derive(move || {
            let word = state
                .get()
                .word(lang())
                .map_or_else(|| compass_word(lang(), to.get_untracked()), |word| word);
            fill(
                texts().live.changed,
                &[("name", &label.get()), ("state", word)],
            )
        });
        let said = settled(change, SETTLE_MS);
        view! { <span class="sr-only" role="status">{move || said.get()}</span> }
    });

    view! {
        <div
            class=move || {
                join_class(
                    &["pointer", state.get().class().unwrap_or_default()].join(" "),
                    class.get(),
                )
            }
            role="group"
            aria-labelledby=id.clone()
        >
            <div class="pointer-dial" aria-hidden="true">
                <svg viewBox=DIAL_VIEW focusable="false">
                    <circle class="pointer-rim" cx="50" cy="50" r="47"></circle>
                    {move || {
                        let points = state.get() == PointerState::Pointing;
                        points
                            .then(|| {
                                view! {
                                    {turning("pointer-north", DIAL_NORTH, north)}
                                    {turning("pointer-arrow", DIAL_ARROW, arrow)}
                                }
                            })
                    }}
                </svg>
                {move || match state.get() {
                    PointerState::Pointing => None,
                    PointerState::Arrived => Some(draw(Icon::Check)),
                    PointerState::NoTarget => Some(draw(Icon::Minus)),
                    PointerState::NoPosition => Some(draw(Icon::MapPin)),
                }}
            </div>
            <div class="pointer-words">
                <p class="pointer-label" id=id.clone()>
                    {move || label.get()}
                </p>
                {move || from.get().map(|from| view! { <p class="pointer-from">{from}</p> })}
                <p class="pointer-main">
                    {move || {
                        state
                            .get()
                            .word(lang())
                            .map(|word| view! { <span class="pointer-state">{word}</span> })
                    }}
                    {move || (state.get() == PointerState::Pointing).then_some(way)}
                    {move || {
                        matches!(state.get(), PointerState::Pointing | PointerState::Arrived)
                            .then(far)
                            .flatten()
                            .map(|far| view! { <span class="pointer-far">{far}</span> })
                    }}
                </p>
                <p class="pointer-turn">
                    {move || {
                        (state.get() == PointerState::Pointing)
                            .then(|| {
                                let heading = has_heading.get().then(|| looks.get());
                                turn_text(lang(), to.get(), heading)
                            })
                    }}
                </p>
            </div>
            {said}
        </div>
    }
}

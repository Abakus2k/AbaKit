//! A gauge: where a live value stands in its range (0.10.0).
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `live/gauge*`, which the maud
//! twin (`aba_kit::ui::Gauge`) matches. The geometry is [`aba_core::gauge`]: zones that differ in
//! thickness as well as in colour, and a marker; a horizontal bar or a half circle.
//!
//! The value is also written as a number, and the zone it is in as a word and an icon (as the
//! [`Readout`](super::live::Readout) does), so nothing depends on the drawing. The drawing is a
//! `role=meter`: a screen reader reads the value, its range and its state when a person goes to
//! it, and is told nothing when it changes (`announce` tells a change of the state).

use aba_core::format;
use aba_core::gauge::{
    ARC_MARK, ARC_VIEW, BAR_HEIGHT, BAR_MARK, arc_track, end_digits, fraction, percent, turn,
    widest_end, zone_state, zones as draw_zones,
};
use aba_core::live::{known, value_text};
use leptos::prelude::*;

pub use aba_core::gauge::{GaugeShape, GaugeZone, ZoneLevel};

use super::common::join_class;
use super::live::{
    LiveState, announced, kept_size, live_class, state_line, state_word, value_line,
};
use crate::lang::lang;
use crate::util::uid;

/// A live value in its range: a bar (the default) or an arc with zones and a marker, the number
/// and the state.
///
/// ```ignore
/// <Gauge label="Tank pressure" value=pressure unit="bar" min=0.0 max=80.0
///     zones=vec![GaugeZone::normal(20.0, 55.0), GaugeZone::caution(55.0, 65.0), GaugeZone::warning(65.0, 80.0)] />
/// <Gauge label="Signal" value=signal unit="dBm" min=-120.0 max=-30.0 shape=GaugeShape::Arc
///     state=Signal::derive(move || lost.get().then_some(LiveState::Stale)) />
/// ```
#[component]
pub fn Gauge(
    /// What the value is; it names the group and the meter.
    #[prop(into)]
    label: Signal<String>,
    /// The value: a plain number, or a signal of an `f64` or an `Option<f64>`. Without one there
    /// is no marker, a dash and the state "no data".
    #[prop(optional, into)]
    value: MaybeProp<f64>,
    /// The start of the range.
    min: f64,
    /// The end of the range. A value outside puts the marker at the end; the number says it.
    max: f64,
    /// The parts of the range that mean something; where they overlap the stronger one counts.
    #[prop(optional, into)]
    zones: Vec<GaugeZone>,
    #[prop(optional, into)] unit: MaybeProp<String>,
    /// The decimals of the number.
    #[prop(default = 1)]
    digits: u8,
    #[prop(optional)] shape: GaugeShape,
    /// The app's state in the place of the one the zones give (a value that is stale).
    #[prop(optional, into)]
    state: MaybeProp<LiveState>,
    /// The app's word for the state it is in; the built-in one without it.
    #[prop(optional, into)]
    state_text: MaybeProp<String>,
    /// Tells a screen reader when the state changes (never when the value does).
    #[prop(optional)]
    announce: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let shapes = draw_zones(min, max, &zones);
    let value = Memo::new(move |_| known(value.get()));
    let own = state;
    let state: Signal<LiveState> = Memo::new(move |_| {
        let Some(value) = value.get() else {
            return LiveState::NoData;
        };
        own.get()
            .unwrap_or_else(|| zone_state(min, max, &zones, value))
    })
    .into();
    let shown = Signal::derive(move || value_text(lang(), value.get(), digits));
    // The scale's ends say how wide the number gets.
    let widest = widest_end(lang(), min, max, digits);
    let kept = kept_size(shown, Some(widest), digits);
    let word = state_word(state, state_text);
    let label_id = uid("gauge");
    let at = move || value.get().map(|value| fraction(min, max, value));
    let said = move || {
        value.with(Option::is_some).then(|| {
            let unit = unit
                .get()
                .map(|unit| format!(" {unit}"))
                .unwrap_or_default();
            let state = match state.get() {
                LiveState::Normal => String::new(),
                _ => format!(", {}", word.get()),
            };
            format!("{}{unit}{state}", shown.get())
        })
    };
    let end = move |end: f64| format::number(lang(), end, end_digits(end, digits));
    let drawing = match shape {
        GaugeShape::Bar => {
            let zones = shapes
                .into_iter()
                .map(|zone| {
                    view! {
                        <rect class=zone.class x=zone.x y=zone.y.to_string() width=zone.width height=zone.height.to_string()></rect>
                    }
                })
                .collect_view();
            view! {
                <svg width="100%" height=BAR_HEIGHT.to_string() aria-hidden="true" focusable="false">
                    <rect class="gauge-track" x="0" y="19" width="100%" height="4"></rect>
                    {zones}
                    {move || {
                        at().is_some()
                            .then(|| {
                                view! {
                                    <svg class="gauge-mark" x=move || percent(at().unwrap_or(0.0))>
                                        <path class="gauge-needle" d=BAR_MARK></path>
                                    </svg>
                                }
                            })
                    }}
                </svg>
            }
            .into_any()
        }
        GaugeShape::Arc => {
            let zones = shapes
                .into_iter()
                .map(|zone| view! { <path class=zone.class d=zone.d></path> })
                .collect_view();
            view! {
                <svg viewBox=ARC_VIEW aria-hidden="true" focusable="false">
                    <path class="gauge-track" d=arc_track()></path>
                    {zones}
                    {move || {
                        at().is_some()
                            .then(|| {
                                view! {
                                    <path
                                        class="gauge-needle"
                                        d=ARC_MARK
                                        transform=move || turn(at().unwrap_or(0.0))
                                    ></path>
                                }
                            })
                    }}
                </svg>
            }
            .into_any()
        }
    };
    view! {
        <div
            class=move || join_class(&live_class("gauge", shape.class(), state.get()), class.get())
            role="group"
            aria-labelledby=label_id.clone()
        >
            <p class="live-label" id=label_id.clone()>
                {move || label.get()}
            </p>
            {value_line(shown, kept, unit, MaybeProp::default(), 0.0)}
            // Without a value there is nothing to measure: a picture named by the label.
            <div
                class="gauge-dial"
                role=move || if at().is_some() { "meter" } else { "img" }
                aria-labelledby=label_id.clone()
                aria-valuemin=move || at().map(|_| min.to_string())
                aria-valuemax=move || at().map(|_| max.to_string())
                aria-valuenow=move || value.get().map(|v| v.clamp(min.min(max), max.max(min)).to_string())
                aria-valuetext=said
            >
                {drawing}
            </div>
            <p class="gauge-ends" aria-hidden="true">
                <span>{move || end(min)}</span>
                <span>{move || end(max)}</span>
            </p>
            {state_line(state, word)}
            {announce.then(|| announced(label, state))}
        </div>
    }
}

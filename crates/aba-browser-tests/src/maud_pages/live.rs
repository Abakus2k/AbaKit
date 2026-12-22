//! The maud gallery's page of the 0.10.0 live displays, served at `/maud/live`. The states have
//! the names of the Leptos pages (`/data/readout` and the others), so a test can open both and
//! compare what they draw.

use aba_kit::ui::{
    Annunciator, Direction, EventTimeline, Gauge, GaugeShape, GaugeZone, LampState, LiveState,
    Picture, PictureStrip, Readout, ReadoutSize, StatusLight, StatusStrip, TimelineStep, readouts,
};
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "live",
    title: "Live displays",
    about: "0.10.0: the maud twins of Readout and the other live displays, as they were when the page was rendered.",
    body: live_page,
}];

/// The Leptos page's pressure gauges, as bars or arcs.
fn gauges(ctx: &Ctx, shape: GaugeShape, third: (&str, f64)) -> Markup {
    let gauge = |label: &str, value: Option<f64>| {
        Gauge::new(ctx.lang, label, value, 0.0, 80.0)
            .unit("bar")
            .shape(shape)
            .zones([
                GaugeZone::warning(0.0, 10.0),
                GaugeZone::caution(10.0, 20.0),
                GaugeZone::normal(20.0, 55.0),
                GaugeZone::caution(55.0, 65.0),
                GaugeZone::warning(65.0, 80.0),
            ])
    };
    readouts([
        gauge("In the normal zone", Some(40.0)),
        gauge("In a caution zone", Some(58.0)),
        gauge(third.0, Some(third.1)),
        gauge("Stale", Some(40.0)).state(LiveState::Stale),
        gauge("Without a value", None),
    ])
}

fn live_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    html! {
        (state("readout-states", readouts([
            Readout::new(lang, "Altitude", Some(1234.5)).unit("m").trend(Direction::Up),
            Readout::new(lang, "Temperature", Some(71.25)).unit("°C").state(LiveState::Caution),
            Readout::new(lang, "Battery", Some(3.12)).unit("V").digits(2)
                .state(LiveState::Warning).trend(Direction::Down),
            Readout::new(lang, "Speed", Some(12.0)).unit("m/s")
                .state(LiveState::Stale).state_text("Stale, 12 s"),
            Readout::new(lang, "Pressure", None).unit("hPa"),
            Readout::new(lang, "Mode", None).text("Standby"),
        ])))
        (state("readout-big", html! {
            (Readout::new(lang, "Altitude above the start", Some(-1234.5)).unit("m")
                .trend(Direction::Flat).lowest(-1300.0).highest(12.25).size(ReadoutSize::Big))
        }))
        (state("readout-fill", html! {
            (Readout::new(lang, "Speed", Some(42.0)).note("derived").unit("km/h")
                .lowest(0.0).highest(130.5).size(ReadoutSize::Fill))
        }))
        (state("strip", html! {
            (StatusStrip::new("Four values", [
                ("Altitude", 1234.5, "m", LiveState::Normal),
                ("Battery", 3.12, "V", LiveState::Caution),
                ("Signal", -75.0, "dBm", LiveState::Stale),
                ("Current", 12.0, "A", LiveState::Warning),
            ].map(|(label, value, unit, state)| {
                Readout::new(lang, label, Some(value)).unit(unit).state(state)
                    .size(ReadoutSize::Compact)
            })).end(html! { a class="btn" href="#strip" { "Stop" } }).sticky())
        }))
        (state("gauge-bars", gauges(ctx, GaugeShape::Bar, ("Beyond the range", 92.5))))
        (state("gauge-arcs", gauges(ctx, GaugeShape::Arc, ("At the start", 0.0))))
        (state("lamps", html! {
            (Annunciator::new("Systems", [
                StatusLight::new(lang, "Heater", LampState::Off),
                StatusLight::new(lang, "Radio link", LampState::Ok).state_text("Connected").age(3900),
                StatusLight::new(lang, "Battery", LampState::Caution).age(3900),
                StatusLight::new(lang, "Pump", LampState::Warning).age(3900),
                StatusLight::new(lang, "Camera", LampState::Unknown),
            ]))
        }))
        (state("timeline", html! {
            (EventTimeline::new(lang, "Test run", [
                TimelineStep::new("Valves open").at(-10.0).done(-10.0),
                TimelineStep::new("Preheat").at(-5.0),
                TimelineStep::new("Start").at(0.0).done(2.2),
                TimelineStep::new("Full power").at(12.0),
                TimelineStep::new("Cut-off").at(65.0),
            ]).now(20.0))
        }))
        (state("picture-strip", html! {
            (PictureStrip::new(lang, "Three pictures", [
                Picture::new(WIDE, "Mountains under an orange sun").caption("Wide: 16 to 9"),
                Picture::new(TALL, "A tower with a round roof"),
                Picture::new(WIDE, "The mountains again"),
            ]))
        }))
    }
}

/// The Leptos page's pictures.
const WIDE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='1600' height='900' viewBox='0 0 1600 900'%3E%3Crect width='1600' height='900' fill='%23c9d8c5'/%3E%3Cpath d='M0 900L500 300L900 700L1200 400L1600 900z' fill='%235d7f5a'/%3E%3Ccircle cx='1300' cy='180' r='90' fill='%23d98f2b'/%3E%3C/svg%3E";
const TALL: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='600' height='900' viewBox='0 0 600 900'%3E%3Crect width='600' height='900' fill='%23b7c7e0'/%3E%3Crect x='200' y='200' width='200' height='700' fill='%235a6f99'/%3E%3Ccircle cx='300' cy='200' r='100' fill='%23e0a878'/%3E%3C/svg%3E";

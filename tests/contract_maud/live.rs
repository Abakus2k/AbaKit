//! The maud twins of the live displays of 0.10.0 against the fixtures in tests/contract/live/,
//! which aba-ui's own test (crates/aba-ui/tests/contract_live.rs) compares its widgets with too.
//! `check` and `EN` come from the parent file.

use super::*;

use aba_kit::ui::{
    Annunciator, Direction, EventTimeline, Gauge, GaugeShape, GaugeZone, LampState, LiveState,
    Picture, PictureStrip, Readout, ReadoutSize, StatusLight, StatusStrip, TimelineStep, readouts,
};

/// Every fixture this file compares, as `<folder>/<name>`.
pub(super) const TESTED: &[&str] = &[
    "live/gauge",
    "live/gauge-arc",
    "live/gauge-no-data",
    "live/lamps",
    "maud/picture-strip",
    "live/timeline",
    "live/readout",
    "live/readout-fill",
    "live/readout-full",
    "live/readout-stale",
    "live/readouts",
    "live/strip",
];

#[test]
fn every_live_fixture_is_compared() {
    assert_every_fixture_tested("live", TESTED);
}

#[test]
fn a_readout_is_a_named_group_with_a_number_and_its_unit() {
    check(
        "live/readout",
        Readout::new(EN, "Altitude", Some(123.45))
            .unit("m")
            .widest(-1000.0)
            .render(),
    );
}

#[test]
fn a_big_readout_with_everything() {
    check(
        "live/readout-full",
        Readout::new(EN, "Altitude", Some(1234.4))
            .unit("m")
            .digits(0)
            .state(LiveState::Caution)
            .trend(Direction::Up)
            .lowest(-5.0)
            .highest(1300.0)
            .size(ReadoutSize::Big)
            .render(),
    );
}

#[test]
fn a_stale_readout_says_the_pages_word() {
    check(
        "live/readout-stale",
        Readout::new(EN, "Speed", Some(12.0))
            .unit("m/s")
            .state(LiveState::Stale)
            .state_text("Stale, 12 s")
            .render(),
    );
}

#[test]
fn a_grid_of_readouts_with_a_warning_no_value_and_a_text() {
    check(
        "live/readouts",
        readouts([
            Readout::new(EN, "Battery", Some(3.1))
                .unit("V")
                .state(LiveState::Warning),
            Readout::new(EN, "Pressure", None),
            Readout::new(EN, "Mode", None).text("Standby"),
        ]),
    );
}

#[test]
fn a_readout_that_fills_its_box_with_a_note_beside_its_label() {
    check(
        "live/readout-fill",
        Readout::new(EN, "Speed", Some(42.0))
            .note("derived")
            .unit("km/h")
            .digits(0)
            .widest(123.0)
            .trend(Direction::Up)
            .size(ReadoutSize::Fill)
            .render(),
    );
}

#[test]
fn a_strip_of_compact_readouts_with_a_control() {
    let compact =
        |label: &str, value| Readout::new(EN, label, Some(value)).size(ReadoutSize::Compact);
    let strip = StatusStrip::new(
        "Plant status",
        [
            compact("Level", 4.2).unit("m"),
            compact("Flow", 12.5).unit("l/s").state(LiveState::Caution),
        ],
    )
    .end(maud::html! { a href="/stop" { "Stop" } });
    check("live/strip", strip.clone().render());
    assert!(
        strip
            .sticky()
            .render()
            .into_string()
            .contains("strip sticky")
    );
}

// ---- gauge ------------------------------------------------------------------------------------

#[test]
fn a_gauge_is_a_meter_with_zones_and_a_marker() {
    check(
        "live/gauge",
        Gauge::new(EN, "Tank pressure", Some(58.0), 0.0, 80.0)
            .unit("bar")
            .zones([
                GaugeZone::warning(65.0, 90.0),
                GaugeZone::normal(20.0, 55.0),
                GaugeZone::caution(55.0, 65.0),
            ])
            .render(),
    );
}

#[test]
fn an_arc_takes_the_pages_state_over_the_zones() {
    check(
        "live/gauge-arc",
        Gauge::new(EN, "Signal", Some(-75.0), -120.0, -30.0)
            .unit("dBm")
            .digits(0)
            .zones([GaugeZone::warning(-120.0, -90.0)])
            .shape(GaugeShape::Arc)
            .state(LiveState::Stale)
            .render(),
    );
}

#[test]
fn a_gauge_without_a_value_is_no_meter() {
    check(
        "live/gauge-no-data",
        Gauge::new(EN, "Level", None, 0.0, 1.5)
            .state(LiveState::Warning)
            .render(),
    );
}

// ---- lamps ------------------------------------------------------------------------------------

#[test]
fn a_panel_of_lamps_in_every_state() {
    check(
        "live/lamps",
        Annunciator::new(
            "Systems",
            [
                StatusLight::new(EN, "Heater", LampState::Off),
                StatusLight::new(EN, "Radio link", LampState::Ok)
                    .state_text("Connected")
                    .age(12),
                StatusLight::new(EN, "Battery", LampState::Caution).age(72),
                StatusLight::new(EN, "Pump", LampState::Warning).age(-5),
                StatusLight::new(EN, "Camera", LampState::Unknown),
            ],
        )
        .render(),
    );
}

// ---- timeline ---------------------------------------------------------------------------------

#[test]
fn a_timeline_with_a_step_in_every_state() {
    let steps = [
        TimelineStep::new("Valves open").at(-10.0).done(-10.0),
        TimelineStep::new("Preheat").at(-5.0),
        TimelineStep::new("Start").at(0.0).done(2.2),
        TimelineStep::new("Full power").at(12.0),
        TimelineStep::new("Cut-off").at(65.0),
    ];
    check(
        "live/timeline",
        EventTimeline::new(EN, "Test run", steps).now(20.0).render(),
    );
}

// ---- pictures ---------------------------------------------------------------------------------

#[test]
fn a_strip_of_pictures() {
    let pictures = [
        Picture::new("/img/a.jpg", "The dam from the south").caption("Before the rain"),
        Picture::new("/img/b.jpg", "The spillway").full("/img/b-large.jpg"),
    ];
    check(
        "maud/picture-strip",
        PictureStrip::new(EN, "Pictures of the dam", pictures).render(),
    );
}

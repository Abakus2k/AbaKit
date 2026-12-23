//! The maud twins of the live displays of 0.10.0 against the fixtures in tests/contract/live/,
//! which aba-ui's own test (crates/aba-ui/tests/contract_live.rs) compares its widgets with too.
//! `check` and `EN` come from the parent file.

use super::*;

use aba_kit::ui::chart_spec::{Dash, LiveLimit, LiveLine, LiveMark, LiveSpec, Slot};
use aba_kit::ui::{
    Annunciator, AnswerLight, AreaShape, AreaStroke, BearingPointer, Direction, Doubt,
    EventTimeline, Gauge, GaugeShape, GaugeZone, GroundTrack, LampState, LiveChart, LiveState,
    MarkerKind, Picture, PictureStrip, Readout, ReadoutSize, StatusLight, StatusStrip,
    TimelineStep, TrackArea, TrackMarker, readouts,
};

/// Every fixture this file compares, as `<folder>/<name>`.
pub(super) const TESTED: &[&str] = &[
    "live/gauge",
    "live/gauge-arc",
    "live/gauge-no-data",
    "live/lamps",
    "live/lamp-answer",
    "live/lamp-big",
    "live/lamp-link",
    "live/lamp-bare",
    "maud/picture-strip",
    "live/timeline",
    "live/timeline-problem",
    "live/readout",
    "live/readout-fill",
    "live/readout-full",
    "live/readout-stale",
    "live/readouts",
    "live/strip",
    "live/chart",
    "live/chart-empty",
    "live/chart-no-head",
    "live/track",
    "live/track-origin",
    "live/track-none",
    "live/track-areas",
    "live/track-moving",
    "live/pointer",
    "live/pointer-big",
    "live/pointer-fill",
    "live/pointer-arrived",
    "live/pointer-no-target",
    "live/pointer-no-position",
    // 0.12.0: a readout that is pressed, and room for words and units.
    "live/readout-link",
    "live/readout-link-state",
    "live/readout-words",
    "live/readout-unit-room",
];

/// The fixtures only aba-ui has: a button needs a script (a server's page links), and a chart that
/// fills its box needs a measure.
const LEPTOS_ONLY: [&str; 3] = [
    "live/readout-press",
    "live/readout-press-compact",
    "live/chart-fill",
];

#[test]
fn every_live_fixture_is_compared() {
    let every: Vec<&str> = TESTED.iter().chain(&LEPTOS_ONLY).copied().collect();
    assert_every_fixture_tested("live", &every);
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

#[test]
fn a_panel_of_answer_lights() {
    let none: [StatusLight; 0] = [];
    let door = |label: &str, answer| AnswerLight::new(EN, label, answer);
    let own = |label: &str, answer| door(label, answer).words("shut", "open", "no signal");
    let fault = |label: &str, answer| {
        door(label, answer)
            .yes(LampState::Warning)
            .no(LampState::Off)
    };
    check(
        "live/lamp-answer",
        Annunciator::new("Doors", none)
            .lamp(door("Front door", Some(true)))
            .lamp(own("Back door", Some(false)).age(12))
            .lamp(own("Cellar door", None))
            .lamp(fault("Fault", Some(true)))
            .lamp(fault("Alarm", Some(false)))
            .render(),
    );
}

#[test]
fn both_lights_in_the_big_size() {
    check(
        "live/lamp-big",
        Annunciator::new(
            "Pumps",
            [StatusLight::new(EN, "Main pump", LampState::Ok)
                .state_text("Running")
                .age(72)
                .big()],
        )
        .lamp(
            AnswerLight::new(EN, "Spare pump", Some(false))
                .words("ready", "BLOCKED", "not known")
                .age(-5)
                .big(),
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

#[test]
fn a_timeline_with_a_problem_step() {
    let steps = [
        TimelineStep::new("Start").at(0.0).done(0.0),
        TimelineStep::new("Pump jammed").done(4.0).problem(),
        TimelineStep::new("Full power").at(12.0),
    ];
    check(
        "live/timeline-problem",
        EventTimeline::new(EN, "Test run", steps).now(10.0).render(),
    );
}

// ---- pictures ---------------------------------------------------------------------------------

#[test]
fn a_strip_without_pictures_says_so() {
    let html = PictureStrip::new(EN, "Pictures of the dam", [])
        .render()
        .into_string();
    assert!(
        html.contains(r#"<p class="photos-none">No pictures</p>"#),
        "{html}"
    );
}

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

// ---- live chart -------------------------------------------------------------------------------

/// The spec of the chart fixture.
fn chart_spec() -> LiveSpec {
    LiveSpec {
        unit: "m".into(),
        window: Some(60.0),
        marks: vec![
            LiveMark::new(10.0, "Start"),
            LiveMark::new(12.0, "Valve open"),
            LiveMark::new(58.0, "Cut-off"),
        ],
        limits: vec![LiveLimit::new(110.0, "Limit")],
        ..LiveSpec::new(EN)
    }
}

const MEASURED: &[(f64, f64)] = &[
    (0.0, 0.0),
    (1.0, 12.0),
    (2.0, 31.5),
    (8.0, 80.0),
    (9.0, 95.25),
    (10.0, 90.0),
];
const ESTIMATE: &[(f64, f64)] = &[(0.0, 2.0), (1.0, 10.0), (2.0, 30.0)];

#[test]
fn a_live_chart_with_a_hole_marks_and_a_limit() {
    let lines = [
        LiveLine {
            label: "Measured",
            slot: Slot(1),
            dash: Dash::Solid,
            points: MEASURED,
        },
        LiveLine {
            label: "Estimate",
            slot: Slot(2),
            dash: Dash::Dashed,
            points: ESTIMATE,
        },
    ];
    let spec = chart_spec();
    check(
        "live/chart",
        LiveChart::new("Altitude", &spec, &lines).id("c1").render(),
    );
}

#[test]
fn a_live_chart_without_a_value() {
    let spec = LiveSpec::new(EN);
    let line = LiveLine {
        label: "Measured",
        slot: Slot(1),
        dash: Dash::Solid,
        points: &[],
    };
    check(
        "live/chart-empty",
        LiveChart::new("Altitude", &spec, &[line]).id("c1").render(),
    );
}

// ---- ground track -----------------------------------------------------------------------------

#[test]
fn a_ground_track_with_everything() {
    check(
        "live/track",
        GroundTrack::new(
            EN,
            "Ground track",
            &[(0.0, 0.0), (30.0, 80.0), (120.0, 90.0)],
        )
        .marker(TrackMarker::new(
            MarkerKind::Target,
            160.0,
            60.0,
            "Landing point",
        ))
        .marker(TrackMarker::new(MarkerKind::Place, -60.0, 20.0, "Tower"))
        .doubt(Doubt {
            east: 150.0,
            north: 60.0,
            radius: 30.0,
        })
        .rings([50.0, 100.0])
        .origin("Base")
        .render(),
    );
}

#[test]
fn a_ground_track_with_the_origin_alone() {
    check(
        "live/track-origin",
        GroundTrack::new(EN, "Ground track", &[]).render(),
    );
}

#[test]
fn a_ground_track_without_an_origin() {
    check(
        "live/track-none",
        GroundTrack::new(EN, "Ground track", &[(1.0, 1.0)])
            .known(false)
            .render(),
    );
}

fn ellipse(east: f64, north: f64, half_a: f64, half_b: f64, direction: f64) -> AreaShape {
    AreaShape::Ellipse {
        east,
        north,
        half_a,
        half_b,
        direction,
    }
}

#[test]
fn a_ground_track_with_areas_and_a_cloud_of_dots() {
    let polygon = AreaShape::Polygon(vec![(-80.0, 0.0), (-40.0, 10.0), (-50.0, 60.0)]);
    check(
        "live/track-areas",
        GroundTrack::new(EN, "Ground track", &[])
            .area(TrackArea::new(
                ellipse(100.0, 50.0, 40.0, 20.0, 90.0),
                "Likely",
            ))
            .area(
                TrackArea::new(polygon, "Possible")
                    .stroke(AreaStroke::Dashed)
                    .old(true),
            )
            .area(
                TrackArea::new(ellipse(0.0, -60.0, 30.0, 30.0, 0.0), "Third")
                    .stroke(AreaStroke::Thin),
            )
            .dots([(90.0, 50.0), (110.0, 55.0), (100.0, 40.0)])
            .origin("Base")
            .render(),
    );
}

#[test]
fn a_ground_track_with_moving_marks() {
    let marker = TrackMarker::new;
    let moving = MarkerKind::Moving;
    check(
        "live/track-moving",
        GroundTrack::new(EN, "Ground track", &[])
            .marker(marker(moving, 60.0, 40.0, "N1").course(135.0))
            .marker(marker(moving, -40.0, 20.0, "N2"))
            .marker(marker(moving, -20.0, -50.0, "N3").course(300.0).old(true))
            .marker(
                marker(moving, 0.0, 5000.0, "Far")
                    .course(180.0)
                    .outside_fit(),
            )
            .marker(marker(MarkerKind::Target, 80.0, -30.0, "Goal"))
            .origin("Base")
            .render(),
    );
}

// ---- bearing pointer --------------------------------------------------------------------------

#[test]
fn a_pointer_with_a_heading() {
    check(
        "live/pointer",
        BearingPointer::new(EN, "Landing point", Some(42.0))
            .from("from this phone")
            .heading(100.0)
            .distance(380.0)
            .render(),
    );
}

#[test]
fn a_big_pointer_and_one_that_fills_its_box() {
    check(
        "live/pointer-big",
        BearingPointer::new(EN, "Landing point", Some(42.0))
            .distance(380.0)
            .size(ReadoutSize::Big)
            .render(),
    );
    check(
        "live/pointer-fill",
        BearingPointer::new(EN, "Landing point", None)
            .size(ReadoutSize::Fill)
            .render(),
    );
    let compact = BearingPointer::new(EN, "Landing point", Some(42.0))
        .size(ReadoutSize::Compact)
        .render()
        .into_string();
    assert!(
        compact.contains(r#"class="pointer""#) && compact.contains(r#"class="pointer-main""#),
        "{compact}"
    );
}

#[test]
fn a_pointer_that_arrived() {
    check(
        "live/pointer-arrived",
        BearingPointer::new(EN, "Landing point", Some(42.0))
            .distance(3.0)
            .unit("yd", 1)
            .arrive_within(5.0)
            .render(),
    );
}

#[test]
fn a_pointer_without_a_target_and_without_a_position() {
    check(
        "live/pointer-no-target",
        BearingPointer::new(EN, "Landing point", None)
            .distance(3.0)
            .render(),
    );
    check(
        "live/pointer-no-position",
        BearingPointer::new(EN, "Landing point", Some(42.0))
            .position_known(false)
            .render(),
    );
}

// ---- 0.12.0: a readout that is a link, and room for words and units ------------------------------

#[test]
fn a_link_readout_has_its_note_trend_and_state_word_in_its_name() {
    check(
        "live/readout-link-state",
        Readout::new(EN, "Altitude", Some(120.0))
            .note("est.")
            .unit("m")
            .widest(-1000.0)
            .trend(Direction::Up)
            .state(LiveState::Caution)
            .state_text("Check it")
            .href("/altitude")
            .render(),
    );
}

#[test]
fn a_readout_with_an_address_is_one_link() {
    check(
        "live/readout-link",
        Readout::new(EN, "Altitude", Some(120.0))
            .unit("m")
            .lowest(-5.0)
            .highest(130.0)
            .href("/altitude")
            .render(),
    );
}

#[test]
fn a_readout_of_words_keeps_the_room_of_every_word() {
    check(
        "live/readout-words",
        Readout::new(EN, "Igniter", None)
            .text("OPEN")
            .widest_of(["connected", "OPEN", " ", "not known"])
            .render(),
    );
}

#[test]
fn a_readout_without_a_value_keeps_the_room_of_number_words_and_unit() {
    check(
        "live/readout-unit-room",
        Readout::new(EN, "Height", None)
            .widest(-1000.0)
            .widest_of(["connected"])
            .widest_unit("km/h")
            .size(ReadoutSize::Fill)
            .render(),
    );
}

#[test]
fn blank_words_and_a_blank_unit_are_as_if_nothing_was_given() {
    check(
        "live/readout",
        Readout::new(EN, "Altitude", Some(123.45))
            .unit("m")
            .widest(-1000.0)
            .widest_of(["", "  "])
            .widest_unit(" ")
            .render(),
    );
}

/// The twin of `LiveChart head=false` (0.12.0).
#[test]
fn a_live_chart_without_its_head() {
    let measured = [(0.0, 0.0), (1.0, 12.0), (2.0, 31.5)];
    let estimate = [(0.0, 2.0), (1.0, 10.0), (2.0, 30.0)];
    let lines = [
        LiveLine {
            label: "Measured",
            slot: Slot(1),
            dash: Dash::Solid,
            points: &measured,
        },
        LiveLine {
            label: "Estimate",
            slot: Slot(2),
            dash: Dash::Dashed,
            points: &estimate,
        },
    ];
    let spec = LiveSpec {
        unit: "m".into(),
        ..LiveSpec::new(EN)
    };
    check(
        "live/chart-no-head",
        LiveChart::new("Height", &spec, &lines)
            .head(false)
            .id("c1")
            .render(),
    );
}

// ---- lamps as a link and without a box (0.13.0) ----------------------------------------------

#[test]
fn a_linked_lamp_is_one_named_link() {
    let none: [StatusLight; 0] = [];
    check(
        "live/lamp-link",
        Annunciator::new("Areas", none)
            .lamp(
                StatusLight::new(EN, "Backup", LampState::Caution)
                    .age(72)
                    .href("/areas/backup"),
            )
            .lamp(
                AnswerLight::new(EN, "Door", Some(true))
                    .words("shut", "open", "no signal")
                    .href("/areas/door"),
            )
            .render(),
    );
}

#[test]
fn a_bare_lamp_is_phrasing_content_and_a_link_wins_over_it() {
    check(
        "live/lamp-bare",
        html! {
            (StatusLight::new(EN, "Radio link", LampState::Ok).state_text("Connected").age(12).bare())
            (AnswerLight::new(EN, "Back door", Some(false)).words("shut", "open", "no signal").bare())
        },
    );
    let both = StatusLight::new(EN, "Backup", LampState::Ok)
        .bare()
        .big()
        .href("/x")
        .render()
        .into_string();
    assert!(
        both.starts_with(r#"<a class="lamp ok big" href="/x""#),
        "{both}"
    );
    let german = StatusLight::new(Lang::German, "Pumpe", LampState::Warning)
        .href("/p")
        .render()
        .into_string();
    assert!(
        german.contains(r#"aria-label="Pumpe, Warnung""#),
        "{german}"
    );
    // A name and an address of the page's own are escaped.
    let odd = StatusLight::new(EN, r#"A "quoted" <b>"#, LampState::Ok)
        .href(r#"/a?x="1"&y=2"#)
        .render()
        .into_string();
    assert!(
        !odd.contains("<b>") && odd.contains("&quot;quoted&quot;"),
        "{odd}"
    );
}

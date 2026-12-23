//! The markup contract of the live displays of 0.10.0 (docs/markup-contract.md, section 5h):
//! each state is rendered on the host (Leptos' `ssr`) and compared with its fixture in
//! tests/contract/live/, which the maud twin matches too (tests/contract_maud/live.rs of aba-kit).
//! What moves (ten values a second, the announcements) is tested in the browser
//! (crates/aba-browser-tests/tests/v0100_live.rs).

use aba_ui::*;
use leptos::prelude::*;

fn render<V: IntoView + 'static>(lang: Lang, build: impl FnOnce() -> V) -> String {
    let html = in_lang(lang, || build().to_html());
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[]);
    html
}

fn check<V: IntoView + 'static>(name: &str, build: impl FnOnce() -> V) {
    aba_contract::assert_fixture(name, &render(Lang::English, build));
}

/// Every fixture of tests/contract/live/ this file compares.
const TESTED: &[&str] = &[
    "live/gauge",
    "live/gauge-arc",
    "live/gauge-no-data",
    "live/lamps",
    "live/lamp-answer",
    "live/lamp-big",
    "live/lamp-link",
    "live/lamp-bare",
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
    "live/chart-fill",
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
    "live/readout-press",
    "live/readout-press-compact",
];

#[test]
fn every_live_fixture_is_compared() {
    aba_contract::assert_every_fixture_tested("live", TESTED);
}

#[test]
fn a_readout_is_a_named_group_with_a_number_and_its_unit() {
    check("live/readout", || {
        view! { <Readout label="Altitude" value=123.45 unit="m" widest=-1000.0 /> }
    });
}

#[test]
fn a_big_readout_with_everything() {
    check("live/readout-full", || {
        view! {
            <Readout
                label="Altitude"
                value=1234.4
                unit="m"
                digits=0
                state=LiveState::Caution
                trend=Direction::Up
                lowest=-5.0
                highest=1300.0
                size=ReadoutSize::Big
            />
        }
    });
}

#[test]
fn a_stale_readout_says_the_apps_word() {
    check("live/readout-stale", || {
        view! {
            <Readout
                label="Speed"
                value=12.0
                unit="m/s"
                state=LiveState::Stale
                state_text="Stale, 12 s"
            />
        }
    });
}

#[test]
fn a_grid_of_readouts_with_a_warning_no_value_and_a_text() {
    check("live/readouts", || {
        view! {
            <Readouts>
                <Readout label="Battery" value=3.1 unit="V" state=LiveState::Warning />
                <Readout label="Pressure" />
                <Readout label="Mode" text="Standby" />
            </Readouts>
        }
    });
}

#[test]
fn a_number_that_is_not_finite_is_no_data_and_german_is_german() {
    let html = render(Lang::German, || {
        view! { <Readout label="Druck" value=f64::NAN state=LiveState::Warning trend=Direction::Flat /> }
    });
    assert!(html.contains("readout no-data") && html.contains("Keine Daten"));
    assert!(html.contains("gleichbleibend"), "{html}");
    let number = render(Lang::German, || {
        view! { <Readout label="Druck" value=1234.5 highest=2000.0 /> }
    });
    assert!(number.contains("1.234,5") && number.contains("Max. 2.000,0"));
}

#[test]
fn only_an_announcing_readout_has_a_live_region_and_it_starts_empty() {
    let quiet = render(Lang::English, || view! { <Readout label="A" value=1.0 /> });
    assert!(!quiet.contains(r#"role="status""#) && !quiet.contains("aria-live"));
    let told = render(Lang::English, || {
        view! { <Readout label="A" value=1.0 state=LiveState::Warning announce=true /> }
    });
    let region = told.split(r#"role="status""#).nth(1).expect("a region");
    let text = region.split("</span>").next().unwrap_or_default();
    assert!(!text.contains("Warning"), "{told}");
}

#[test]
fn a_readout_that_fills_its_box_with_a_note_beside_its_label() {
    check("live/readout-fill", || {
        view! {
            <Readout
                label="Speed"
                note="derived"
                value=42.0
                unit="km/h"
                digits=0
                widest=123.0
                trend=Direction::Up
                size=ReadoutSize::Fill
            />
        }
    });
}

#[test]
fn a_strip_of_compact_readouts_with_a_control() {
    check("live/strip", || {
        view! {
            <StatusStrip label="Plant status" end=|| view! { <a href="/stop">"Stop"</a> }>
                <Readout label="Level" value=4.2 unit="m" size=ReadoutSize::Compact />
                <Readout
                    label="Flow"
                    value=12.5
                    unit="l/s"
                    state=LiveState::Caution
                    size=ReadoutSize::Compact
                />
            </StatusStrip>
        }
    });
}

#[test]
fn the_app_frame_holds_a_strip_over_main_and_is_unchanged_without_one() {
    let nav = || vec![NavLink::new("/", "Home")];
    let with = render(Lang::English, move || {
        view! {
            <AppFrame app="Plant" nav=nav() path="/" strip=|| view! { <StatusStrip label="Status">"x"</StatusStrip> }>
                <h1>"Home"</h1>
            </AppFrame>
        }
    });
    let body = with.find("shell-body").expect("the wrapper");
    let strip = with.find("shell-strip").expect("the strip");
    let main = with.find("<main").expect("main");
    assert!(body < strip && strip < main, "{with}");
    let without = render(Lang::English, move || {
        view! { <AppFrame app="Plant" nav=nav() path="/"><h1>"Home"</h1></AppFrame> }
    });
    assert!(!without.contains("shell-body") && !without.contains("shell-strip"));
}

// ---- gauge ------------------------------------------------------------------------------------

#[test]
fn a_gauge_is_a_meter_with_zones_and_a_marker() {
    check("live/gauge", || {
        view! {
            <Gauge
                label="Tank pressure"
                value=58.0
                unit="bar"
                min=0.0
                max=80.0
                zones=vec![
                    GaugeZone::warning(65.0, 90.0),
                    GaugeZone::normal(20.0, 55.0),
                    GaugeZone::caution(55.0, 65.0),
                ]
            />
        }
    });
}

#[test]
fn an_arc_takes_the_apps_state_over_the_zones() {
    check("live/gauge-arc", || {
        view! {
            <Gauge
                label="Signal"
                value=-75.0
                unit="dBm"
                min=-120.0
                max=-30.0
                digits=0
                zones=vec![GaugeZone::warning(-120.0, -90.0)]
                shape=GaugeShape::Arc
                state=LiveState::Stale
            />
        }
    });
}

#[test]
fn a_gauge_without_a_value_is_no_meter() {
    check("live/gauge-no-data", || {
        view! { <Gauge label="Level" min=0.0 max=1.5 state=LiveState::Warning /> }
    });
}

#[test]
fn a_value_beyond_the_range_stays_at_the_end_and_the_number_says_it() {
    let html = render(Lang::German, || {
        view! {
            <Gauge label="Druck" value=1234.5 min=0.0 max=80.0 zones=vec![GaugeZone::warning(65.0, 80.0)] />
        }
    });
    assert!(html.contains(r#"aria-valuenow="80""#), "{html}");
    assert!(html.contains("1.234,5, Warnung"), "{html}");
    assert!(html.contains(r#"x="100%""#), "{html}");
}

// ---- lamps ------------------------------------------------------------------------------------

#[test]
fn a_panel_of_lamps_in_every_state() {
    // The host's clock stands at 0, so a change 12 s before it is 12 s old.
    check("live/lamps", || {
        view! {
            <Annunciator label="Systems" announce=false>
                <StatusLight label="Heater" state=LampState::Off />
                <StatusLight
                    label="Radio link"
                    state=LampState::Ok
                    state_text="Connected"
                    changed_at=-12_000.0
                />
                <StatusLight label="Battery" state=LampState::Caution changed_at=-72_900.0 />
                <StatusLight label="Pump" state=LampState::Warning changed_at=5_000.0 />
                <StatusLight label="Camera" state=LampState::Unknown />
            </Annunciator>
        }
    });
}

#[test]
fn a_panel_has_one_voice_and_a_lamp_alone_none() {
    let panel = render(Lang::German, || {
        view! {
            <Annunciator label="Systeme">
                <StatusLight label="Pumpe" state=LampState::Warning changed_at=-4_000_000.0 />
                <StatusLight label="Kamera" state=LampState::Unknown />
            </Annunciator>
        }
    });
    assert_eq!(panel.matches(r#"role="status""#).count(), 1, "{panel}");
    assert!(panel.contains("seit 1 h 06 min") && panel.contains("Unbekannt"));
    let alone = render(
        Lang::German,
        || view! { <StatusLight label="Pumpe" state=LampState::Ok /> },
    );
    assert!(!alone.contains("status"), "{alone}");
}

#[test]
fn a_panel_of_answer_lights() {
    check("live/lamp-answer", || {
        view! {
            <Annunciator label="Doors" announce=false>
                <AnswerLight label="Front door" answer=Some(true) />
                <AnswerLight
                    label="Back door"
                    answer=Some(false)
                    yes_word="shut"
                    no_word="open"
                    unknown_word="no signal"
                    changed_at=-12_000.0
                />
                <AnswerLight
                    label="Cellar door"
                    answer=None
                    yes_word="shut"
                    no_word="open"
                    unknown_word="no signal"
                />
                // A yes can be the bad one, and a no can mean nothing.
                <AnswerLight label="Fault" answer=Some(true) yes=LampState::Warning no=LampState::Off />
                <AnswerLight label="Alarm" answer=Some(false) yes=LampState::Warning no=LampState::Off />
            </Annunciator>
        }
    });
}

#[test]
fn both_lights_in_the_big_size() {
    check("live/lamp-big", || {
        view! {
            <Annunciator label="Pumps" announce=false>
                <StatusLight
                    label="Main pump"
                    state=LampState::Ok
                    state_text="Running"
                    changed_at=-72_000.0
                    size=LampSize::Big
                />
                <AnswerLight
                    label="Spare pump"
                    answer=Some(false)
                    yes_word="ready"
                    no_word="BLOCKED"
                    unknown_word="not known"
                    changed_at=5_000.0
                    size=LampSize::Big
                />
            </Annunciator>
        }
    });
}

#[test]
fn an_answer_light_has_its_words_in_the_apps_language_and_keeps_the_times_place() {
    let html = render(Lang::German, || {
        view! { <AnswerLight label="Tor" answer=None no_word="  " /> }
    });
    for word in ["Ja", "Nein", "Nicht bekannt"] {
        assert!(html.contains(&format!(">{word}</span>")), "{word}: {html}");
    }
    assert!(html.contains("lamp-age"), "{html}");
    assert!(
        !html.contains("status"),
        "a lamp alone has no voice: {html}"
    );
}

// ---- timeline ---------------------------------------------------------------------------------

fn run() -> Vec<TimelineStep> {
    vec![
        TimelineStep::new("Valves open").at(-10.0).done(-10.0),
        TimelineStep::new("Preheat").at(-5.0),
        TimelineStep::new("Start").at(0.0).done(2.2),
        TimelineStep::new("Full power").at(12.0),
        TimelineStep::new("Cut-off").at(65.0),
    ]
}

#[test]
fn a_timeline_with_a_step_in_every_state() {
    check("live/timeline", || {
        view! { <EventTimeline label="Test run" steps=run() now=20.0 /> }
    });
}

#[test]
fn a_timeline_in_german_with_its_own_zero_time_and_one_voice() {
    let html = render(Lang::German, || {
        view! {
            <EventTimeline label="Lauf" steps=run() now=12.5 grace=1.0 digits=1 zero="H" announce=true />
        }
    });
    assert!(
        html.contains("H+0:02,2") && html.contains("geplant H+0:00,0"),
        "{html}"
    );
    assert!(
        html.contains("Aktuell") && !html.contains("Überfällig"),
        "{html}"
    );
    // Two regions, both empty when the page opens: the step under way, and the problems.
    assert_eq!(html.matches(r#"role="status""#).count(), 2);
    assert_eq!(html.matches("aria-current").count(), 1);
}

fn lost() -> Vec<TimelineStep> {
    vec![
        TimelineStep::new("Start").at(0.0).done(0.0),
        TimelineStep::new("Pump jammed").done(4.0).problem(),
        TimelineStep::new("Full power").at(12.0),
    ]
}

#[test]
fn a_timeline_with_a_problem_step() {
    check("live/timeline-problem", || {
        view! { <EventTimeline label="Test run" steps=lost() now=10.0 /> }
    });
    let german = render(
        Lang::German,
        || view! { <EventTimeline label="Lauf" steps=lost() now=10.0 /> },
    );
    assert!(german.contains("Störung"), "{german}");
}

// ---- live chart -------------------------------------------------------------------------------

#[test]
fn a_live_chart_with_a_hole_marks_and_a_limit() {
    let measured = vec![
        (0.0, 0.0),
        (1.0, 12.0),
        (2.0, 31.5),
        (8.0, 80.0),
        (9.0, 95.25),
        (10.0, 90.0),
    ];
    let estimate = vec![(0.0, 2.0), (1.0, 10.0), (2.0, 30.0)];
    check("live/chart", || {
        view! {
            <LiveChart
                id="c1"
                title="Altitude"
                unit="m"
                window=60.0
                pause_button=false
                series=vec![
                    LiveSeries::new("Measured", measured),
                    LiveSeries::new("Estimate", estimate).dash(geometry::Dash::Dashed),
                ]
                marks=vec![
                    LiveMark::new(10.0, "Start"),
                    LiveMark::new(12.0, "Valve open"),
                    LiveMark::new(58.0, "Cut-off"),
                ]
                limits=vec![LiveLimit::new(110.0, "Limit")]
            />
        }
    });
}

#[test]
fn a_live_chart_without_a_value() {
    let none: Vec<(f64, f64)> = Vec::new();
    check("live/chart-empty", || {
        view! {
            <LiveChart
                id="c1"
                title="Altitude"
                pause_button=false
                series=vec![LiveSeries::new("Measured", none)]
            />
        }
    });
}

#[test]
fn a_live_chart_has_a_button_that_stops_it_unless_told_not_to() {
    let one = |paused: bool, lang: Lang| {
        render(lang, move || {
            view! {
                <LiveChart
                    title="Altitude"
                    paused=RwSignal::new(paused)
                    series=vec![LiveSeries::new("Measured", vec![(0.0, 1.0)])]
                />
            }
        })
    };
    let running = one(false, Lang::English);
    assert!(running.contains("aria-label=\"Pause\"") && !running.contains("chart-paused"));
    let stopped = one(true, Lang::German);
    assert!(stopped.contains("aria-label=\"Weiter\"") && stopped.contains("Angehalten"));
}

// ---- ground track -----------------------------------------------------------------------------

/// The markup of a ground track without its zoom buttons, which the maud twin does not have.
fn without_zoom(html: &str) -> String {
    let (before, rest) = html
        .split_once("<div class=\"track-zoom\">")
        .expect("the zoom buttons");
    let (buttons, after) = rest.split_once("</div>").expect("their end");
    assert!(
        buttons.contains("aria-label=\"Zoom in\"") && buttons.contains("aria-label=\"Zoom out\"")
    );
    format!("{before}{after}")
}

#[test]
fn a_ground_track_with_everything() {
    let html = render(Lang::English, || {
        view! {
            <GroundTrack
                label="Ground track"
                track=vec![(0.0, 0.0), (30.0, 80.0), (120.0, 90.0)]
                markers=vec![
                    TrackMarker::new(MarkerKind::Target, 160.0, 60.0, "Landing point"),
                    TrackMarker::new(MarkerKind::Place, -60.0, 20.0, "Tower"),
                ]
                doubt=Doubt { east: 150.0, north: 60.0, radius: 30.0 }
                rings=vec![50.0, 100.0]
                origin="Base"
            />
        }
    });
    aba_contract::assert_fixture("live/track", &without_zoom(&html));
}

#[test]
fn a_ground_track_with_the_origin_alone() {
    let html = render(Lang::English, || {
        view! { <GroundTrack label="Ground track" /> }
    });
    aba_contract::assert_fixture("live/track-origin", &without_zoom(&html));
}

#[test]
fn a_ground_track_without_an_origin() {
    check("live/track-none", || {
        view! { <GroundTrack label="Ground track" track=vec![(1.0, 1.0)] known=false /> }
    });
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
    let html = render(Lang::English, || {
        let polygon = AreaShape::Polygon(vec![(-80.0, 0.0), (-40.0, 10.0), (-50.0, 60.0)]);
        view! {
            <GroundTrack
                label="Ground track"
                areas=vec![
                    TrackArea::new(ellipse(100.0, 50.0, 40.0, 20.0, 90.0), "Likely"),
                    TrackArea::new(polygon, "Possible").stroke(AreaStroke::Dashed).old(true),
                    TrackArea::new(ellipse(0.0, -60.0, 30.0, 30.0, 0.0), "Third")
                        .stroke(AreaStroke::Thin),
                ]
                dots=vec![(90.0, 50.0), (110.0, 55.0), (100.0, 40.0)]
                origin="Base"
            />
        }
    });
    aba_contract::assert_fixture("live/track-areas", &without_zoom(&html));
}

#[test]
fn a_ground_track_with_moving_marks() {
    let html = render(Lang::English, || {
        let marker = TrackMarker::new;
        let moving = MarkerKind::Moving;
        view! {
            <GroundTrack
                label="Ground track"
                markers=vec![
                    marker(moving, 60.0, 40.0, "N1").course(135.0),
                    marker(moving, -40.0, 20.0, "N2"),
                    marker(moving, -20.0, -50.0, "N3").course(300.0).old(true),
                    marker(moving, 0.0, 5000.0, "Far").course(180.0).outside_fit(),
                    marker(MarkerKind::Target, 80.0, -30.0, "Goal"),
                ]
                origin="Base"
            />
        }
    });
    aba_contract::assert_fixture("live/track-moving", &without_zoom(&html));
}

// ---- bearing pointer --------------------------------------------------------------------------

#[test]
fn a_pointer_with_a_heading() {
    check("live/pointer", || {
        view! {
            <BearingPointer
                label="Landing point"
                from="from this phone"
                bearing=42.0
                heading=100.0
                distance=380.0
            />
        }
    });
}

#[test]
fn a_big_pointer_and_one_that_fills_its_box() {
    check("live/pointer-big", || {
        view! {
            <BearingPointer label="Landing point" bearing=42.0 distance=380.0 size=ReadoutSize::Big />
        }
    });
    check("live/pointer-fill", || {
        view! { <BearingPointer label="Landing point" size=ReadoutSize::Fill /> }
    });
    // Compact has no pointer of its own: it is the size as before, without a room class.
    let compact = render(Lang::English, || {
        view! {
            <BearingPointer label="Landing point" bearing=42.0 size=ReadoutSize::Compact />
        }
    });
    assert!(
        compact.contains(r#"class="pointer""#) && compact.contains(r#"class="pointer-main""#),
        "{compact}"
    );
}

#[test]
fn a_pointer_that_arrived() {
    check("live/pointer-arrived", || {
        view! {
            <BearingPointer
                label="Landing point"
                bearing=42.0
                distance=3.0
                unit="yd"
                digits=1
                arrive_within=5.0
            />
        }
    });
}

#[test]
fn a_pointer_without_a_target_and_without_a_position() {
    check("live/pointer-no-target", || {
        view! { <BearingPointer label="Landing point" distance=3.0 /> }
    });
    check("live/pointer-no-position", || {
        view! { <BearingPointer label="Landing point" bearing=42.0 position_known=false /> }
    });
}

// ---- 0.12.0: a readout that is pressed, and room for words and units ----------------------------

#[test]
fn a_pressable_readout_is_one_button_with_one_name() {
    check("live/readout-press", || {
        view! {
            <Readout
                label="Altitude"
                note="est."
                value=120.0
                unit="m"
                widest=-1000.0
                trend=Direction::Up
                state=LiveState::Caution
                on_click=Callback::new(|()| ())
            />
        }
    });
}

#[test]
fn a_link_readout_has_its_note_trend_and_state_word_in_its_name() {
    check("live/readout-link-state", || {
        view! {
            <Readout
                label="Altitude"
                note="est."
                value=120.0
                unit="m"
                widest=-1000.0
                trend=Direction::Up
                state=LiveState::Caution
                state_text="Check it"
                href="/altitude"
            />
        }
    });
}

#[test]
fn a_compact_pressable_readout_has_its_live_region_beside_the_button() {
    check("live/readout-press-compact", || {
        view! {
            <Readout
                label="Altitude"
                value=120.0
                unit="m"
                size=ReadoutSize::Compact
                on_click=Callback::new(|()| ())
                haspopup=Haspopup::Dialog
                announce=true
            />
        }
    });
}

#[test]
fn a_readout_with_an_address_is_one_link() {
    // What it opens is the button's to say; a link goes somewhere.
    check("live/readout-link", || {
        view! {
            <Readout
                label="Altitude"
                value=120.0
                unit="m"
                lowest=-5.0
                highest=130.0
                href="/altitude"
                haspopup=Haspopup::Dialog
            />
        }
    });
}

fn listed(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

#[test]
fn a_readout_of_words_keeps_the_room_of_every_word() {
    check("live/readout-words", || {
        let words = listed(&["connected", "OPEN", " ", "not known"]);
        view! { <Readout label="Igniter" text="OPEN" widest_of=words /> }
    });
}

#[test]
fn a_readout_without_a_value_keeps_the_room_of_number_words_and_unit() {
    check("live/readout-unit-room", || {
        view! {
            <Readout
                label="Height"
                widest=-1000.0
                widest_of=listed(&["connected"])
                widest_unit="km/h"
                size=ReadoutSize::Fill
            />
        }
    });
}

#[test]
fn blank_words_and_a_blank_unit_are_as_if_nothing_was_given() {
    check("live/readout", || {
        view! {
            <Readout
                label="Altitude"
                value=123.45
                unit="m"
                widest=-1000.0
                widest_of=listed(&["", "  "])
                widest_unit=" "
            />
        }
    });
    // NaN is an app's "none", and a number longer than all of it counts.
    let html = render(Lang::English, || {
        view! { <Readout label="A" value=1234567.0 widest=f64::NAN widest_of=listed(&["on"]) /> }
    });
    assert!(
        html.contains("1,234,567.0") && html.contains("n-11"),
        "{html}"
    );
    assert!(!html.contains("words"), "a number is never cut: {html}");
}

#[test]
fn the_name_of_a_pressable_readout_is_german_and_says_the_apps_word() {
    let html = render(Lang::German, || {
        view! {
            <Readout
                label="Druck"
                value=1234.5
                unit="hPa"
                state=LiveState::Stale
                state_text="Veraltet, 12 s"
                on_click=Callback::new(|()| ())
            />
        }
    });
    assert!(
        html.contains(r#"aria-label="Druck, 1.234,5 hPa, Veraltet, 12 s""#),
        "{html}"
    );
}

// ---- LiveChart in a box (0.12.0) --------------------------------------------------------------

/// A chart of two series without its head (title and legend for screen readers only, and no
/// pause button, though `pause_button` is left on).
#[test]
fn a_live_chart_without_its_head() {
    let measured = vec![(0.0, 0.0), (1.0, 12.0), (2.0, 31.5)];
    let estimate = vec![(0.0, 2.0), (1.0, 10.0), (2.0, 30.0)];
    check("live/chart-no-head", || {
        view! {
            <LiveChart
                id="c1"
                title="Height"
                unit="m"
                head=false
                series=vec![
                    LiveSeries::new("Measured", measured),
                    LiveSeries::new("Estimate", estimate).dash(geometry::Dash::Dashed),
                ]
            />
        }
    });
}

#[test]
fn a_live_chart_without_its_head_says_that_it_stands_still_in_its_plot() {
    let html = render(Lang::English, || {
        view! {
            <LiveChart
                title="Height"
                head=false
                paused=RwSignal::new(true)
                series=vec![LiveSeries::new("Measured", vec![(0.0, 1.0)])]
            />
        }
    });
    let (head, plot) = html.split_once("chart-plot").expect("the plot");
    assert!(!head.contains("chart-paused") && !html.contains("aria-label=\"Resume"));
    assert!(
        plot.contains("<span class=\"chart-paused\">Paused</span>"),
        "{html}"
    );
    assert!(!html.contains("icon-btn"), "no button that nobody sees");
}

/// A chart that takes the height of its container: one element more, which gives the row its
/// natural height where the container has none.
#[test]
fn a_live_chart_that_fills_its_box() {
    check("live/chart-fill", || {
        view! {
            <LiveChart
                id="c1"
                title="Height"
                fill=true
                height=60.0
                pause_button=false
                series=vec![LiveSeries::new("Measured", vec![(0.0, 0.0), (1.0, 12.0)])]
            />
        }
    });
}

// ---- lamps as a link and without a box (0.13.0) ----------------------------------------------

#[test]
fn a_linked_lamp_is_one_named_link() {
    check("live/lamp-link", || {
        view! {
            <Annunciator label="Areas" announce=false>
                <StatusLight
                    label="Backup"
                    state=LampState::Caution
                    changed_at=-72_900.0
                    href="/areas/backup"
                />
                <AnswerLight
                    label="Door"
                    answer=Some(true)
                    yes_word="shut"
                    no_word="open"
                    unknown_word="no signal"
                    href="/areas/door"
                />
            </Annunciator>
        }
    });
}

#[test]
fn a_bare_lamp_is_phrasing_content() {
    check("live/lamp-bare", || {
        view! {
            <StatusLight
                label="Radio link"
                state=LampState::Ok
                state_text="Connected"
                changed_at=-12_000.0
                bare=true
            />
            <AnswerLight
                label="Back door"
                answer=Some(false)
                yes_word="shut"
                no_word="open"
                unknown_word="no signal"
                bare=true
            />
        }
    });
}

#[test]
fn a_link_wins_over_bare_and_an_announcing_lamp_has_its_region_beside_the_link() {
    let region = r#"role="status""#;
    let link = render(Lang::English, || {
        view! { <StatusLight label="Backup" state=LampState::Ok href="/x" bare=true announce=true /> }
    });
    assert!(link.starts_with(r#"<div class="lamp-row"><a "#), "{link}");
    assert!(!link.contains("bare"), "{link}");
    let (before, after) = link.split_once("</a>").expect("a link");
    assert!(!before.contains(region) && after.contains(region), "{link}");
    assert_eq!(link.matches(region).count(), 1, "{link}");

    // Without a link the region stands in the block; a bare lamp never has one.
    let block = render(Lang::English, || {
        view! { <AnswerLight label="Door" answer=None announce=true /> }
    });
    assert!(
        block.starts_with("<div") && block.contains(region),
        "{block}"
    );
    let bare = render(Lang::English, || {
        view! { <StatusLight label="Backup" state=LampState::Ok bare=true announce=true /> }
    });
    assert!(
        bare.starts_with("<span") && !bare.contains(region),
        "{bare}"
    );

    // In a panel the panel says it: one region, and no box of its own around the link.
    let panel = render(Lang::English, || {
        view! {
            <Annunciator label="Areas">
                <StatusLight label="Backup" state=LampState::Ok href="/x" announce=true />
            </Annunciator>
        }
    });
    assert_eq!(panel.matches(region).count(), 1, "{panel}");
    assert!(!panel.contains("lamp-row"), "{panel}");
}

#[test]
fn the_apps_class_is_on_the_root_also_around_a_link_and_its_region() {
    let pair = render(Lang::English, || {
        view! { <StatusLight label="Backup" state=LampState::Ok href="/x" announce=true class="wide" /> }
    });
    assert!(
        pair.starts_with(r#"<div class="lamp-row wide"><a "#),
        "{pair}"
    );
    assert_eq!(pair.matches("wide").count(), 1, "{pair}");
    // Without the region the link is the root and holds it.
    let link = render(Lang::English, || {
        view! { <AnswerLight label="Door" answer=None href="/x" class="wide" /> }
    });
    assert!(link.starts_with("<a "), "{link}");
    assert!(
        link.contains(r#"class="lamp answer unknown wide""#),
        "{link}"
    );
}

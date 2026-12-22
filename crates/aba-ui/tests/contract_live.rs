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
    assert_eq!(html.matches(r#"role="status""#).count(), 1);
    assert_eq!(html.matches("aria-current").count(), 1);
}

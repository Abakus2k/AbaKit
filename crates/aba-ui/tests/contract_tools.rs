//! The markup contract of the tools around live values of 0.10.0 (docs/markup-contract.md, section
//! 5i): each is rendered on the host (Leptos' `ssr`) as it is before a person touches it, and
//! compared with its fixture in tests/contract/tools/. What a press, a finger or the device does is
//! tested in the browser (crates/aba-browser-tests/tests/v0100_tools.rs and v0100_map.rs).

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

/// Every fixture of tests/contract/tools/ this file compares.
const TESTED: &[&str] = &[
    "tools/access",
    "tools/chart-cursor",
    "tools/check-list",
    "tools/full-screen",
    "tools/keep-awake",
    "tools/legibility-switch",
    "tools/log",
    "tools/log-empty",
    "tools/qr-code",
    "tools/qr-code-copy",
    "tools/qr-code-size",
    "tools/qr-code-size-empty",
    "tools/qr-code-too-long",
    "tools/scrubber",
    "tools/scrubber-plain",
    "tools/sound",
    "tools/track-map",
];

#[test]
fn every_tools_fixture_is_compared() {
    aba_contract::assert_every_fixture_tested("tools", TESTED);
}

// ---- the map under a ground track -------------------------------------------------------------

fn tiles(url: &str) -> TileLayer {
    TileLayer::new(url, GeoPoint::new(48.0, 11.0), "Map: the survey office")
}

#[test]
fn a_ground_track_on_a_map_has_tiles_a_credit_and_keys() {
    check("tools/track-map", || {
        view! {
            <GroundTrack
                label="Ground track"
                track=vec![(0.0, 0.0), (120.0, 90.0)]
                map=tiles("/tiles/{z}/{x}/{y}.png").credit_href("/about/map")
            />
        }
    });
}

#[test]
fn a_map_from_another_server_is_not_asked_for() {
    let html = render(Lang::English, || {
        view! {
            <GroundTrack
                label="Ground track"
                track=vec![(0.0, 0.0), (120.0, 90.0)]
                map=tiles("https://tiles.example.org/{z}/{x}/{y}.png")
            />
        }
    });
    assert!(!html.contains("example.org"), "{html}");
}

// ---- charts with one cursor -------------------------------------------------------------------

#[test]
fn a_chart_with_a_cursor_shows_the_newest_values_until_somebody_points() {
    check("tools/chart-cursor", || {
        let cursor = ChartCursor::new();
        view! {
            <ChartZoomBar cursor />
            <LiveChart
                id="c1"
                title="Altitude"
                unit="m"
                cursor
                pause_button=false
                series=vec![
                    LiveSeries::new("Measured", vec![(0.0, 0.0), (1.0, 12.0), (2.0, 31.5)]),
                    LiveSeries::new("Estimate", vec![(0.0, 2.0), (1.0, 10.0)])
                        .dash(geometry::Dash::Dashed),
                ]
            />
        }
    });
}

// ---- scrubber ---------------------------------------------------------------------------------

#[test]
fn a_scrubber_with_events_and_a_selected_part() {
    check("tools/scrubber", || {
        view! {
            <Scrubber
                label="Position"
                bind=RwSignal::new(45.0)
                to=300.0
                marks=vec![LiveMark::new(12.0, "Start"), LiveMark::new(220.0, "Valve open")]
                range=RwSignal::new(Some((30.0, 200.0)))
            />
        }
    });
}

#[test]
fn a_scrubber_alone() {
    check("tools/scrubber-plain", || {
        view! { <Scrubber label="Position" bind=RwSignal::new(20.0) to=60.0 /> }
    });
}

// ---- what a browser may refuse ----------------------------------------------------------------

#[test]
fn a_sensor_asks_nothing_by_itself_and_says_so() {
    check("tools/access", || {
        let place = use_device_position();
        view! { <AccessButton label="Use my position" access=place.access /> }
    });
    in_lang(Lang::English, || {
        let compass = use_device_heading();
        assert_eq!(compass.access.state.get_untracked(), AccessState::NotAsked);
        assert_eq!(compass.heading.get_untracked(), None);
    });
}

#[test]
fn every_state_of_a_sensor_has_its_own_word_and_class() {
    let states = [
        AccessState::NotAsked,
        AccessState::Asking,
        AccessState::Granted,
        AccessState::Refused,
        AccessState::Unavailable,
        AccessState::NotSecure,
    ];
    for lang in [Lang::English, Lang::German] {
        let mut seen = std::collections::BTreeSet::new();
        for state in states {
            // A device that has lost its position still listens for it.
            let on = !matches!(
                state,
                AccessState::NotAsked | AccessState::Refused | AccessState::NotSecure
            );
            let html = render(lang, move || {
                let access = DeviceAccess {
                    state: Signal::stored(state),
                    on: Signal::stored(on),
                    ask: Callback::new(|()| {}),
                    stop: Callback::new(|()| {}),
                };
                view! { <AccessButton label="Compass" access=access detail="To 5 m." /> }
            });
            assert!(html.contains(&format!("access {}", state.class())));
            assert_eq!(html.contains("To 5 m."), state == AccessState::Granted);
            assert!(html.contains(&format!("aria-pressed=\"{on}\"")), "{html}");
            assert!(seen.insert(state.sentence(aba_core::texts::texts(lang))));
        }
    }
}

#[test]
fn a_screen_that_stays_on_as_a_switch() {
    check("tools/keep-awake", || {
        view! { <KeepAwake bind=RwSignal::new(false) /> }
    });
}

#[test]
fn a_full_screen_button() {
    check("tools/full-screen", || view! { <FullScreenButton /> });
}

#[test]
fn the_controls_of_the_sounds() {
    check("tools/sound", || {
        let cues = SoundCues::new();
        view! { <SoundControls cues /> }
    });
}

#[test]
fn the_switch_of_the_high_legibility_mode() {
    check("tools/legibility-switch", || {
        view! { <LegibilitySwitch bind=RwSignal::new(false) /> }
    });
}

// ---- log tail ---------------------------------------------------------------------------------

#[test]
fn a_log_tail_shows_the_last_lines() {
    check("tools/log", || {
        let log = LogBuffer::new(2);
        log.extend(["12:00:00 gone", "12:00:01 pump on", "12:00:02 <valve> off"]);
        view! { <LogTail label="Station" log /> }
    });
}

#[test]
fn a_log_tail_without_a_line() {
    check("tools/log-empty", || {
        view! { <LogTail label="Station" log=LogBuffer::new(9) filter=false /> }
    });
}

// ---- check list -------------------------------------------------------------------------------

fn items() -> Vec<String> {
    ["Valve closed", "Area clear", "Countdown"]
        .map(String::from)
        .to_vec()
}

#[test]
fn a_check_list_in_its_order() {
    check("tools/check-list", || {
        view! {
            <CheckList
                label="Before the start"
                items=items()
                bind=RwSignal::new(vec![Some(50_712_000.0)])
            />
        }
    });
}

#[test]
fn a_check_list_that_is_done_in_german_with_the_apps_own_time() {
    let html = render(Lang::German, || {
        view! {
            <CheckList
                label="Vor dem Start"
                items=items()
                bind=RwSignal::new(vec![Some(1.0), Some(2.0), Some(3.0)])
                time=Callback::new(|at: f64| format!("T-{at}"))
                reset=false
            />
        }
    });
    assert!(html.contains("T-3") && html.contains("Alle 3"), "{html}");
    assert!(!html.contains("aria-disabled=\"true\"><span") || html.contains("aria-checked"));
    assert!(!html.contains("class=\"btn"), "{html}");
}

// ---- QR code ----------------------------------------------------------------------------------

#[test]
fn a_qr_code_without_its_text() {
    check("tools/qr-code", || {
        view! {
            <QrCode
                label="This page"
                text="https://example.org/a"
                caption="Open it on another phone"
                show_text=false
            />
        }
    });
}

#[test]
fn a_qr_code_with_its_text_to_copy() {
    check("tools/qr-code-copy", || {
        view! { <QrCode label="This page" text="A" /> }
    });
}

#[test]
fn a_text_that_is_too_long_says_so() {
    check("tools/qr-code-too-long", || {
        view! { <QrCode label="This page" text="x".repeat(4000) show_text=false /> }
    });
}

#[test]
fn a_qr_code_at_a_fixed_size_is_that_square() {
    check("tools/qr-code-size", || {
        view! {
            <QrCode label="This page" text="https://example.org/a" size=224.0 show_text=false />
        }
    });
}

#[test]
fn without_a_code_a_sized_qr_code_keeps_its_square() {
    check("tools/qr-code-size-empty", || {
        view! { <QrCode label="This page" text="" size=224.0 show_text=false /> }
    });
    let long = render(Lang::English, || {
        view! { <QrCode label="This page" text="x".repeat(4000) size=224.0 show_text=false /> }
    });
    assert!(long.contains("class=\"qr-blank\""), "{long}");
    assert!(
        long.contains("This text is too long for a QR code."),
        "{long}"
    );
}

#[test]
fn a_size_that_is_none_is_as_no_size() {
    let plain = render(Lang::English, || {
        view! { <QrCode label="This page" text="A" show_text=false /> }
    });
    for bad in [0.0, -5.0, f64::NAN, f64::INFINITY] {
        let sized = render(Lang::English, move || {
            view! { <QrCode label="This page" text="A" size=bad show_text=false /> }
        });
        assert_eq!(
            aba_contract::norm(&sized),
            aba_contract::norm(&plain),
            "{bad}"
        );
    }
}

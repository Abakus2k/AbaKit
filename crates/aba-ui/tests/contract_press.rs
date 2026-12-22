//! The buttons that are held (0.10.0) against the fixtures in tests/contract/press/: HoldButton,
//! and Button and IconButton with `on_long_press`. They need a script, so no maud twin has them.

use aba_ui::*;
use leptos::prelude::*;

/// Every fixture this file compares.
const TESTED: &[&str] = &[
    "press/button-long-press",
    "press/hold-button",
    "press/icon-button-long-press",
];

#[track_caller]
fn check<V: IntoView + 'static>(name: &str, build: impl FnOnce() -> V) -> String {
    let html = in_lang(Lang::English, || build().to_html());
    if !name.is_empty() {
        aba_contract::assert_fixture(name, &html);
    }
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[]);
    html
}

#[test]
fn every_press_fixture_is_tested() {
    aba_contract::assert_every_fixture_tested("press", TESTED);
}

#[test]
fn a_button_with_a_long_press() {
    check("press/button-long-press", || {
        view! {
            <Button label="Play" haspopup=Haspopup::Menu expanded=false on_long_press=|()| {} />
        }
    });
}

#[test]
fn an_icon_button_with_a_long_press() {
    check("press/icon-button-long-press", || {
        view! { <IconButton icon=Icon::Play label="Play" on_long_press=|()| {} /> }
    });
}

#[test]
fn a_hold_button_at_rest() {
    let html = check("press/hold-button", || {
        view! {
            <HoldButton
                label="Start the pump"
                kind=ButtonKind::Danger
                icon=Icon::Play
                hold_ms=1500
                on_hold=|()| {}
            />
        }
    });
    assert!(html.contains("<dialog"), "the second step is there: {html}");
}

#[test]
fn a_busy_hold_button_is_off() {
    let html = check("", || {
        view! { <HoldButton label="Start" busy=true on_hold=|()| {} /> }
    });
    assert!(html.contains("disabled") && html.contains(r#"aria-busy="true""#));
    assert!(html.contains("Hold for 1 s"), "{html}");
}

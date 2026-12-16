//! The maud twin of the buttons of 0.7.0 against the fixtures in tests/contract/buttons/, which
//! aba-ui's own test (crates/aba-ui/tests/contract_buttons.rs) compares its widgets with too:
//! `Button::label_markup` and `Button::pressed` are the twin of aba-ui's children and `pressed`,
//! `Button::autofocus` of its `autofocus`.

use aba_contract::{assert_csp_clean, assert_every_fixture_tested, assert_fixture, assert_styled};
use aba_kit::{
    theme::CSS,
    ui::{Button, Icon},
};
use maud::{Markup, Render, html};

#[track_caller]
fn check(name: &str, markup: Markup) {
    let html = markup.into_string();
    assert_fixture(name, &html);
    assert_csp_clean(&html);
    assert_styled(&html, CSS, &[]);
}

#[test]
fn a_button_with_a_markup_face_is_a_pressed_toggle_named_by_its_label() {
    check(
        "buttons/button-face",
        Button::new("Squat")
            .pressed(true)
            .label_markup(html! { img src="/squat.png" alt=""; })
            .render(),
    );
}

#[test]
fn a_face_takes_the_apps_own_name_and_markup() {
    check(
        "buttons/button-face-named",
        Button::new("Yes")
            .aria_label("Yes, move it")
            .label_markup(html! { strong { "Yes" } " " small { "move it to tomorrow" } })
            .render(),
    );
}

#[test]
fn autofocus_is_the_attribute() {
    check(
        "buttons/button-autofocus",
        Button::new("No").autofocus().render(),
    );
}

#[test]
fn an_icon_and_a_face_sit_side_by_side() {
    let html = Button::new("Pose")
        .icon(Icon::Check)
        .label_markup(html! { "x" })
        .render()
        .into_string();
    assert!(
        html.contains("<svg") && html.contains("<span>x</span>"),
        "{html}"
    );
    assert_csp_clean(&html);
}

#[test]
fn every_button_fixture_is_compared() {
    assert_every_fixture_tested(
        "buttons",
        &[
            "buttons/button-autofocus",
            "buttons/button-face",
            "buttons/button-face-named",
        ],
    );
}

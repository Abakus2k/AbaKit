//! The maud twin of the buttons of 0.7.0 against the fixtures in tests/contract/buttons/, which
//! aba-ui's own test (crates/aba-ui/tests/contract_buttons.rs) compares its widgets with too:
//! `Button::label_markup` and `Button::pressed` are the twin of aba-ui's children and `pressed`,
//! `Button::autofocus` of its `autofocus`.

use aba_contract::{assert_csp_clean, assert_every_fixture_tested, assert_fixture, assert_styled};
use aba_kit::{
    theme::CSS,
    ui::{Button, CameraSide, FilePicker, Haspopup, Icon, IconButton, IconLinkButton},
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
fn a_button_that_opens_a_popup_says_what_and_whether_it_is_open() {
    check(
        "buttons/button-expanded",
        Button::new("Add")
            .haspopup(Haspopup::Dialog)
            .expanded(false)
            .render(),
    );
    check(
        "buttons/button-expanded-open",
        Button::new("Options")
            .haspopup(Haspopup::Menu)
            .expanded(true)
            .render(),
    );
    check(
        "buttons/button-disclosure",
        Button::new("Filters").expanded(true).render(),
    );
}

#[test]
fn an_icon_button_that_opens_a_menu_keeps_its_name_and_tooltip() {
    check(
        "buttons/icon-button-menu",
        IconButton::new(Icon::DotsVertical, "More actions")
            .haspopup(Haspopup::Menu)
            .expanded(false)
            .render(),
    );
}

#[test]
fn neither_attribute_is_written_when_the_app_sets_none_and_a_link_opens_nothing() {
    let button = Button::new("Save").render().into_string();
    let icon = IconButton::new(Icon::Edit, "Edit").render().into_string();
    for html in [&button, &icon] {
        assert!(
            !html.contains("aria-expanded") && !html.contains("aria-haspopup"),
            "{html}"
        );
    }
    let link = Button::new("Open")
        .href("/x")
        .haspopup(Haspopup::Menu)
        .expanded(true)
        .render()
        .into_string();
    assert!(
        !link.contains("aria-expanded") && !link.contains("aria-haspopup"),
        "{link}"
    );
}

#[test]
fn an_icon_link_is_a_link_with_a_name_and_the_same_tooltip() {
    check(
        "buttons/icon-link-button",
        IconLinkButton::new(Icon::Back, "All recipes", "/recipes").render(),
    );
    let html = IconLinkButton::new(Icon::Back, "Back", "/x")
        .class("muted")
        .render()
        .into_string();
    assert!(html.contains(r#"class="icon-btn muted""#), "{html}");
}

#[test]
fn a_file_picker_is_a_label_button_around_a_hidden_input() {
    check(
        "buttons/file-picker",
        FilePicker::new("Choose a file").render(),
    );
    check(
        "buttons/file-picker-camera",
        FilePicker::new("Take a photo")
            .icon(Icon::Camera)
            .accept("image/*")
            .capture(CameraSide::Environment)
            .multiple()
            .render(),
    );
    check(
        "buttons/file-picker-busy",
        FilePicker::new("Choose an audio file")
            .accept("audio/*")
            .kind(aba_kit::ui::ButtonKind::Primary)
            .disabled()
            .render(),
    );
    // In a form the file travels under the field's name.
    let named = FilePicker::new("Choose")
        .name("clip")
        .render()
        .into_string();
    assert!(named.contains(r#"name="clip""#), "{named}");
}

#[test]
fn every_button_fixture_is_compared() {
    assert_every_fixture_tested(
        "buttons",
        &[
            "buttons/action-menu-closed",
            "buttons/action-menu-open",
            "buttons/button-autofocus",
            "buttons/button-disclosure",
            "buttons/button-expanded",
            "buttons/button-expanded-open",
            "buttons/button-face",
            "buttons/button-face-named",
            "buttons/button-practice",
            "buttons/file-picker",
            "buttons/file-picker-busy",
            "buttons/file-picker-camera",
            "buttons/icon-button-menu",
            "buttons/icon-link-button",
        ],
    );
}

#[test]
fn a_rehearsal_in_the_largest_size() {
    check(
        "buttons/button-practice",
        Button::new("Practice").practice().huge().render(),
    );
}

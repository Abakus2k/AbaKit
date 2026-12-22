//! The maud twin of the buttons of 0.7.0 against the fixtures in tests/contract/widgets/, which
//! aba-ui's own test (crates/aba-ui/tests/contract_widgets/buttons.rs) compares its widgets with too:
//! `Button::label_markup` and `Button::pressed` are the twin of aba-ui's children and `pressed`,
//! `Button::autofocus` of its `autofocus`.

use super::*;

use aba_kit::ui::{ActionMenu, CameraSide, FilePicker, Haspopup, IconLinkButton, MenuItem};

/// Every fixture this file compares; `contract_maud.rs` joins it with the others.
pub(super) const TESTED: &[&str] = &[
    "widgets/button-autofocus",
    "widgets/button-disclosure",
    "widgets/button-expanded",
    "widgets/button-expanded-open",
    "widgets/button-face",
    "widgets/button-face-named",
    "widgets/button-practice",
    "widgets/file-picker",
    "widgets/file-picker-busy",
    "widgets/file-picker-camera",
    "widgets/icon-button-menu",
    "widgets/icon-link-button",
    "widgets/button-link-off",
    "widgets/icon-button-badge",
    "widgets/icon-button-badge-many",
    "widgets/icon-button-pressed",
    "widgets/link-button-face",
    "widgets/menu-maud-choices",
];

#[test]
fn a_button_with_a_markup_face_is_a_pressed_toggle_named_by_its_label() {
    check(
        "widgets/button-face",
        Button::new("Squat")
            .pressed(true)
            .label_markup(html! { img src="/squat.png" alt=""; })
            .render(),
    );
}

#[test]
fn a_face_takes_the_apps_own_name_and_markup() {
    check(
        "widgets/button-face-named",
        Button::new("Yes")
            .aria_label("Yes, move it")
            .label_markup(html! { strong { "Yes" } " " small { "move it to tomorrow" } })
            .render(),
    );
}

#[test]
fn autofocus_is_the_attribute() {
    check(
        "widgets/button-autofocus",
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
        "widgets/button-expanded",
        Button::new("Add")
            .haspopup(Haspopup::Dialog)
            .expanded(false)
            .render(),
    );
    check(
        "widgets/button-expanded-open",
        Button::new("Options")
            .haspopup(Haspopup::Menu)
            .expanded(true)
            .render(),
    );
    check(
        "widgets/button-disclosure",
        Button::new("Filters").expanded(true).render(),
    );
}

#[test]
fn an_icon_button_that_opens_a_menu_keeps_its_name_and_tooltip() {
    check(
        "widgets/icon-button-menu",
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
        "widgets/icon-link-button",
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
        "widgets/file-picker",
        FilePicker::new("Choose a file").render(),
    );
    check(
        "widgets/file-picker-camera",
        FilePicker::new("Take a photo")
            .icon(Icon::Camera)
            .accept("image/*")
            .capture(CameraSide::Environment)
            .multiple()
            .render(),
    );
    check(
        "widgets/file-picker-busy",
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
fn a_rehearsal_in_the_largest_size() {
    check(
        "widgets/button-practice",
        Button::new("Practice").practice().huge().render(),
    );
}

#[test]
fn a_link_button_takes_a_face_with_markup() {
    check(
        "widgets/link-button-face",
        Button::new("Centre of mass l SP")
            .primary()
            .big()
            .href("/calc/3")
            .label_markup(html! { "Centre of mass l" sub { "SP" } })
            .render(),
    );
}

#[test]
fn an_icon_button_carries_a_count_and_says_it() {
    check(
        "widgets/icon-button-badge",
        IconButton::new(Icon::Image, "Make a picture")
            .badge(Lang::English, 3)
            .render(),
    );
    check(
        "widgets/icon-button-badge-many",
        IconButton::new(Icon::Image, "Make a picture")
            .badge(Lang::English, 120)
            .badge_label("{n} pictures to come")
            .description("Hold for the settings.")
            .render(),
    );
    let german = IconButton::new(Icon::Image, "Bild machen")
        .badge(Lang::German, 2)
        .render()
        .into_string();
    assert!(
        german.contains(r#"aria-label="Bild machen, 2 wartend""#),
        "{german}"
    );
    let none = IconButton::new(Icon::Image, "Make a picture")
        .badge(Lang::English, 0)
        .render()
        .into_string();
    assert!(
        !none.contains("icon-badge") && none.contains(r#"aria-label="Make a picture""#),
        "{none}"
    );
}

#[test]
fn an_icon_button_is_a_toggle_and_takes_the_apps_class() {
    check(
        "widgets/icon-button-pressed",
        IconButton::new(Icon::Heart, "Favourite")
            .pressed(true)
            .render(),
    );
    let placed = IconButton::new(Icon::Edit, "Edit")
        .class("corner")
        .render()
        .into_string();
    assert!(placed.contains(r#"class="icon-btn corner""#), "{placed}");
}

#[test]
fn a_disabled_link_button_is_no_link() {
    check(
        "widgets/button-link-off",
        Button::new("Next")
            .primary()
            .href("/page/3")
            .aria_label("Next page")
            .title("No more pages")
            .disabled()
            .render(),
    );
    let off = Button::new("Next")
        .href("/page/3")
        .disabled()
        .render()
        .into_string();
    assert!(!off.contains("href"), "{off}");
}

#[test]
fn a_menu_marks_the_chosen_one_of_several() {
    check(
        "widgets/menu-maud-choices",
        ActionMenu::new(Lang::English)
            .item(MenuItem::link("By name", "/recipes?by=name").checked(true))
            .item(MenuItem::link("By date", "/recipes?by=date").checked(false))
            .render(),
    );
}

//! The maud twins of the badge and the button that keep the room of their widest word
//! (`widest_of`). `check` and `EN` come from the parent file.

use super::*;

use aba_kit::ui::{Badge, Button};

/// Every fixture this file compares, as `<folder>/<name>`.
pub(super) const TESTED: &[&str] = &["widgets/badge-widest", "widgets/button-widest"];

#[test]
fn a_badge_and_a_button_keep_the_room_of_their_widest_word() {
    check(
        "widgets/badge-widest",
        Badge::new("ok")
            .kind(BadgeKind::Ok)
            .widest_of(["ok", "caution", "warning"])
            .render(),
    );
    check(
        "widgets/button-widest",
        Button::new("Copy")
            .icon(Icon::Copy)
            .widest_of(["Copy", "Copied"])
            .render(),
    );
}

#[test]
fn blank_words_a_link_and_a_face_keep_no_room() {
    let plain = Button::new("Copy").render().into_string();
    let blank = Button::new("Copy")
        .widest_of(["", "  "])
        .render()
        .into_string();
    assert_eq!(blank, plain);
    let link = Button::new("Copy")
        .href("/x")
        .widest_of(["Copy", "Copied"])
        .render()
        .into_string();
    assert!(!link.contains("kept"), "{link}");
    let face = Button::new("Squat")
        .label_markup(html! { img src="/squat.png" alt=""; })
        .widest_of(["Squat", "Lunge"])
        .render()
        .into_string();
    assert!(!face.contains("kept"), "{face}");
    let badge = Badge::new("ok").widest_of([""]).render().into_string();
    assert_eq!(badge, Badge::new("ok").render().into_string());
}

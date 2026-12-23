//! The widgets of 0.10.0 that need a script, so no maud twin has them, against their fixtures:
//! the buttons that are held (tests/contract/press/: HoldButton, and Button and IconButton with
//! `on_long_press`) and the picture viewer (tests/contract/pictures/).

use aba_ui::*;
use leptos::prelude::*;

/// Every fixture this file compares.
const TESTED: &[&str] = &[
    "pictures/picture-strip",
    "pictures/picture-viewer",
    "pictures/picture-viewer-one",
    "press/button-long-press",
    "press/hold-button",
    "press/hold-button-busy",
    "press/hold-button-control",
    "press/hold-button-huge",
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
    aba_contract::assert_every_fixture_tested("pictures", TESTED);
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
fn a_busy_hold_button_is_off_and_can_keep_the_focus() {
    let html = check("press/hold-button-busy", || {
        view! { <HoldButton label="Start" busy=true on_hold=|()| {} /> }
    });
    assert!(!html.contains(" disabled"), "{html}");
}

fn dam() -> Vec<Picture> {
    vec![
        Picture::new("/img/a.jpg", "The dam from the south").caption("Before the rain"),
        Picture::new("/img/b.jpg", "The spillway").full("/img/b-large.jpg"),
    ]
}

#[test]
fn a_picture_viewer_at_its_first_picture() {
    check("pictures/picture-viewer", || {
        view! { <PictureViewer label="Pictures of the dam" pictures=dam() /> }
    });
}

#[test]
fn a_single_picture_has_no_arrows_and_none_says_so() {
    check("pictures/picture-viewer-one", || {
        let one = vec![Picture::new("/img/a.jpg", "The dam from the south")];
        view! { <PictureViewer label="The dam" pictures=one /> }
    });
    let none = check("", || {
        view! { <PictureViewer label="The dam" pictures=Vec::new() /> }
    });
    assert!(
        none.contains("No pictures") && !none.contains("<button"),
        "{none}"
    );
}

#[test]
fn a_strip_has_a_button_per_place_and_dots_or_a_counter() {
    check("pictures/picture-strip", || {
        let mut pictures = dam();
        pictures[0] = pictures[0].clone().size(1200, 800);
        view! { <PictureViewer label="Pictures of the dam" pictures=pictures strip=true /> }
    });
    let many = check("", || {
        let pictures: Vec<Picture> = (1..=6)
            .map(|i| Picture::new(format!("/img/{i}.jpg"), format!("Picture {i}")))
            .collect();
        view! { <PictureViewer label="Six" pictures=pictures strip=true /> }
    });
    assert!(
        many.contains("photos-tag") && many.contains("1 of 6") && !many.contains("photos-dot"),
        "{many}"
    );
    let one = check("", || {
        let pictures = vec![Picture::new("/img/a.jpg", "The dam")];
        view! { <PictureViewer label="One" pictures=pictures strip=true /> }
    });
    assert!(
        !one.contains("photos-dot") && !one.contains("photos-tag") && !one.contains("icon-btn"),
        "{one}"
    );
}

#[test]
fn the_full_screen_alone_is_an_empty_dialog_until_it_is_opened() {
    let html = check("", || {
        let open = RwSignal::new(false);
        view! { <FullScreenPictures open label="Pictures of the dam" pictures=dam() save=true /> }
    });
    assert_eq!(
        aba_contract::norm(&html),
        "<dialog aria-label=\"Pictures of the dam\" class=\"photos-full\"></dialog>"
    );
}

#[test]
fn an_index_past_the_end_shows_the_last_picture() {
    let html = check("", || {
        view! { <PictureViewer label="The dam" pictures=dam() index=RwSignal::new(9_usize) /> }
    });
    assert!(
        html.contains("2 of 2") && html.contains("/img/b.jpg"),
        "{html}"
    );
}

#[test]
fn a_large_hold_button_with_a_key_a_second_line_and_a_text_while_it_is_held() {
    check("press/hold-button-huge", || {
        view! {
            <HoldButton
                label="Open the gate"
                detail="Nothing happens"
                holding_label="Keep holding"
                kind=ButtonKind::Practice
                size=ButtonSize::Huge
                hold_ms=600
                hold_key="KeyE"
                on_hold=|()| {}
            />
        }
    });
}

#[test]
fn the_key_of_a_hold_button_has_the_name_the_app_gives_it() {
    let html = check("", || {
        view! { <HoldButton label="Zoom" hold_key="KeyY" hold_key_label="Z" on_hold=|()| {} /> }
    });
    assert!(html.contains(r#"aria-keyshortcuts="Z""#), "{html}");
    assert!(html.contains("with the key Z"), "{html}");
}

/// The hint keeps the room of its own words and of two lines; what the program says is told at once.
#[test]
fn a_hold_button_that_the_program_can_end_keeps_the_room_of_its_reason() {
    let html = check("press/hold-button-control", || {
        let control = HoldControl::new();
        view! { <HoldButton label="Open the gate" control on_hold=|()| {} /> }
    });
    assert!(html.contains(r#"class="hold-now">"#), "{html}");
}

/// The key that passes a sheet, and the letting go, change nothing at rest.
#[test]
fn what_a_hold_button_does_later_is_not_in_its_markup() {
    let plain = check("", || {
        view! { <HoldButton label="Open the gate" hold_key="KeyE" on_hold=|()| {} /> }
    });
    let over = check("", || {
        view! {
            <HoldButton
                label="Open the gate"
                hold_key="KeyE"
                hold_key_over_sheets=true
                on_hold=|()| {}
                on_let_go=|()| {}
            />
        }
    });
    let ids = |html: &str| {
        // The generated ids count on: `hold-hint-1`, `hold-hint-2`.
        let mut out = String::new();
        for c in aba_contract::norm(html).chars() {
            if !c.is_ascii_digit() {
                out.push(c);
            }
        }
        out
    };
    assert_eq!(ids(&plain), ids(&over));
    let escape = check("", || {
        view! { <HoldButton label="Lock the door" hold_key="Escape" on_hold=|()| {} /> }
    });
    assert!(
        !escape.contains("aria-keyshortcuts") && escape.contains("Hold for 1 s<"),
        "{escape}"
    );
}

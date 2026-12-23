//! The badge and the button that keep the room of their widest word (`widest_of`), and the hidden
//! words' rules: fixtures `widgets/badge-widest`, `button-widest`, `button-widest-busy`, which the
//! maud twin matches too (the busy one is Leptos only). What moves and what is heard is tested in the
//! browser (crates/aba-browser-tests/tests/v0120_words.rs).

use super::*;

/// Every fixture this file compares.
pub(super) const TESTED: &[&str] = &[
    "widgets/badge-widest",
    "widgets/button-widest",
    "widgets/button-widest-busy",
];

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| word.to_string()).collect()
}

#[test]
fn a_badge_keeps_the_room_of_its_widest_word() {
    check("widgets/badge-widest", || {
        view! {
            <Badge kind=BadgeKind::Ok widest_of=words(&["ok", "caution", "warning"])>"ok"</Badge>
        }
    });
}

#[test]
fn a_button_keeps_the_room_of_its_widest_label() {
    check("widgets/button-widest", || {
        view! { <Button label="Copy" icon=Icon::Copy widest_of=words(&["Copy", "Copied"]) /> }
    });
}

#[test]
fn a_busy_button_without_an_icon_spins_in_the_words_place() {
    check("widgets/button-widest-busy", || {
        view! { <Button label="Copy" busy=true widest_of=words(&["Copy", "Copied"]) /> }
    });
    // With an icon the spinner takes its place, before the words.
    let with_icon = render(Lang::English, || {
        view! { <Button label="Copy" icon=Icon::Copy busy=true widest_of=words(&["Copied"]) /> }
    });
    assert!(!with_icon.contains("kept-busy"), "{with_icon}");
    let spinner = with_icon.find("spinner").expect("a spinner");
    let kept = with_icon.find("class=\"kept\"").expect("the kept place");
    assert!(spinner < kept, "{with_icon}");
    assert!(!with_icon.contains("<svg"), "{with_icon}");
}

#[test]
fn blank_words_are_no_words_and_the_markup_is_as_without_them() {
    let plain = render(Lang::English, || view! { <Button label="Copy" /> });
    for list in [vec![], words(&["", "  "])] {
        let button = render(Lang::English, move || {
            view! { <Button label="Copy" widest_of=list /> }
        });
        assert_eq!(aba_contract::norm(&button), aba_contract::norm(&plain));
    }
    let plain = render(Lang::English, || view! { <Badge>"ok"</Badge> });
    let badge = render(Lang::English, || {
        view! { <Badge widest_of=words(&[" "])>"ok"</Badge> }
    });
    assert_eq!(aba_contract::norm(&badge), aba_contract::norm(&plain));
    // One word, blanks beside it: one hidden word.
    let one = render(Lang::English, || {
        view! { <Badge widest_of=words(&["", "off"])>"on"</Badge> }
    });
    assert_eq!(one.matches("kept-size").count(), 1, "{one}");
}

#[test]
fn a_button_with_a_face_keeps_no_room() {
    let face = render(Lang::English, || {
        view! {
            <Button label="Squat" widest_of=words(&["Squat", "Lunge"])>
                <img src="/squat.png" alt="" />
            </Button>
        }
    });
    assert!(!face.contains("kept"), "{face}");
}

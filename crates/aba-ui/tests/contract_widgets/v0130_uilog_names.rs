//! A named button for the usage log (`ui`): the fixture `widgets/button-ui-name`, which the maud twin
//! meets too. What a busy button tells is tested in `aba_ui` (uilog) and in the browser
//! (crates/aba-browser-tests/tests/v0130_uilog_names.rs).

use aba_kit::ui as maud_ui;
use maud::Render;

use super::*;

/// Every fixture this file compares.
pub(super) const TESTED: &[&str] = &["widgets/button-ui-name"];

#[test]
fn a_named_button_is_the_same_in_both_twins() {
    let name = ui_name!("save-week");
    check("widgets/button-ui-name", || {
        view! { <Button label="Save" kind=ButtonKind::Primary ui=name /> }
    });
    let twin = maud_ui::Button::new("Save").primary().ui(name).render();
    aba_contract::assert_fixture("widgets/button-ui-name", &twin.into_string());
}

#[test]
fn every_control_carries_the_name_and_none_without_it() {
    let name = ui_name!("save-week");
    let mark = "data-ui=\"save-week.c9f0\"";
    let named = render(Lang::English, || {
        view! {
            <IconButton icon=Icon::Edit label="Edit" ui=name />
            <LinkButton href="/x" label="Open" ui=name />
            <IconLinkButton href="/x" icon=Icon::Edit label="Edit" ui=name />
        }
    });
    assert_eq!(named.matches(mark).count(), 3, "{named}");
    let none = render(Lang::English, || {
        view! {
            <Button label="Save" />
            <IconButton icon=Icon::Edit label="Edit" />
            <LinkButton href="/x" label="Open" />
            <IconLinkButton href="/x" icon=Icon::Edit label="Edit" />
        }
    });
    assert!(!none.contains("data-ui"), "{none}");
}

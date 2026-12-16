//! The maud twins of the floating button and the dock of 0.7.0 against the fixtures in
//! tests/contract/dock/, which aba-ui's own test (crates/aba-ui/tests/contract_dock.rs) compares
//! its widgets with too. The dock's built-in name is tested in both languages.

use aba_contract::{assert_csp_clean, assert_every_fixture_tested, assert_fixture, assert_styled};
use aba_kit::{
    Lang,
    theme::CSS,
    ui::{Dock, DockSide, FloatingButton, Icon},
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
fn every_dock_fixture_is_compared() {
    assert_every_fixture_tested(
        "dock",
        &[
            "dock/dock",
            "dock/dock-start",
            "dock/fab",
            "dock/fab-extended",
            "dock/fab-link",
            "dock/fab-submit-disabled",
        ],
    );
}

#[test]
fn an_icon_only_button_is_named_by_its_label_and_its_tooltip() {
    check(
        "dock/fab",
        FloatingButton::new("New recipe", Icon::Plus).render(),
    );
}

#[test]
fn an_extended_button_is_named_by_its_text() {
    check(
        "dock/fab-extended",
        FloatingButton::new("New recipe", Icon::Plus)
            .extended()
            .render(),
    );
}

#[test]
fn a_button_with_an_address_is_a_link_in_the_start_corner() {
    check(
        "dock/fab-link",
        FloatingButton::new("New recipe", Icon::Plus)
            .href("/recipes/new")
            .side(DockSide::Start)
            .render(),
    );
}

#[test]
fn a_button_can_submit_its_form_and_be_disabled() {
    check(
        "dock/fab-submit-disabled",
        FloatingButton::new("Save", Icon::Check)
            .submit()
            .disabled()
            .render(),
    );
}

#[test]
fn a_dock_is_a_named_region_holding_the_apps_content() {
    check(
        "dock/dock",
        Dock::new(Lang::English, html! { p { "x = 3" } })
            .label("Given values")
            .render(),
    );
}

#[test]
fn a_dock_without_a_name_has_the_built_in_one_in_both_languages() {
    check(
        "dock/dock-start",
        Dock::new(Lang::English, html! { p { "x = 3" } })
            .start()
            .id("values")
            .render(),
    );
    let de = Dock::new(Lang::German, html! { p { "x = 3" } })
        .render()
        .into_string();
    assert!(de.contains(r#"aria-label="Angeheftetes Panel""#), "{de}");
    // A blank name is no name.
    let blank = Dock::new(Lang::English, html! {})
        .label("  ")
        .render()
        .into_string();
    assert!(blank.contains(r#"aria-label="Pinned panel""#), "{blank}");
}

#[test]
fn the_apps_class_is_added_after_the_widgets_own() {
    let html = html! {
        (FloatingButton::new("Add", Icon::Plus).class("wide"))
        (Dock::new(Lang::English, html! {}).class("wide"))
    }
    .into_string();
    assert_styled(&html, CSS, &["wide"]);
    assert!(html.contains(r#"class="fab wide""#), "{html}");
    assert!(html.contains(r#"class="dock wide""#), "{html}");
}

#[test]
fn a_disabled_link_leaves_the_tab_order_and_says_it_is_disabled() {
    let html = FloatingButton::new("New recipe", Icon::Plus)
        .href("/recipes/new")
        .disabled()
        .render()
        .into_string();
    assert!(html.contains(r#"aria-disabled="true""#), "{html}");
    assert!(html.contains(r#"tabindex="-1""#), "{html}");
    let live = FloatingButton::new("New recipe", Icon::Plus)
        .href("/recipes/new")
        .render()
        .into_string();
    assert!(
        !live.contains("tabindex") && !live.contains("aria-disabled"),
        "{live}"
    );
}

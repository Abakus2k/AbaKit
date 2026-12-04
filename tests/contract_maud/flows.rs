//! Owner: flows (the 0.5.0 wave; docs/conventions.md, section 13). The maud twins this worker
//! adds or extends in 0.5.0 (message pages, load view, offline note, settings sections and their maud twins, app frame, editor frame, image picker), each against its fixture under
//! tests/contract/ (the one its aba-ui twin matches; a maud-only one in tests/contract/maud/), the
//! CSP and the stylesheet, as the tests in `contract_maud.rs` do. Start with `use super::*;` to get
//! `check`, `EN`, `aba_kit::ui::*` names imported there and `maud::{Markup, Render, html}`.

use super::*;
use aba_kit::theme::Look;
use aba_kit::ui::{settings_section, theme_section};

/// The drawing of `which` (its first path), to tell an icon in a rendering.
fn drawn(which: Icon) -> String {
    format!("d=\"{}\"", which.paths()[0])
}

#[test]
fn a_message_page_with_a_second_way_out() {
    let twin = MessagePage::new(EN, MessageKind::NoAccess).secondary("/today", "Back to today");
    check("flows/message-secondary", twin.render());
}

#[test]
fn a_message_page_that_is_the_start_page_itself() {
    let twin = MessagePage::new(EN, MessageKind::NotFound)
        .icon(Icon::Info)
        .title("Personal data is off")
        .text("This server keeps no personal data.")
        .extra(html! { p class="hint" { "The app on the phone keeps every entry." } })
        .no_home();
    let html = twin.render().into_string();
    check("flows/message-no-home-extra", twin.render());
    assert!(html.contains(&drawn(Icon::Info)), "{html}");
    assert!(!html.contains(&drawn(Icon::Search)), "{html}");
    // Without the home link but with a second one, the row stays with that link alone.
    let html = MessagePage::new(EN, MessageKind::NotFound)
        .no_home()
        .secondary("/", "Overview")
        .render()
        .into_string();
    assert!(
        html.contains(
            r#"<div class="btn-row"><a class="btn" href="/"><span>Overview</span></a></div>"#
        ),
        "{html}"
    );
}

#[test]
fn a_settings_section_and_the_theme_section() {
    check(
        "flows/settings-section",
        settings_section("Sync", html! { p { "Every device keeps its own copy." } }),
    );
    let look = Look::new(Scheme::Dark, Palette::Ember);
    let twin = theme_section(EN, "/settings", look);
    check("flows/settings-theme", twin.clone());
    // The fixture leaves the picker open ({{*}}): it is exactly the picker's twin.
    let picker = theme_picker(EN, "/settings", Scheme::Dark, Palette::Ember).into_string();
    assert!(
        twin.into_string()
            .contains(&format!(">Theme</h2>{picker}</section>")),
        "the theme section holds the theme picker under its heading"
    );
    check(
        "maud/settings-theme-german",
        theme_section(
            Lang::German,
            "/einstellungen",
            Look::new(Scheme::System, Palette::Aba),
        ),
    );
}

/// Every fixture this file compares, as `<folder>/<name>`; `contract_maud.rs` joins it with the
/// others (the `maud/` folder must be covered completely).
pub(super) const TESTED: &[&str] = &[
    "flows/message-secondary",
    "flows/message-no-home-extra",
    "flows/settings-section",
    "flows/settings-theme",
    "maud/settings-theme-german",
];

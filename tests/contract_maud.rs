//! Every maud twin in `aba_kit::ui` against its fixture of the markup
//! contract (tests/contract/, docs/markup-contract.md), normalised by `aba_contract`, so the maud
//! side and the Leptos side cannot drift: aba-ui's own tests compare its widgets with the same
//! fixtures.
//!
//! Every rendering is also checked for what the production CSP refuses (`assert_csp_clean`) and
//! for a rule in the stylesheet for each class it uses (`assert_styled`).

use aba_contract::{
    assert_csp_clean, assert_every_fixture_tested, assert_fixture, assert_styled, fixture,
};
use aba_kit::{
    Lang,
    theme::CSS,
    ui::{
        BadgeKind, Button, ChoiceChip, EmptyState, ErrorBox, Field, Icon, IconButton, LinkChip,
        MessageKind, MessagePage, Meter, Notice, NoticeKind, Palette, ProgressBar, RadioGroup, Row,
        Scheme, Table, Tile, Toast, badge, button_form, card_head, check_chips, chips, disclosure,
        error_box, link_chips, radio_chips, rows, spinner, stars, theme_picker, theme_picker_with,
        tiles,
    },
};
use maud::{Markup, Render, html};

const EN: Lang = Lang::English;

/// One twin's output against its fixture, the CSP and the stylesheet.
#[track_caller]
fn check(name: &str, markup: Markup) {
    check_with(name, &[], markup);
}

/// [`check`] for markup that carries classes of an app's own (`app_classes`), which the theme has
/// no rule for.
#[track_caller]
fn check_with(name: &str, app_classes: &[&str], markup: Markup) {
    let html = markup.into_string();
    assert_fixture(name, &html);
    assert_csp_clean(&html);
    assert_styled(&html, CSS, app_classes);
}

// The maud tests of 0.5.0 are in their own modules (tests/contract_maud/<key>.rs), which use `check` and `EN`
// above through `use super::*;` and list what they compare in their `TESTED`.
#[path = "contract_maud/blocks.rs"]
mod blocks;
#[path = "contract_maud/choice.rs"]
mod choice;
#[path = "contract_maud/fields.rs"]
mod fields;
#[path = "contract_maud/flows.rs"]
mod flows;
// 0.9.0: fields and forms (colour field, hidden text label, a control beside a radio option).
#[path = "contract_maud/fields_v090.rs"]
mod fields_v090;
// 0.9.0: the action menu.
#[path = "contract_maud/menu.rs"]
mod menu;
// 0.9.0: avatars, cards with a cover, the key and value list, a row's end icon.
#[path = "contract_maud/v090_tiles.rs"]
mod v090_tiles;
// 0.9.0: chips with icons, the end-of-list link and the pager of a detail page.
#[path = "contract_maud/v090_maud.rs"]
mod v090_maud;
// 0.10.0: the tools around live values.
#[path = "contract_maud/tools.rs"]
mod tools;
// 0.10.0: the live displays.
#[path = "contract_maud/live.rs"]
mod live;
// 0.11.0: a thing drawn to scale from the side.
#[path = "contract_maud/sideview.rs"]
mod sideview;
// 0.11.0: rows, disclosures, tiles, the Stat link, the colour key, two fields.
#[path = "contract_maud/v0110_rows.rs"]
mod v0110_rows;
// 0.7.0 and 0.9.0: the buttons with a face of their own, what opens something, the file picker.
#[path = "contract_maud/buttons.rs"]
mod buttons;
// 0.11.0: meters and bars without a value text, a table without rows, Markdown's row headers.
// 0.13.0: a lamp as the line of a fold, texts of a fixed number of lines.
#[path = "contract_maud/v0110_data.rs"]
mod v0110_data;
#[path = "contract_maud/v0130_rows.rs"]
mod v0130_rows;
// 0.13.0: the usage log's section.
#[path = "contract_maud/v0130_uilog.rs"]
mod v0130_uilog;
// 0.12.0: the notice over the page.
#[path = "contract_maud/v0120_over.rs"]
mod v0120_over;
// The badge and the button that keep the room of their widest word.
#[path = "contract_maud/v0120_words.rs"]
mod v0120_words;
// 0.13.0: the parts of a server page that refresh in place.
#[path = "contract_maud/v0130_live_parts.rs"]
mod v0130_live_parts;
// 0.13.0: the head of a screen.
#[path = "contract_maud/v0130_head.rs"]
mod v0130_head;
// 0.7.0: values that show (highlighted chips, a count's words).
#[path = "contract_maud/shown.rs"]
mod shown;
// 0.6.0: the charts, the data widgets and the value widgets, one module each.
#[path = "contract_maud/charts.rs"]
mod charts;
#[path = "contract_maud/data.rs"]
mod data;
#[path = "contract_maud/value.rs"]
mod value;

/// Every fixture the tests compare: this file's and the modules'.
fn all_tested() -> Vec<&'static str> {
    TESTED
        .iter()
        .chain(fields::TESTED)
        .chain(choice::TESTED)
        .chain(blocks::TESTED)
        .chain(v090_tiles::TESTED)
        .chain(v090_maud::TESTED)
        .chain(shown::TESTED)
        .chain(flows::TESTED)
        .chain(charts::TESTED)
        .chain(data::TESTED)
        .chain(value::TESTED)
        .chain(menu::TESTED)
        .chain(fields_v090::TESTED)
        .chain(live::TESTED)
        .chain(tools::TESTED)
        .chain(sideview::TESTED)
        .chain(v0110_rows::TESTED)
        .chain(buttons::TESTED)
        .chain(v0110_data::TESTED)
        .chain(v0120_over::TESTED)
        .chain(v0120_words::TESTED)
        .chain(v0130_live_parts::TESTED)
        .chain(v0130_head::TESTED)
        .chain(v0130_rows::TESTED)
        .chain(v0130_uilog::TESTED)
        .copied()
        .collect()
}

#[test]
fn every_chart_and_data_fixture_is_tested() {
    let tested = all_tested();
    assert_every_fixture_tested("charts", &tested);
    assert_every_fixture_tested("data", &tested);
}

// ---- maud only: the fixtures of its own folder ------------------------------------

#[test]
fn maud_button_form() {
    let button = Button::new("Delete").danger().icon(Icon::Trash);
    check(
        "maud/button-form",
        button_form("/tasks/7/delete", &[], button),
    );
}

#[test]
fn maud_error_box_link() {
    let twin = ErrorBox::new("The list could not be loaded.").retry(EN, "/tasks");
    check("maud/error-box-link", twin.render());
}

#[test]
fn maud_toast_flash() {
    check("maud/toast-flash", Toast::info("Saved.").render());
}

#[test]
fn maud_toast_flash_error() {
    check(
        "maud/toast-flash-error",
        Toast::error("Not saved.").render(),
    );
}

#[test]
fn every_maud_fixture_is_tested() {
    assert_every_fixture_tested("maud", &all_tested());
}

// ---- feedback -------------------------------------------------------------------------------

#[test]
fn spinner_matches_its_fixture() {
    check("existing/spinner", spinner(EN));
}

#[test]
fn error_box_matches_its_fixture() {
    check("existing/error-box", error_box("Not saved."));
}

#[test]
fn notice_matches_its_fixtures() {
    let warn = Notice::new(NoticeKind::Warn, "Changes are kept on this device.")
        .title("Offline copy")
        .actions(Button::new("Reload").render());
    check("widgets/notice-warn", warn.render());
    let error = Notice::new(NoticeKind::Error, "Not saved.").announced();
    check("widgets/notice-error-announced", error.render());
}

#[test]
fn a_big_notice_matches_its_fixture() {
    let big = Notice::new(NoticeKind::Warn, "The room is getting cold.")
        .title("Close the window")
        .size(aba_kit::ui::NoticeSize::Big)
        .announced();
    check("widgets/notice-big", big.render());
}

#[test]
fn empty_state_matches_its_fixture() {
    let twin = EmptyState::new("No recipes yet")
        .icon(Icon::Book)
        .text("Add the first one with the plus.")
        .action(
            Button::new("Add a recipe")
                .primary()
                .icon(Icon::Plus)
                .href("/new")
                .render(),
        );
    check("widgets/empty-state", twin.render());
}

#[test]
fn message_pages_match_their_fixtures() {
    for (kind, name) in [
        (MessageKind::NotFound, "flows/message-not-found"),
        (MessageKind::Fault, "flows/message-fault"),
        (MessageKind::NoAccess, "flows/message-no-access"),
    ] {
        check(name, MessagePage::new(EN, kind).render());
    }
}

// ---- progress -------------------------------------------------------------------------------

#[test]
fn progress_matches_its_fixtures() {
    // The Leptos bar's built-in percent text has a no-break space.
    let known = ProgressBar::new("Upload")
        .value(30.0, 100.0)
        .text("30\u{a0}%");
    check("widgets/progress", known.render());
    check(
        "widgets/progress-indeterminate",
        ProgressBar::new("Upload").render(),
    );
}

#[test]
fn meter_matches_its_fixture() {
    let twin = Meter::new("Protein", 62.0, 0.0, 120.0)
        .low(40.0)
        .high(100.0)
        .optimum(80.0)
        .text("62 g");
    check("widgets/meter", twin.render());
}

// ---- blocks ---------------------------------------------------------------------------------

#[test]
fn card_head_matches_its_fixture() {
    check(
        "widgets/card-head",
        card_head("Today", html! { a href="/tasks" { "All" } }),
    );
}

#[test]
fn row_list_matches_its_fixture() {
    let list = rows([
        Row::new("Push-ups", "45").meta("3 sets"),
        Row::new("Plank", "2:00"),
    ]);
    check("widgets/row-list", list);
}

#[test]
fn tiles_match_their_fixture() {
    let grid = tiles([
        Tile::link("Day", "/day").about("Tasks and goals"),
        Tile::planned("Books").about("Planned"),
    ]);
    check("widgets/tiles", grid);
}

#[test]
fn badge_matches_its_fixtures() {
    check("widgets/badge", badge(BadgeKind::Neutral, None, "New"));
    check(
        "widgets/badge-ok-icon",
        badge(BadgeKind::Ok, Some(Icon::Check), "Done"),
    );
}

#[test]
fn static_chips_match_their_fixture() {
    check("widgets/chips-static", chips(["Basil", "Thyme"]));
}

#[test]
fn disclosure_matches_its_fixtures() {
    let body = || html! { p { "Per serving." } };
    check("widgets/disclosure", disclosure("Nutrition", false, body()));
    check(
        "widgets/disclosure-open",
        disclosure("Nutrition", true, body()),
    );
}

#[test]
fn table_matches_its_fixture() {
    let twin = Table::new("Nutrition")
        .column("Name")
        .numeric_column("Per serving")
        .row(["Protein", "12 g"])
        .row(["Fat", "8 g"]);
    check("widgets/table", twin.render());
}

// ---- buttons --------------------------------------------------------------------------------

#[test]
fn buttons_match_their_fixtures() {
    check("widgets/button", Button::new("Cancel").render());
    check(
        "widgets/button-primary-icon",
        Button::new("Save").primary().icon(Icon::Check).render(),
    );
    check(
        "widgets/button-submit-danger",
        Button::new("Delete")
            .danger()
            .icon(Icon::Trash)
            .submit()
            .render(),
    );
    check(
        "widgets/link-button",
        Button::new("All recipes")
            .ghost()
            .icon(Icon::ChevronRight)
            .href("/recipes")
            .render(),
    );
    check(
        "widgets/icon-button",
        IconButton::new(Icon::Edit, "Edit").render(),
    );
}

// ---- choices --------------------------------------------------------------------------------

#[test]
fn chips_that_act_match_their_fixtures() {
    check(
        "widgets/chips-check",
        check_chips(
            "Diet",
            "diet",
            [
                ChoiceChip::new("veg", "Vegetarian").checked(true),
                ChoiceChip::new("quick", "Quick"),
            ],
        ),
    );
    check(
        "widgets/chips-radio",
        radio_chips(
            "Sort",
            "sort",
            [
                ChoiceChip::new("new", "Newest").checked(true),
                ChoiceChip::new("az", "A to Z"),
            ],
        ),
    );
    check(
        "widgets/chips-link",
        link_chips(
            "Categories",
            [
                LinkChip::new("Soup", "/c/soup").current(true),
                LinkChip::new("Bread", "/c/bread"),
            ],
        ),
    );
}

#[test]
fn radio_group_matches_its_fixture() {
    let twin = RadioGroup::new("Plan", "plan")
        .option("light", "Light", Some("Three days a week"))
        .option("full", "Full", None)
        .value("light");
    check("widgets/radio-group", twin.render());
}

#[test]
fn star_ratings_match_their_fixtures() {
    check("widgets/star-rating-readonly", stars(EN, 4, 5));
}

// ---- field rows -----------------------------------------------------------------------------

#[test]
fn field_rows_match_their_fixtures() {
    let text = Field::text("title", "Title")
        .required()
        .value("Soup")
        .help("As it shows in the list.")
        .error("The title is too long.");
    check("existing/field-text", text.render());
    let number = Field::number("change", "Change").value("-2,5").unit("kg");
    check("existing/field-number-unit", number.render());
    let limited = Field::number("weight", "Weight")
        .value("72,5")
        .unit("kg")
        .maxlength(6);
    check("existing/field-number-maxlength", limited.render());
    let select = Field::select("place", "Place", [("1", "Home"), ("2", "Work")])
        .value("1")
        .empty_choice("None");
    check("existing/field-select", select.render());
    check(
        "existing/field-textarea",
        Field::textarea("notes", "Notes")
            .value("First line")
            .render(),
    );
    let switch = Field::switch("remind", "Remind me")
        .checked(true)
        .help("On this device.");
    check("existing/field-switch", switch.render());
}

// ---- the theme picker -----------------------------------------------------------------------

#[test]
fn theme_picker_matches_its_fixture() {
    let look = aba_kit::theme::Look::new(Scheme::Dark, Palette::Ember);
    for (fixture, own) in [
        ("themes/theme-picker", Some(false)),
        ("themes/theme-picker-own", Some(true)),
        ("themes/theme-picker-plain", None),
    ] {
        check(fixture, theme_picker_with(EN, "/settings", look, own));
    }
    // Outside the kit layers the short form has no switch.
    check(
        "themes/theme-picker-plain",
        theme_picker(EN, "/settings", Scheme::Dark, Palette::Ember),
    );
}

// ---- the contract's table of twins ----------------------------------------------------------

/// Every fixture the tests above compare, as `<folder>/<name>`.
const TESTED: &[&str] = &[
    "maud/button-form",
    "maud/error-box-link",
    "maud/toast-flash",
    "maud/toast-flash-error",
    "existing/spinner",
    "existing/error-box",
    "widgets/notice-warn",
    "widgets/notice-big",
    "widgets/notice-error-announced",
    "widgets/empty-state",
    "flows/message-not-found",
    "flows/message-fault",
    "flows/message-no-access",
    "widgets/progress",
    "widgets/progress-indeterminate",
    "widgets/meter",
    "widgets/card-head",
    "widgets/row-list",
    "widgets/tiles",
    "widgets/badge",
    "widgets/badge-ok-icon",
    "widgets/chips-static",
    "widgets/disclosure",
    "widgets/disclosure-open",
    "widgets/table",
    "widgets/button",
    "widgets/button-primary-icon",
    "widgets/button-submit-danger",
    "widgets/link-button",
    "widgets/icon-button",
    "widgets/chips-check",
    "widgets/chips-radio",
    "widgets/chips-link",
    "widgets/radio-group",
    "widgets/star-rating-readonly",
    "existing/field-text",
    "existing/field-number-unit",
    "existing/field-number-maxlength",
    "existing/field-select",
    "existing/field-textarea",
    "existing/field-switch",
    "themes/theme-picker",
    "themes/theme-picker-own",
    "themes/theme-picker-plain",
];

/// Section 6 of docs/markup-contract.md ("Which fixture each maud twin matches") is what the
/// maud twins promise: every fixture it names must be compared above, and every fixture
/// compared above must exist.
#[test]
fn every_fixture_the_contract_promises_the_maud_twins_is_compared() {
    let doc = std::fs::read_to_string(aba_contract::repo_root().join("docs/markup-contract.md"))
        .expect("docs/markup-contract.md");
    let section = doc
        .split("## 6.")
        .nth(1)
        .expect("section 6 of the markup contract");
    let promised: Vec<&str> = section
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|token| token.contains('/') && !token.contains(' '))
        .collect();
    assert!(promised.len() >= 25, "{promised:?}");
    let tested = all_tested();
    for name in promised {
        assert!(
            tested.contains(&name),
            "the contract promises {name}, no test compares it"
        );
    }
    for name in tested {
        assert!(!fixture(name).trim().is_empty(), "{name} is empty");
    }
}

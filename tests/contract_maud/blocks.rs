//! Owner: blocks (the 0.5.0 wave; docs/conventions.md, section 13). The maud twins this worker
//! adds or extends in 0.5.0 (rows, disclosure, data table, notice, avatar and image, Markdown), each against its fixture under
//! tests/contract/ (the one its aba-ui twin matches; a maud-only one in tests/contract/maud/), the
//! CSP and the stylesheet, as the tests in `contract_maud.rs` do. Start with `use super::*;` to get
//! `check`, `EN`, `aba_kit::ui::*` names imported there and `maud::{Markup, Render, html}`.
//!
//! The avatar and the image have no maud twin (a server-rendered page has no script for the
//! fallback); their fixtures are compared by aba-ui's tests only.

use super::*;

use aba_kit::ui::{Disclosure, Markdown, markdown};

/// Every fixture this file compares, as `<folder>/<name>`; `contract_maud.rs` joins it with the
/// others (the `maud/` folder must be covered completely).
pub(super) const TESTED: &[&str] = &[
    "flows/markdown",
    "flows/markdown-external-links",
    "flows/markdown-heading-ids",
    "flows/markdown-task-lists",
    "flows/markdown-text-hook",
    "widgets/disclosure-heading",
    "widgets/notice-flash",
    "widgets/notice-info",
    "widgets/row-list-actions",
    "widgets/row-list-current",
    "widgets/row-list-quiet",
    "widgets/table-footer",
    "widgets/table-row-class",
    "widgets/table-stacked",
];

// ---- rows ------------------------------------------------------------------------------------

#[test]
fn rows_with_actions_and_a_fold_match_their_fixture() {
    check(
        "widgets/row-list-actions",
        rows([
            Row::titled("Water the plants")
                .meta("Today")
                .actions(Button::new("Done"))
                .below(disclosure("Rename", false, html! { p { "A form." } })),
            Row::new("Plank", "2:00").actions(Button::new("Edit")),
        ]),
    );
}

#[test]
fn the_current_and_the_quiet_row_match_their_fixtures() {
    check(
        "widgets/row-list-current",
        rows([
            Row::new("Monday", "45 min"),
            Row::new("Tuesday", "30 min").meta("Today").current(),
        ]),
    );
    check(
        "widgets/row-list-quiet",
        rows([
            Row::new("Monday", "45 min").meta("Done").quiet(),
            Row::new("Tuesday", "30 min"),
        ]),
    );
}

// ---- disclosure ------------------------------------------------------------------------------

#[test]
fn a_disclosure_with_a_heading_and_an_id_matches_its_fixture() {
    check(
        "widgets/disclosure-heading",
        Disclosure::new("Nutrition", html! { p { "Per serving." } })
            .heading(3)
            .id("nutrition")
            .open(true)
            .render(),
    );
}

// ---- table -----------------------------------------------------------------------------------

/// The nutrition table of the fixtures, without its rows.
fn nutrition() -> Table {
    Table::new("Nutrition")
        .column("Name")
        .numeric_column("Per serving")
}

#[test]
fn a_table_with_a_footer_row_matches_its_fixture() {
    check(
        "widgets/table-footer",
        nutrition()
            .row(["Protein", "12 g"])
            .row(["Fat", "8 g"])
            .footer_row(["Total", "20 g"])
            .render(),
    );
}

#[test]
fn a_table_row_with_a_class_matches_its_fixture() {
    check(
        "widgets/table-row-class",
        nutrition()
            .row(["Protein", "12 g"])
            .row_with_class("muted", ["Fat", "8 g"])
            .render(),
    );
}

#[test]
fn a_stacked_table_matches_its_fixture() {
    check(
        "widgets/table-stacked",
        nutrition()
            .row(["Protein", "12 g"])
            .row(["Fat", "8 g"])
            .stacked()
            .render(),
    );
}

// ---- notice ----------------------------------------------------------------------------------

#[test]
fn a_flash_notice_and_an_info_notice_match_their_fixtures() {
    check(
        "widgets/notice-flash",
        Notice::new(NoticeKind::Ok, "Saved.")
            .announced()
            .flash()
            .render(),
    );
    check(
        "widgets/notice-info",
        Notice::new(NoticeKind::Info, "Notes sit in the page.").render(),
    );
}

// ---- Markdown --------------------------------------------------------------------------------

#[test]
fn markdown_matches_the_fixture_of_0_4() {
    check(
        "flows/markdown",
        markdown("## Steps\n\nMix **well**.\n\n<b>raw</b>"),
    );
}

#[test]
fn markdown_with_the_options_of_0_5_matches_their_fixtures() {
    check(
        "flows/markdown-heading-ids",
        Markdown::new(EN, "## Steps\n\nMix.\n\n## Steps\n\n### Next time (B2)")
            .heading_ids()
            .render(),
    );
    check(
        "flows/markdown-external-links",
        Markdown::new(
            EN,
            "[Shop](https://example.org/shop) and [the recipe](/recipes/3).",
        )
        .external_links()
        .render(),
    );
    check(
        "flows/markdown-task-lists",
        Markdown::new(EN, "- [x] Flour\n- [ ] Sugar")
            .task_lists()
            .render(),
    );
    let symbols = |text: &str| -> Option<String> {
        text.contains("m_m")
            .then(|| text.replace("m_m", "m<sub>m</sub>"))
    };
    check(
        "flows/markdown-text-hook",
        Markdown::new(EN, "Set m_m, not `m_m`.")
            .text_hook(&symbols)
            .render(),
    );
}

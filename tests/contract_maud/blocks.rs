//! The maud twins that 0.5.0
//! adds or extends (rows, disclosure, data table, notice, avatar and image, Markdown), each against its fixture under
//! tests/contract/ (the one its aba-ui twin matches; a maud-only one in tests/contract/maud/), the
//! CSP and the stylesheet, as the tests in `contract_maud.rs` do. Start with `use super::*;` to get
//! `check`, `EN`, `aba_kit::ui::*` names imported there and `maud::{Markup, Render, html}`.
//!
//! The image has no maud twin (a server-rendered page has no script for the fallback); since
//! 0.9.0 the avatar has one, tested in `v090_tiles.rs`.

use super::*;

use aba_kit::ui::{
    Cell, CellTone, Disclosure, Fact, FactList, Markdown, Sort, TipPlace, Tooltip, markdown,
};

/// Every fixture this file compares, as `<folder>/<name>`; `contract_maud.rs` joins it with the
/// others (the `maud/` folder must be covered completely).
pub(super) const TESTED: &[&str] = &[
    "flows/markdown",
    "flows/markdown-address-hook",
    "flows/markdown-external-links",
    "flows/markdown-footnotes",
    "flows/markdown-heading-ids",
    "flows/markdown-heading-links",
    "flows/markdown-html-comments",
    "flows/markdown-task-lists",
    "flows/markdown-text-hook",
    "widgets/disclosure-heading",
    "widgets/notice-flash",
    "widgets/notice-info",
    "widgets/row-lead",
    "widgets/row-link",
    "widgets/row-link-external",
    "widgets/row-list-actions",
    "widgets/row-list-current",
    "widgets/fact-list",
    "widgets/row-list-quiet",
    "widgets/row-tone",
    "widgets/tooltip",
    "widgets/tooltip-below",
    "widgets/tooltip-focusable",
    "widgets/table-fixed",
    "widgets/table-footer",
    "widgets/table-hidden-caption",
    "widgets/table-row-class",
    "widgets/table-row-header",
    "widgets/table-signed",
    "widgets/table-span",
    "widgets/table-stacked",
    "maud/table-sort-link",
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

fn thumb() -> Markup {
    html! { img src="/thumb.png" alt="" width="40" height="40"; }
}

#[test]
fn a_row_with_a_picture_matches_its_fixture() {
    check(
        "widgets/row-lead",
        rows([
            Row::new("Bench press", "45").meta("3 sets").lead(thumb()),
            Row::titled("Plank").lead(thumb()),
        ]),
    );
}

#[test]
fn a_row_that_is_one_link_matches_its_fixtures() {
    check(
        "widgets/row-link",
        rows([
            Row::new("Bench press", "45")
                .meta("3 sets")
                .lead(thumb())
                .link("/exercises/7")
                .actions(Button::new("Edit")),
            Row::titled("Plank").link("/exercises/8"),
        ]),
    );
    check(
        "widgets/row-link-external",
        rows([Row::titled("Guide")
            .meta("Another site")
            .link_external(Lang::English, "https://example.org/guide")]),
    );
    let german =
        rows([Row::titled("Anleitung").link_external(Lang::German, "https://example.org/")])
            .into_string();
    assert!(german.contains("(öffnet in einem neuen Tab)"), "{german}");
    assert!(german.contains(r#"rel="noopener noreferrer""#), "{german}");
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
fn a_table_with_widths_matches_its_fixture() {
    let link = |to: &str| html! { a href=(to) { "Open" } };
    check(
        "widgets/table-fixed",
        Table::new("Fields")
            .row_header("Name")
            .one_line()
            .numeric_column("Value")
            .width_chars(9)
            .one_line()
            .column("State")
            .width_chars(8)
            .one_line()
            .column("Record")
            .width_chars(6)
            .one_line()
            .row([
                html! { "Tank pressure" },
                html! { "21.4" },
                html! { "ok" },
                link("#tank"),
            ])
            .row([
                html! { "Valve \"A\" & seal" },
                html! { "3" },
                html! {},
                link("#valve"),
            ])
            .render(),
    );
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

#[test]
fn a_table_row_may_have_a_cell_that_spans_columns() {
    check(
        "widgets/table-span",
        Table::new("Bots")
            .column("Name")
            .numeric_column("Trades")
            .numeric_column("Win")
            .row(["Alpha", "12", "58 %"])
            .row_cells([Cell::new("Reference"), Cell::new("no trades").span(2)])
            .render(),
    );
}

#[test]
fn a_row_header_column_matches_its_fixture() {
    check(
        "widgets/table-row-header",
        Table::new("Training")
            .row_header("Day")
            .numeric_column("Minutes")
            .row(["Monday", "45"])
            .row(["Tuesday", "30"])
            .footer_row(["Total", "75"])
            .render(),
    );
}

#[test]
fn a_signed_cell_matches_its_fixture() {
    check(
        "widgets/table-signed",
        Table::new("Returns")
            .column("Name")
            .numeric_column("Change")
            .row_cells([Cell::new("Alpha"), Cell::new("+2.1 %").tone(CellTone::Up)])
            .row_cells([
                Cell::new("Beta"),
                Cell::new("\u{2212}0.4 %").tone(CellTone::Down),
            ])
            .row_cells([Cell::new("Gamma"), Cell::new("0.0 %").tone(CellTone::Flat)])
            .row(["Delta", "n/a"])
            .render(),
    );
}

#[test]
fn a_hidden_caption_matches_its_fixture() {
    check(
        "widgets/table-hidden-caption",
        nutrition()
            .hidden_caption()
            .row(["Protein", "12 g"])
            .render(),
    );
}

#[test]
fn a_server_sorted_header_matches_its_fixture() {
    check(
        "maud/table-sort-link",
        Table::new("Bots")
            .sort_column("Name", "/bots?sort=name", Some(Sort::Descending))
            .numeric_sort_column("Trades", "/bots?sort=trades", None)
            .row(["Beta", "3"])
            .row(["Alpha", "12"])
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
fn markdown_with_the_options_of_0_7_matches_their_fixtures() {
    check(
        "flows/markdown-heading-links",
        Markdown::new(
            EN,
            "See [the prep](#prep) and [the tips](#tips), not [away](/log/b2#prep).\n\n## Prep\n\n## Tips",
        )
        .heading_ids()
        .render(),
    );
    check(
        "flows/markdown-footnotes",
        Markdown::new(
            EN,
            "Mix well.[^a] Then rest.[^b]\n\n[^a]: Stir slowly.\n[^b]: Cover it.",
        )
        .footnotes()
        .render(),
    );
    check(
        "flows/markdown-html-comments",
        Markdown::new(
            EN,
            "Before<!-- note --> after.\n\n<!-- a block -->\n\n<!--\nmany\nlines\n-->\n\n<b>raw</b>",
        )
        .drop_html_comments()
        .render(),
    );
    let route = |url: &str, image: bool| -> Option<String> {
        if url.contains(':') {
            return None;
        }
        let page = if image { "/picture" } else { "/view" };
        Some(format!("{page}?path={url}"))
    };
    check(
        "flows/markdown-address-hook",
        Markdown::new(
            EN,
            "[Notes](notes/b.md) ![Cover](cover.png) [Elsewhere](https://example.org)",
        )
        .address_hook(&route)
        .render(),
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

// ---- 0.8.0: tooltip, facts and the tone of a row ------------------------------------------

#[test]
fn a_tooltip_on_a_control_and_on_text() {
    check(
        "widgets/tooltip",
        Tooltip::new(
            html! { button class="btn" type="button" { "Details" } },
            "Needs about 20 minutes",
        )
        .render(),
    );
    check(
        "widgets/tooltip-focusable",
        Tooltip::new("Quick", "Needs about 20 minutes")
            .focusable()
            .render(),
    );
    check(
        "widgets/tooltip-below",
        Tooltip::new("Level", FactList::new().fact(Fact::new("Easy")))
            .place(TipPlace::Below)
            .focusable()
            .render(),
    );
}

#[test]
fn a_list_of_facts_with_every_tone() {
    check(
        "widgets/fact-list",
        FactList::new()
            .fact(Fact::new("25 min").icon(Icon::Clock).label("Time"))
            .fact(Fact::new("Easy").label("Effort").tone(BadgeKind::Ok))
            .fact(Fact::new("Spicy").tone(BadgeKind::Warn))
            .fact(Fact::new("Raw egg").tone(BadgeKind::Danger))
            .fact(Fact::new("Keeps 3 days").tone(BadgeKind::Info))
            .render(),
    );
}

#[test]
fn a_tinted_row() {
    check(
        "widgets/row-tone",
        rows([
            Row::new("Monday", "45 min")
                .meta("On plan")
                .tone(BadgeKind::Ok),
            Row::new("Tuesday", "30 min").tone(BadgeKind::Warn),
            Row::new("Wednesday", "0 min")
                .quiet()
                .tone(BadgeKind::Danger),
            Row::new("Thursday", "20 min").tone(BadgeKind::Info),
            Row::new("Friday", "30 min").tone(BadgeKind::Neutral),
        ]),
    );
}

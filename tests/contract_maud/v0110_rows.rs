//! The maud twins of 0.11.0's rows, disclosures, tiles, Stat link, colour key and field pair,
//! against the fixtures their aba-ui twins match (crates/aba-ui/tests/contract_widgets/
//! v0110_rows.rs). Start with `use super::*;` to get `check` and `EN`.

use super::*;

use aba_kit::ui::{ColorKey, Disclosure, KeyColor, KeyEntry, Stat, chart_spec::Slot, field_pair};
use maud::PreEscaped;

pub(super) const TESTED: &[&str] = &[
    "widgets/row-body",
    "widgets/disclosure-line",
    "widgets/tile-detailed",
    "data/stat-link",
    "widgets/color-key",
    "widgets/field-pair",
];

#[test]
fn a_row_takes_a_block_between_the_title_and_the_second_line() {
    check(
        "widgets/row-body",
        rows([
            Row::new("Read more", "40 %")
                .meta("Ends in June")
                .link("/goals/1")
                .lead(html! { img src="/thumb.png" alt="" width="40" height="40"; })
                .body(html! { p { "Twelve of thirty" } }),
            Row::titled("Sleep early").body(html! { p { "Four nights" } }),
        ]),
    );
}

#[test]
fn only_a_row_that_is_one_link_is_described_by_its_value() {
    let html = rows([
        Row::new("Monday", "45"),
        Row::new("Tuesday", "").link("/t"),
        Row::titled("Wednesday").link("/w"),
        Row::titled("Thursday")
            .link("/th")
            .end_icon(Icon::Heart, ""),
    ])
    .into_string();
    assert!(!html.contains("aria-describedby"), "{html}");
    assert!(!html.contains(" id="), "{html}");
    let external =
        rows([Row::new("Guide", "3 pages").link_external(EN, "https://example.org")]).into_string();
    assert!(
        external.contains("aria-describedby=\"row-value-"),
        "{external}"
    );
}

#[test]
fn a_disclosure_has_a_line_under_its_title() {
    check(
        "widgets/disclosure-line",
        Disclosure::new("Nutrients", html! { p { "Per serving." } })
            .heading(3)
            .count(3)
            .line("2 too little, 1 too much")
            .render(),
    );
    let none = Disclosure::new("T", "x").line("").render().into_string();
    assert!(none.contains("<summary>T</summary>"), "{none}");
}

#[test]
fn a_tile_with_more_is_a_card_that_is_one_link() {
    check(
        "widgets/tile-detailed",
        tiles([
            Tile::link("Water, H2O", "/packs/1")
                .about("12 cards")
                .heading(3)
                .label_markup(PreEscaped("Water, H<sub>2</sub>O"))
                .badges(badge(BadgeKind::Neutral, None, "New"))
                .body(html! { p { "Boils at 100 degrees." } }),
            Tile::planned("Gases").about("Planned").heading(3),
        ]),
    );
}

#[test]
fn a_stat_with_an_href_is_a_link() {
    check(
        "data/stat-link",
        Stat::new("Waiting for you", "3")
            .note("since Monday")
            .href("/tasks")
            .delta(html! { span class="delta up" { "+2" } })
            .spark(html! {
                svg viewBox="0 0 10 4" aria-hidden="true" focusable="false" {
                    path d="M0 4L10 0" {}
                }
            })
            .render(),
    );
}

#[test]
fn a_colour_key_lists_swatches_and_their_texts() {
    check(
        "widgets/color-key",
        ColorKey::new([
            KeyEntry::new("Done", KeyColor::Series(Slot::nth(0))),
            KeyEntry::new("Planned", KeyColor::Series(Slot::nth(0))).dashed(),
            KeyEntry::new("Missed", KeyColor::Danger).outline(),
        ])
        .label("Key")
        .render(),
    );
}

#[test]
fn two_fields_stand_in_a_pair() {
    check(
        "widgets/field-pair",
        field_pair(
            html! { div class="field-group" { label class="field" { "From" } } },
            html! { div class="field-group" { label class="field" { "To" } } },
        ),
    );
}

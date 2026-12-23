//! The maud twins of the rows of a status list (0.13.0): a lamp as the line of a fold, and texts
//! of a fixed number of lines. `check` and `EN` come from the parent file.

use super::*;

use aba_kit::ui::{Disclosure, LampState, Row, StatusLight, Table, rows};

/// Every fixture this file compares, as `<folder>/<name>`.
pub(super) const TESTED: &[&str] = &[
    "widgets/disclosure-lamp",
    "widgets/row-lines",
    "widgets/table-lines",
];

const COPY: &str = "The last copy is 30 hours old.";

#[test]
fn a_lamp_is_the_line_of_a_fold() {
    let lamp = StatusLight::new(EN, "Backup", LampState::Caution).bare();
    check(
        "widgets/disclosure-lamp",
        Disclosure::new(lamp, html! { p { "Two checks." } })
            .id("backup")
            .render(),
    );
    let lamp = StatusLight::new(EN, "Backup", LampState::Caution).bare();
    let heading = Disclosure::new(lamp, html! {})
        .heading(3)
        .render()
        .into_string();
    assert!(
        heading.contains(r#"<summary><h3><span class="lamp bare caution">"#),
        "{heading}"
    );
}

#[test]
fn a_rows_second_line_of_fixed_lines() {
    check(
        "widgets/row-lines",
        rows([
            Row::titled("db-3").meta(COPY).meta_lines(2),
            Row::titled("db-4").meta_lines(2),
            Row::titled("web")
                .meta("ok")
                .meta_lines(9)
                .link("/checks/web"),
        ]),
    );
}

#[test]
fn a_column_of_fixed_lines() {
    check(
        "widgets/table-lines",
        Table::new("Checks")
            .row_header("Name")
            .column("Detail")
            .lines(2)
            .column("Note")
            .lines(1)
            .stacked()
            .lang(EN)
            .row(["db-3", COPY, "ok"])
            .row(["db-4", "", ""])
            .render(),
    );
}

#[test]
fn the_title_of_markup_is_its_text_and_no_quote_ends_it() {
    let meta = html! { span class="as-two" { "Disk " b { "91 %" } " \"full\" & old" } };
    let list = rows([Row::titled("a").meta(meta).meta_lines(3)]).into_string();
    assert!(
        list.contains(
            r#"<span class="row-meta lines-3" title="Disk 91 % &quot;full&quot; &amp; old">"#
        ),
        "{list}"
    );
    // A quote a page wrote unescaped stays inside the attribute.
    let raw = rows([Row::titled("a")
        .meta(maud::PreEscaped(r#"say "no""#))
        .meta_lines(2)])
    .into_string();
    assert!(raw.contains(r#"title="say &quot;no&quot;""#), "{raw}");
    // So does the title a stacked table puts above each cell (`data-label`).
    let stacked = Table::new("T")
        .column(maud::PreEscaped(r#"say "no""#))
        .stacked()
        .row(["x"])
        .render()
        .into_string();
    assert!(
        stacked.contains(r#"data-label="say &quot;no&quot;""#),
        "{stacked}"
    );
    // Without a number of lines there is no line without a text, and no title.
    let plain = rows([Row::titled("a"), Row::titled("b").meta("x").meta_lines(0)]).into_string();
    assert_eq!(plain.matches("row-meta").count(), 1, "{plain}");
    assert!(!plain.contains("title="), "{plain}");
}

#[test]
fn one_line_and_lines_take_each_others_place() {
    let one = Table::new("T")
        .column("A")
        .lines(2)
        .one_line()
        .row(["x"])
        .render()
        .into_string();
    assert!(
        one.contains(r#"<td class="one-line" title="x">x</td>"#),
        "{one}"
    );
    let two = Table::new("T")
        .column("A")
        .one_line()
        .lines(2)
        .row(["x"])
        .render()
        .into_string();
    assert!(
        two.contains(r#"<td><span class="lines-2" title="x">x</span></td>"#),
        "{two}"
    );
    // 0 is none given and takes nothing away; before the first column nothing happens.
    let none = Table::new("T")
        .lines(2)
        .column("A")
        .one_line()
        .lines(0)
        .row(["x"])
        .render()
        .into_string();
    assert!(
        none.contains(r#"<td class="one-line" title="x">x</td>"#),
        "{none}"
    );
}

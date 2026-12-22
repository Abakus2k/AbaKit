//! 0.11.0, the maud twins of the data widgets: the meter and bar without a value text and with
//! a label of markup, the table without rows, and Markdown's row headers and id prefix.

use aba_kit::ui::{Markdown, Meter, ProgressBar, Table};
use maud::{Render, html};

use super::{EN, check};

/// The fixtures this file compares (the flows' and some widgets' are compared elsewhere too).
pub(super) const TESTED: &[&str] = &[
    "widgets/progress",
    "widgets/meter-plain",
    "widgets/meter-label-view",
    "widgets/table-empty",
    "flows/markdown-row-headers",
    "flows/markdown-id-prefix",
];

#[test]
fn a_bar_without_a_text_shows_the_percentage_as_the_leptos_one_does() {
    check(
        "widgets/progress",
        ProgressBar::new("Upload").value(30.0, 100.0).render(),
    );
    let hidden = ProgressBar::new("Upload")
        .value(30.0, 100.0)
        .hide_value()
        .render()
        .into_string();
    assert!(!hidden.contains("progress-value"), "{hidden}");
    assert!(hidden.contains("aria-valuetext=\"30\u{a0}%\""), "{hidden}");
}

#[test]
fn a_meter_without_a_text_writes_its_number_in_the_language() {
    check(
        "widgets/meter-plain",
        Meter::new("Share", 0.1 + 0.2, 0.0, 1.0).lang(EN).render(),
    );
    let german = Meter::new("Anteil", 0.1 + 0.2, 0.0, 1.0)
        .render()
        .into_string();
    assert!(german.contains(r#"aria-valuetext="0,3""#), "{german}");
    let odd = Meter::new("x", f64::NAN, 0.0, f64::INFINITY)
        .low(f64::NAN)
        .render()
        .into_string();
    assert!(
        odd.contains(r#"min="0" max="1" value="0""#) && !odd.contains("NaN"),
        "{odd}"
    );
}

#[test]
fn a_label_of_markup_leaves_the_plain_label_as_the_name() {
    check(
        "widgets/meter-label-view",
        Meter::new("m m", 2.0, 0.0, 5.0)
            .lang(EN)
            .label_markup(html! { "m" sub { "m" } })
            .render(),
    );
    let bar = ProgressBar::new("m m")
        .label_markup(html! { "m" sub { "m" } })
        .value(1.0, 2.0)
        .render()
        .into_string();
    assert!(
        bar.contains(
            r#"<span aria-hidden="true">m<sub>m</sub></span><span class="sr-only">m m</span>"#
        ),
        "{bar}"
    );
}

#[test]
fn a_table_without_rows_says_so() {
    check(
        "widgets/table-empty",
        Table::new("Values")
            .lang(EN)
            .column("Name")
            .numeric_column("Per serving")
            .render(),
    );
}

#[test]
fn markdown_row_headers_and_an_id_prefix() {
    check(
        "flows/markdown-row-headers",
        Markdown::new(
            EN,
            "| Case | Open | Shut |\n|---|:-:|--:|\n| Rain | yes | no |\n| Sun | no | yes |",
        )
        .row_headers()
        .render(),
    );
    check(
        "flows/markdown-id-prefix",
        Markdown::new(EN, "## Mix\n\nSee [above](#mix).[^a]\n\n[^a]: Stir.")
            .heading_ids()
            .footnotes()
            .id_prefix("n7")
            .render(),
    );
}

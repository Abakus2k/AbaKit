//! The maud gallery's page of 0.11.0's data twins, served at `/maud/data-texts`: meters and bars
//! without a value text, a label of markup, a table without rows, and Markdown tables. The states
//! have the names of the Leptos pages; the data are invented.

use aba_kit::ui::{Markdown, Meter, ProgressBar, Table};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "data-texts",
    title: "Data texts",
    about: "0.11.0: the maud twins of the meter texts, the empty table and the Markdown table options.",
    body: page,
}];

const RULES: &str = "| Condition | R1 | R2 | R3 | R4 | R5 | R6 | R7 | R8 |
|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|
| Engine warm | yes | yes | yes | yes | no | no | no | no |
| Fuel above half | yes | yes | no | no | yes | yes | no | no |
| Crew aboard | yes | no | yes | no | yes | no | yes | no |";

fn page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let note = |n: u32| {
        Markdown::new(
            lang,
            format!("## Note {n}\n\nStowed.[^a]\n\n[^a]: Checked on day {n}."),
        )
        .heading_ids()
        .footnotes()
        .id_prefix(format!("{n}"))
        .render()
    };
    html! {
        (state("texts-meter", Meter::new("Share", 0.1 + 0.2, 0.0, 1.0).lang(lang).render()))
        (state("texts-progress", ProgressBar::new("Upload").value(30.0, 100.0).render()))
        (state("texts-markup", html! {
            (Meter::new("Mass flow", 2.0, 0.0, 5.0)
                .lang(lang)
                .label_markup(html! { "m" sub { "flow" } }))
            (ProgressBar::new("Mass filled")
                .label_markup(html! { "m" sub { "filled" } })
                .value(40.0, 100.0))
        }))
        (state("texts-odd", html! {
            (Meter::new("Nothing measured", f64::NAN, 0.0, f64::INFINITY).lang(lang))
            (ProgressBar::new("Nothing done").value(f64::NAN, 100.0))
        }))
        (state("texts-empty", Table::new("No values")
            .lang(lang)
            .column("Name")
            .numeric_column("Count")
            .render()))
        (state("md-rules", Markdown::new(lang, RULES).row_headers().render()))
        (state("md-two-notes", html! { (note(1)) (note(2)) }))
    }
}

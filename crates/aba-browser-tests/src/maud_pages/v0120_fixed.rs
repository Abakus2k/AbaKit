//! The maud gallery's page of 0.12.0's twins, served at `/maud/fixed-answers`: a table with
//! widths and cells on one line, and lights for an answer in both sizes. The states have the
//! names of the Leptos pages; the data are invented.

use aba_kit::ui::{Annunciator, AnswerLight, LampState, StatusLight, Table};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "fixed-answers",
    title: "Fixed columns and answers",
    about: "0.12.0: the maud twins of the table with widths and of AnswerLight.",
    body: page,
}];

fn page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let none: [StatusLight; 0] = [];
    let signs = |big: bool| {
        let light = |label: &str, answer| {
            let light = AnswerLight::new(lang, label, answer);
            if big { light.big() } else { light }
        };
        Annunciator::new("Signs", none.clone())
            .lamp(light("Yes", Some(true)))
            .lamp(light("No", Some(false)))
            .lamp(light("Neither", None))
    };
    let nine = Table::new("Nine digits")
        .row_header("Item")
        .width_chars(9)
        .one_line()
        .numeric_column("Amount")
        .width_chars(9)
        .one_line()
        .column("Note")
        .one_line()
        .row([
            "888888888",
            "888888888",
            "A note that is much longer than the column has room for on any screen, on a phone as on a desk, and so it is cut at the end with an ellipsis while the title keeps every word of it.",
        ])
        .row(["Spare", "1", ""])
        .footer_row(["Total", "888888888", "all"]);
    let channels = Annunciator::new(
        "Channels",
        [StatusLight::new(lang, "Radio", LampState::Ok).big()],
    )
    .lamp(
        AnswerLight::new(lang, "Gate sensor", Some(false))
            .words("connected", "OPEN", "not known")
            .big(),
    );
    html! {
        (state("fixed-nine", nine.render()))
        (state("signs", signs(false).render()))
        (state("signs-big", signs(true).render()))
        (state("answers-big", channels.render()))
    }
}

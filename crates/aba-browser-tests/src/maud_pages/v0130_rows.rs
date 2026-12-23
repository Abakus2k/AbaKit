//! The maud gallery's page of 0.13.0's rows of a status list, served at `/maud/status-rows`:
//! lamps that are links, lamps without their box as the line of a fold, rows and a table with
//! texts of a fixed number of lines. The states have the names of the Leptos page where it has
//! them; the data are invented.

use aba_kit::ui::{Annunciator, AnswerLight, Disclosure, LampState, Row, StatusLight, Table, rows};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "status-rows",
    title: "Rows of a status list",
    about: "0.13.0: the maud twins of the linked and the bare lamp and of texts of fixed lines.",
    body: page,
}];

const SHORT: &str = "Fine.";
const LONG: &str = "The last copy is thirty hours old, the one before it failed because the disk \
    was full, and nothing has tried again since then; the job runs every night at three and keeps \
    seven copies on the other machine.";
const WORD: &str = "certificate_of_the_second_machine_behind_the_shed_expires_in_three_days_and_\
    nobody_renewed_it";

fn page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let none: [StatusLight; 0] = [];
    let links = Annunciator::new("Areas", none)
        .lamp(
            StatusLight::new(lang, "Backup", LampState::Warning)
                .state_text("No connection to the box in the shed")
                .age(72)
                .href("#led-to-backup"),
        )
        .lamp(
            AnswerLight::new(lang, "Gate", Some(true))
                .words("shut", "open", "no signal")
                .href("#led-to-gate"),
        );
    let backup = StatusLight::new(lang, "Backup", LampState::Caution).bare();
    let gate = AnswerLight::new(
        lang,
        "Gate sensor at the far end of the north side of the old shed",
        Some(false),
    )
    .words("connected", "OPEN", "not known")
    .age(3600)
    .bare();
    let table = |stacked: bool| {
        let table = Table::new("Checks")
            .row_header("Name")
            .width_chars(6)
            .column("Detail")
            .lines(2)
            .column("Short")
            .width_chars(8)
            .lines(1)
            .row(["db-1", "", ""])
            .row(["db-2", SHORT, SHORT])
            .row(["db-3", LONG, LONG])
            .row(["db-4", WORD, WORD]);
        if stacked { table.stacked() } else { table }.render()
    };
    html! {
        (state("lamp-links", links.render()))
        (state("lamp-beside", html! {
            p { "The pump: " (StatusLight::new(lang, "Pump", LampState::Ok).bare()) }
        }))
        (state("lamp-folds", html! {
            (Disclosure::new(backup, html! { p { "Two checks." } }).id("fold-backup"))
            (Disclosure::new(gate, html! { p { "One check." } })
                .id("fold-gate")
                .heading(3)
                .count(2))
        }))
        (state("row-lines", rows([
            Row::titled("db-1").meta_lines(2),
            Row::new("db-2", "3 h").meta(SHORT).meta_lines(2),
            Row::titled("db-3").meta(LONG).meta_lines(2).link("#led-to-db-3"),
            Row::titled("db-4").meta(html! { code { (WORD) } }).meta_lines(2),
        ])))
        (state("table-lines", table(false)))
        (state("table-lines-stacked", table(true)))
    }
}

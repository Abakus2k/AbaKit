//! The maud gallery's page of 0.11.0's rows, disclosures, tiles, Stat link, colour key and field
//! pair, served at `/maud/v0110-rows`. The states have the names of the Leptos page
//! (`/widgets/rows-tiles`), so a test can open both and compare what they draw.

use aba_kit::ui::{
    BadgeKind, ColorKey, Disclosure, Field, Icon, KeyColor, KeyEntry, ProgressBar, Row, Stat,
    Stats, Tile, badge, chart_spec::Slot, field_pair, rows, tiles,
};
use maud::{Markup, PreEscaped, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0110-rows",
    title: "Rows with a body, disclosure lines, cards, keys and pairs",
    about: "0.11.0: the maud twins of the row body, the disclosure line, the card, the Stat link, the colour key and the field pair.",
    body: rows_page,
}];

const PICTURE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='80' height='80' viewBox='0 0 80 80'%3E%3Crect width='80' height='80' fill='%23c9d8c5'/%3E%3C/svg%3E";

fn two_bars() -> Markup {
    html! {
        (ProgressBar::new("Pages").value(120.0, 300.0).text("120 of 300"))
        (ProgressBar::new("Time").value(40.0, 100.0).text("40 %"))
    }
}

fn rows_page(_: &Ctx) -> Markup {
    html! {
        (state("row-body", html! {
            (rows([
                Row::new("Read more in the evenings before the lights go out", "40 %")
                    .meta("Ends in June")
                    .link("#goal-1")
                    .lead(html! { img src=(PICTURE) alt="" width="40" height="40"; })
                    .body(two_bars()),
                Row::titled("Sleep early").meta("Ends in May").link("#goal-2").body(two_bars()),
                Row::new("No target", "1").body(two_bars()),
            ]))
        }))
        (state("row-described", html! {
            (rows([
                Row::new("Bench press", "60 kg").meta("3 sets").link("#bench"),
                Row::titled("Tomato").link("#tomato").end_icon(Icon::Heart, "Liked"),
                Row::new("Plank", "2:00"),
            ]))
        }))
        (state("disclosure-line", html! {
            (Disclosure::new("Nutrients", html! { p { "Iron, zinc and iodine." } })
                .heading(3)
                .count(3)
                .line("2 too little, 1 too much"))
            (Disclosure::new(
                "How this was worked out and why the numbers differ between sources",
                html! { p { "Per serving." } },
            )
            .line("A long line that says what stands inside, long enough to wrap onto a second and a third line on a narrow phone.")
            .open(true))
        }))
        (state("stat-targets", html! {
            (Stats::new([
                Stat::new("Waiting for you", "3").note("since Monday").href("#waiting"),
                Stat::new("Balance", "1,204.50"),
            ]))
        }))
        (state("tile-cards", html! {
            (tiles([
                Tile::link("Water, H2O", "#water")
                    .about("12 cards")
                    .heading(3)
                    .label_markup(PreEscaped("Water, H<sub>2</sub>O"))
                    .badges(html! {
                        (badge(BadgeKind::Ok, None, "Learned"))
                        (badge(BadgeKind::Neutral, None, "New"))
                    })
                    .body(html! { p { "Boils at 100 degrees." } p { "Freezes at 0 degrees." } }),
                Tile::link("Antidisestablishmentarianism in a very long name", "#long")
                    .heading(3)
                    .body(html! { p { "A summary." } }),
                Tile::planned("Gases").about("Planned").heading(3),
            ]))
        }))
        (state("color-key", html! {
            (ColorKey::new([
                KeyEntry::new("Done", KeyColor::Series(Slot::nth(0))),
                KeyEntry::new("Planned", KeyColor::Series(Slot::nth(1))).dashed(),
                KeyEntry::new("Missed", KeyColor::Danger).outline(),
                KeyEntry::new("Fine", KeyColor::Ok),
                KeyEntry::new("Take care", KeyColor::Warn).dashed(),
                KeyEntry::new("Something to know", KeyColor::Info).outline(),
            ])
            .label("Key"))
        }))
        (state("field-pair", html! {
            div class="fields" {
                (Field::text("name", "Name").render())
                (field_pair(
                    Field::text("from", "From").value("1"),
                    Field::text("to", "To").value("9").help("The last one counts too."),
                ))
                (Field::text("note", "Note").render())
            }
        }))
    }
}

//! The maud gallery's page of the 0.7.0 number field, served at `/maud/<slug>` next to the pages
//! of `maud_pages.rs` (tests/number_input.rs drives it): a number field with a step and a range,
//! whose arrow keys come from `/aba/aba-number.js`, and one without, which keeps the plain text
//! field. A page is a [`Page`](super::Page) whose body builds its states with
//! [`state`](super::state) from the [`Ctx`](super::Ctx).
//!
//! | Page | What |
//! |---|---|
//! | `/maud/number-steps` | `Field::number` with `step`, `min`, `max` and `range_hint`: a step of 2.5 with a range, a comma and a step of a quarter, a range alone, and no step at all |

use aba_kit::theme::NUMBER_PATH;
use aba_kit::ui::Field;
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "number-steps",
    title: "Number field with a step and a range",
    about: "0.7.0: ArrowUp and ArrowDown step the number (Shift: ten), kept within the range, in the separator typed.",
    body: number_page,
}];

fn number_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    html! {
        // The script the arrow keys come from; a page without it keeps plain text fields.
        script src=(NUMBER_PATH) defer {}
        (state("number-step", html! {
            (Field::number("plates", "Plate weight").id("m-plates").unit("kg").value("20")
                .step(2.5).min("0").max("300").range_hint(lang))
        }))
        (state("number-step-comma", html! {
            (Field::number("ratio", "Ratio").id("m-ratio").value("2,5")
                .step(0.25).min("0").help("Steps of a quarter."))
        }))
        (state("number-step-whole", html! {
            (Field::number("rounds", "Rounds").id("m-rounds").value("3")
                .min("1").max("12").range_hint(lang))
        }))
        (state("number-plain", html! {
            (Field::number("note", "Plain number").id("m-plain").value("7"))
        }))
    }
}

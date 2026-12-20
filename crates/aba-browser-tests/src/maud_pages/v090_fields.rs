//! The maud gallery's page of 0.9.0 for fields and forms (`/maud/fields-v090`), served at
//! `/maud/<slug>` next to the pages of `maud_pages.rs`.
//!
//! | Page | Twins (0.9.0) |
//! |---|---|
//! | `/maud/fields-v090` | `Field::color` (chosen, automatic with a fallback, plain with an error), `Field::text(..).hide_label()`, `RadioOption::trailing` |

use aba_kit::ui::{Field, Icon, IconButton, RadioGroup, RadioOption};
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "fields-v090",
    title: "Colour field, hidden text label, radio with a control",
    about: "0.9.0: the colour input with an Automatic box, a text field whose label only a screen reader reads, a control beside a radio option.",
    body: fields_page,
}];

fn fields_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let play = |name: &str| {
        html! {
            (IconButton::new(Icon::Play, format!("Play {name}")))
        }
    };
    html! {
        (state("color-chosen", html! {
            div class="fields" {
                (Field::color("accent", "Accent colour").id("m-accent").automatic(lang)
                    .value("#2F6B3A").help("Used for the item's tag."))
            }
        }))
        (state("color-automatic", html! {
            div class="fields" {
                (Field::color("tag", "Tag colour").id("m-tag").automatic(lang).fallback("#b4532a"))
            }
        }))
        (state("color-plain-error", html! {
            div class="fields" {
                (Field::color("plain", "Colour").id("m-plain").error("Pick a colour."))
            }
        }))
        (state("text-hidden-label", html! {
            div class="fields" {
                (Field::text("title", "Rename Tomato soup").id("m-rename")
                    .value("Tomato soup").hide_label())
            }
        }))
        (state("radio-trailing", html! {
            (RadioGroup::new("Clip", "clip")
                .choice(RadioOption::new("bell", "Bell").trailing(play("Bell")))
                .choice(RadioOption::new("chime", "Chime").hint("A soft one").trailing(play("Chime")))
                .choice(RadioOption::new("long", "A clip with a long name that has to wrap on a small phone")
                    .trailing(play("the long one")))
                .value("bell"))
        }))
    }
}

//! The maud gallery's buttons with a name for the usage log, served at `/maud/<slug>`.
//!
//! | Page | Twins |
//! |---|---|
//! | `/maud/v0130-uilog-names` | `ui` on `Button`, `IconButton` and `IconLinkButton` |

use aba_kit::ui::{Button, Icon, IconButton, IconLinkButton};
use aba_kit::ui_name;
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0130-uilog-names",
    title: "Names for the usage log",
    about: "ui: data-ui on a button or link, and nothing else changes.",
    body: names_page,
}];

fn names_page(_: &Ctx) -> Markup {
    html! {
        (state("named", html! {
            div.btn-row {
                (Button::new("Save").ui(ui_name!("save-week")))
                (Button::new("Save"))
                (IconButton::new(Icon::Edit, "Edit").ui(ui_name!("edit-dish")))
                (Button::new("Recipes").href("/maud").ui(ui_name!("open-recipes")))
                (IconLinkButton::new(Icon::Back, "Back", "/maud").ui(ui_name!("back-list")))
            }
        }))
    }
}

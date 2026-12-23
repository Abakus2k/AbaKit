//! The maud gallery's page of the head of a screen, served at `/maud/<slug>`. Invented screens.
//!
//! | Page | Twins |
//! |---|---|
//! | `/maud/v0130-head` | `PageHead` in every form |

use aba_kit::ui::{Button, Icon, IconButton, PageHead};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0130-head",
    title: "The head of a screen",
    about: "PageHead: the way back, the title, a line below and the actions.",
    body: head_page,
}];

fn head_page(ctx: &Ctx) -> Markup {
    let head = |title: &str| PageHead::new(ctx.lang, title);
    html! {
        (state("title", html! { (head("Pancakes")) }))
        (state("full", html! {
            (head("Pancakes")
                .back("Recipes", "/maud")
                .sub("Four people, 20 minutes")
                .actions(Button::new("Add to week")))
        }))
        (state("long", html! {
            (head("Pancakes with apples, cinnamon and a little lemon for a slow Sunday morning")
                .back("Every recipe of the house, also the ones nobody has cooked yet", "/maud")
                .actions(Button::new("Add to week")))
        }))
        (state("beside", html! {
            (head("Pancakes")
                .back("Recipes", "/maud")
                .actions(html! {
                    (IconButton::new(Icon::Edit, "Edit"))
                    (IconButton::new(Icon::Trash, "Delete"))
                })
                .beside())
        }))
        (state("hidden", html! { (head("Live").hide_title().render()) p { "The dashboard" } }))
    }
}

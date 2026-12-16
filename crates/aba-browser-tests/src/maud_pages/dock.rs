//! The maud gallery's page of the 0.7.0 floating button and dock, served at `/maud/<slug>` next
//! to the pages of `maud_pages.rs`. The page stands in the maud shell, so the tab bar below 900 px
//! and the side navigation from 900 px are the real ones the placement is measured against.
//!
//! | Page | Twins (0.7.0) |
//! |---|---|
//! | `/maud/floating-dock` | `FloatingButton` (icon only, a link, at the end; extended, at the start), `Dock` (named by the page) |

use aba_kit::ui::{Dock, FloatingButton, Icon};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "floating-dock",
    title: "Floating button and dock",
    about: "0.7.0: a link button and a panel that stay in a corner, above the tab bar and beside the side navigation.",
    body: dock_page,
}];

fn dock_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    html! {
        (state("about", html! {
            p {
                "A floating button and a docked panel stay over the page while it scrolls. "
                "The theme places them: above the tab bar on a phone, at the bottom edge beside the side navigation from 900 px."
            }
        }))
        @for n in 1..=40 {
            p { (n) ". A line of the page, long enough that the page scrolls under the corner pieces." }
        }
        p id="page-end" { "The end of the page." }
        (FloatingButton::new("New recipe", Icon::Plus).href("/maud/floating-dock").render())
        (FloatingButton::new("Add a line", Icon::Plus)
            .href("/maud/floating-dock#page-end")
            .extended()
            .start()
            .render())
        (Dock::new(lang, html! { p { "x = 3" } }).label("Given values").render())
    }
}

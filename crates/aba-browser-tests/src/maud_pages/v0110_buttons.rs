//! The maud gallery's page of the 0.11.0 buttons, served at `/maud/<slug>`: the count on an icon
//! button, an icon button as a toggle, a link button with a face of its own, a link button that is
//! off and a menu with one choice of several. Invented labels.
//!
//! | Page | Twins (0.11.0) |
//! |---|---|
//! | `/maud/v0110-buttons` | `IconButton::badge`, `::description`, `::pressed`; `Button::disabled` on a link; `MenuItem::checked` |

use aba_kit::ui::{ActionMenu, Button, Icon, IconButton, MenuItem};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0110-buttons",
    title: "Count badge, link face, a link that is off",
    about: "0.11.0: the maud twins of the count badge, the link face, a disabled link button and a menu choice.",
    body: buttons_page,
}];

fn buttons_page(ctx: &Ctx) -> Markup {
    let badges = html! {
        div class="btn-row" {
            (IconButton::new(Icon::Image, "Make a picture").badge(ctx.lang, 3)
                .description("Hold for the settings.").render())
            (IconButton::new(Icon::Image, "Pictures").badge(ctx.lang, 250).render())
            (IconButton::new(Icon::Heart, "Favourite").pressed(true).render())
        }
    };
    let face = html! {
        (Button::new("Centre of mass l SP of a long calculation").primary().big().href("#one")
            .label_markup(html! {
                "Centre of mass l" sub { "SP" }
                " of a long calculation with a name that does not fit on one line of a small phone"
            })
            .render())
    };
    let off = html! {
        div class="btn-row" {
            (Button::new("Next").primary().href("#two").disabled().render())
            (Button::new("Previous").href("#three").render())
        }
    };
    let menu = html! {
        div class="btn-row" {
            (ActionMenu::new(ctx.lang)
                .at_start()
                .item(MenuItem::link("By name", "#name").checked(true))
                .item(MenuItem::link("By date", "#date").checked(false))
                .render())
        }
    };
    html! {
        (state("maud-badge", badges))
        (state("maud-face", face))
        (state("maud-off", off))
        (state("maud-choices", menu))
    }
}

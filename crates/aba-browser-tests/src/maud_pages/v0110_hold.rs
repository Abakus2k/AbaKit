//! The maud gallery's page of the large size and the rehearsal look (0.11.0), served at
//! `/maud/<slug>`: what a server-rendered page has of the held button's two new looks. Invented
//! labels.
//!
//! | Page | Twins (0.11.0) |
//! |---|---|
//! | `/maud/v0110-hold` | `Button::huge` and `Button::practice` |

use aba_kit::ui::{Button, ButtonKind};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0110-hold",
    title: "Huge and practice buttons",
    about: "0.11.0: the maud twins of the largest button size and the rehearsal look.",
    body: buttons_page,
}];

fn buttons_page(_: &Ctx) -> Markup {
    let huge = html! {
        (Button::new("Open the gate").kind(ButtonKind::Danger).huge().render())
    };
    let practice = html! {
        div class="practice-area" {
            (Button::new("Practice: start").practice().render())
            (Button::new("Practice, huge").practice().huge().render())
        }
    };
    html! {
        (state("maud-huge", huge))
        (state("maud-practice", practice))
    }
}

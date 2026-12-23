//! The maud gallery's page of `widest_of` and of the fixed QR code, served at `/maud/<slug>`.
//! Each word is drawn in a row of its own, so a test compares what they take. Invented words.
//!
//! | Page | Twins |
//! |---|---|
//! | `/maud/v0120-words` | `Badge::widest_of`, `Button::widest_of`, `QrCode::size` |

use aba_kit::ui::{Badge, Button, QrCode};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0120-words",
    title: "Kept size of words and codes",
    about: "widest_of on the maud badge and button, and a QR code of a fixed size.",
    body: words_page,
}];

fn words_page(ctx: &Ctx) -> Markup {
    let badges = html! {
        @for word in ["ok", "warning"] {
            div class="badges" { (Badge::new(word).widest_of(["ok", "caution", "warning"]).render()) }
        }
    };
    let buttons = html! {
        @for word in ["Copy", "Copied"] {
            div class="btn-row" { (Button::new(word).widest_of(["Copy", "Copied"]).render()) }
        }
    };
    let codes = html! {
        (QrCode::new(ctx.lang, "The place", "a.b/c").size(224.0).hide_text().render())
        (QrCode::new(ctx.lang, "No place yet", "").size(224.0).hide_text().render())
    };
    html! {
        (state("maud-badges", badges))
        (state("maud-buttons", buttons))
        (state("maud-codes", codes))
    }
}

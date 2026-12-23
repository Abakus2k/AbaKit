//! The maud gallery's page of the notice over the page (0.12.0), served at `/maud/v0120-over`.

use aba_kit::ui::{Button, Notice, NoticeKind, NoticeSize};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0120-over",
    title: "Notice over the page",
    about: "0.12.0: a server's notice that lies over the page and moves nothing.",
    body: over_page,
}];

fn over_page(_ctx: &Ctx) -> Markup {
    let seen = Button::new("Seen").href("/maud").render();
    html! {
        (state("over", html! {
            p id="over-below" { "The page goes on under it." }
            (Notice::new(NoticeKind::Error, "The gate is falling.")
                .title("Take cover")
                .size(NoticeSize::Big)
                .actions(seen)
                .over())
        }))
    }
}

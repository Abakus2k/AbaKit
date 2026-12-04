//! Owner: flows (the 0.5.0 wave; docs/conventions.md, section 13). The maud gallery's pages of
//! this worker's new twins (message pages, load view, offline note, settings sections and their maud twins, app frame, editor frame, image picker), served at `/maud/<slug>` next to the pages of
//! `maud_pages.rs`. A page is a [`Page`](super::Page) whose body builds its states with
//! [`state`](super::state) from the [`Ctx`](super::Ctx) (language, look, posted values); a slug is
//! unique across every file (start it with something of your own, `/maud/<slug>`).
//!
//! | Page | Twins |
//! |---|---|
//! | `/maud/flows-messages` | the message page's second way out, a start page without a way out, more than one sentence, another icon |
//! | `/maud/flows-settings` | `settings_section` and `theme_section` (the picker posts to `/aba/theme` and comes back here) |

use aba_kit::ui::{Icon, MessageKind, MessagePage, settings_section, theme_section};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// This worker's pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[
    Page {
        slug: "flows-messages",
        title: "Message pages (0.5)",
        about: "A second way out, a start page without one, more than one sentence, another icon.",
        body: messages_page,
    },
    Page {
        slug: "flows-settings",
        title: "Settings sections",
        about: "A settings section and the theme section, which posts to /aba/theme and comes back.",
        body: settings_page,
    },
];

fn messages_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    html! {
        (state("message-secondary", MessagePage::new(lang, MessageKind::NoAccess)
            .secondary("/maud", "Back to the gallery")
            .render()))
        (state("message-no-home-extra", MessagePage::new(lang, MessageKind::NotFound)
            .icon(Icon::Info)
            .title("Personal data is off")
            .text("This server keeps no personal data.")
            .extra(html! { p class="hint" { "The app on the phone keeps every entry. The server shows the plans again once it may hold them." } })
            .no_home()
            .render()))
        (state("message-no-home-secondary", MessagePage::new(lang, MessageKind::NotFound)
            .title("Nothing planned")
            .text("There is no plan for today.")
            .no_home()
            .secondary("/maud", "All pages")
            .render()))
    }
}

fn settings_page(ctx: &Ctx) -> Markup {
    // The picker comes back to this page in the same language.
    let back = format!("{}?lang={}", ctx.path, ctx.lang.code());
    html! {
        (state("settings-section", settings_section("Sync", html! {
            p { "Every device keeps its own copy. A very long word stays inside the box: Datenabgleichseinstellungsübersichtsseite." }
        })))
        (state("theme-section", theme_section(ctx.lang, &back, ctx.look)))
    }
}

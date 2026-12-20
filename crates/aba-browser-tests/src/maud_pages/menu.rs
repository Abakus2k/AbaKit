//! The maud gallery's pages of 0.9.0: the buttons that open something, the icon link and the file
//! picker (`/maud/buttons-v090`) and the action menu as a native `details` (`/maud/menu`), served
//! at `/maud/<slug>` next to the pages of `maud_pages.rs`.
//!
//! | Page | Twins (0.9.0) |
//! |---|---|
//! | `/maud/buttons-v090` | `Button` and `IconButton` with `expanded` and `haspopup`, `IconLinkButton`, `FilePicker` |
//! | `/maud/menu` | `ActionMenu`: at the end and at the start of a row, with a link, a posting button, a disabled entry |

use aba_kit::ui::{
    ActionMenu, Button, ButtonKind, CameraSide, FilePicker, Haspopup, Icon, IconButton,
    IconLinkButton, MenuItem, Row, card_head_level, rows,
};
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[
    Page {
        slug: "buttons-v090",
        title: "Buttons that open something, icon link, file picker",
        about: "0.9.0: `expanded` and `haspopup` on a button, an icon-only link, a button that picks a file.",
        body: buttons_page,
    },
    Page {
        slug: "menu",
        title: "Action menu",
        about: "0.9.0: a menu of links and one-button forms in a native details, no script.",
        body: menu_page,
    },
];

fn buttons_page(ctx: &Ctx) -> Markup {
    let _ = ctx;
    html! {
        (state("button-expanded", html! {
            div class="btn-row" {
                (Button::new("Add").haspopup(Haspopup::Dialog).expanded(false))
                (Button::new("Options").haspopup(Haspopup::Menu).expanded(true))
                (Button::new("Filters").expanded(true))
            }
        }))
        (state("icon-button-menu", html! {
            div class="btn-row" {
                (IconButton::new(Icon::DotsVertical, "More actions").haspopup(Haspopup::Menu).expanded(false))
            }
        }))
        (state("icon-links", html! {
            div class="btn-row" {
                (IconLinkButton::new(Icon::Back, "All recipes", "/maud/buttons-v090#back"))
                (IconLinkButton::new(Icon::Plus, "New recipe", "/maud/buttons-v090#new"))
            }
        }))
        (state("file-pickers", html! {
            div class="btn-row" {
                (FilePicker::new("Choose an audio file").icon(Icon::SoundFile).accept("audio/*").name("clip"))
                (FilePicker::new("Take a photo").icon(Icon::Camera).accept("image/*")
                    .capture(CameraSide::Environment).multiple().kind(ButtonKind::Primary).name("photo"))
                (FilePicker::new("Busy").disabled())
            }
        }))
        (state("file-picker-default", html! {
            div class="btn-row" { (FilePicker::new("Choose a file")) }
        }))
    }
}

fn menu_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let soup = |label: &str| {
        ActionMenu::new(lang)
            .trigger_label(label)
            .item(MenuItem::link("Edit", "/maud/menu#edit").icon(Icon::Edit))
            .item(
                // The posted values come back on the forms page, listed.
                MenuItem::post("Delete", "/maud/forms")
                    .hidden("deleted", "tomato-soup")
                    .icon(Icon::Trash)
                    .danger(),
            )
            .item(MenuItem::post("Archive", "/maud/forms").disabled())
            .item(MenuItem::link("Share", "/maud/menu#share").disabled())
    };
    html! {
        (state("menu-end", html! {
            (card_head_level(3, "Tomato soup", soup("More actions for Tomato soup")))
        }))
        (state("menu-start", html! {
            div class="btn-row" {
                (soup("More actions at the start").at_start())
                span { "A menu at the start of its row" }
            }
        }))
        (state("menu-default-name", html! {
            (ActionMenu::new(lang).item(MenuItem::link("Edit", "/maud/menu#edit")))
        }))
        (state("menu-in-rows", html! {
            (rows([
                Row::titled("Tomato soup").link("/maud/menu#row").actions(soup("More actions for Tomato soup row")),
                Row::titled("Pea soup").link("/maud/menu#row").actions(soup("More actions for Pea soup row")),
                Row::titled("Onion soup").link("/maud/menu#row").actions(soup("More actions for Onion soup row")),
            ]))
        }))
        (state("menu-last", html! {
            p { "The last state of the page." }
            (soup("Menu at the bottom"))
        }))
    }
}

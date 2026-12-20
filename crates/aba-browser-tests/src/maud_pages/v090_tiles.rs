//! The maud gallery's page of the 0.9.0 avatars, cards with a cover, key and value list and row
//! end icon, served at `/maud/<slug>` next to the pages of `maud_pages.rs`. The states have the
//! names of the Leptos page (`/widgets/avatar-faces` and the others), so a test can open both and
//! compare what they draw.
//!
//! | Page | Twins (0.9.0) |
//! |---|---|
//! | `/maud/v090-tiles` | `Avatar` (small sizes, lazy), `AvatarStack`, `CoverTile`, `key_value_list`, `Row::end_icon` |

use aba_kit::ui::{
    Avatar, AvatarSize, AvatarStack, BadgeKind, CoverTile, Icon, Row, badge, card_head,
    cover_tiles, key_value_list, rows,
};
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v090-tiles",
    title: "Avatars, cards with a cover, key and value, row end icon",
    about: "0.9.0: the maud twins of the avatar sizes, the stack, CoverTile, KeyValueList and Row end_icon.",
    body: tiles_page,
}];

/// A picture that loads: an inline SVG as a `data:` URL, 4:3.
const PICTURE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='240' viewBox='0 0 320 240'%3E%3Crect width='320' height='240' fill='%23c9d8c5'/%3E%3Ccircle cx='160' cy='120' r='64' fill='%23d98f2b'/%3E%3C/svg%3E";

fn tiles_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let pairs = [
        ("Strength", "12"),
        ("Agility", "15"),
        ("Wits", "9"),
        ("Home", "A village called Kelm-on-the-Water"),
        ("Gold", "1.234,50 \u{20ac}"),
    ];
    html! {
        (state("avatar-small-sizes", html! {
            div class="gallery-row" {
                (Avatar::new("Kai Muster").size(AvatarSize::XSmall))
                (Avatar::new("Kai Muster").size(AvatarSize::Small))
                (Avatar::new("Kai Muster").size(AvatarSize::Compact))
                (Avatar::new("Kai Muster"))
                (Avatar::new("Kai Muster").src(PICTURE).size(AvatarSize::XSmall))
                (Avatar::new("Kai Muster").src(PICTURE).size(AvatarSize::Compact).lazy())
            }
        }))
        (state("avatar-stack", html! {
            div class="gallery-row" {
                (AvatarStack::new(lang)
                    .label("Anna, Ben and 2 more")
                    .size(AvatarSize::Small)
                    .face(Avatar::new("Anna").size(AvatarSize::Small).decorative())
                    .face(Avatar::new("Ben").src(PICTURE).size(AvatarSize::Small).decorative())
                    .more(2))
                (AvatarStack::new(lang)
                    .face(Avatar::new("Anna"))
                    .face(Avatar::new("Ben"))
                    .face(Avatar::new("Cem")))
            }
        }))
        (state("cover-tiles", html! {
            (cover_tiles([
                CoverTile::new(
                    "Mira",
                    "#mira",
                    Avatar::new("Mira").src(PICTURE).size(AvatarSize::Fill).decorative().lazy(),
                )
                .about("Ranger of the north road")
                .badges(html! {
                    (badge(BadgeKind::Neutral, None, "Elf"))
                    (badge(BadgeKind::Ok, None, "Level 3"))
                    (badge(BadgeKind::Warn, None, "Wounded"))
                }),
                CoverTile::new(
                    "Lou Beispiel with a rather long name",
                    "#lou",
                    Avatar::new("Lou Beispiel").size(AvatarSize::Fill).decorative(),
                )
                .about("Initials on the cover"),
            ]))
        }))
        (state("key-value-one", html! { (key_value_list(pairs, 1)) }))
        (state("key-value-columns-3", html! { (key_value_list(pairs, 3)) }))
        (state("key-value-in-a-card", html! {
            section class="card" {
                (card_head("Details", html! {}))
                (key_value_list(pairs, 2))
            }
        }))
        (state("row-end-icon", html! {
            (rows([
                Row::titled("Tomato")
                    .meta("Liked")
                    .link("#tomato")
                    .tone(BadgeKind::Ok)
                    .end_icon(Icon::Heart, "Liked"),
                Row::new("Olive", "3 g").link("#olive").end_icon(Icon::Minus, "Not wanted"),
                Row::titled("A row with a long name that has to wrap onto a second line at a small width")
                    .link("#long")
                    .end_icon(Icon::Heart, "Liked"),
            ]))
        }))
    }
}

//! The maud gallery's page of the upright covers of 0.11.0, served at `/maud/v0110-pictures`. The
//! state has the name of the Leptos page (`/widgets/portrait-covers`), so a test can open both and
//! compare what they draw.

use aba_kit::ui::{
    Avatar, AvatarSize, CoverShape, CoverTile, Picture, PictureStrip, cover_tiles_shaped,
};
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0110-pictures",
    title: "Upright covers, a picture strip",
    about: "0.11.0: the maud twin of CoverTiles with an upright shape, and a PictureStrip of files the server has.",
    body: pictures_page,
}];

/// An upright picture, 2:3.
const UPRIGHT: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='600' height='900' viewBox='0 0 600 900'%3E%3Crect width='600' height='900' fill='%23b7c7e0'/%3E%3Ccircle cx='300' cy='200' r='100' fill='%23e0a878'/%3E%3C/svg%3E";

fn pictures_page(ctx: &Ctx) -> Markup {
    html! {
        (state("portraits", html! {
            (cover_tiles_shaped(CoverShape::Portrait, Some("People"), [
                CoverTile::new(
                    "Ada Example",
                    "#ada",
                    Avatar::new("Ada Example").src(UPRIGHT).size(AvatarSize::Fill).decorative(),
                )
                .about("An upright picture"),
                CoverTile::new(
                    "Cleo",
                    "#cleo",
                    Avatar::new("Cleo").size(AvatarSize::Fill).decorative(),
                ),
            ]))
        }))
        (state("strip", html! {
            (PictureStrip::new(ctx.lang, "Two pictures", [
                Picture::new(UPRIGHT, "A tower").full("/icon.svg?one"),
                Picture::new(UPRIGHT, "The tower again").full("/icon.svg?two"),
                Picture::new("/icon.svg?three", "The mark"),
            ]))
        }))
    }
}

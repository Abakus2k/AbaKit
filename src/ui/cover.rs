//! Cards with a cover and the key and value list (0.9.0): the twins of aba-ui's `CoverTiles`,
//! `CoverTile` and `KeyValueList` (docs/markup-contract.md, section 5e; fixtures
//! `widgets/cover-tile` and `widgets/key-value*`).
//!
//! A server-rendered page cannot write the app's `tint` (it is a CSSOM colour; the CSP forbids a
//! `style` attribute): a page that wants a colour behind the cover styles it in its own
//! stylesheet.

pub use aba_core::picture::CoverShape;
use maud::{Markup, Render, html};

use super::util::{class_list, rendered};

/// One card of [`cover_tiles`]: a link with a cover (a portrait, a photo, an
/// [`Avatar`](super::Avatar) at `AvatarSize::Fill`), a title, a short line and a row of badges.
///
/// ```
/// use aba_kit::ui::{CoverTile, cover_tiles};
/// use maud::html;
///
/// let grid = cover_tiles([CoverTile::new("Mira", "/cards/7", html! { "cover" }).about("Ranger")]);
/// let grid = grid.into_string();
/// assert!(grid.starts_with(r#"<ul class="tiles covers"><li><a class="tile with-cover" href="/cards/7">"#));
/// assert!(grid.contains(r#"<span class="tile-about">Ranger</span>"#));
/// ```
#[derive(Debug, Clone)]
pub struct CoverTile {
    title: Markup,
    href: String,
    cover: Markup,
    about: Option<Markup>,
    badges: Option<Markup>,
}

impl CoverTile {
    /// A card with `title` that leads to `href`, with `cover` on top. The card's name is the
    /// title, so give the cover no name of its own (a decorative avatar, an empty `alt`).
    pub fn new(title: impl Render, href: impl Into<String>, cover: impl Render) -> CoverTile {
        CoverTile {
            title: rendered(title),
            href: href.into(),
            cover: rendered(cover),
            about: None,
            badges: None,
        }
    }

    /// The short line under the title.
    pub fn about(mut self, about: impl Render) -> CoverTile {
        self.about = Some(rendered(about));
        self
    }

    /// The card's badges ([`badge`](super::badge) spans, not a `div.badges`: the card is a link).
    pub fn badges(mut self, badges: impl Render) -> CoverTile {
        self.badges = Some(rendered(badges));
        self
    }
}

/// A grid of cards with a cover (`ul.tiles.covers > li > a.tile.with-cover`): a library of
/// portraits or photos, two across a phone.
pub fn cover_tiles(items: impl IntoIterator<Item = CoverTile>) -> Markup {
    tiles_list(CoverShape::Square, None, items)
}

/// [`cover_tiles`] with the covers' shape and, when there is one, a name for the list (0.11.0):
/// `CoverShape::Portrait` for upright covers that show the whole picture. Twin of aba-ui's
/// `CoverTiles` with `shape`.
///
/// ```
/// use aba_kit::ui::{CoverShape, CoverTile, cover_tiles_shaped};
/// use maud::html;
///
/// let grid = cover_tiles_shaped(
///     CoverShape::Portrait,
///     None,
///     [CoverTile::new("Mira", "/cards/7", html! { "cover" })],
/// );
/// assert!(grid.into_string().starts_with(r#"<ul class="tiles covers portrait-covers">"#));
/// ```
pub fn cover_tiles_shaped(
    shape: CoverShape,
    label: Option<&str>,
    items: impl IntoIterator<Item = CoverTile>,
) -> Markup {
    tiles_list(shape, label.map(str::to_string), items)
}

/// [`cover_tiles`] with a name for the list (`aria-label`, 0.9.0): what a screen reader says when
/// it comes to the grid ("Library"). Twin of aba-ui's `CoverTiles` with `label`.
///
/// ```
/// use aba_kit::ui::{CoverTile, cover_tiles_labelled};
/// use maud::html;
///
/// let grid = cover_tiles_labelled("Library", [CoverTile::new("Mira", "/cards/7", html! { "cover" })]);
/// assert!(grid.into_string().starts_with(r#"<ul class="tiles covers" aria-label="Library">"#));
/// ```
pub fn cover_tiles_labelled(
    label: impl Into<String>,
    items: impl IntoIterator<Item = CoverTile>,
) -> Markup {
    tiles_list(CoverShape::Square, Some(label.into()), items)
}

fn tiles_list(
    shape: CoverShape,
    label: Option<String>,
    items: impl IntoIterator<Item = CoverTile>,
) -> Markup {
    html! {
        ul class=(shape.class()) aria-label=[label] {
            @for tile in items {
                li {
                    a class="tile with-cover" href=(tile.href) {
                        span class="tile-cover" { (tile.cover) }
                        span class="tile-body" {
                            span class="tile-name" { (tile.title) }
                            @if let Some(about) = &tile.about { span class="tile-about" { (about) } }
                            @if let Some(badges) = &tile.badges { span class="tile-badges" { (badges) } }
                        }
                    }
                }
            }
        }
    }
}

/// A list of label and value pairs (`dl.kv > div > dt + dd`), the facts of a detail page. With
/// `columns` of 2 to 4 (`.cols-2` to `.cols-4`) the pairs form a grid that shows fewer columns on
/// a narrow screen; 0 or 1 is the plain list.
///
/// ```
/// use aba_kit::ui::key_value_list;
///
/// let list = key_value_list([("Age", "34"), ("Home", "Kelm")], 1).into_string();
/// assert_eq!(
///     list,
///     r#"<dl class="kv"><div><dt>Age</dt><dd>34</dd></div><div><dt>Home</dt><dd>Kelm</dd></div></dl>"#
/// );
/// ```
pub fn key_value_list<L: Render, V: Render>(
    items: impl IntoIterator<Item = (L, V)>,
    columns: u8,
) -> Markup {
    let class = class_list(
        "kv",
        &[match columns {
            0 | 1 => None,
            2 => Some("cols-2"),
            3 => Some("cols-3"),
            _ => Some("cols-4"),
        }],
    );
    html! {
        dl class=(class) {
            @for (label, value) in items {
                div { dt { (label) } dd { (value) } }
            }
        }
    }
}

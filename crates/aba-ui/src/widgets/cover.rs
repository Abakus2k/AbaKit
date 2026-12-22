//! A grid of cards that each have a cover, and a list of label and value pairs (0.9.0).
//!
//! Markup: docs/markup-contract.md, section 5e:
//!
//! - [`CoverTiles`] and [`CoverTile`]: `ul.tiles.covers > li > a.tile.with-cover (span.tile-cover +
//!   span.tile-body (span.tile-name + span.tile-about? + span.tile-badges?))`; fixture
//!   `widgets/cover-tile`. The maud twin is `aba_kit::ui::cover_tiles` with `CoverTile`.
//! - [`KeyValueList`]: the kit's own `dl.kv > div > dt + dd` (the look the apps write by hand
//!   since 0.3), with `.cols-2` to `.cols-4` for a grid of pairs; fixtures `widgets/key-value`,
//!   `widgets/key-value-columns`. The maud twin is `aba_kit::ui::key_value_list`.

use leptos::prelude::*;

pub use aba_core::picture::CoverShape;

use super::common::{class_attr, join_class};
use crate::util::in_browser;

/// A grid of [`CoverTile`]s: two cards across a phone, more on a wider window. With
/// `shape=CoverShape::Portrait` the covers are upright (2:3) and show the whole picture.
///
/// ```ignore
/// <CoverTiles label="Library">
///     <CoverTile href="/cards/7" title="Mira" about="Ranger"
///         cover=|| view! { <Avatar name="Mira" src="/img/7.png" size=AvatarSize::Fill
///             decorative=true lazy=true /> }
///         badges=|| view! { <Badge>"Elf"</Badge> <Badge>"Level 3"</Badge> } />
/// </CoverTiles>
/// ```
#[component]
pub fn CoverTiles(
    /// Names the list for a screen reader.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// The shape of the covers (0.11.0): square (the default) or upright, for portraits.
    #[prop(optional)]
    shape: CoverShape,
    children: Children,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <ul class=class_attr(shape.class(), class) aria-label=move || label.get()>
            {children()}
        </ul>
    }
}

/// One card of [`CoverTiles`]: a link with a cover (a portrait, a photo), a title, a short line
/// and a row of badges. The whole card is the one target.
#[component]
pub fn CoverTile(
    /// Where the card leads.
    #[prop(into)]
    href: Signal<String>,
    #[prop(into)] title: Signal<String>,
    /// The short line under the title.
    #[prop(optional, into)]
    about: MaybeProp<String>,
    /// The picture: an [`Avatar`](crate::Avatar) at `AvatarSize::Fill` or an
    /// [`ImageWithFallback`](crate::ImageWithFallback) with `fill`, both lazy for a long grid.
    /// The card's name is the title, so give the picture no name of its own (`decorative=true`,
    /// `alt=""`): a link that says the name twice is read twice.
    #[prop(into)]
    cover: ViewFn,
    /// The card's badges (up to six fit a phone's card): [`Badge`](crate::Badge)s, not
    /// [`Badges`](crate::Badges), because the card is a link and a `div` does not belong in one.
    #[prop(optional, into)]
    badges: Option<ViewFn>,
    /// The app's own colour behind the cover (`#7a3e9d`), set through CSSOM (never a `style`
    /// attribute: the CSP): it shows while the picture loads and around one that does not fill
    /// the frame. Not written on the host.
    #[prop(optional, into)]
    tint: MaybeProp<String>,
) -> impl IntoView {
    let background = move || tint.get().filter(|_| in_browser());
    view! {
        <li>
            <a class="tile with-cover" href=move || href.get()>
                <span class="tile-cover" style:background-color=background>
                    {cover.run()}
                </span>
                <span class="tile-body">
                    <span class="tile-name">{move || title.get()}</span>
                    {move || about.get().map(|line| view! { <span class="tile-about">{line}</span> })}
                    {badges
                        .as_ref()
                        .map(|badges| view! { <span class="tile-badges">{badges.run()}</span> })}
                </span>
            </a>
        </li>
    }
}

/// The class of a [`KeyValueList`] with at most `columns` columns: 1 to 4 (more is 4).
fn columns_class(columns: u8) -> &'static str {
    match columns {
        2 => "kv cols-2",
        3 => "kv cols-3",
        0 | 1 => "kv",
        _ => "kv cols-4",
    }
}

/// A list of label and value pairs (a definition list): the facts of a detail page. Several
/// columns make a grid of pairs that gives way to fewer columns on a narrow screen.
///
/// ```ignore
/// <KeyValueList items=vec![("Age".to_string(), "34".to_string()),
///                          ("Home".to_string(), "Kelm".to_string())] />
/// <KeyValueList items=stats columns=3 />
/// ```
#[component]
pub fn KeyValueList(
    /// The pairs, label first, in the order they show.
    #[prop(into)]
    items: Signal<Vec<(String, String)>>,
    /// At most this many pairs side by side: 1 (the default), 2, 3 or 4. A pair keeps at least
    /// 12 rem, so a narrow screen shows fewer.
    #[prop(optional)]
    columns: u8,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let own = columns_class(columns);
    view! {
        <dl class=move || join_class(own, class.get())>
            {move || {
                items
                    .get()
                    .into_iter()
                    .map(|(label, value)| view! { <div><dt>{label}</dt><dd>{value}</dd></div> })
                    .collect_view()
            }}
        </dl>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_columns_are_one_to_four() {
        assert_eq!(columns_class(0), "kv");
        assert_eq!(columns_class(1), "kv");
        assert_eq!(columns_class(2), "kv cols-2");
        assert_eq!(columns_class(4), "kv cols-4");
        assert_eq!(columns_class(9), "kv cols-4");
    }
}

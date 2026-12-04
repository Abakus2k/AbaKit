//! Owner: W2. A card's head (heading plus a link or badge), a list of rows (name left, numbers
//! right) and a grid of tiles.
//!
//! Markup: docs/markup-contract.md, section 2 (CardHead, RowList, Tiles):
//!
//! - [`CardHead`]: `div.card-head > h2 + the aside`. The heading wraps; the aside keeps its width.
//! - [`RowList`] and [`Row`]: `ul.rows > li.row > div.row-main (span.row-title + span.row-meta?) +
//!   span.row-value`; the numbers are tabular and on the right.
//! - [`Tiles`] and [`Tile`]: `ul.tiles > li > a.tile (span.tile-name + span.tile-about)`; a
//!   tile that is not there yet is a `span.tile.planned`, not a link.

use leptos::prelude::*;

use super::common::class_attr;

/// A card's head: the heading on the left and what stands beside it (a link, a badge) on the
/// right.
///
/// ```ignore
/// <CardHead title="Today"><a href="/tasks">"All"</a></CardHead>
/// <CardHead title="Sets" level=3 />
/// ```
#[component]
pub fn CardHead(
    #[prop(into)] title: Signal<String>,
    /// The heading's level: 2 (the default) or 3.
    #[prop(default = 2)]
    level: u8,
    /// The heading's `id`, for a `section` that names itself by it (`aria-labelledby`).
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Beside the heading.
    #[prop(optional)]
    children: Option<Children>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let heading = if level == 3 {
        view! {
            <h3 id=move || id.get()>{move || title.get()}</h3>
        }
        .into_any()
    } else {
        view! {
            <h2 id=move || id.get()>{move || title.get()}</h2>
        }
        .into_any()
    };
    view! {
        <div class=class_attr("card-head", class)>{heading} {children.map(|children| children())}</div>
    }
}

/// A list of rows: a name on the left (and a second line), a number on the right. The rows are
/// [`Row`]s.
///
/// ```ignore
/// <RowList label="Exercises">
///     <Row title="Push-ups" meta="3 sets" value="45" />
///     <Row title="Plank" value="2:00" />
/// </RowList>
/// ```
#[component]
pub fn RowList(
    /// Names the list for a screen reader.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    children: Children,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <ul class=class_attr("rows", class) aria-label=move || label.get()>
            {children()}
        </ul>
    }
}

/// One row of a [`RowList`].
#[component]
pub fn Row(
    #[prop(into)] title: Signal<String>,
    /// A second, quieter line under the title.
    #[prop(optional, into)]
    meta: MaybeProp<String>,
    /// The number (or short text) on the right; one too long to stand beside the title goes
    /// onto a line of its own under it.
    #[prop(optional, into)]
    value: MaybeProp<String>,
    /// Makes the title a link.
    #[prop(optional, into)]
    href: MaybeProp<String>,
    /// More at the end of the row (a button).
    #[prop(optional)]
    children: Option<Children>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <li class=class_attr("row", class)>
            <div class="row-main">
                <span class="row-title">
                    {move || match href.get() {
                        Some(href) => view! { <a href=href>{title.get()}</a> }.into_any(),
                        None => title.get().into_any(),
                    }}
                </span>
                {move || meta.get().map(|line| view! { <span class="row-meta">{line}</span> })}
            </div>
            {move || value.get().map(|text| view! { <span class="row-value">{text}</span> })}
            {children.map(|children| children())}
        </li>
    }
}

/// A grid of tiles: a name and a line each, a link to a place. The tiles are [`Tile`]s.
///
/// ```ignore
/// <Tiles label="Apps">
///     <Tile name="Day" about="Tasks and goals" href="/day" />
///     <Tile name="Books" about="Planned" planned=true />
/// </Tiles>
/// ```
#[component]
pub fn Tiles(
    /// Names the list for a screen reader.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    children: Children,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <ul class=class_attr("tiles", class) aria-label=move || label.get()>
            {children()}
        </ul>
    }
}

/// One tile of [`Tiles`]: a link, or with `planned` (or without an `href`) a tile that is not a
/// link yet.
#[component]
pub fn Tile(
    #[prop(into)] name: Signal<String>,
    #[prop(optional, into)] about: MaybeProp<String>,
    #[prop(optional, into)] href: MaybeProp<String>,
    /// Not there yet: shown, not a link.
    #[prop(optional)]
    planned: bool,
) -> impl IntoView {
    let inside = move || {
        view! {
            <span class="tile-name">{move || name.get()}</span>
            {move || about.get().map(|line| view! { <span class="tile-about">{line}</span> })}
        }
    };
    view! {
        <li>
            {move || match href.get() {
                Some(href) if !planned => {
                    view! {
                        <a class="tile" href=href>
                            {inside()}
                        </a>
                    }
                        .into_any()
                }
                _ => {
                    view! { <span class="tile planned">{inside()}</span> }.into_any()
                }
            }}
        </li>
    }
}

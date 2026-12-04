//! The building blocks of a page's cards and lists (markup contract, section 2): card head, row
//! list, tiles, badge, static chips and disclosure.

use aba_core::Icon;
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::{class_list, rendered};

// ---- card head --------------------------------------------------------------------------------

/// The heading of a card (an `h2`) and what stands beside it: a link, a badge, a count
/// (`div.card-head`). The heading wraps, the aside keeps its width.
///
/// ```
/// use aba_kit::ui::card_head;
/// use maud::html;
///
/// let head = card_head("Today", html! { a href="/tasks" { "All" } }).into_string();
/// assert_eq!(head, r#"<div class="card-head"><h2>Today</h2><a href="/tasks">All</a></div>"#);
/// ```
pub fn card_head(heading: impl Render, aside: impl Render) -> Markup {
    card_head_level(2, heading, aside)
}

/// [`card_head`] with another heading level (2 to 6; anything else is 2): a card inside a
/// section that has its own `h2` uses 3.
pub fn card_head_level(level: u8, heading: impl Render, aside: impl Render) -> Markup {
    let heading = rendered(heading);
    html! {
        div class="card-head" {
            @match level {
                3 => { h3 { (heading) } }
                4 => { h4 { (heading) } }
                5 => { h5 { (heading) } }
                6 => { h6 { (heading) } }
                _ => { h2 { (heading) } }
            }
            (aside)
        }
    }
}

// ---- row list ---------------------------------------------------------------------------------

/// One row of a [`rows`] list: a name (and a second line) on the left, a number on the right.
#[derive(Debug, Clone)]
pub struct Row {
    title: Markup,
    meta: Option<Markup>,
    value: Markup,
}

impl Row {
    /// A row with a `title` and a `value` (shown right, in tabular numbers; a value too long to
    /// stand beside the title goes onto a line of its own under it).
    pub fn new(title: impl Render, value: impl Render) -> Row {
        Row {
            title: rendered(title),
            meta: None,
            value: rendered(value),
        }
    }

    /// A second, quieter line under the title.
    pub fn meta(mut self, meta: impl Render) -> Row {
        self.meta = Some(rendered(meta));
        self
    }
}

/// A list of rows (`ul.rows > li.row`): the set of an exercise, a line of a plan, a total.
///
/// ```
/// use aba_kit::ui::{Row, rows};
///
/// let list = rows([Row::new("Push-ups", "45").meta("3 sets"), Row::new("Plank", "2:00")]);
/// let list = list.into_string();
/// assert!(list.starts_with(r#"<ul class="rows"><li class="row"><div class="row-main">"#));
/// assert!(list.contains(r#"<span class="row-value">2:00</span>"#));
/// ```
pub fn rows(items: impl IntoIterator<Item = Row>) -> Markup {
    html! {
        ul class="rows" {
            @for row in items {
                li class="row" {
                    div class="row-main" {
                        span class="row-title" { (row.title) }
                        @if let Some(meta) = &row.meta { span class="row-meta" { (meta) } }
                    }
                    span class="row-value" { (row.value) }
                }
            }
        }
    }
}

// ---- tiles ------------------------------------------------------------------------------------

/// One tile of [`tiles`]: a link with a name and a line, or a planned one that leads nowhere.
#[derive(Debug, Clone)]
pub struct Tile {
    name: String,
    about: Option<String>,
    href: Option<String>,
}

impl Tile {
    /// A tile that links to `href`.
    pub fn link(name: impl Into<String>, href: impl Into<String>) -> Tile {
        Tile {
            name: name.into(),
            about: None,
            href: Some(href.into()),
        }
    }

    /// A planned tile: not a link (a `span`, so the keyboard and a screen reader skip it).
    pub fn planned(name: impl Into<String>) -> Tile {
        Tile {
            name: name.into(),
            about: None,
            href: None,
        }
    }

    /// The line under the name.
    pub fn about(mut self, about: impl Into<String>) -> Tile {
        self.about = Some(about.into());
        self
    }
}

/// A grid of tiles (`ul.tiles > li > a.tile`): the start page's services, a menu of areas.
///
/// ```
/// use aba_kit::ui::{Tile, tiles};
///
/// let grid = tiles([Tile::link("Day", "/day").about("Tasks and goals"), Tile::planned("Books")]);
/// let grid = grid.into_string();
/// assert!(grid.contains(r#"<a class="tile" href="/day">"#));
/// assert!(grid.contains(r#"<span class="tile planned"><span class="tile-name">Books</span></span>"#));
/// ```
pub fn tiles(items: impl IntoIterator<Item = Tile>) -> Markup {
    html! {
        ul class="tiles" {
            @for tile in items {
                @let inside = html! {
                    span class="tile-name" { (tile.name) }
                    @if let Some(about) = &tile.about { span class="tile-about" { (about) } }
                };
                li {
                    @if let Some(href) = &tile.href {
                        a class="tile" href=(href) { (inside) }
                    } @else {
                        span class="tile planned" { (inside) }
                    }
                }
            }
        }
    }
}

// ---- badge ------------------------------------------------------------------------------------

/// What a badge says about its subject.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BadgeKind {
    #[default]
    Neutral,
    Ok,
    Warn,
    Danger,
    Info,
}

impl BadgeKind {
    /// The class that follows `badge` (none for the neutral one).
    pub const fn class(self) -> Option<&'static str> {
        match self {
            BadgeKind::Neutral => None,
            BadgeKind::Ok => Some("ok"),
            BadgeKind::Warn => Some("warn"),
            BadgeKind::Danger => Some("danger"),
            BadgeKind::Info => Some("info"),
        }
    }
}

/// A short word in a pill (`span.badge`), with an optional icon before it. Colour is never the
/// only sign: the word says it too.
///
/// ```
/// use aba_kit::ui::{BadgeKind, Icon, badge};
///
/// assert_eq!(badge(BadgeKind::Neutral, None, "New").into_string(), r#"<span class="badge">New</span>"#);
/// let done = badge(BadgeKind::Ok, Some(Icon::Check), "Done").into_string();
/// assert!(done.starts_with(r#"<span class="badge ok"><svg"#) && done.ends_with("Done</span>"));
/// ```
pub fn badge(kind: BadgeKind, icon_before: Option<Icon>, text: impl Render) -> Markup {
    html! {
        span class=(class_list("badge", &[kind.class()])) {
            @if let Some(which) = icon_before { (icon(which)) " " }
            (text)
        }
    }
}

// ---- chips ------------------------------------------------------------------------------------

/// Chips that only show (`ul.chips > li.chip`): tags, ingredients. Chips that act are
/// [`link_chips`](super::link_chips), [`check_chips`](super::check_chips) and [`radio_chips`](super::radio_chips).
///
/// ```
/// use aba_kit::ui::chips;
///
/// assert_eq!(
///     chips(["Basil", "Thyme"]).into_string(),
///     r#"<ul class="chips"><li class="chip">Basil</li><li class="chip">Thyme</li></ul>"#
/// );
/// ```
pub fn chips<T: Render>(items: impl IntoIterator<Item = T>) -> Markup {
    html! {
        ul class="chips" {
            @for item in items { li class="chip" { (item) } }
        }
    }
}

// ---- disclosure -------------------------------------------------------------------------------

/// A disclosure (`details.disclosure`): a native `details`, so it opens with a click, Enter or
/// Space and a screen reader says expanded or collapsed, with no script. The body is in the page
/// in both states.
///
/// ```
/// use aba_kit::ui::disclosure;
/// use maud::html;
///
/// let closed = disclosure("Nutrition", false, html! { p { "Per serving." } }).into_string();
/// assert_eq!(
///     closed,
///     r#"<details class="disclosure"><summary>Nutrition</summary><div class="disclosure-body"><p>Per serving.</p></div></details>"#
/// );
/// let open = disclosure("Nutrition", true, html! {}).into_string();
/// assert!(open.starts_with(r#"<details class="disclosure" open>"#));
/// ```
pub fn disclosure(summary: impl Render, open: bool, body: impl Render) -> Markup {
    html! {
        details class="disclosure" open[open] {
            summary { (summary) }
            div class="disclosure-body" { (body) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_head_has_the_asked_level() {
        for (level, tag) in [(2, "h2"), (3, "h3"), (6, "h6"), (0, "h2"), (9, "h2")] {
            let html = card_head_level(level, "T", html! {}).into_string();
            assert!(
                html.contains(&format!("<{tag}>T</{tag}>")),
                "{level}: {html}"
            );
        }
    }

    #[test]
    fn a_row_without_a_second_line_has_no_meta() {
        let html = rows([Row::new("Plank", "2:00")]).into_string();
        assert!(!html.contains("row-meta"), "{html}");
    }

    #[test]
    fn an_empty_list_is_an_empty_list() {
        assert_eq!(rows([]).into_string(), r#"<ul class="rows"></ul>"#);
        assert_eq!(tiles([]).into_string(), r#"<ul class="tiles"></ul>"#);
    }

    #[test]
    fn a_planned_tile_is_not_a_link() {
        let html = tiles([Tile::planned("Books").about("Planned")]).into_string();
        assert!(!html.contains("<a ") && !html.contains("href"), "{html}");
    }

    #[test]
    fn the_texts_of_blocks_are_escaped() {
        let html = tiles([Tile::link("<b>", "/x?a=1&b=2")]).into_string();
        assert!(
            html.contains("&lt;b&gt;") && html.contains("a=1&amp;b=2"),
            "{html}"
        );
    }

    #[test]
    fn every_badge_kind_has_its_class() {
        for (kind, class) in [
            (BadgeKind::Ok, "badge ok"),
            (BadgeKind::Warn, "badge warn"),
            (BadgeKind::Danger, "badge danger"),
            (BadgeKind::Info, "badge info"),
        ] {
            assert!(badge(kind, None, "x").into_string().contains(class));
        }
    }
}

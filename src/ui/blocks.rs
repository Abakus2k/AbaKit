//! Owner: blocks (the 0.5.0 wave; docs/conventions.md, section 13). The building blocks of a
//! page's cards and lists (markup contract, section 2): card head, row list, tiles, static chips and
//! disclosure. The badge moved to `badge.rs` in 0.5.0 (its path `aba_kit::ui::badge` is the same).
//!
//! 0.5.0 (T50), the same as aba-ui's `Row` and `Disclosure`: a row without a value
//! ([`Row::titled`]), its actions ([`Row::actions`], `div.row-actions`) and a fold under it
//! ([`Row::below`], `div.row-below`; fixture `widgets/row-list-actions`), the current row
//! ([`Row::current`], `aria-current="step"`; `widgets/row-list-current`) and a quiet one
//! ([`Row::quiet`], `li.row.quiet`; `widgets/row-list-quiet`); a disclosure with a heading and an
//! id ([`Disclosure`]; `widgets/disclosure-heading`).

use maud::{Markup, Render, html};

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

/// One row of a [`rows`] list: a name (and a second line) on the left, a number on the right;
/// since 0.5.0 also the row's own buttons ([`Row::actions`]), a fold under it ([`Row::below`]),
/// the current row ([`Row::current`]) and a quiet one ([`Row::quiet`]).
#[derive(Debug, Clone)]
pub struct Row {
    title: Markup,
    meta: Option<Markup>,
    value: Option<Markup>,
    actions: Option<Markup>,
    below: Option<Markup>,
    current: bool,
    quiet: bool,
}

impl Row {
    /// A row with a `title` and a `value` (shown right, in tabular numbers; a value too long to
    /// stand beside the title goes onto a line of its own under it).
    pub fn new(title: impl Render, value: impl Render) -> Row {
        Row {
            value: Some(rendered(value)),
            ..Row::titled(title)
        }
    }

    /// A row with a `title` and no value on the right (no `span.row-value`): a task with its
    /// own buttons, a field with its fold (0.5.0). `Row::new(title, "")` keeps its empty value.
    pub fn titled(title: impl Render) -> Row {
        Row {
            title: rendered(title),
            meta: None,
            value: None,
            actions: None,
            below: None,
            current: false,
            quiet: false,
        }
    }

    /// A second, quieter line under the title.
    pub fn meta(mut self, meta: impl Render) -> Row {
        self.meta = Some(rendered(meta));
        self
    }

    /// The row's own buttons, links or one-button forms (`div.row-actions`, after the value):
    /// they wrap as one group, and the row wraps them under its text when they do not fit
    /// beside it. A form is fine here (it is a `div`, not the value's `span`).
    pub fn actions(mut self, actions: impl Render) -> Row {
        self.actions = Some(rendered(actions));
        self
    }

    /// A fold under the row, the whole row wide (`div.row-below`): an edit form in a
    /// [`disclosure`], a note.
    pub fn below(mut self, below: impl Render) -> Row {
        self.below = Some(rendered(below));
        self
    }

    /// The row the list stands at now (`aria-current="step"`): today in a plan. An edge on its
    /// start side marks it as well (not colour alone).
    pub fn current(mut self) -> Row {
        self.current = true;
        self
    }

    /// A row that matters less now (`li.row.quiet`): a done day, a skipped item. Its title is
    /// quieter.
    pub fn quiet(mut self) -> Row {
        self.quiet = true;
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
                li class=(if row.quiet { "row quiet" } else { "row" })
                    aria-current=[row.current.then_some("step")] {
                    div class="row-main" {
                        span class="row-title" { (row.title) }
                        @if let Some(meta) = &row.meta { span class="row-meta" { (meta) } }
                    }
                    @if let Some(value) = &row.value { span class="row-value" { (value) } }
                    @if let Some(actions) = &row.actions { div class="row-actions" { (actions) } }
                    @if let Some(below) = &row.below { div class="row-below" { (below) } }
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
/// in both states. [`Disclosure`] has the options of 0.5.0 (a heading, an id).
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
    Disclosure::new(summary, body).open(open).render()
}

/// A disclosure with the options of 0.5.0: the title as a heading inside the summary
/// (`summary > h3`: the page's outline and a screen reader's list of headings hold it; it looks
/// like the summary's text) and an `id` on the `details` (an anchor). The twin of aba-ui's
/// `Disclosure` with `heading` and `id` (fixture `widgets/disclosure-heading`).
///
/// ```
/// use aba_kit::ui::Disclosure;
/// use maud::{Render, html};
///
/// let html = Disclosure::new("Rename", html! { p { "A form." } })
///     .heading(3)
///     .id("rename")
///     .render()
///     .into_string();
/// assert!(html.starts_with(r#"<details class="disclosure" id="rename"><summary><h3>Rename</h3></summary>"#));
/// ```
#[derive(Debug, Clone)]
pub struct Disclosure {
    summary: Markup,
    body: Markup,
    open: bool,
    heading: Option<u8>,
    id: Option<String>,
    class: Option<String>,
}

impl Disclosure {
    /// A closed disclosure with `summary` (its title) and `body`.
    pub fn new(summary: impl Render, body: impl Render) -> Disclosure {
        Disclosure {
            summary: rendered(summary),
            body: rendered(body),
            open: false,
            heading: None,
            id: None,
            class: None,
        }
    }

    /// Open (`open`) or closed.
    pub fn open(mut self, open: bool) -> Disclosure {
        self.open = open;
        self
    }

    /// The title as a heading of this `level` inside the summary (2 to 6; anything else is 2).
    pub fn heading(mut self, level: u8) -> Disclosure {
        self.heading = Some(if (2..=6).contains(&level) { level } else { 2 });
        self
    }

    /// The `id` of the `details`: an anchor a link can point to.
    pub fn id(mut self, id: impl Into<String>) -> Disclosure {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Disclosure {
        self.class = Some(class.into());
        self
    }
}

impl Render for Disclosure {
    fn render(&self) -> Markup {
        let summary = &self.summary;
        html! {
            details class=(class_list("disclosure", &[self.class.as_deref()]))
                id=[self.id.as_deref()] open[self.open] {
                summary {
                    @match self.heading {
                        Some(3) => { h3 { (summary) } }
                        Some(4) => { h4 { (summary) } }
                        Some(5) => { h5 { (summary) } }
                        Some(6) => { h6 { (summary) } }
                        Some(_) => { h2 { (summary) } }
                        None => { (summary) }
                    }
                }
                div class="disclosure-body" { (self.body) }
            }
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
    fn a_row_takes_actions_a_fold_and_a_state() {
        let html = rows([
            Row::titled("Water")
                .actions(html! { button { "Done" } })
                .below("Fold"),
            Row::new("Mon", "45").quiet(),
            Row::new("Tue", "30").current(),
        ])
        .into_string();
        assert!(
            html.contains(r#"<li class="row"><div class="row-main"><span class="row-title">Water</span></div><div class="row-actions"><button>Done</button></div><div class="row-below">Fold</div></li>"#),
            "{html}"
        );
        assert!(html.contains(r#"<li class="row quiet">"#), "{html}");
        assert!(
            html.contains(r#"<li class="row" aria-current="step">"#),
            "{html}"
        );
        // `Row::new` keeps its value, an empty one too (as in 0.4).
        let empty = rows([Row::new("A", "")]).into_string();
        assert!(
            empty.contains(r#"<span class="row-value"></span>"#),
            "{empty}"
        );
    }

    #[test]
    fn a_disclosure_takes_a_heading_level_and_an_id() {
        for (level, tag) in [(2, "h2"), (3, "h3"), (6, "h6"), (1, "h2"), (9, "h2")] {
            let html = Disclosure::new("T", "b")
                .heading(level)
                .render()
                .into_string();
            assert!(
                html.contains(&format!("<summary><{tag}>T</{tag}></summary>")),
                "{level}: {html}"
            );
        }
        let html = Disclosure::new("T", "b")
            .id("x")
            .class("wide")
            .open(true)
            .render()
            .into_string();
        assert!(
            html.starts_with(
                r#"<details class="disclosure wide" id="x" open><summary>T</summary>"#
            ),
            "{html}"
        );
    }
}

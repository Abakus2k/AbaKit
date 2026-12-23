//! The building blocks of a
//! page's cards and lists (markup contract, section 2): card head, row list, tiles, static chips and
//! disclosure. The badge moved to `badge.rs` in 0.5.0 (its path `aba_kit::ui::badge` is the same).
//!
//! 0.5.0, the same as aba-ui's `Row` and `Disclosure`: a row without a value
//! ([`Row::titled`]), its actions ([`Row::actions`], `div.row-actions`) and a fold under it
//! ([`Row::below`], `div.row-below`; fixture `widgets/row-list-actions`), the current row
//! ([`Row::current`], `aria-current="step"`; `widgets/row-list-current`) and a quiet one
//! ([`Row::quiet`], `li.row.quiet`; `widgets/row-list-quiet`); a disclosure with a heading and an
//! id ([`Disclosure`]; `widgets/disclosure-heading`).
//!
//! 0.9.0, the same as aba-ui's `Row`: an icon at the end of the value ([`Row::end_icon`],
//! `span.row-value > ICON + span.sr-only`; `widgets/row-end-icon`).
//!
//! 0.7.0, the same as aba-ui's `Row`: a picture before the title ([`Row::lead`], `span.row-lead`;
//! `widgets/row-lead`) and the whole row as one link ([`Row::link`], `a.row-main`;
//! `widgets/row-link`; [`Row::link_external`], `widgets/row-link-external`).
//!
//! 0.11.0, the same as aba-ui: a block between a row's title and its second line ([`Row::body`],
//! `div.row-body`; `widgets/row-body`), a whole-row link described by its value, a line under a
//! disclosure's title ([`Disclosure::line`]; `widgets/disclosure-line`), a tile that is a card
//! ([`Tile::heading`], [`Tile::badges`], [`Tile::body`]; `widgets/tile-detailed`) and two fields
//! side by side ([`field_pair`]; `widgets/field-pair`).

use aba_core::table::lines_class;
use aba_core::{Icon, Lang, fill, texts};
use maud::{Markup, Render, html};

use super::badge::BadgeKind;
use super::icon::icon;
use super::table::text_of;
use super::util::{class_list, rendered, uid};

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
    lead: Option<Markup>,
    link: Option<RowLink>,
    tone: BadgeKind,
    end: Option<(Icon, String)>,
    body: Option<Markup>,
    meta_lines: u8,
}

/// The whole row as one link ([`Row::link`]).
#[derive(Debug, Clone)]
struct RowLink {
    href: String,
    /// The words a screen reader hears after the text of a link that opens a new tab: set by
    /// [`Row::link_external`].
    external_hint: Option<&'static str>,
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
            lead: None,
            link: None,
            tone: BadgeKind::Neutral,
            end: None,
            body: None,
            meta_lines: 0,
        }
    }

    /// A picture before the title (`span.row-lead` first in `.row-main`; 0.7.0): a thumbnail,
    /// an avatar. It must be phrasing content (a `span`, an `img`), since it sits inside the
    /// link when the row is one. Twin of aba-ui's `Row` with `lead`.
    pub fn lead(mut self, lead: impl Render) -> Row {
        self.lead = Some(rendered(lead));
        self
    }

    /// The whole row is one link (0.7.0): `.row-main` becomes `a.row-main[href]` and the
    /// stylesheet stretches it over the whole row, at least 44 px high. The row's actions and
    /// fold stay their own targets (so a form there is fine, a link is not nested in the link).
    /// Twin of aba-ui's `Row` with `link`. A server-rendered page has no script, so a row that
    /// acts instead of going somewhere is a [`button_form`](super::button_form) in
    /// [`Row::actions`].
    pub fn link(mut self, href: impl Into<String>) -> Row {
        self.link = Some(RowLink {
            href: href.into(),
            external_hint: None,
        });
        self
    }

    /// [`Row::link`] to another site or page that opens in a new tab (`target="_blank"`,
    /// `rel="noopener noreferrer"`), with the screen-reader words "(opens in a new tab)" after
    /// the text, in the page's `lang` (0.7.0).
    pub fn link_external(mut self, lang: Lang, href: impl Into<String>) -> Row {
        self.link = Some(RowLink {
            href: href.into(),
            external_hint: Some(texts(lang).flows.opens_in_new_tab),
        });
        self
    }

    /// A block of the page's own between the title and the second line (`div.row-body` inside
    /// `.row-main`; 0.11.0), spaced by the kit and part of the whole-row link: two
    /// [`ProgressBar`](super::ProgressBar)s under a title. Nothing to click or focus in it, since it
    /// sits inside the link; it is read as part of the row's name. Twin of aba-ui's `Row` with
    /// `body`.
    pub fn body(mut self, body: impl Render) -> Row {
        self.body = Some(rendered(body));
        self
    }

    /// A second, quieter line under the title.
    pub fn meta(mut self, meta: impl Render) -> Row {
        self.meta = Some(rendered(meta));
        self
    }

    /// The second line has `lines` lines (0.13.0), 1 to 4: what does not fit is cut with an
    /// ellipsis, and the room of all of them is kept for a shorter and for an empty text, so a
    /// new text moves no row. It is drawn also without a [`meta`](Row::meta). 0 is none given, more
    /// than 4 counts as 4. The whole text is the line's `title` and stands in the page, so a
    /// screen reader hears all of it; nobody reads a `title` on a phone, and what is cut cannot be
    /// reached: what matters stands in the first line, or the row leads to the detail, and no
    /// link or button belongs in it. Twin of aba-ui's `Row` with `meta_lines`.
    ///
    /// ```
    /// use aba_kit::ui::{Row, rows};
    ///
    /// let list = rows([Row::titled("db-3").meta("Disk 91 % full").meta_lines(2)]).into_string();
    /// assert!(list.contains(r#"<span class="row-meta lines-2" title="Disk 91 % full">"#), "{list}");
    /// ```
    pub fn meta_lines(mut self, lines: u8) -> Row {
        self.meta_lines = lines;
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

    /// An icon at the end of the value (0.9.0), in the same `span.row-value` (after the value's
    /// text, or alone on a [`Row::titled`] row): a state the row shows by a picture (a heart for
    /// liked, a minus for not wanted). It is part of the value, so the stretched target of a row
    /// that is one link covers it and the icon never takes the tap. `label` is what the icon says
    /// for a screen reader (`span.sr-only`; empty for none: then it is decoration). Twin of
    /// aba-ui's `Row` with `end_icon` and `end_label`.
    pub fn end_icon(mut self, icon: Icon, label: impl Into<String>) -> Row {
        self.end = Some((icon, label.into()));
        self
    }

    /// A tinted row with a bar on its start side (`li.row.tone-ok`, `tone-warn`, `tone-danger`,
    /// `tone-info`; 0.8.0): a day that went well, a line that needs a look. The neutral kind is
    /// no tone. The tint is never the only sign: the row's text, an icon or a badge says it too.
    /// Twin of aba-ui's `Row` with `tone`.
    pub fn tone(mut self, tone: BadgeKind) -> Row {
        self.tone = tone;
        self
    }
}

/// A row's second line: there with a text, or with a number of lines, whose room it keeps.
fn second_line(meta: Option<&Markup>, lines: u8) -> Markup {
    html! {
        @if let Some(class) = lines_class(lines) {
            @let whole = meta.map(text_of).filter(|text| !text.0.is_empty());
            span class={ "row-meta " (class) } title=[whole] {
                @if let Some(meta) = meta { (meta) }
            }
        } @else if let Some(meta) = meta {
            span class="row-meta" { (meta) }
        }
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
                @let tone = row.tone.class().map(|t| format!("tone-{t}"));
                li class=(class_list(if row.quiet { "row quiet" } else { "row" }, &[tone.as_deref()]))
                    aria-current=[row.current.then_some("step")] {
                    // A whole-row link is described by its value, which is its sibling.
                    @let said = row.value.as_ref().is_some_and(|v| !v.0.is_empty())
                        || row.end.as_ref().is_some_and(|(_, label)| !label.is_empty());
                    @let value_id = (row.link.is_some() && said).then(|| uid("row-value"));
                    @let inside = html! {
                        @if let Some(lead) = &row.lead { span class="row-lead" { (lead) } }
                        span class="row-title" { (row.title) }
                        @if let Some(body) = &row.body { div class="row-body" { (body) } }
                        (second_line(row.meta.as_ref(), row.meta_lines))
                    };
                    @match &row.link {
                        Some(RowLink { href, external_hint: Some(hint) }) => {
                            a class="row-main" href=(href) target="_blank" rel="noopener noreferrer"
                                aria-describedby=[value_id.as_deref()] {
                                (inside)
                                span class="sr-only" { (hint) }
                            }
                        }
                        Some(RowLink { href, external_hint: None }) => {
                            a class="row-main" href=(href) aria-describedby=[value_id.as_deref()] { (inside) }
                        }
                        None => { div class="row-main" { (inside) } }
                    }
                    @if row.value.is_some() || row.end.is_some() {
                        span class="row-value" id=[value_id.as_deref()] {
                            @if let Some(value) = &row.value { (value) }
                            @if let Some((which, label)) = &row.end {
                                (icon(*which))
                                @if !label.is_empty() { span class="sr-only" { (label) } }
                            }
                        }
                    }
                    @if let Some(actions) = &row.actions { div class="row-actions" { (actions) } }
                    @if let Some(below) = &row.below { div class="row-below" { (below) } }
                }
            }
        }
    }
}

// ---- tiles ------------------------------------------------------------------------------------

/// One tile of [`tiles`]: a link with a name and a line, or a planned one that leads nowhere;
/// with a heading, badges or content of its own, a card (0.11.0).
#[derive(Debug, Clone)]
pub struct Tile {
    name: String,
    about: Option<String>,
    href: Option<String>,
    heading: Option<u8>,
    label_markup: Option<Markup>,
    badges: Option<Markup>,
    body: Option<Markup>,
}

impl Tile {
    /// A tile that links to `href`.
    pub fn link(name: impl Into<String>, href: impl Into<String>) -> Tile {
        Tile {
            href: Some(href.into()),
            ..Tile::planned(name)
        }
    }

    /// A planned tile: not a link (a `span`, so the keyboard and a screen reader skip it).
    pub fn planned(name: impl Into<String>) -> Tile {
        Tile {
            name: name.into(),
            about: None,
            href: None,
            heading: None,
            label_markup: None,
            badges: None,
            body: None,
        }
    }

    /// The line under the name.
    pub fn about(mut self, about: impl Into<String>) -> Tile {
        self.about = Some(about.into());
        self
    }

    /// The name as a heading of this `level` in the card (2 to 6; anything else is 2), so it is
    /// in the page's outline (0.11.0). It makes the tile a card (see [`tiles`]).
    pub fn heading(mut self, level: u8) -> Tile {
        self.heading = Some(if (2..=6).contains(&level) { level } else { 2 });
        self
    }

    /// The name drawn with markup (a formula with a subscript; 0.11.0). The name of
    /// [`Tile::link`] stays what a screen reader hears. Nothing to click or focus in it.
    pub fn label_markup(mut self, label: impl Render) -> Tile {
        self.label_markup = Some(rendered(label));
        self
    }

    /// Badges under the line (`div.tile-badges`; 0.11.0).
    pub fn badges(mut self, badges: impl Render) -> Tile {
        self.badges = Some(rendered(badges));
        self
    }

    /// A summary and fact lines under the badges (0.11.0). Nothing to click or focus: the card
    /// is one link.
    pub fn body(mut self, body: impl Render) -> Tile {
        self.body = Some(rendered(body));
        self
    }

    /// Whether the tile is a card: a heading, markup for its name, badges or content of its own.
    fn is_detailed(&self) -> bool {
        self.heading.is_some()
            || self.label_markup.is_some()
            || self.badges.is_some()
            || self.body.is_some()
    }

    /// The card: the name (a heading, when asked for) and the rest, which describes the card.
    fn card(&self) -> Markup {
        let name_id = uid("tile-name");
        let more_id = uid("tile-more");
        let more = self.about.is_some() || self.badges.is_some() || self.body.is_some();
        let name = html! {
            @if let Some(label) = &self.label_markup {
                span aria-hidden="true" { (label) }
                span class="sr-only" { (self.name) }
            } @else {
                (self.name)
            }
        };
        let inside = html! {
            @match self.heading {
                Some(3) => { h3 class="tile-name" id=(name_id) { (name) } }
                Some(4) => { h4 class="tile-name" id=(name_id) { (name) } }
                Some(5) => { h5 class="tile-name" id=(name_id) { (name) } }
                Some(6) => { h6 class="tile-name" id=(name_id) { (name) } }
                Some(_) => { h2 class="tile-name" id=(name_id) { (name) } }
                None => { span class="tile-name" id=(name_id) { (name) } }
            }
            @if more {
                div class="tile-more" id=(more_id) {
                    @if let Some(about) = &self.about { span class="tile-about" { (about) } }
                    @if let Some(badges) = &self.badges { div class="tile-badges" { (badges) } }
                    @if let Some(body) = &self.body { (body) }
                }
            }
        };
        html! {
            @if let Some(href) = &self.href {
                a class="tile detailed" href=(href) aria-labelledby=(name_id)
                    aria-describedby=[more.then_some(more_id.as_str())] { (inside) }
            } @else {
                div class="tile detailed planned" { (inside) }
            }
        }
    }
}

/// A grid of tiles (`ul.tiles > li > a.tile`): the start page's services, a menu of areas.
///
/// A tile with a [`Tile::heading`], [`Tile::label_markup`], [`Tile::badges`] or [`Tile::body`] is
/// a card (`a.tile.detailed`, 0.11.0; the grid's cells are then wider): the whole card is one
/// link, named by the tile's name and described by the rest.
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
                    @if tile.is_detailed() {
                        (tile.card())
                    } @else if let Some(href) = &tile.href {
                        a class="tile" href=(href) { (inside) }
                    } @else {
                        span class="tile planned" { (inside) }
                    }
                }
            }
        }
    }
}

// ---- two fields side by side ------------------------------------------------------------------

/// Two fields side by side, one under the other where they do not fit (a phone, a narrow card):
/// `div.field-pair`, the twin of aba-ui's `FieldPair` (0.11.0; fixture `widgets/field-pair`).
///
/// ```
/// use aba_kit::ui::{Field, field_pair};
///
/// let pair = field_pair(Field::number("from", "From"), Field::number("to", "To"));
/// assert!(pair.into_string().starts_with(r#"<div class="field-pair">"#));
/// ```
pub fn field_pair(first: impl Render, second: impl Render) -> Markup {
    html! {
        div class="field-pair" {
            (first)
            (second)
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

/// Static chips with a highlighted set (0.7.0): the twin of aba-ui's `Chips` with `highlighted`
/// (fixture `widgets/chips-highlighted`). One list holds two kinds, for example primary and
/// secondary muscles. A highlighted chip has a heavier border and, for a screen reader, one more
/// word after its text ([`Chips::highlight_label`]; the built-in "highlighted" in the page's
/// language without it): the look never says it alone.
///
/// ```
/// use aba_kit::{Lang, ui::Chips};
/// use maud::Render;
///
/// let html = Chips::new(Lang::English)
///     .highlighted_chip("Chest")
///     .chip("Triceps")
///     .highlight_label("primary")
///     .render()
///     .into_string();
/// assert_eq!(
///     html,
///     r#"<ul class="chips"><li class="chip highlighted">Chest<span class="sr-only"> primary</span></li><li class="chip">Triceps</li></ul>"#
/// );
/// ```
#[derive(Debug, Clone)]
pub struct Chips {
    lang: Lang,
    items: Vec<(Markup, bool)>,
    label: Option<String>,
    highlight_label: Option<String>,
    class: Option<String>,
}

impl Chips {
    /// No chips yet; `lang` is the page's language (the built-in word after a highlighted chip).
    pub fn new(lang: Lang) -> Chips {
        Chips {
            lang,
            items: Vec::new(),
            label: None,
            highlight_label: None,
            class: None,
        }
    }

    /// A plain chip.
    pub fn chip(mut self, content: impl Render) -> Chips {
        self.items.push((rendered(content), false));
        self
    }

    /// A chip that stands out from the plain ones.
    pub fn highlighted_chip(mut self, content: impl Render) -> Chips {
        self.items.push((rendered(content), true));
        self
    }

    /// Names the list for a screen reader ("Muscles").
    pub fn label(mut self, label: impl Into<String>) -> Chips {
        self.label = Some(label.into());
        self
    }

    /// The word a screen reader reads after a highlighted chip's text ("primary"); the built-in
    /// word without it.
    pub fn highlight_label(mut self, label: impl Into<String>) -> Chips {
        self.highlight_label = Some(label.into());
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Chips {
        self.class = Some(class.into());
        self
    }
}

impl Render for Chips {
    fn render(&self) -> Markup {
        let word = self
            .highlight_label
            .as_deref()
            .unwrap_or(texts(self.lang).widgets.highlighted);
        html! {
            ul class=(class_list("chips", &[self.class.as_deref()])) aria-label=[self.label.as_deref()] {
                @for (item, on) in &self.items {
                    li class=(if *on { "chip highlighted" } else { "chip" }) {
                        (item)
                        @if *on { span class="sr-only" { " " (word) } }
                    }
                }
            }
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
    count: Option<u32>,
    count_label: Option<String>,
    class: Option<String>,
    line: Option<Markup>,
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
            count: None,
            count_label: None,
            class: None,
            line: None,
        }
    }

    /// A count after the title (a number of items inside), as a badge.
    pub fn count(mut self, count: u32) -> Disclosure {
        self.count = Some(count);
        self
    }

    /// What the count means, for a screen reader (0.7.0): a text with `{n}` where the number
    /// goes ("{n} active filters"). The badge then shows the number to the eye only
    /// (`aria-hidden`) and the text follows it in `.sr-only`, so the summary reads "Filters, 2
    /// active filters" and not "Filters 2". Pass the singular or plural text the count needs.
    /// Without it the badge is the bare number. Twin of aba-ui's `count_label` (fixture
    /// `widgets/disclosure-count-label`).
    ///
    /// ```
    /// use aba_kit::ui::Disclosure;
    /// use maud::{Render, html};
    ///
    /// let html = Disclosure::new("Filters", html! {})
    ///     .count(2)
    ///     .count_label("{n} active filters")
    ///     .render()
    ///     .into_string();
    /// assert!(html.contains(
    ///     r#"<span class="badge"><span aria-hidden="true">2</span><span class="sr-only">2 active filters</span></span>"#
    /// ));
    /// ```
    pub fn count_label(mut self, template: impl Into<String>) -> Disclosure {
        self.count_label = Some(template.into());
        self
    }

    /// A line under the title, inside the summary but outside the heading: what is inside, or
    /// what stands out. Shown closed and open, read after the title (and the count); an empty one
    /// is no line. Twin of aba-ui's `summary_line` (0.11.0; fixture `widgets/disclosure-line`).
    pub fn line(mut self, line: impl Render) -> Disclosure {
        self.line = Some(rendered(line));
        self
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
                    @if let Some(n) = self.count {
                        @if let Some(template) = &self.count_label {
                            span class="badge" {
                                span aria-hidden="true" { (n) }
                                span class="sr-only" { (fill(template, &[("n", &n.to_string())])) }
                            }
                        } @else {
                            span class="badge" { (n) }
                        }
                    }
                    @if let Some(line) = self.line.as_ref().filter(|line| !line.0.is_empty()) {
                        span class="disclosure-line" { (line) }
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

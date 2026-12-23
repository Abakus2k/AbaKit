//! The data table (markup
//! contract, section 2: DataTable, the server-rendered form).
//!
//! `div.table-wrap[role=region][aria-labelledby][tabindex=0] > table.table`: a focusable
//! scrolling frame named by the table's caption (a table wider than a phone scrolls inside its
//! frame, never the page, and a keyboard can scroll it), numeric columns right-aligned. A page
//! that sorts does it on the server ([`Table::sort_column`]: a link per header); the sortable
//! header buttons of the Leptos table need its script.
//!
//! 0.5.0, the same as aba-ui's `DataTable`: footer rows ([`Table::footer_row`], `tfoot`),
//! a class on a body row ([`Table::row_with_class`], the twin of `row_class`) and the stacked
//! phone layout ([`Table::stacked`]: below 700 px each row is a block of its cells, each
//! `td[data-label]` with its column's title above it, and every part carries its role).
//!
//! 0.6.0: a column sorted on the server ([`Table::sort_column`]: `th[aria-sort] > a.th-sort`,
//! the same look and ARIA as the Leptos header button), a cell that spans columns
//! ([`Table::row_cells`] with [`Cell::span`]; `Column::span_when` in aba-ui), a row header column
//! ([`Table::row_header`]: `th[scope=row]` in the body and the foot) and a signed cell
//! ([`Cell::tone`], the tones of a Delta: `up`, `down`, `flat`). The caption stays within the
//! frame's visible width (it is as wide as the frame and sticks to its start while the table is
//! scrolled) and a hidden caption leaves no band.
//!
//! 0.11.0: a table without rows says so, as aba-ui's does: one `td.table-empty` across the
//! columns, "Nothing to show" in the page's language ([`Table::lang`]) or the app's own words
//! ([`Table::empty`]).
//!
//! 0.12.0, the same as aba-ui's `DataTable`: columns with a width in digits
//! ([`Table::width_chars`]; with one the table has a fixed layout) and cells on one line
//! ([`Table::one_line`], cut with an ellipsis; a cell that is a plain text carries it as its
//! `title`).

use aba_core::table::{
    MOST_LINES, column_width, least_class, lines_class, width_chars, width_class,
};
use aba_core::{Icon, texts};
use maud::{Markup, PreEscaped, Render, html};

use super::icon::icon;
use super::util::{class_list, rendered, uid};
use crate::Lang;

/// The direction a server-sorted column ([`Table::sort_column`]) is sorted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Ascending,
    Descending,
}

impl Sort {
    /// The value of `aria-sort`.
    pub const fn aria(self) -> &'static str {
        match self {
            Sort::Ascending => "ascending",
            Sort::Descending => "descending",
        }
    }
}

/// The tone of a signed cell: the tones of a Delta. The cell's text always carries the sign (or
/// an arrow); the colour only repeats it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellTone {
    /// A rise, a gain (`--ok`).
    Up,
    /// A fall, a loss (`--danger`).
    Down,
    /// No change (`--muted`).
    Flat,
}

impl CellTone {
    /// The class on the cell.
    pub const fn class(self) -> &'static str {
        match self {
            CellTone::Up => "up",
            CellTone::Down => "down",
            CellTone::Flat => "flat",
        }
    }
}

/// One cell of a row given to [`Table::row_cells`]: its content, how many columns it spans and
/// its tone.
///
/// ```
/// use aba_kit::ui::{Cell, Table};
/// use maud::{Render, html};
///
/// let table = Table::new("Bots")
///     .column("Name")
///     .numeric_column("Trades")
///     .numeric_column("Win")
///     .row_cells([Cell::new("Reference"), Cell::new("no trades").span(2)])
///     .render()
///     .into_string();
/// assert!(table.contains(r#"<td class="num" colspan="2">no trades</td>"#));
/// ```
#[derive(Debug, Clone)]
pub struct Cell {
    content: Markup,
    span: usize,
    tone: Option<CellTone>,
}

impl Cell {
    /// A cell of one column.
    pub fn new(content: impl Render) -> Cell {
        Cell {
            content: rendered(content),
            span: 1,
            tone: None,
        }
    }

    /// The cell spans `columns` columns (at least one; no further than the last column). The
    /// columns it covers have no cells of their own in the row. It looks like its first column's
    /// cells (numeric, row header).
    pub fn span(mut self, columns: usize) -> Cell {
        self.span = columns.max(1);
        self
    }

    /// A signed cell: the text takes the tone's colour (always with its sign, never by colour
    /// alone).
    pub fn tone(mut self, tone: CellTone) -> Cell {
        self.tone = Some(tone);
        self
    }
}

/// One column: its title and how its cells look.
#[derive(Debug, Clone)]
struct Col {
    title: Markup,
    numeric: bool,
    /// The body cells are `th[scope=row]`.
    row_header: bool,
    /// A server-sorted column: the link and the state.
    sort: Option<(String, Option<Sort>)>,
    width: Option<u8>,
    one_line: bool,
    /// The number of lines of its cells (0 for none given).
    lines: u8,
}

impl Col {
    fn new(title: Markup) -> Col {
        Col {
            title,
            numeric: false,
            row_header: false,
            sort: None,
            width: None,
            one_line: false,
            lines: 0,
        }
    }

    /// The width the column is drawn with: a sorted one is wide enough for its link.
    fn width_drawn(&self) -> Option<u8> {
        column_width(self.width, self.sort.is_some())
    }
}

/// A table: a caption, columns and rows of cells.
///
/// ```
/// use aba_kit::ui::Table;
/// use maud::{Render, html};
///
/// let table = Table::new("Nutrition")
///     .column("Name")
///     .numeric_column("Per serving")
///     .row([html! { "Protein" }, html! { "12 g" }])
///     .render()
///     .into_string();
/// assert!(table.contains(r#"<th scope="col" class="num">Per serving</th>"#));
/// assert!(table.contains(r#"<td class="num">12 g</td>"#));
/// ```
#[derive(Debug, Clone)]
pub struct Table {
    caption: Markup,
    columns: Vec<Col>,
    rows: Vec<(Option<String>, Vec<Cell>)>,
    footer: Vec<Vec<Cell>>,
    stacked: bool,
    id: Option<String>,
    class: Option<String>,
    hidden_caption: bool,
    lang: Lang,
    empty: Option<Markup>,
}

impl Table {
    /// A table named `caption` (shown as its title and read as the name of the scrolling region).
    pub fn new(caption: impl Render) -> Table {
        Table {
            caption: rendered(caption),
            columns: Vec::new(),
            rows: Vec::new(),
            footer: Vec::new(),
            stacked: false,
            id: None,
            class: None,
            hidden_caption: false,
            lang: Lang::default(),
            empty: None,
        }
    }

    /// A column of text.
    pub fn column(mut self, title: impl Render) -> Table {
        self.columns.push(Col::new(rendered(title)));
        self
    }

    /// A column of numbers: right-aligned, in tabular figures.
    pub fn numeric_column(mut self, title: impl Render) -> Table {
        let mut column = Col::new(rendered(title));
        column.numeric = true;
        self.columns.push(column);
        self
    }

    /// A column whose cells name their row: `th[scope=row]` in the body and the foot, with a
    /// readable minimum width. Use it for the column that says what a row is (a name, a day).
    pub fn row_header(mut self, title: impl Render) -> Table {
        let mut column = Col::new(rendered(title));
        column.row_header = true;
        self.columns.push(column);
        self
    }

    /// A column the server sorts: its header is a link (`th > a.th-sort`, 44 px high, with the
    /// kit's arrow) to `href`, the page sorted by this column. `sort` is the state: `None` when
    /// the table is sorted by another column, else the direction; the header then carries
    /// `aria-sort`, as the Leptos table's sortable header does.
    pub fn sort_column(
        mut self,
        title: impl Render,
        href: impl Into<String>,
        sort: Option<Sort>,
    ) -> Table {
        let mut column = Col::new(rendered(title));
        column.sort = Some((href.into(), sort));
        self.columns.push(column);
        self
    }

    /// [`Table::sort_column`] for numbers: right-aligned, in tabular figures.
    pub fn numeric_sort_column(
        mut self,
        title: impl Render,
        href: impl Into<String>,
        sort: Option<Sort>,
    ) -> Table {
        let mut column = Col::new(rendered(title));
        column.numeric = true;
        column.sort = Some((href.into(), sort));
        self.columns.push(column);
        self
    }

    /// The column added last has room for `chars` digits beside its padding, whatever is in it
    /// (aba-ui's `Column::width_chars`): 0 counts as 1, more than 40 as 40, and a column that
    /// sorts has 4 at least. With a width on any
    /// column the table has a fixed layout, in which the others share the rest. Before the first
    /// column it does nothing.
    ///
    /// ```
    /// use aba_kit::ui::Table;
    /// use maud::Render;
    ///
    /// let table = Table::new("Fields")
    ///     .row_header("Name").one_line()
    ///     .numeric_column("Value").width_chars(9).one_line()
    ///     .render()
    ///     .into_string();
    /// assert!(table.contains(r#"<colgroup><col><col class="ch-9"></colgroup>"#));
    /// ```
    pub fn width_chars(mut self, chars: u8) -> Table {
        if let Some(column) = self.columns.last_mut() {
            column.width = Some(width_chars(chars));
        }
        self
    }

    /// The cells of the column added last stay on one line (aba-ui's `Column::one_line`): what
    /// does not fit ends in an ellipsis. A cell that is a plain text carries it as its `title`;
    /// a cell of markup has none. Before the first column it does nothing. It takes the place of
    /// [`lines`](Table::lines).
    pub fn one_line(mut self) -> Table {
        if let Some(column) = self.columns.last_mut() {
            column.one_line = true;
            column.lines = 0;
        }
        self
    }

    /// The cells of the column added last have `lines` lines (0.13.0, aba-ui's `Column::lines`),
    /// 1 to 4: what does not fit is cut with an ellipsis, and the room of all of them is kept for a
    /// shorter and an empty text, so a new value moves no row. 0 is none given, more than 4 counts
    /// as 4; `lines(1)` looks as [`one_line`](Table::one_line) does, whose place it takes. The text
    /// stands in a `span` inside the cell and whole in its `title` (of markup: its text). Nobody
    /// reads a `title` on a phone, and what is cut cannot be reached: what matters stands in the
    /// first line (or the row leads to the detail), and links and buttons do not belong in such a
    /// cell. Without a [`width`](Table::width_chars) the column is as wide as its longest text
    /// asks, and a new value may move the columns. Before the first column it does nothing.
    ///
    /// ```
    /// use aba_kit::ui::Table;
    /// use maud::Render;
    ///
    /// let table = Table::new("Checks")
    ///     .column("Detail").lines(2)
    ///     .row(["The last copy is 30 hours old."])
    ///     .render()
    ///     .into_string();
    /// assert!(table.contains(
    ///     r#"<td><span class="lines-2" title="The last copy is 30 hours old.">The last copy is 30 hours old.</span></td>"#
    /// ));
    /// ```
    pub fn lines(mut self, lines: u8) -> Table {
        if let Some(column) = self.columns.last_mut() {
            column.lines = lines.min(MOST_LINES);
            if column.lines > 0 {
                column.one_line = false;
            }
        }
        self
    }

    /// A row: one cell per column, in order (a missing cell is an empty one, an extra one is
    /// dropped).
    pub fn row<C: Render>(mut self, cells: impl IntoIterator<Item = C>) -> Table {
        self.rows
            .push((None, cells.into_iter().map(Cell::new).collect()));
        self
    }

    /// A row of [`Cell`]s: a cell may span columns and carry a tone. The columns a cell covers
    /// have none of their own; a missing cell at the end is an empty one.
    pub fn row_cells(mut self, cells: impl IntoIterator<Item = Cell>) -> Table {
        self.rows.push((None, cells.into_iter().collect()));
        self
    }

    /// A row with a class of its own (`tr.<class>`): a state the app styles, as `muted` for a
    /// row that does not count. The twin of the Leptos table's `row_class`; an empty class is
    /// none.
    pub fn row_with_class<C: Render>(
        mut self,
        class: impl Into<String>,
        cells: impl IntoIterator<Item = C>,
    ) -> Table {
        let class = class.into();
        let class = (!class.trim().is_empty()).then_some(class);
        self.rows
            .push((class, cells.into_iter().map(Cell::new).collect()));
        self
    }

    /// A row at the foot of the table (`tfoot`): a total, a sum. One cell per column, as
    /// [`Table::row`].
    pub fn footer_row<C: Render>(mut self, cells: impl IntoIterator<Item = C>) -> Table {
        self.footer.push(cells.into_iter().map(Cell::new).collect());
        self
    }

    /// A row at the foot of the table made of [`Cell`]s, as [`Table::row_cells`].
    pub fn footer_cells(mut self, cells: impl IntoIterator<Item = Cell>) -> Table {
        self.footer.push(cells.into_iter().collect());
        self
    }

    /// The stacked phone layout (`div.table-wrap.stacked`): below 700 px each row is a block of
    /// its cells, each with its column's title above it (`data-label`, the title's text), instead
    /// of a table that scrolls sideways. The table and its parts carry their roles, which a
    /// browser may drop when the stylesheet changes their `display`.
    pub fn stacked(mut self) -> Table {
        self.stacked = true;
        self
    }

    /// The id of the caption, when the app needs it (otherwise one is made).
    pub fn id(mut self, id: impl Into<String>) -> Table {
        self.id = Some(id.into());
        self
    }

    /// The caption is for screen readers only (a heading above the table, or a chart's title,
    /// says it already): aba-ui's `hide_caption`. It leaves no padded band.
    pub fn hidden_caption(mut self) -> Table {
        self.hidden_caption = true;
        self
    }

    /// The page's language, for what a table without rows says (German by default).
    pub fn lang(mut self, lang: Lang) -> Table {
        self.lang = lang;
        self
    }

    /// What a table without rows says, instead of "Nothing to show" (aba-ui's `empty`).
    ///
    /// ```
    /// use aba_kit::ui::Table;
    /// use maud::Render;
    ///
    /// let none = Table::new("T").column("A").empty("No bots yet.").render().into_string();
    /// assert!(none.contains(r#"<td class="table-empty" colspan="1">No bots yet.</td>"#));
    /// ```
    pub fn empty(mut self, text: impl Render) -> Table {
        self.empty = Some(rendered(text));
        self
    }

    /// Extra classes of the app on the frame, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Table {
        self.class = Some(class.into());
        self
    }

    /// The cells of one row: a cell per column it covers, as the row gives them (a missing
    /// cell at the end is an empty one, an extra one is dropped).
    fn cells(&self, row: &[Cell], labels: &[Option<PreEscaped<String>>]) -> Markup {
        let empty = Cell::new(html! {});
        let count = self.columns.len();
        let mut placed: Vec<(usize, &Cell, usize)> = Vec::new();
        let mut at = 0;
        for cell in row {
            if at >= count {
                break;
            }
            let span = cell.span.min(count - at);
            placed.push((at, cell, span));
            at += span;
        }
        while at < count {
            placed.push((at, &empty, 1));
            at += 1;
        }
        let role = |name: &'static str| self.stacked.then_some(name);
        html! {
            @for (at, cell, span) in placed {
                @let column = &self.columns[at];
                @let class = class_list(
                    "",
                    &[
                        column.numeric.then_some("num"),
                        cell.tone.map(CellTone::class),
                        column.one_line.then_some("one-line"),
                    ],
                );
                @let class = (!class.is_empty()).then_some(class);
                @let colspan = (span > 1).then(|| span.to_string());
                @let label = labels.get(at).cloned().flatten();
                @let title = column.one_line.then(|| plain_text(&cell.content)).flatten();
                @let content = in_lines(column.lines, &cell.content);
                @if column.row_header {
                    th scope="row" class=[class] colspan=[colspan] title=[title]
                        role=[role("rowheader")] data-label=[label] {
                        (content)
                    }
                } @else {
                    td class=[class] colspan=[colspan] title=[title] role=[role("cell")]
                        data-label=[label] {
                        (content)
                    }
                }
            }
        }
    }

    /// The header cell of one column.
    fn header(&self, column: &Col) -> Markup {
        let role = self.stacked.then_some("columnheader");
        let aria = column
            .sort
            .as_ref()
            .and_then(|(_, sort)| sort.map(Sort::aria));
        html! {
            th scope="col" class=[column.numeric.then_some("num")] role=[role] aria-sort=[aria] {
                @if let Some((href, sort)) = &column.sort {
                    a class="th-sort" href=(href) {
                        (column.title) " "
                        (icon(match sort {
                            Some(Sort::Ascending) => Icon::ArrowUp,
                            Some(Sort::Descending) => Icon::ArrowDown,
                            None => Icon::Swap,
                        }))
                    }
                } @else {
                    (column.title)
                }
            }
        }
    }
}

/// A cell's content in its `span` of a fixed number of lines, with its whole text as the title;
/// as it is without one.
fn in_lines(lines: u8, content: &Markup) -> Markup {
    match lines_class(lines) {
        Some(class) => {
            let whole = Some(text_of(content)).filter(|text| !text.0.is_empty());
            html! { span class=(class) title=[whole] { (content) } }
        }
        None => content.clone(),
    }
}

/// A cell's content when it is a text and no markup, for its `title`. It is escaped already, as
/// for a text; a quote that the page wrote unescaped must not end the attribute.
fn plain_text(markup: &Markup) -> Option<PreEscaped<String>> {
    let text = markup.0.as_str();
    (!text.is_empty() && !text.contains('<')).then(|| PreEscaped(text.replace('"', "&quot;")))
}

/// The text of a piece of markup (its tags left out, its entities kept), for an attribute: a
/// column title as a cell's `data-label`, a text of fixed lines as its `title`. A quote that the
/// page wrote unescaped must not end the attribute.
pub(super) fn text_of(markup: &Markup) -> PreEscaped<String> {
    let mut text = String::new();
    let mut in_tag = false;
    for c in markup.0.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            c if !in_tag => text.push(c),
            _ => {}
        }
    }
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    PreEscaped(text.replace('"', "&quot;"))
}

impl Render for Table {
    fn render(&self) -> Markup {
        let id = self.id.clone().unwrap_or_else(|| uid("t"));
        let class = class_list(
            "table-wrap",
            &[self.stacked.then_some("stacked"), self.class.as_deref()],
        );
        let role = |name: &'static str| self.stacked.then_some(name);
        let fixed = self.columns.iter().any(|column| column.width.is_some());
        let table_class = if fixed {
            let least = least_class(self.columns.iter().map(Col::width_drawn));
            format!("table fixed {least}")
        } else {
            "table".to_string()
        };
        let labels: Vec<Option<PreEscaped<String>>> = self
            .columns
            .iter()
            .map(|column| self.stacked.then(|| text_of(&column.title)))
            .collect();
        html! {
            div class=(class) role="region" aria-labelledby=(id) tabindex="0" {
                table class=(table_class) role=[role("table")] {
                    caption id=(id) class=[self.hidden_caption.then_some("sr-only")] { (self.caption) }
                    @if fixed {
                        colgroup {
                            @for column in &self.columns {
                                col class=[column.width_drawn().map(width_class)];
                            }
                        }
                    }
                    thead role=[role("rowgroup")] {
                        tr role=[role("row")] {
                            @for column in &self.columns {
                                (self.header(column))
                            }
                        }
                    }
                    tbody role=[role("rowgroup")] {
                        @if self.rows.is_empty() {
                            tr role=[role("row")] {
                                td class="table-empty" colspan=(self.columns.len().max(1))
                                    role=[role("cell")] {
                                    @match &self.empty {
                                        Some(own) => (own),
                                        None => (texts(self.lang).widgets.no_rows),
                                    }
                                }
                            }
                        }
                        @for (row_class, row) in &self.rows {
                            tr class=[row_class.as_deref()] role=[role("row")] {
                                (self.cells(row, &labels))
                            }
                        }
                    }
                    @if !self.footer.is_empty() {
                        tfoot role=[role("rowgroup")] {
                            @for row in &self.footer {
                                tr role=[role("row")] { (self.cells(row, &labels)) }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_without_rows_says_so_across_its_columns() {
        let table = || Table::new("T").column("A").numeric_column("B");
        let german = table().render().into_string();
        assert!(
            german
                .contains(r#"<tr><td class="table-empty" colspan="2">Nichts zu zeigen</td></tr>"#),
            "{german}"
        );
        let english = table().lang(Lang::English).stacked().render().into_string();
        assert!(
            english.contains(
                r#"<tr role="row"><td class="table-empty" colspan="2" role="cell">Nothing to show</td></tr>"#
            ),
            "{english}"
        );
        let own = table().empty("No values yet.").render().into_string();
        assert!(own.contains(">No values yet.</td>"), "{own}");
        let full = table().row(["a", "1"]).render().into_string();
        assert!(!full.contains("table-empty"), "{full}");
    }

    #[test]
    fn a_short_row_is_filled_and_a_long_one_cut() {
        let html = Table::new("T")
            .column("A")
            .numeric_column("B")
            .row(["only"])
            .row(["1", "2", "3"])
            .render()
            .into_string();
        assert_eq!(html.matches("<td").count(), 4, "{html}");
        assert!(html.contains(r#"<td class="num"></td>"#), "{html}");
        assert!(!html.contains(">3<"), "{html}");
    }

    #[test]
    fn the_region_is_named_by_the_caption() {
        let html = Table::new("T").id("cap").column("A").render().into_string();
        assert!(
            html.contains(r#"aria-labelledby="cap""#)
                && html.contains(r#"<caption id="cap">T</caption>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"role="region""#) && html.contains(r#"tabindex="0""#),
            "{html}"
        );
    }

    #[test]
    fn a_hidden_caption_still_names_the_region() {
        let html = Table::new("T")
            .id("cap")
            .hidden_caption()
            .column("A")
            .render()
            .into_string();
        assert!(
            html.contains(r#"<caption id="cap" class="sr-only">T</caption>"#),
            "{html}"
        );
        assert!(html.contains(r#"aria-labelledby="cap""#), "{html}");
    }

    #[test]
    fn cells_are_escaped_and_markup_passes() {
        let html = Table::new("T")
            .column("A")
            .row([html! { a href="/x" { "x & y" } }])
            .render()
            .into_string();
        assert!(html.contains(r#"<a href="/x">x &amp; y</a>"#), "{html}");
    }

    #[test]
    fn a_column_that_sorts_is_wide_enough_for_its_link() {
        let html = Table::new("T")
            .numeric_sort_column("A", "/a", None)
            .width_chars(1)
            .column("B")
            .width_chars(1)
            .render()
            .into_string();
        assert!(
            html.contains(r#"<colgroup><col class="ch-4"><col class="ch-1"></colgroup>"#),
            "{html}"
        );
    }

    #[test]
    fn a_one_line_cell_of_text_has_it_as_its_title_and_no_quote_ends_it() {
        let html = Table::new("T")
            .column("A")
            .width_chars(4)
            .one_line()
            .row([PreEscaped("6\" pipe")])
            .row([PreEscaped("")])
            .render()
            .into_string();
        assert!(html.contains(r#"title="6&quot; pipe""#), "{html}");
        assert_eq!(html.matches("title=").count(), 1, "{html}");
        // Before the first column the two settings do nothing.
        let none = Table::new("T")
            .width_chars(4)
            .one_line()
            .column("A")
            .row(["a"]);
        let html = none.render().into_string();
        assert!(
            !html.contains("one-line") && !html.contains("colgroup"),
            "{html}"
        );
    }

    #[test]
    fn a_footer_row_a_row_class_and_the_stacked_labels() {
        let html = Table::new("T")
            .column(html! { "Fat " em { "&" } " oil" })
            .numeric_column("g")
            .row_with_class("muted", ["a", "1"])
            .row_with_class(" ", ["b", "2"])
            .footer_row(["Total", "3"])
            .stacked()
            .render()
            .into_string();
        assert!(html.contains(r#"<tr class="muted" role="row">"#), "{html}");
        assert!(!html.contains(r#"class=" ""#), "{html}");
        assert!(html.contains(r#"<tfoot role="rowgroup">"#), "{html}");
        assert!(
            html.contains(r#"<td role="cell" data-label="Fat &amp; oil">Total</td>"#),
            "{html}"
        );
        assert!(html.contains(r#"class="table-wrap stacked""#), "{html}");
        // Without stacking: no roles on the parts, no labels, no foot when there is none.
        let plain = Table::new("T")
            .column("A")
            .row(["a"])
            .render()
            .into_string();
        for part in ["data-label", "role=\"row\"", "<tfoot", "stacked"] {
            assert!(!plain.contains(part), "{part} in {plain}");
        }
    }

    #[test]
    fn a_spanning_cell_covers_columns_and_never_more_than_there_are() {
        let table = || {
            Table::new("T")
                .column("A")
                .numeric_column("B")
                .numeric_column("C")
        };
        let html = table()
            .row_cells([Cell::new("x"), Cell::new("y").span(2)])
            .render()
            .into_string();
        assert_eq!(html.matches("<td").count(), 2, "{html}");
        assert!(
            html.contains(r#"<td class="num" colspan="2">y</td>"#),
            "{html}"
        );
        // Too wide: cut at the last column; a span of 0 is 1; the row after it is filled.
        let html = table()
            .row_cells([
                Cell::new("x").span(0),
                Cell::new("y").span(9),
                Cell::new("z"),
            ])
            .row_cells([Cell::new("only")])
            .render()
            .into_string();
        assert!(
            html.contains(r#"<td class="num" colspan="2">y</td>"#),
            "{html}"
        );
        assert!(!html.contains(">z<"), "{html}");
        assert_eq!(html.matches("<td").count(), 2 + 3, "{html}");
        // A spanning cell in the stacked layout keeps its roles and its first column's label.
        let html = table()
            .stacked()
            .row_cells([Cell::new("x"), Cell::new("y").span(2)])
            .render()
            .into_string();
        assert!(
            html.contains(r#"<td class="num" colspan="2" role="cell" data-label="B">y</td>"#),
            "{html}"
        );
    }

    #[test]
    fn a_row_header_column_writes_th_scope_row_in_the_body_and_the_foot() {
        let html = Table::new("T")
            .row_header("Day")
            .numeric_column("Sum")
            .row(["Monday", "3"])
            .footer_row(["Total", "3"])
            .render()
            .into_string();
        assert_eq!(html.matches(r#"<th scope="row">"#).count(), 2, "{html}");
        assert!(html.contains(r#"<th scope="col">Day</th>"#), "{html}");
        assert!(html.contains(r#"<td class="num">3</td>"#), "{html}");
        let stacked = Table::new("T")
            .row_header("Day")
            .row(["Monday"])
            .stacked()
            .render()
            .into_string();
        assert!(
            stacked.contains(r#"<th scope="row" role="rowheader" data-label="Day">Monday</th>"#),
            "{stacked}"
        );
    }

    #[test]
    fn a_signed_cell_takes_its_tone_next_to_the_numeric_class() {
        let html = Table::new("T")
            .numeric_column("Change")
            .row_cells([Cell::new("+2.1 %").tone(CellTone::Up)])
            .row_cells([Cell::new("\u{2212}0.4 %").tone(CellTone::Down)])
            .row_cells([Cell::new("0.0 %").tone(CellTone::Flat)])
            .render()
            .into_string();
        for (class, text) in [
            ("up", "+2.1 %"),
            ("down", "\u{2212}0.4 %"),
            ("flat", "0.0 %"),
        ] {
            assert!(
                html.contains(&format!(r#"<td class="num {class}">{text}</td>"#)),
                "{html}"
            );
        }
    }

    #[test]
    fn a_server_sorted_header_is_a_link_with_aria_sort_and_the_arrow() {
        let html = Table::new("T")
            .sort_column("Name", "/?sort=name", Some(Sort::Ascending))
            .numeric_sort_column("Fees", "/?sort=fees", None)
            .numeric_sort_column("Trades", "/?sort=trades", Some(Sort::Descending))
            .render()
            .into_string();
        assert!(
            html.contains(r#"<th scope="col" aria-sort="ascending"><a class="th-sort" href="/?sort=name">Name "#),
            "{html}"
        );
        assert!(html.contains(r#"aria-sort="descending""#), "{html}");
        assert_eq!(html.matches("aria-sort").count(), 2, "{html}");
        assert_eq!(html.matches(r#"<a class="th-sort""#).count(), 3, "{html}");
        // Never a button: a sorted page is a link.
        assert!(!html.contains("<button"), "{html}");
        assert_eq!(html.matches("<svg").count(), 3, "{html}");
        assert!(html.contains(r#"<th scope="col" class="num">"#), "{html}");
    }

    #[test]
    fn the_caption_is_a_plain_caption_inside_the_frame() {
        // The caption is a child of the table inside the frame, and the stylesheet keeps it as
        // wide as the frame (a container unit) and at the frame's start while the table scrolls.
        let html = Table::new("A very long caption that must wrap at the width of the frame")
            .column("A")
            .render()
            .into_string();
        let frame = html.find("table-wrap").expect("frame");
        let caption = html.find("<caption").expect("caption");
        let table = html.find("<table").expect("table");
        assert!(frame < table && table < caption, "{html}");
        assert!(!html.contains("style="), "{html}");
        let css = crate::theme::CSS;
        let rule = |selector: &str| {
            let at = css.find(selector).unwrap_or_else(|| panic!("{selector}"));
            let rest = &css[at..];
            &rest[..rest.find('}').expect("end of rule")]
        };
        assert!(rule(".table-wrap {").contains("container-type: inline-size"));
        let caption = rule(".table caption:not(.sr-only) {");
        assert!(caption.contains("width: 100cqw") && caption.contains("position: sticky"));
        // A hidden caption keeps no padding.
        assert!(rule(".table caption.sr-only {").contains("padding: 0"));
    }
}

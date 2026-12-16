//! The data table (markup
//! contract, section 2: DataTable, the server-rendered form).
//!
//! `div.table-wrap[role=region][aria-labelledby][tabindex=0] > table.table`: a focusable
//! scrolling frame named by the table's caption (a table wider than a phone scrolls inside its
//! frame, never the page, and a keyboard can scroll it), numeric columns right-aligned. A page
//! that sorts does it on the server (a link per header in the cell's own markup); the sortable
//! header buttons of the Leptos table need its script.
//!
//! 0.5.0, the same as aba-ui's `DataTable`: footer rows ([`Table::footer_row`], `tfoot`),
//! a class on a body row ([`Table::row_with_class`], the twin of `row_class`) and the stacked
//! phone layout ([`Table::stacked`]: below 700 px each row is a block of its cells, each
//! `td[data-label]` with its column's title above it, and every part carries its role).

use maud::{Markup, PreEscaped, Render, html};

use super::util::{class_list, rendered, uid};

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
    columns: Vec<(Markup, bool)>,
    rows: Vec<(Option<String>, Vec<Markup>)>,
    footer: Vec<Vec<Markup>>,
    stacked: bool,
    id: Option<String>,
    class: Option<String>,
    hidden_caption: bool,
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
        }
    }

    /// A column of text.
    pub fn column(mut self, title: impl Render) -> Table {
        self.columns.push((rendered(title), false));
        self
    }

    /// A column of numbers: right-aligned, in tabular figures.
    pub fn numeric_column(mut self, title: impl Render) -> Table {
        self.columns.push((rendered(title), true));
        self
    }

    /// A row: one cell per column, in order (a missing cell is an empty one, an extra one is
    /// dropped).
    pub fn row<C: Render>(mut self, cells: impl IntoIterator<Item = C>) -> Table {
        self.rows
            .push((None, cells.into_iter().map(rendered).collect()));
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
            .push((class, cells.into_iter().map(rendered).collect()));
        self
    }

    /// A row at the foot of the table (`tfoot`): a total, a sum. One cell per column, as
    /// [`Table::row`].
    pub fn footer_row<C: Render>(mut self, cells: impl IntoIterator<Item = C>) -> Table {
        self.footer.push(cells.into_iter().map(rendered).collect());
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
    /// says it already): aba-ui's `hide_caption`.
    pub fn hidden_caption(mut self) -> Table {
        self.hidden_caption = true;
        self
    }

    /// Extra classes of the app on the frame, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Table {
        self.class = Some(class.into());
        self
    }

    /// The cells of one row, one per column.
    fn cells(&self, row: &[Markup], labels: &[Option<PreEscaped<String>>]) -> Markup {
        let empty = html! {};
        let role = self.stacked.then_some("cell");
        html! {
            @for (at, (_, numeric)) in self.columns.iter().enumerate() {
                td class=[numeric.then_some("num")] role=[role]
                    data-label=[labels.get(at).cloned().flatten()] {
                    (row.get(at).unwrap_or(&empty))
                }
            }
        }
    }
}

/// The text of a piece of markup (its tags left out, its entities kept), for an attribute: a
/// column title as a cell's `data-label`.
fn text_of(markup: &Markup) -> PreEscaped<String> {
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
    PreEscaped(text.split_whitespace().collect::<Vec<_>>().join(" "))
}

impl Render for Table {
    fn render(&self) -> Markup {
        let id = self.id.clone().unwrap_or_else(|| uid("t"));
        let class = class_list(
            "table-wrap",
            &[self.stacked.then_some("stacked"), self.class.as_deref()],
        );
        let role = |name: &'static str| self.stacked.then_some(name);
        let labels: Vec<Option<PreEscaped<String>>> = self
            .columns
            .iter()
            .map(|(title, _)| self.stacked.then(|| text_of(title)))
            .collect();
        html! {
            div class=(class) role="region" aria-labelledby=(id) tabindex="0" {
                table class="table" role=[role("table")] {
                    caption id=(id) class=[self.hidden_caption.then_some("sr-only")] { (self.caption) }
                    thead role=[role("rowgroup")] {
                        tr role=[role("row")] {
                            @for (title, num) in &self.columns {
                                th scope="col" class=[num.then_some("num")] role=[role("columnheader")] { (title) }
                            }
                        }
                    }
                    tbody role=[role("rowgroup")] {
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
}

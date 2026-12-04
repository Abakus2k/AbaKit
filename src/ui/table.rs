//! The data table (markup contract, section 2: DataTable, the server-rendered form).
//!
//! `div.table-wrap[role=region][aria-labelledby][tabindex=0] > table.table`: a focusable
//! scrolling frame named by the table's caption (a table wider than a phone scrolls inside its
//! frame, never the page, and a keyboard can scroll it), numeric columns right-aligned. A page
//! that sorts does it on the server (a link per header in the cell's own markup); the sortable
//! header buttons of the Leptos table need its script.

use maud::{Markup, Render, html};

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
    rows: Vec<Vec<Markup>>,
    id: Option<String>,
    class: Option<String>,
}

impl Table {
    /// A table named `caption` (shown as its title and read as the name of the scrolling region).
    pub fn new(caption: impl Render) -> Table {
        Table {
            caption: rendered(caption),
            columns: Vec::new(),
            rows: Vec::new(),
            id: None,
            class: None,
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
        self.rows.push(cells.into_iter().map(rendered).collect());
        self
    }

    /// The id of the caption, when the app needs it (otherwise one is made).
    pub fn id(mut self, id: impl Into<String>) -> Table {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app on the frame, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Table {
        self.class = Some(class.into());
        self
    }
}

impl Render for Table {
    fn render(&self) -> Markup {
        let id = self.id.clone().unwrap_or_else(|| uid("t"));
        let numeric = |at: usize| self.columns.get(at).is_some_and(|(_, num)| *num);
        let empty = html! {};
        html! {
            div class=(class_list("table-wrap", &[self.class.as_deref()])) role="region"
                aria-labelledby=(id) tabindex="0" {
                table class="table" {
                    caption id=(id) { (self.caption) }
                    thead {
                        tr {
                            @for (title, num) in &self.columns {
                                th scope="col" class=[num.then_some("num")] { (title) }
                            }
                        }
                    }
                    tbody {
                        @for row in &self.rows {
                            tr {
                                @for at in 0..self.columns.len() {
                                    td class=[numeric(at).then_some("num")] {
                                        (row.get(at).unwrap_or(&empty))
                                    }
                                }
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
    fn cells_are_escaped_and_markup_passes() {
        let html = Table::new("T")
            .column("A")
            .row([html! { a href="/x" { "x & y" } }])
            .render()
            .into_string();
        assert!(html.contains(r#"<a href="/x">x &amp; y</a>"#), "{html}");
    }
}

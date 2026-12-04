//! Owner: W2. A data table: our own classes, a caption, numeric columns, sortable headers, a
//! scrolling frame.
//!
//! Markup: docs/markup-contract.md, section 2 (DataTable). A `div.table-wrap` (`role=region`,
//! `aria-labelledby` the caption, `tabindex=0`) holds `table.table` with a `caption`, a `thead`
//! of `th[scope=col]` and a `tbody`. The frame scrolls sideways when the table is wider than the
//! screen and can take the focus, so a keyboard user can scroll it; the caption names it. Numeric
//! cells are `.num` (right-aligned, tabular figures). A sortable header is `th[aria-sort]` with a
//! `button.th-sort`; the sort state is kept by the table (a column, a direction) and told by
//! `aria-sort` and the arrow, never by colour alone.
//!
//! 0.5.0 (T51): footer rows (`tfoot`, drawn by the same columns, never sorted; fixture
//! `widgets/table-footer`), a class per body row from the row (`row_class`; fixture
//! `widgets/table-row-class`) and an opt-in stacked phone layout (`div.table-wrap.stacked`: below
//! 700 px each row is a block of its cells, each `td[data-label]` with its column's title above
//! it; the table, its row groups, rows, header cells and cells carry their roles, which a browser
//! may drop when the stylesheet changes their `display`; fixture `widgets/table-stacked`).

use std::cmp::Ordering;
use std::sync::Arc;

use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::util::uid;

use super::common::class_attr;

/// The direction a column is sorted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    Ascending,
    Descending,
}

impl SortDir {
    /// The value of `aria-sort`.
    pub const fn aria(self) -> &'static str {
        match self {
            SortDir::Ascending => "ascending",
            SortDir::Descending => "descending",
        }
    }

    /// The other direction.
    pub const fn flipped(self) -> SortDir {
        match self {
            SortDir::Ascending => SortDir::Descending,
            SortDir::Descending => SortDir::Ascending,
        }
    }
}

/// The sort after the header of column `clicked` was activated: a new column starts ascending,
/// the sorted column turns round.
pub fn next_sort(current: Option<(usize, SortDir)>, clicked: usize) -> (usize, SortDir) {
    match current {
        Some((column, dir)) if column == clicked => (column, dir.flipped()),
        _ => (clicked, SortDir::Ascending),
    }
}

/// `rows` sorted by `compare` in `dir` (the sort is stable: equal rows keep their order in both
/// directions).
pub fn sorted_rows<R: Clone>(
    rows: &[R],
    compare: &dyn Fn(&R, &R) -> Ordering,
    dir: SortDir,
) -> Vec<R> {
    let mut list = rows.to_vec();
    match dir {
        SortDir::Ascending => list.sort_by(|a, b| compare(a, b)),
        SortDir::Descending => list.sort_by(|a, b| compare(b, a)),
    }
    list
}

type CellFn<R> = Arc<dyn Fn(&R) -> AnyView + Send + Sync>;
type CompareFn<R> = Arc<dyn Fn(&R, &R) -> Ordering + Send + Sync>;

/// One column of a [`DataTable`]: its title, how a row's cell looks and, when the column can be
/// sorted, how two rows compare.
///
/// ```ignore
/// Column::text("Name", |row: &Nutrient| row.name.clone()).sortable_by(|row| row.name.clone())
/// Column::text("Per serving", |row| format!("{} g", row.grams)).numeric()
///     .sortable(|a, b| a.grams.total_cmp(&b.grams))
/// Column::new("Link", |row| view! { <a href=row.url.clone()>"Open"</a> }.into_any())
/// ```
pub struct Column<R> {
    title: Signal<String>,
    numeric: bool,
    cell: CellFn<R>,
    compare: Option<CompareFn<R>>,
}

impl<R> Clone for Column<R> {
    fn clone(&self) -> Self {
        Column {
            title: self.title,
            numeric: self.numeric,
            cell: self.cell.clone(),
            compare: self.compare.clone(),
        }
    }
}

impl<R: 'static> Column<R> {
    /// A column whose cell is any view.
    pub fn new(
        title: impl Into<Signal<String>>,
        cell: impl Fn(&R) -> AnyView + Send + Sync + 'static,
    ) -> Self {
        Column {
            title: title.into(),
            numeric: false,
            cell: Arc::new(cell),
            compare: None,
        }
    }

    /// A column whose cell is a text.
    pub fn text(
        title: impl Into<Signal<String>>,
        get: impl Fn(&R) -> String + Send + Sync + 'static,
    ) -> Self {
        Column::new(title, move |row| view! { {get(row)} }.into_any())
    }

    /// Numbers: the column is aligned to the right, with tabular figures.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }

    /// The column can be sorted: `compare` orders two rows ascending.
    pub fn sortable(
        mut self,
        compare: impl Fn(&R, &R) -> Ordering + Send + Sync + 'static,
    ) -> Self {
        self.compare = Some(Arc::new(compare));
        self
    }

    /// The column can be sorted by a key of each row.
    pub fn sortable_by<K: Ord>(self, key: impl Fn(&R) -> K + Send + Sync + 'static) -> Self {
        self.sortable(move |a, b| key(a).cmp(&key(b)))
    }
}

/// A table of rows. The caption names it; the columns say how each row is shown.
///
/// ```ignore
/// <DataTable
///     caption="Nutrition"
///     rows=nutrients
///     columns=vec![
///         Column::text("Name", |n: &Nutrient| n.name.clone()).sortable_by(|n| n.name.clone()),
///         Column::text("Per serving", |n| n.amount.clone()).numeric(),
///     ]
///     footer=vec![total]
///     row_class=Callback::new(|n: Nutrient| if n.extra { "muted".into() } else { String::new() })
///     stacked=true
/// />
/// ```
#[component]
pub fn DataTable<R>(
    /// Names the table: its caption, and the scrolling frame's accessible name.
    #[prop(into)]
    caption: Signal<String>,
    columns: Vec<Column<R>>,
    #[prop(into)] rows: Signal<Vec<R>>,
    /// The column the table starts sorted by, and the direction.
    #[prop(optional)]
    sort: Option<(usize, SortDir)>,
    /// The caption is for screen readers only (a heading above the table says it already).
    #[prop(optional)]
    hide_caption: bool,
    /// What a table without rows says; "Nothing to show" by default.
    #[prop(optional, into)]
    empty: MaybeProp<String>,
    /// Rows at the foot of the table (`tfoot`: a total, a sum), drawn by the same columns and
    /// never sorted.
    #[prop(optional, into)]
    footer: Option<Signal<Vec<R>>>,
    /// The classes of a body row (`tr`), from the row: a state the app styles (`muted` for one
    /// that does not count, an app's own class). An empty text is no class.
    #[prop(optional)]
    row_class: Option<Callback<R, String>>,
    /// On a phone (below 700 px) each row is a block of its cells, each cell with its column's
    /// title above it (`data-label`), instead of a table that scrolls sideways. The table keeps
    /// its roles (`role` on every part) for a screen reader in either layout.
    #[prop(optional)]
    stacked: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView
where
    R: Clone + Send + Sync + 'static,
{
    let caption_id = uid("t");
    let caption_for = caption_id.clone();
    let sort_state = RwSignal::new(sort);
    let empty_text = text_or(empty, |t| t.widgets.no_rows);
    let columns = Arc::new(columns);
    let column_count = columns.len();
    let own = if stacked {
        "table-wrap stacked"
    } else {
        "table-wrap"
    };
    let role = move |name: &'static str| stacked.then_some(name);

    let head = columns
        .iter()
        .enumerate()
        .map(|(index, column)| {
            let title = column.title;
            let sortable = column.compare.is_some();
            let here = move || sort_state.get().filter(|(c, _)| *c == index);
            let inside = if sortable {
                view! {
                    <button
                        class="th-sort"
                        type="button"
                        on:click=move |_| {
                            sort_state.update(|state| *state = Some(next_sort(*state, index)));
                        }
                    >
                        {move || title.get()}
                        {move || match here() {
                            Some((_, SortDir::Ascending)) => icon(Icon::ArrowUp).into_any(),
                            Some((_, SortDir::Descending)) => icon(Icon::ArrowDown).into_any(),
                            None => icon(Icon::Swap).into_any(),
                        }}
                    </button>
                }
                .into_any()
            } else {
                view! { {move || title.get()} }.into_any()
            };
            view! {
                <th
                    scope="col"
                    class=column.numeric.then_some("num")
                    role=role("columnheader")
                    aria-sort=move || here().map(|(_, dir)| dir.aria())
                >
                    {inside}
                </th>
            }
        })
        .collect_view();

    let body = {
        let columns = columns.clone();
        move || {
            let mut list = rows.get();
            if let Some((index, dir)) = sort_state.get()
                && let Some(compare) = columns.get(index).and_then(|c| c.compare.clone())
            {
                list = sorted_rows(&list, &*compare, dir);
            }
            if list.is_empty() {
                return view! {
                    <tr role=role("row")>
                        <td
                            class="table-empty"
                            colspan=column_count.to_string()
                            role=role("cell")
                        >
                            {move || empty_text.get()}
                        </td>
                    </tr>
                }
                .into_any();
            }
            list.into_iter()
                .map(|row| {
                    let class = row_class
                        .map(|class_of| class_of.run(row.clone()))
                        .filter(|class| !class.trim().is_empty());
                    let cells = row_cells(&columns, &row, stacked);
                    view! {
                        <tr class=class role=role("row")>
                            {cells}
                        </tr>
                    }
                })
                .collect_view()
                .into_any()
        }
    };

    let foot = footer.map(|footer| {
        let columns = columns.clone();
        view! {
            <tfoot role=role("rowgroup")>
                {move || {
                    footer
                        .get()
                        .into_iter()
                        .map(|row| {
                            let cells = row_cells(&columns, &row, stacked);
                            view! { <tr role=role("row")>{cells}</tr> }
                        })
                        .collect_view()
                }}
            </tfoot>
        }
    });

    view! {
        <div
            class=class_attr(own, class)
            role="region"
            aria-labelledby=caption_id
            tabindex="0"
        >
            <table class="table" role=role("table")>
                <caption id=caption_for class=hide_caption.then_some("sr-only")>
                    {move || caption.get()}
                </caption>
                <thead role=role("rowgroup")>
                    <tr role=role("row")>{head}</tr>
                </thead>
                <tbody role=role("rowgroup")>{body}</tbody>
                {foot}
            </table>
        </div>
    }
}

/// The cells of one row: `td` per column (`.num` for numbers); in the stacked layout each with
/// its column's title as `data-label` and the cell role.
fn row_cells<R: 'static>(columns: &[Column<R>], row: &R, stacked: bool) -> impl IntoView + use<R> {
    columns
        .iter()
        .map(|column| {
            let title = column.title;
            view! {
                <td
                    class=column.numeric.then_some("num")
                    role=stacked.then_some("cell")
                    data-label=move || stacked.then(|| title.get())
                >
                    {(column.cell)(row)}
                </td>
            }
        })
        .collect_view()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_turns_a_column_round_and_starts_a_new_one_ascending() {
        assert_eq!(next_sort(None, 1), (1, SortDir::Ascending));
        assert_eq!(
            next_sort(Some((1, SortDir::Ascending)), 1),
            (1, SortDir::Descending)
        );
        assert_eq!(
            next_sort(Some((1, SortDir::Descending)), 1),
            (1, SortDir::Ascending)
        );
        assert_eq!(
            next_sort(Some((1, SortDir::Descending)), 0),
            (0, SortDir::Ascending)
        );
    }

    #[test]
    fn rows_sort_both_ways_and_equal_rows_keep_their_order() {
        let rows = vec![(2, "b"), (1, "x"), (2, "a"), (1, "y")];
        let by_number = |a: &(i32, &str), b: &(i32, &str)| a.0.cmp(&b.0);
        assert_eq!(
            sorted_rows(&rows, &by_number, SortDir::Ascending),
            vec![(1, "x"), (1, "y"), (2, "b"), (2, "a")]
        );
        assert_eq!(
            sorted_rows(&rows, &by_number, SortDir::Descending),
            vec![(2, "b"), (2, "a"), (1, "x"), (1, "y")]
        );
        assert_eq!(rows[0], (2, "b"), "the input is not changed");
    }

    #[test]
    fn aria_sort_values() {
        assert_eq!(SortDir::Ascending.aria(), "ascending");
        assert_eq!(SortDir::Descending.aria(), "descending");
    }

    #[test]
    fn a_column_can_be_sorted_by_a_key() {
        let owner = Owner::new();
        owner.with(|| {
            let column = Column::<(i32, i32)>::text("Number", |r| r.0.to_string())
                .numeric()
                .sortable_by(|r| r.1);
            let compare = column.compare.clone().expect("sortable");
            assert_eq!(compare(&(0, 1), &(0, 2)), Ordering::Less);
            assert!(column.numeric);
        });
    }
}

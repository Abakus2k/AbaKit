//! A data table: our own classes, a caption, numeric columns, sortable headers, a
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
//! 0.5.0: footer rows (`tfoot`, drawn by the same columns, never sorted; fixture
//! `widgets/table-footer`), a class per body row from the row (`row_class`; fixture
//! `widgets/table-row-class`) and an opt-in stacked phone layout (`div.table-wrap.stacked`: below
//! 700 px each row is a block of its cells, each `td[data-label]` with its column's title above
//! it; the table, its row groups, rows, header cells and cells carry their roles, which a browser
//! may drop when the stylesheet changes their `display`; fixture `widgets/table-stacked`).
//!
//! 0.6.0: a cell that spans columns ([`Column::span_when`]; fixture `widgets/table-span`), a row
//! header column ([`Column::row_header`]: `th[scope=row]` in the body and the foot; fixture
//! `widgets/table-row-header`) and a signed cell ([`Column::signed`], the tones of a Delta;
//! fixture `widgets/table-signed`). The maud `Table` writes the same markup (and a column sorted
//! by the server, which this table does itself with its header buttons); the caption stays within
//! the frame's visible width in the stylesheet.
//!
//! 0.11.0: rows that keep their identity (`key`): a row's cells stay in the document through a
//! sort, an insert and a live update and are changed in place, so the focus, a typed text or an
//! open fold stays with its record; and an `id` for the caption.
//!
//! 0.12.0: columns that stand still. A column may have a width in digits
//! ([`Column::width_chars`]); with a width on any column the table has a fixed layout
//! (`table.fixed.least-N` and a `colgroup` with one `col.ch-N` per column that has a width), so
//! what a cell holds no longer moves the columns. [`Column::one_line`] keeps a cell on one line
//! and cuts what does not fit with an ellipsis (`.one-line`; fixture `widgets/table-fixed`).

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::Arc;

use aba_core::table::{
    MOST_LINES, column_width, least_class, lines_class, width_chars, width_class,
};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::util::{active_element, after, uid};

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

/// The tone of a signed cell ([`Column::signed`]): the tones of a Delta. The cell's text always
/// carries the sign (or an arrow); the colour only repeats it.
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

type CellFn<R> = Arc<dyn Fn(&R) -> AnyView + Send + Sync>;
type CompareFn<R> = Arc<dyn Fn(&R, &R) -> Ordering + Send + Sync>;
type ToneFn<R> = Arc<dyn Fn(&R) -> Option<CellTone> + Send + Sync>;
type WhenFn<R> = Arc<dyn Fn(&R) -> bool + Send + Sync>;
type TextFn<R> = Arc<dyn Fn(&R) -> String + Send + Sync>;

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
    row_header: bool,
    tone: Option<ToneFn<R>>,
    span: Option<(usize, WhenFn<R>)>,
    cell: CellFn<R>,
    compare: Option<CompareFn<R>>,
    /// The text of a text column's cell, for its `title` when it is cut.
    text: Option<TextFn<R>>,
    width: Option<u8>,
    one_line: bool,
    /// The number of lines of its cells (0 for none given).
    lines: u8,
}

impl<R> Clone for Column<R> {
    fn clone(&self) -> Self {
        Column {
            title: self.title,
            numeric: self.numeric,
            row_header: self.row_header,
            tone: self.tone.clone(),
            span: self.span.clone(),
            cell: self.cell.clone(),
            compare: self.compare.clone(),
            text: self.text.clone(),
            width: self.width,
            one_line: self.one_line,
            lines: self.lines,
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
            row_header: false,
            tone: None,
            span: None,
            cell: Arc::new(cell),
            compare: None,
            text: None,
            width: None,
            one_line: false,
            lines: 0,
        }
    }

    /// A column whose cell is a text.
    pub fn text(
        title: impl Into<Signal<String>>,
        get: impl Fn(&R) -> String + Send + Sync + 'static,
    ) -> Self {
        let get: TextFn<R> = Arc::new(get);
        let shown = get.clone();
        let mut column = Column::new(title, move |row| view! { {shown(row)} }.into_any());
        column.text = Some(get);
        column
    }

    /// Numbers: the column is aligned to the right, with tabular figures.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }

    /// The cells of this column name their row: `th[scope=row]` in the body and the foot, with a
    /// readable minimum width. Use it for the column that says what a row is (a name, a day).
    pub fn row_header(mut self) -> Self {
        self.row_header = true;
        self
    }

    /// A signed column: `tone` gives a row's tone (`None` for none), and the cell's text takes
    /// its colour (`up`, `down`, `flat`, the tones of a Delta). The text must carry the sign or
    /// an arrow itself; colour is never the only sign.
    pub fn signed(mut self, tone: impl Fn(&R) -> Option<CellTone> + Send + Sync + 'static) -> Self {
        self.tone = Some(Arc::new(tone));
        self
    }

    /// For the rows `when` is true of, this column's cell spans `columns` columns (cut at the
    /// last one), and the columns it covers have no cell of their own in that row: a reference
    /// row with one note in place of three empty cells. The cell keeps this column's look
    /// (numeric, row header) and shows this column's cell.
    pub fn span_when(
        mut self,
        columns: usize,
        when: impl Fn(&R) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.span = Some((columns.max(1), Arc::new(when)));
        self
    }

    /// The column has room for `chars` digits beside its padding, whatever is in it (0.12.0):
    /// 0 counts as 1, more than 40 as 40, and a column that sorts has 4 at least, so its button
    /// can be pressed. With a width on any column the table has a fixed
    /// layout: the columns with a width keep it, the others share the rest, and a new value
    /// moves no column. A table that is narrower than its columns need scrolls sideways in its
    /// frame. A value that is wider than its column wraps and so makes its row higher; with
    /// [`one_line`](Column::one_line) it is cut instead.
    pub fn width_chars(mut self, chars: u8) -> Self {
        self.width = Some(width_chars(chars));
        self
    }

    /// The cells of this column stay on one line (0.12.0): what does not fit ends in an
    /// ellipsis. A [`Column::text`] then carries the whole text as the cell's `title`; a column
    /// whose cell is a view has none. In a table without widths the column is as wide as the
    /// longest text, so nothing is cut. It takes the place of [`lines`](Column::lines).
    pub fn one_line(mut self) -> Self {
        self.one_line = true;
        self.lines = 0;
        self
    }

    /// The cells of this column have `lines` lines (0.13.0), 1 to 4: what does not fit is cut
    /// with an ellipsis, and the room of all of them is kept for a shorter and an empty text, so a
    /// new value moves no row. 0 is none given, more than 4 counts as 4; `lines(1)` looks as
    /// [`one_line`](Column::one_line) does, whose place it takes. The cell's content stands in a
    /// `span`, so the cell keeps its role and its `data-label`; a [`Column::text`] carries the
    /// whole text as that span's `title`, a column whose cell is a view has none. Nobody reads a
    /// `title` on a phone, and what is cut cannot be reached: what matters stands in the first
    /// line (or the row leads to the detail), and links and buttons do not belong in such a cell.
    /// Without a [`width_chars`](Column::width_chars) the column is as wide as its longest text
    /// asks, and a new value may move the columns.
    pub fn lines(mut self, lines: u8) -> Self {
        self.lines = lines.min(MOST_LINES);
        if self.lines > 0 {
            self.one_line = false;
        }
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

/// The rows of a keyed list: the keys in the order the rows came, and each key's row.
pub(crate) struct Keyed<R> {
    pub(crate) keys: Vec<String>,
    pub(crate) rows: HashMap<String, R>,
}

/// `list` under the keys `key` gives (it gets a row's place too). A key that is there already gets
/// a number of its own, so no row is lost.
pub(crate) fn keyed<R>(list: Vec<R>, mut key: impl FnMut(usize, &R) -> String) -> Keyed<R> {
    let mut keys = Vec::with_capacity(list.len());
    let mut rows = HashMap::with_capacity(list.len());
    for (at, row) in list.into_iter().enumerate() {
        let mut own = key(at, &row);
        if rows.contains_key(&own) {
            // One of the numbers up to the rows there are (and two more) is free.
            own = (2..=rows.len() + 2)
                .map(|n| format!("{own}\u{1}{n}"))
                .find(|other| !rows.contains_key(other))
                .unwrap_or(own);
        }
        keys.push(own.clone());
        rows.insert(own, row);
    }
    Keyed { keys, rows }
}

/// What can have the focus inside a row.
const CONTROLS: &str = "a[href], button, input, select, textarea, summary, [tabindex]";

/// The elements of `selector` under `within`, in order.
fn all(within: &web_sys::Element, selector: &str) -> Vec<web_sys::Element> {
    let Ok(found) = within.query_selector_all(selector) else {
        return Vec::new();
    };
    (0..found.length())
        .filter_map(|i| found.get(i))
        .filter_map(|node| node.dyn_into::<web_sys::Element>().ok())
        .collect()
}

/// Gives `el` the focus without scrolling to it.
fn focus_still(el: web_sys::Element) {
    if let Ok(el) = el.dyn_into::<web_sys::HtmlElement>() {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = el.focus_with_options(&options);
    }
}

/// Rows that move in the document (a sort, another order from the app) take the focus out of the
/// element that had it, and a removed row takes its controls along. Called before the list is
/// changed: when the focus is in `within` and the change drops it, it goes back to the same
/// element; when that is gone, to the control at its place in its row, else in the row that now
/// stands there, else to the `frame` around the list. `rows` selects the rows under `within`.
pub(crate) fn hold_focus(
    within: Option<web_sys::Element>,
    rows: &'static str,
    frame: &'static str,
) {
    let Some(within) = within else {
        return;
    };
    let Some(active) = active_element().filter(|active| within.contains(Some(active))) else {
        return;
    };
    let place = all(&within, rows)
        .into_iter()
        .enumerate()
        .find(|(_, row)| row.contains(Some(&active)))
        .map(|(at, row)| {
            let control = all(&row, CONTROLS)
                .iter()
                .position(|own| *own == active)
                .unwrap_or(0);
            (row, at, control)
        });
    // After the effects that change the list, which are done before a timer runs.
    after(0, move || {
        let lost = active_element().is_none_or(|now| now.tag_name() == "BODY");
        if !lost {
            return;
        }
        if active.is_connected() {
            focus_still(active);
            return;
        }
        let next = place.and_then(|(row, at, control)| {
            let row = if row.is_connected() {
                Some(row)
            } else {
                let mut now = all(&within, rows);
                let last = now.len().checked_sub(1)?;
                Some(now.swap_remove(at.min(last)))
            }?;
            let mut own = all(&row, CONTROLS);
            let last = own.len().checked_sub(1)?;
            Some(own.swap_remove(control.min(last)))
        });
        if let Some(next) = next {
            focus_still(next);
        } else if let Some(frame) = within.closest(frame).ok().flatten() {
            if !frame.has_attribute("tabindex") {
                let _ = frame.set_attribute("tabindex", "-1");
            }
            focus_still(frame);
        }
    });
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
///
/// Rows that can move (a sort, a list that grows at its start, a live table) need a `key`, or a
/// focused button, an open fold or a typed text stays at its place while another record moves in:
///
/// ```ignore
/// <DataTable caption="Tasks" columns=columns rows=tasks key=Callback::new(|t: Task| t.id.to_string()) />
/// ```
///
/// With a `key`, a change of `rows` draws each row's cells again in place (a text that stayed the
/// same is left alone, but a component made inside a cell is a new one: an open menu closes, an
/// armed confirm disarms). A table whose rows change while they are used gets a `version` too:
///
/// ```ignore
/// <DataTable caption="Rigs" columns=columns rows=rigs key=Callback::new(|r: Rig| r.id.to_string())
///     version=Callback::new(|r: Rig| format!("{} {}", r.state, r.load)) />
/// ```
///
/// Without one, what a cell must remember past a new value belongs to the app (a signal outside
/// the cell). A removed row passes its focus to the same control of the row that takes its place.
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
    /// What names a row's record (0.11.0): a row keeps its place in the document under its key,
    /// through a sort, an insert and a live update. Keys are unique within the table.
    #[prop(optional)]
    key: Option<Callback<R, String>>,
    /// What a row's cells show, as one text (0.11.0, with `key`): a row's cells are drawn again
    /// only when it changes, so the components in the other rows keep their state.
    #[prop(optional)]
    version: Option<Callback<R, String>>,
    /// The id of the caption, when the app needs it (0.11.0; otherwise one is made).
    #[prop(optional, into)]
    id: Option<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView
where
    R: Clone + Send + Sync + 'static,
{
    let caption_id = id.unwrap_or_else(|| uid("t"));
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

    let fixed = columns.iter().any(|column| column.width.is_some());
    let table_class = if fixed {
        let width_of = |column: &Column<R>| column_width(column.width, column.compare.is_some());
        let least = least_class(columns.iter().map(width_of));
        format!("table fixed {least}")
    } else {
        "table".to_string()
    };
    let colgroup = fixed.then(|| {
        let cols = columns
            .iter()
            .map(|column| {
                let width = column_width(column.width, column.compare.is_some());
                view! { <col class=width.map(width_class) /> }
            })
            .collect_view();
        view! { <colgroup>{cols}</colgroup> }
    });

    let body_ref = NodeRef::<leptos::html::Tbody>::new();
    let empty_row = move || {
        view! {
            <tr role=role("row")>
                <td class="table-empty" colspan=column_count.to_string() role=role("cell")>
                    {move || empty_text.get()}
                </td>
            </tr>
        }
    };
    let class_of = move |row: &R| {
        row_class
            .map(|class_of| class_of.run(row.clone()))
            .filter(|class| !class.trim().is_empty())
    };

    let body = match key {
        // By place: the whole body follows the rows.
        None => {
            let columns = columns.clone();
            (move || {
                let mut list = rows.get();
                if let Some((index, dir)) = sort_state.get()
                    && let Some(compare) = columns.get(index).and_then(|c| c.compare.clone())
                {
                    list = sorted_rows(&list, &*compare, dir);
                }
                if list.is_empty() {
                    return empty_row().into_any();
                }
                list.into_iter()
                    .map(|row| {
                        let class = class_of(&row);
                        let cells = row_cells(&columns, &row, stacked);
                        view! {
                            <tr class=class role=role("row")>
                                {cells}
                            </tr>
                        }
                    })
                    .collect_view()
                    .into_any()
            })
            .into_any()
        }
        // By key: a row stays in the document; its cells and its place follow the rows.
        Some(key) => {
            let held = move || {
                hold_focus(
                    body_ref.get_untracked().map(Into::into),
                    ":scope > tr",
                    ".table-wrap",
                )
            };
            let data = Memo::new_owning(move |_: Option<Arc<Keyed<R>>>| {
                held();
                let list = keyed(rows.get(), |_, row| key.run(row.clone()));
                (Arc::new(list), true)
            });
            let order = {
                let columns = columns.clone();
                Memo::new(move |_| {
                    held();
                    let data = data.get();
                    let mut keys = data.keys.clone();
                    if let Some((index, dir)) = sort_state.get()
                        && let Some(compare) = columns.get(index).and_then(|c| c.compare.clone())
                    {
                        keys.sort_by(|a, b| {
                            let (a, b) = (&data.rows[a], &data.rows[b]);
                            match dir {
                                SortDir::Ascending => compare(a, b),
                                SortDir::Descending => compare(b, a),
                            }
                        });
                    }
                    keys
                })
            };
            let columns = columns.clone();
            let draw = move |key: String| {
                let key = StoredValue::new(key);
                let row = move || data.with(|d| key.with_value(|k| d.rows.get(k).cloned()));
                let columns = columns.clone();
                let own =
                    version.map(|version| Memo::new(move |_| row().map(|row| version.run(row))));
                let cells = move || {
                    let now = match own {
                        Some(own) => {
                            own.with(|_| ());
                            untrack(row)
                        }
                        None => row(),
                    };
                    now.map(|row| row_cells(&columns, &row, stacked))
                };
                view! {
                    <tr class=move || row().and_then(|row| class_of(&row)) role=role("row")>
                        {cells}
                    </tr>
                }
            };
            let none = Memo::new(move |_| order.with(Vec::is_empty));
            view! {
                {move || none.get().then(empty_row)}
                <For each=move || order.get() key=|key| key.clone() children=draw />
            }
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
            <table class=table_class role=role("table")>
                <caption id=caption_for class=hide_caption.then_some("sr-only")>
                    {move || caption.get()}
                </caption>
                {colgroup}
                <thead role=role("rowgroup")>
                    <tr role=role("row")>{head}</tr>
                </thead>
                <tbody node_ref=body_ref role=role("rowgroup")>{body}</tbody>
                {foot}
            </table>
        </div>
    }
}

/// The cells of one row: `td` per column (`.num` for numbers; a row header column writes
/// `th[scope=row]`); a column's cell may span the columns after it (`span_when`) and carry a tone
/// (`signed`); in the stacked layout each cell has its column's title as `data-label` and its
/// role.
fn row_cells<R: 'static>(columns: &[Column<R>], row: &R, stacked: bool) -> impl IntoView + use<R> {
    let mut cells: Vec<AnyView> = Vec::new();
    let mut covered = 0;
    for (at, column) in columns.iter().enumerate() {
        if covered > 0 {
            covered -= 1;
            continue;
        }
        let span = column
            .span
            .as_ref()
            .filter(|(_, when)| when(row))
            .map(|(count, _)| (*count).min(columns.len() - at))
            .filter(|count| *count > 1);
        covered = span.map_or(0, |count| count - 1);
        let class = [
            column.numeric.then_some("num"),
            column
                .tone
                .as_ref()
                .and_then(|tone| tone(row))
                .map(CellTone::class),
            column.one_line.then_some("one-line"),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
        let class = (!class.is_empty()).then_some(class);
        let colspan = span.map(|count| count.to_string());
        let whole = column
            .text
            .as_ref()
            .filter(|_| column.one_line)
            .map(|text| text(row))
            .filter(|text| !text.is_empty());
        let title = column.title;
        let label = move || stacked.then(|| title.get());
        let content = match lines_class(column.lines) {
            Some(lines) => {
                let whole = column
                    .text
                    .as_ref()
                    .map(|text| text(row))
                    .filter(|text| !text.is_empty());
                view! {
                    <span class=lines title=whole>
                        {(column.cell)(row)}
                    </span>
                }
                .into_any()
            }
            None => (column.cell)(row),
        };
        cells.push(if column.row_header {
            view! {
                <th
                    scope="row"
                    class=class
                    colspan=colspan
                    title=whole
                    role=stacked.then_some("rowheader")
                    data-label=label
                >
                    {content}
                </th>
            }
            .into_any()
        } else {
            view! {
                <td
                    class=class
                    colspan=colspan
                    title=whole
                    role=stacked.then_some("cell")
                    data-label=label
                >
                    {content}
                </td>
            }
            .into_any()
        });
    }
    cells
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
    fn a_doubled_key_loses_no_row() {
        let list = keyed(vec!["a", "b", "a", "a"], |_, row| row.to_string());
        assert_eq!(list.keys, ["a", "b", "a\u{1}2", "a\u{1}3"]);
        assert_eq!(list.rows.len(), 4);
        assert_eq!(list.rows["a\u{1}2"], "a");
        let by_place = keyed(vec!["x", "x"], |at, _| at.to_string());
        assert_eq!(by_place.keys, ["0", "1"]);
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

//! DayGroupList: rows grouped under day headings (0.6.0), for a list that runs over days: the
//! transactions of a month, the entries of a diary.
//!
//! The maud twin is `aba_kit::ui` `DayGroups`; both write the markup of the fixture
//! `tests/contract/maud/day-groups.html`:
//! `div.day-groups > div.day-group > h3.day-heading > time[datetime] + ul.day-rows > li`.
//! The heading is the day in the long form of the language ("16 Dec 2026", "16. Dez. 2026");
//! with `sticky_headings` the heading of the day being read stays at the top of the page while
//! its rows scroll (under a sticky `FilterBar` the app sets `--filter-bar-h` to the bar's
//! height). Classes: `57-data.css`.
//!
//! 0.11.0: a day keeps its group under its date, and with `key` a row keeps its `li` under its
//! own key, so the focus or an open fold stays with its record when a day or a row comes in above.

use std::sync::Arc;

use aba_core::chart::{Day, day_label_long};
use leptos::prelude::*;

use super::common::join_class;
use super::table::{Keyed, hold_focus, keyed};
use crate::lang::use_lang;

/// The days that have rows, each with its date, under their keys.
type Days<T> = Arc<Keyed<(Day, Vec<T>)>>;

/// Rows under day headings, in the order the app gives (newest first or oldest first): one group
/// per `(day, rows)` entry, a heading with the day as `<time>`, then one `li` per row, drawn by
/// `row`. A day without rows is left out. The groups are a signal: the list follows a filter, a
/// month, a language.
///
/// ```ignore
/// <DayGroupList
///     groups=Signal::derive(move || by_day(transactions.get()))
///     row=Callback::new(move |t: Transaction| view! { <span>{t.payee}</span> }.into_any())
///     sticky_headings=true
///     key=Callback::new(|t: Transaction| t.id.to_string())
/// />
/// ```
#[component]
pub fn DayGroupList<T>(
    /// The days with their rows.
    #[prop(into)]
    groups: Signal<Vec<(Day, Vec<T>)>>,
    /// Draws one row (the content of its `li`).
    #[prop(into)]
    row: Callback<T, AnyView>,
    /// The heading of the day being read sticks to the top of the page.
    #[prop(optional, into)]
    sticky_headings: Signal<bool>,
    /// What names a row's record (0.11.0), unique within its day: the row keeps its `li` under
    /// it when the list changes. Without it, rows are matched by their place in the day.
    #[prop(optional)]
    key: Option<Callback<T, String>>,
    /// What a row shows, as one text (0.11.0, with `key`): a row is drawn again only when it
    /// changes, so the components in the other rows keep their state.
    #[prop(optional)]
    version: Option<Callback<T, String>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView
where
    T: Clone + Send + Sync + 'static,
{
    let lang = use_lang();
    let root_class = move || {
        let own = if sticky_headings.get() {
            "day-groups sticky"
        } else {
            "day-groups"
        };
        join_class(own, class.get())
    };
    let root = NodeRef::<leptos::html::Div>::new();
    let held = move || {
        hold_focus(
            root.get_untracked().map(Into::into),
            ".day-rows > li",
            ".day-groups",
        )
    };
    // The days that have rows, under their date.
    let days = Memo::new_owning(move |_: Option<Days<T>>| {
        held();
        let list: Vec<(Day, Vec<T>)> = groups
            .get()
            .into_iter()
            .filter(|(_, rows)| !rows.is_empty())
            .collect();
        (Arc::new(keyed(list, |_, (day, _)| day.iso())), true)
    });
    let order = Memo::new(move |_| days.with(|d| d.keys.clone()));
    let group = move |date: String| {
        let day = days.with_untracked(|d| d.rows.get(&date).map(|(day, _)| *day));
        let items = Memo::new_owning(move |_: Option<Arc<Keyed<T>>>| {
            let list = days.with(|d| d.rows.get(&date).map(|(_, rows)| rows.clone()));
            let list = keyed(list.unwrap_or_default(), |at, item| {
                key.map_or_else(|| at.to_string(), |key| key.run(item.clone()))
            });
            (Arc::new(list), true)
        });
        let item_order = Memo::new(move |_| items.with(|i| i.keys.clone()));
        let draw = move |own: String| {
            let own = StoredValue::new(own);
            let item = move || items.with(|i| own.with_value(|k| i.rows.get(k).cloned()));
            let shown =
                version.map(|version| Memo::new(move |_| item().map(|item| version.run(item))));
            let drawn = move || {
                let now = match shown {
                    Some(shown) => {
                        shown.with(|_| ());
                        untrack(item)
                    }
                    None => item(),
                };
                now.map(|item| row.run(item))
            };
            view! { <li>{drawn}</li> }
        };
        day.map(|day| {
            view! {
                <div class="day-group">
                    <h3 class="day-heading">
                        <time datetime=day.iso()>{move || day_label_long(lang.get(), day)}</time>
                    </h3>
                    <ul class="day-rows">
                        <For each=move || item_order.get() key=|key| key.clone() children=draw />
                    </ul>
                </div>
            }
        })
    };
    view! {
        <div node_ref=root class=root_class>
            <For each=move || order.get() key=|key| key.clone() children=group />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_is_the_long_day_in_the_language() {
        let day = Day::from_ymd(2026, 12, 16).expect("a day");
        assert_eq!(day_label_long(aba_core::Lang::English, day), "16 Dec 2026");
        assert_eq!(day.iso(), "2026-12-16");
    }
}

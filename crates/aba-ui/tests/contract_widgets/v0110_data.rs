//! 0.11.0, the Leptos data widgets against the fixtures the maud twins match: the meter without
//! a value text and with a label of markup, the table without rows, keyed rows and the
//! caption's id.

use super::*;

/// The fixtures of tests/contract/widgets/ this file compares that no other list has.
pub(super) const TESTED: &[&str] = &[
    "widgets/meter-plain",
    "widgets/meter-label-view",
    "widgets/table-empty",
];

#[test]
fn a_meter_without_a_value_text_writes_its_number() {
    check("widgets/meter-plain", || {
        view! { <Meter label="Share" value=0.1 + 0.2 max=1.0 /> }
    });
    let german = render(Lang::German, || {
        view! { <Meter label="Anteil" value=0.1 + 0.2 max=1.0 /> }
    });
    assert!(german.contains(r#"aria-valuetext="0,3""#), "{german}");
}

#[test]
fn a_meter_and_a_bar_without_a_number_do_no_harm() {
    let html = render(Lang::English, || {
        view! {
            <Meter label="x" value=f64::NAN max=f64::INFINITY low=f64::NAN high=2.0 />
            <ProgressBar label="y" value=f64::NAN />
        }
    });
    assert!(!html.contains("NaN") && !html.contains("inf"), "{html}");
    assert!(html.contains(r#"aria-valuetext="0""#), "{html}");
    assert!(!html.contains("low="), "{html}");
}

#[test]
fn a_label_view_leaves_the_plain_label_as_the_name() {
    check("widgets/meter-label-view", || {
        view! {
            <Meter
                label="m m"
                label_view=|| view! { "m" <sub>"m"</sub> }
                value=2.0
                max=5.0
            />
        }
    });
    let bar = render(Lang::English, || {
        view! { <ProgressBar label="m m" label_view=|| view! { <sub>"m"</sub> } value=1.0 /> }
    });
    let bar = aba_contract::norm(&bar);
    assert!(
        bar.contains(r#"<span class="sr-only">m m</span>"#) && bar.contains("aria-hidden"),
        "{bar}"
    );
}

#[test]
fn a_table_without_rows_is_the_row_of_the_maud_twin() {
    check("widgets/table-empty", || {
        view! { <DataTable caption="Values" columns=plain_columns() rows=no_rows() /> }
    });
    check("widgets/table-empty", || {
        view! {
            <DataTable
                caption="Values"
                columns=plain_columns()
                rows=no_rows()
                key=Callback::new(|n: Nutrient| n.name.to_string())
            />
        }
    });
}

#[test]
fn a_keyed_table_has_the_markup_of_a_table_and_takes_an_id() {
    let key = Callback::new(|n: Nutrient| n.name.to_string());
    check("widgets/table", || {
        view! { <DataTable caption="Nutrition" columns=plain_columns() rows=nutrients() key=key /> }
    });
    check("widgets/table-sorted", || {
        view! {
            <DataTable
                caption="Nutrition"
                columns=sortable_columns()
                rows=nutrients()
                sort=(0, SortDir::Ascending)
                key=key
            />
        }
    });
    let by_amount = render(Lang::English, || {
        view! {
            <DataTable
                caption="Nutrition"
                columns=sortable_columns()
                rows=nutrients()
                sort=(1, SortDir::Descending)
                key=key
                id="food"
            />
        }
    });
    let rows = by_amount
        .find("Protein")
        .zip(by_amount.find("Fat"))
        .expect("both rows");
    assert!(rows.0 < rows.1, "{by_amount}");
    assert!(
        by_amount.contains(r#"<caption id="food""#)
            && by_amount.contains(r#"aria-labelledby="food""#),
        "{by_amount}"
    );
}

#[test]
fn a_keyed_day_list_has_the_markup_of_the_twins() {
    let day = |d| aba_core::chart::Day::from_ymd(2026, 12, d).expect("a day");
    let groups = vec![
        (day(16), vec!["Rent", "Coffee"]),
        (day(15), vec!["Train ticket"]),
        (day(14), vec![]),
    ];
    check("maud/day-groups", || {
        view! {
            <DayGroupList
                groups=Signal::stored(groups.clone())
                row=Callback::new(|row: &'static str| row.into_any())
                sticky_headings=true
                key=Callback::new(|row: &'static str| row.to_string())
            />
        }
    });
}

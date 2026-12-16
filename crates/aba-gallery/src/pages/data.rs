//! The gallery pages of the 0.6.0 data widgets (`/data/<slug>`): `Stat` and `Stats`, `Delta` and
//! `MoneyText`, `FilterBar`, `MonthStepper`, `RangePresets` and the table's new columns, German
//! and English (the language switch) and in both densities (the density switch, or
//! `?density=compact`), on invented data.
//!
//! | Page | Holds |
//! |---|---|
//! | `/data/stats` | a Stat, a full one (change, note, spark), the delta tones, six tiles in a row |
//! | `/data/values` | `Delta` (percent, lower is better, absolute, money) and `MoneyText` (signs) |
//! | `/data/controls` | `FilterBar` (also sticky), `MonthStepper` (middle, at the ends, clamped, year turn), `RangePresets` |
//! | `/data/tables` | `DataTable` with a row header, numeric and signed columns, a footer, a spanning cell, a hidden caption, the stacked layout and a sortable header |
//!
//! `DayGroupList` (the Leptos twin of the maud `DayGroups`) has its page under `/widgets/files`.
//! The states carry the names of the maud twins' pages (`crates/aba-browser-tests/src/maud_pages/
//! charts.rs`) and each section has the id `state-<name>`.

use aba_core::format;
use aba_ui::{
    Better, CellTone, Column, DataTable, Delta, DeltaValue, FilterBar, LinkChips, Money, MoneyText,
    Month, MonthStepper, RangePresets, Sign, SortDir, Sparkline, Stat, Stats, use_lang,
};
use leptos::prelude::*;

use super::charts::{NAMES, state, wave};
use super::{Area, Frame, PageDef};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![
            PageDef {
                slug: "stats",
                title: "Stat and Stats",
                about: "A figure with its change, note and spark; six tiles in a row (0.6.0).",
                frame: Frame::Gallery,
                view: stats_page,
            },
            PageDef {
                slug: "values",
                title: "Delta and money",
                about: "Changes in every direction and tone; amounts with and without a sign (0.6.0).",
                frame: Frame::Gallery,
                view: values_page,
            },
            PageDef {
                slug: "controls",
                title: "Filter bar, month stepper, range presets",
                about: "The controls above a data page; the bar sticks while the page scrolls (0.6.0).",
                frame: Frame::Gallery,
                view: controls_page,
            },
            PageDef {
                slug: "tables",
                title: "Table: row header, signed cells, span, footer",
                about: "The 0.6.0 table columns and the hidden caption (0.6.0).",
                frame: Frame::Gallery,
                view: tables_page,
            },
        ],
        _ => Vec::new(),
    }
}

// ---- Stat and Stats ----------------------------------------------------------------------------

fn stats_page() -> AnyView {
    let lang = use_lang();
    let percent = move |x: f64| Signal::derive(move || format::percent(lang.get(), x, 1));
    let money = move |cents: i64| {
        Signal::derive(move || format::money(lang.get(), Money::eur(cents), Sign::Auto))
    };
    view! {
        {state("stat", view! { <Stat label="Balance" value=money(120_450) /> })}
        {state(
            "stat-full",
            view! {
                <Stat
                    label="Return"
                    value=percent(12.4)
                    note="since Monday"
                    delta=|| view! { <Delta value=DeltaValue::Pct(2.1) /> }
                    spark=|| view! { <Sparkline values=wave(2, 30) /> }
                />
            },
        )}
        {state(
            "stat-delta-tones",
            view! {
                <Stats>
                    <Stat
                        label="Profit"
                        value=money(84_200)
                        delta=|| {
                            view! { <Delta value=DeltaValue::Money(Money::eur(1_250)) /> }
                        }
                    />
                    <Stat
                        label="Cost"
                        value=money(31_000)
                        delta=|| {
                            view! {
                                <Delta
                                    value=DeltaValue::Money(Money::eur(-1_250))
                                    better=Better::Lower
                                />
                            }
                        }
                    />
                    <Stat
                        label="Cost up"
                        value=money(32_500)
                        delta=|| {
                            view! {
                                <Delta
                                    value=DeltaValue::Money(Money::eur(1_500))
                                    better=Better::Lower
                                />
                            }
                        }
                    />
                    <Stat
                        label="Count"
                        value="42"
                        delta=|| {
                            view! { <Delta value=DeltaValue::Abs(0.0) digits=0 /> }
                        }
                    />
                </Stats>
            },
        )}
        {state(
            "stats-six",
            view! {
                <Stats>
                    {(0..6)
                        .map(|k| {
                            let v = [2.1_f64, -0.8, 5.5, 0.0, -3.2, 1.4][k];
                            view! {
                                <Stat
                                    label=NAMES[k]
                                    value=percent(v + 10.0)
                                    delta=move || view! { <Delta value=DeltaValue::Pct(v) /> }
                                    spark=move || view! { <Sparkline values=wave(k, 20) /> }
                                />
                            }
                        })
                        .collect_view()}
                </Stats>
            },
        )}
    }
    .into_any()
}

// ---- delta and money ---------------------------------------------------------------------------

fn values_page() -> AnyView {
    view! {
        {state(
            "delta-percent",
            view! {
                <p>
                    <Delta value=DeltaValue::Pct(2.1) />
                    " "
                    <Delta value=DeltaValue::Pct(-2.1) />
                    " "
                    <Delta value=DeltaValue::Pct(0.0) />
                </p>
            },
        )}
        {state(
            "delta-lower-is-better",
            view! {
                <p>
                    <Delta value=DeltaValue::Pct(-3.4) better=Better::Lower />
                    " "
                    <Delta value=DeltaValue::Pct(3.4) better=Better::Lower />
                    " "
                    <Delta value=DeltaValue::Pct(0.0) better=Better::Lower />
                </p>
            },
        )}
        {state(
            "delta-abs",
            view! {
                <p>
                    <Delta value=DeltaValue::Abs(3.0) />
                    " "
                    <Delta value=DeltaValue::Abs(-0.5) />
                    " "
                    <Delta value=DeltaValue::Abs(0.04) digits=1 />
                </p>
            },
        )}
        {state(
            "delta-money",
            view! {
                <p>
                    <Delta value=DeltaValue::Money(Money::eur(125_000)) />
                    " "
                    <Delta value=DeltaValue::Money(Money::eur(-5)) />
                    " "
                    <Delta value=DeltaValue::Abs(12.0) digits=0 />
                </p>
            },
        )}
        {state(
            "money",
            view! {
                <p>
                    <MoneyText money=Money::eur(123_456) />
                    " "
                    <MoneyText money=Money::eur(-5) />
                    " "
                    <MoneyText money=Money::eur(0) />
                    " "
                    <MoneyText money=Money::eur(10_000_000_000) />
                </p>
            },
        )}
        {state(
            "money-sign-always",
            view! {
                <p>
                    <MoneyText money=Money::eur(250) sign=Sign::Always />
                    " "
                    <MoneyText money=Money::eur(-250) sign=Sign::Always />
                    " "
                    <MoneyText money=Money::eur(-250) sign=Sign::Never />
                </p>
            },
        )}
    }
    .into_any()
}

// ---- controls ----------------------------------------------------------------------------------

/// The generation chips, `current` the key that is on.
fn generation_chips(current: &'static str) -> impl IntoView {
    let item = |key: &str, text: &str| (format!("?generation={key}"), text.to_string());
    view! {
        <LinkChips
            label="Generation"
            items=vec![item("g1", "Gen 1"), item("g2", "Gen 2"), item("all", "All")]
            current=format!("?generation={current}")
        />
    }
}

/// The range chips; `current` is the one that is on.
fn range_chips(current: &'static str) -> impl IntoView {
    let range = |text: &str| -> Signal<String> { text.to_string().into() };
    view! {
        <RangePresets
            presets=vec![
                ("d", range("Today")),
                ("w", range("Week")),
                ("m", range("Month")),
                ("all", range("All")),
            ]
            current=Signal::stored(current)
            href=Callback::new(|key: &'static str| format!("?range={key}"))
        />
    }
}

fn stepper(month: Month, min: Option<Month>, max: Option<Month>) -> AnyView {
    let month = Signal::stored(month);
    let href = Callback::new(|m: Month| format!("?month={}", m.iso()));
    match (min, max) {
        (None, None) => view! { <MonthStepper month href /> }.into_any(),
        (Some(min), None) => view! { <MonthStepper month href min /> }.into_any(),
        (None, Some(max)) => view! { <MonthStepper month href max /> }.into_any(),
        (Some(min), Some(max)) => view! { <MonthStepper month href min max /> }.into_any(),
    }
}

fn controls_page() -> AnyView {
    let this_month = Month::new(2026, 12);
    view! {
        {state(
            "filter-bar",
            view! { <FilterBar>{range_chips("w")} {generation_chips("all")}</FilterBar> },
        )}
        {state(
            "filter-bar-many",
            view! {
                <FilterBar>
                    {range_chips("m")} {generation_chips("g2")}
                    <LinkChips
                        label="Sort"
                        items=vec![
                            ("?sort=return".to_string(), "Return".to_string()),
                            ("?sort=name".to_string(), "Name".to_string()),
                            ("?sort=trades".to_string(), "Trades".to_string()),
                            ("?sort=drawdown".to_string(), "Drawdown".to_string()),
                        ]
                        current="?sort=return"
                    />
                </FilterBar>
            },
        )}
        {state(
            "filter-bar-sticky",
            view! {
                <p class="muted">
                    "The bar sticks below the page's top while the list under it scrolls."
                </p>
                <FilterBar sticky=true>{range_chips("w")} {generation_chips("g1")}</FilterBar>
                <ol>{(1..=60).map(|k| view! { <li>"Row " {k}</li> }).collect_view()}</ol>
            },
        )}
        {state("month-stepper", stepper(this_month, None, None))}
        {state(
            "month-stepper-min",
            stepper(Month::new(2026, 1), Some(Month::new(2026, 1)), None),
        )}
        {state("month-stepper-max", stepper(this_month, None, Some(this_month)))}
        {state(
            "month-stepper-clamped",
            stepper(Month::new(2027, 6), None, Some(this_month)),
        )}
        {state("month-stepper-new-year", stepper(Month::new(2027, 1), None, None))}
        {state("range-presets", range_chips("w"))}
        {state("range-presets-all", range_chips("all"))}
    }
    .into_any()
}

// ---- tables ------------------------------------------------------------------------------------

/// A row of the bots tables: invented name, return in percent, profit in cents.
#[derive(Clone)]
struct Bot {
    name: &'static str,
    ret: f64,
    cents: i64,
    /// A reference row: one note across every column.
    note: bool,
}

fn bots() -> Vec<Bot> {
    let bot = |name, ret, cents| Bot {
        name,
        ret,
        cents,
        note: false,
    };
    vec![
        bot("Alpha", 4.2, 120_450),
        bot("Bravo", -1.5, -8_000),
        bot("Cedar", 0.0, 0),
        bot("Delta", 2.8, 55_500),
    ]
}

fn tone(ret: f64) -> Option<CellTone> {
    Some(if ret > 0.0 {
        CellTone::Up
    } else if ret < 0.0 {
        CellTone::Down
    } else {
        CellTone::Flat
    })
}

/// The bots table's columns: a row header, a signed return and a money column, both numeric.
fn bot_columns() -> Vec<Column<Bot>> {
    let lang = use_lang();
    vec![
        Column::text("Name", |b: &Bot| b.name.to_string()).row_header(),
        Column::new("Return", move |b: &Bot| {
            let ret = b.ret;
            view! { {move || format::signed_percent(lang.get(), ret, 1)} }.into_any()
        })
        .numeric()
        .signed(|b| tone(b.ret)),
        Column::new("Profit", move |b: &Bot| {
            let cents = b.cents;
            view! { {move || format::money(lang.get(), Money::eur(cents), Sign::Auto)} }.into_any()
        })
        .numeric(),
    ]
}

fn tables_page() -> AnyView {
    let reference = vec![
        Bot {
            name: "Alpha",
            ret: 4.2,
            cents: 120_450,
            note: false,
        },
        Bot {
            name: "Reference: no trades in this range",
            ret: 0.0,
            cents: 0,
            note: true,
        },
    ];
    let spanning = vec![
        Column::text("Name", |b: &Bot| b.name.to_string())
            .row_header()
            .span_when(3, |b| b.note),
        Column::text("Return", |b: &Bot| format!("{:+.1}%", b.ret)).numeric(),
        Column::text("Profit", |b: &Bot| format!("{}", b.cents / 100)).numeric(),
    ];
    let no_bots: Vec<Bot> = Vec::new();
    let total = vec![Bot {
        name: "Total",
        ret: 2.0,
        cents: 167_950,
        note: false,
    }];
    view! {
        {state(
            "table-sorted-ascending",
            view! {
                <DataTable
                    caption="Bots"
                    columns=vec![
                        Column::text("Name", |b: &Bot| b.name.to_string())
                            .sortable_by(|b| b.name),
                        Column::text("Return", |b: &Bot| format!("{:+.1}%", b.ret))
                            .numeric()
                            .signed(|b| tone(b.ret))
                            .sortable(|a, b| a.ret.total_cmp(&b.ret)),
                        Column::text("Profit", |b: &Bot| format!("{}", b.cents / 100))
                            .numeric()
                            .sortable_by(|b| b.cents),
                    ]
                    rows=bots()
                    sort=(0, SortDir::Ascending)
                />
            },
        )}
        {state(
            "table-sorted-descending",
            view! {
                <DataTable
                    caption="Bots by profit"
                    columns=vec![
                        Column::text("Name", |b: &Bot| b.name.to_string())
                            .sortable_by(|b| b.name),
                        Column::text("Return", |b: &Bot| format!("{:+.1}%", b.ret))
                            .numeric()
                            .signed(|b| tone(b.ret))
                            .sortable(|a, b| a.ret.total_cmp(&b.ret)),
                        Column::text("Profit", |b: &Bot| format!("{}", b.cents / 100))
                            .numeric()
                            .sortable_by(|b| b.cents),
                    ]
                    rows=bots()
                    sort=(2, SortDir::Descending)
                />
            },
        )}
        {state(
            "table-unsorted",
            view! { <DataTable caption="Bots" columns=bot_columns() rows=bots() /> },
        )}
        {state(
            "table-row-header-footer",
            view! {
                <DataTable
                    caption="Bots by name"
                    columns=bot_columns()
                    rows=vec![
                        Bot {
                            name: "Bravo with a name long enough to wrap in the readable minimum width of the column",
                            ret: -1.5,
                            cents: -8_000,
                            note: false,
                        },
                        bots().remove(0),
                    ]
                    footer=total
                />
            },
        )}
        {state(
            "table-span",
            view! { <DataTable caption="A reference row" columns=spanning rows=reference /> },
        )}
        {state(
            "table-hidden-caption",
            view! {
                <DataTable
                    caption="The same values as the chart"
                    hide_caption=true
                    columns=vec![
                        Column::text("Day", |r: &(&'static str, &'static str)| r.0.to_string())
                            .row_header(),
                        Column::text("Value", |r: &(&'static str, &'static str)| r.1.to_string())
                            .numeric(),
                    ]
                    rows=vec![("1 Dec", "1.5"), ("2 Dec", "2.5")]
                />
            },
        )}
        {state(
            "table-stacked",
            view! { <DataTable caption="Bots" columns=bot_columns() rows=bots() stacked=true /> },
        )}
        {state(
            "table-empty",
            view! { <DataTable caption="Bots" columns=bot_columns() rows=no_bots /> },
        )}
    }
    .into_any()
}

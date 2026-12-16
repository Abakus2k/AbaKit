//! The maud gallery's pages of the 0.6.0 chart family and data widgets, served at `/maud/<slug>`
//! next to the pages of `maud_pages.rs`. Every state is a `section.gallery-state[data-state]` with
//! the id `state-<name>`, so `/maud/charts-line#state-line-gaps-break` leads to one state; the
//! language is the gallery's `?lang=de|en`, the look its `?scheme=` and `?palette=`, and two more
//! switches belong to these pages (see `maud_pages.rs`): `?density=compact` writes
//! `data-density="compact"` on `<html>` (`Shell::density`) and `?script=off` leaves
//! `/aba/aba-chart.js` out, so a chart shows what it does without the script.
//!
//! The data is invented and deterministic (no real series, names or amounts): twelve series with
//! negatives, gaps and a 77-point day axis, so every state is the same on every run and in the
//! Leptos gallery (`crates/aba-gallery/src/pages/charts.rs` and `data.rs` carry the same states
//! under the same names).
//!
//! | Page | Twins |
//! |---|---|
//! | `/maud/charts-line` | `LineChart`: two, three and twelve series, a 77-day axis, gaps, negatives, area, one point, empty, long names, legend off, no Values table |
//! | `/maud/charts-bars` | `BarChart` ranked and grouped: markers, negatives, gaps, twelve rows, long names, empty |
//! | `/maud/charts-small` | `sparkline`, `DotPair`, `ShareBar`, `HeatTiles` in every state |
//! | `/maud/data-stats` | `Stat` and `Stats` with delta, note and spark |
//! | `/maud/data-values` | `delta` and `money` in every direction and sign |
//! | `/maud/data-controls` | `FilterBar` (sticky too), `MonthStepper`, `range_presets` |
//! | `/maud/data-tables` | the table's 0.6.0 columns: server-sorted header, row header, numeric and signed cells, span, footer |
//! | `/maud/data-days` | `DayGroups`, plain and with sticky headings |

use aba_core::chart::{
    BarLayout, BarRow, BarSpec, Dash, Day, Gaps, LineSpec, Series, Size, Slot, Unit, XAxis,
    moving_average,
};
use aba_kit::Lang;
use aba_kit::ui::{
    BarChart, Better, Cell, CellTone, DayGroups, DeltaValue, DotPair, FilterBar, Heat, HeatTiles,
    Legend, LineChart, LinkChip, Money, Month, MonthStepper, Part, ShareBar, Sign, Sort, Stat,
    Stats, Table, delta, delta_digits, format, link_chips, money, money_with, range_presets,
    sparkline, sparkline_sized,
};
use maud::{Markup, Render, html};

use super::{Ctx, Page};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[
    Page {
        slug: "charts-line",
        title: "Line charts",
        about: "Two, three and twelve series, a 77-day axis, gaps, negatives, an area, one point, nothing (0.6.0).",
        body: line_page,
    },
    Page {
        slug: "charts-bars",
        title: "Bar charts",
        about: "Ranked and grouped bars: markers, negatives, gaps, twelve rows, long names, nothing (0.6.0).",
        body: bars_page,
    },
    Page {
        slug: "charts-small",
        title: "Sparkline, dot pair, share bar, heat tiles",
        about: "The small charts in every state (0.6.0).",
        body: small_page,
    },
    Page {
        slug: "data-stats",
        title: "Stat and Stats",
        about: "A figure with its change, note and spark; six tiles in a row (0.6.0).",
        body: stats_page,
    },
    Page {
        slug: "data-values",
        title: "Delta and money",
        about: "Changes in every direction and tone; amounts with and without a sign (0.6.0).",
        body: values_page,
    },
    Page {
        slug: "data-controls",
        title: "Filter bar, month stepper, range presets",
        about: "The controls above a data page; the bar sticks while the page scrolls (0.6.0).",
        body: controls_page,
    },
    Page {
        slug: "data-tables",
        title: "Table: sort links, row header, signed cells, span",
        about: "The 0.6.0 table columns in the maud twin (0.6.0).",
        body: tables_page,
    },
    Page {
        slug: "data-days",
        title: "Day groups",
        about: "Rows under their day, plain and with sticky headings (0.6.0).",
        body: days_page,
    },
];

/// A state: a frame with its name, found as `[data-state='<name>']` and by the anchor
/// `#state-<name>`.
fn state(name: &str, content: Markup) -> Markup {
    let anchor = format!("state-{name}");
    html! {
        section class="gallery-state" data-state=(name) id=(anchor) {
            p class="state-name" { (name) }
            (content)
        }
    }
}

// ---- the invented data -------------------------------------------------------------------------

/// `n` days from 1 Dec 2026, counted from `from` (0 is 1 Dec).
fn days(from: i32, n: i32) -> XAxis {
    let first = Day::from_ymd(2026, 12, 1).expect("a real day");
    XAxis::Days((from..from + n).map(|d| first.plus(d)).collect())
}

fn some(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().copied().map(Some).collect()
}

/// The k-th invented wave of `n` points, rounded to a tenth, around a level that rises with `k`
/// (so twelve of them do not lie on one another) and dips below zero.
fn wave(k: usize, n: usize) -> Vec<Option<f64>> {
    (0..n)
        .map(|i| {
            let x = i as f64 * 0.31 + k as f64 * 0.8;
            Some(((x.sin() * 2.0 + k as f64 * 0.35 - 2.0) * 10.0).round() / 10.0)
        })
        .collect()
}

const NAMES: [&str; 12] = [
    "Alpha", "Bravo", "Cedar", "Delta", "Ember", "Fjord", "Garnet", "Harbor", "Indigo", "Juniper",
    "Kestrel", "Lantern",
];

/// `count` solid series of `n` points.
fn plain_series(count: usize, n: usize) -> Vec<Series> {
    (0..count)
        .map(|k| Series::new(format!("s{k}"), NAMES[k], Slot::nth(k), wave(k, n)))
        .collect()
}

/// [`plain_series`] whose second line is dashed and third dotted (a dash is the second sign
/// beside colour).
fn series(count: usize, n: usize) -> Vec<Series> {
    plain_series(count, n)
        .into_iter()
        .enumerate()
        .map(|(k, s)| match k {
            1 => s.dash(Dash::Dashed),
            2 => s.dash(Dash::Dotted),
            _ => s,
        })
        .collect()
}

/// A change in percent, as the charts of a returns page write it: `+2.1%` with the real minus.
fn pct_unit(lang: Lang) -> Unit {
    Unit::new(move |v, d| format::signed_percent(lang, v, d))
}

/// A plain number with grouping (`1.234` or `1,234`).
fn num_unit(lang: Lang) -> Unit {
    Unit::new(move |v, d| format::number(lang, v, d))
}

fn months() -> Vec<String> {
    [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .map(|m| m.to_string())
    .collect()
}

// ---- line charts -------------------------------------------------------------------------------

fn line_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let narrow = Size::new(320.0, 200.0);
    let two = LineSpec::new(
        lang,
        days(9, 7),
        vec![
            Series::new(
                "alpha",
                "Alpha",
                Slot(1),
                some(&[0.0, 0.8, 1.4, 1.1, 1.9, 2.4, 2.1]),
            ),
            Series::new(
                "beta",
                "Beta",
                Slot(2),
                some(&[0.0, -0.4, 0.2, 0.9, 0.7, 1.2, 1.0]),
            )
            .dash(Dash::Dashed),
        ],
    )
    .unit(pct_unit(lang))
    .size(narrow);
    let three = LineSpec::new(lang, days(0, 30), series(3, 30))
        .unit(pct_unit(lang))
        .size(Size::new(480.0, 220.0));
    let twelve = LineSpec::new(lang, days(0, 30), series(12, 30))
        .unit(pct_unit(lang))
        .size(Size::new(480.0, 260.0));
    let day77 = LineSpec::new(lang, days(0, 77), series(2, 77))
        .unit(pct_unit(lang))
        .size(Size::new(720.0, 240.0));
    let gaps = |gaps: Gaps| {
        LineSpec::new(
            lang,
            days(9, 9),
            vec![
                Series::new(
                    "alpha",
                    "Alpha",
                    Slot(1),
                    vec![
                        Some(-2.0),
                        Some(1.0),
                        None,
                        Some(-0.5),
                        Some(3.0),
                        None,
                        None,
                        Some(2.0),
                        Some(2.5),
                    ],
                ),
                Series::new("flat", "Context", Slot(0), some(&[0.0; 9])),
            ],
        )
        .gaps(gaps)
        .zero(true)
        .size(narrow)
    };
    let negative = LineSpec::new(
        lang,
        days(0, 10),
        vec![
            Series::new(
                "loss",
                "Loss",
                Slot(3),
                some(&[-1.0, -2.5, -4.0, -3.2, -6.5, -5.0, -7.1, -4.4, -2.0, -0.5]),
            ),
            Series::new(
                "gain",
                "Gain",
                Slot(1),
                some(&[0.5, 1.5, 0.0, 2.0, 1.0, 3.5, 2.0, 4.0, 3.0, 5.0]),
            ),
        ],
    )
    .zero(true)
    .unit(pct_unit(lang))
    .size(narrow);
    let area = LineSpec::new(
        lang,
        XAxis::Labels(months()),
        vec![Series::new(
            "balance",
            "Balance",
            Slot(1),
            some(&[
                1200.0, 1800.0, 900.0, 2400.0, 3100.0, 2800.0, 3600.0, 3300.0, 4200.0, 3900.0,
                4800.0, 5200.0,
            ]),
        )],
    )
    .area(true)
    .zero(true)
    .digits(0)
    .unit(num_unit(lang))
    .size(narrow);
    let one_point = LineSpec::new(
        lang,
        days(15, 1),
        vec![Series::new("alpha", "Alpha", Slot(1), some(&[1.5]))],
    )
    .size(narrow);
    let empty = LineSpec::new(
        lang,
        days(9, 3),
        vec![Series::new(
            "alpha",
            "Alpha",
            Slot(1),
            vec![None, None, None],
        )],
    );
    let long = LineSpec::new(
        lang,
        XAxis::Labels(vec![
            "A very long first label of an x".into(),
            "Second".into(),
            "A very long third label of an x".into(),
        ]),
        vec![
            Series::new(
                "a",
                "A series with a name much longer than the end label may show",
                Slot(1),
                some(&[1.0, 2.0, 1.5]),
            ),
            Series::new("b", "Short", Slot(2), some(&[2.0, 1.0, 2.5])),
        ],
    )
    .size(Size::new(220.0, 160.0));
    // A daily series with its 7-day average (a dashed line of the same colour).
    let daily = wave(2, 40);
    let average = moving_average(&daily, 7);
    let moving = LineSpec::new(
        lang,
        days(0, 40),
        vec![
            Series::new("daily", "Daily", Slot(1), daily),
            Series::new("avg", "7-day average", Slot(1), average).dash(Dash::Dashed),
        ],
    )
    .size(Size::new(480.0, 220.0));
    html! {
        (state("line-two-series", LineChart::new("Returns", &two).id("line-two").render()))
        (state("line-three-series", LineChart::new("Three bots", &three).id("line-three").render()))
        (state("line-twelve-series", LineChart::new("Twelve bots", &twelve).id("line-twelve").render()))
        (state("line-day-77", LineChart::new("77 days", &day77).id("line-77").render()))
        (state("line-gaps-span", LineChart::new("Gaps spanned", &gaps(Gaps::Span)).id("line-span").render()))
        (state("line-gaps-break", LineChart::new("Gaps broken", &gaps(Gaps::Break)).id("line-break").render()))
        (state("line-negative", LineChart::new("Below zero", &negative).id("line-negative").render()))
        (state("line-area", LineChart::new("Balance", &area).id("line-area").heading("Month").render()))
        (state("line-moving-average", LineChart::new("Weight and its 7-day average", &moving).id("line-average").render()))
        (state("line-one-point", LineChart::new("Single", &one_point).id("line-one").render()))
        (state("line-empty", LineChart::new("Nothing yet", &empty).id("line-empty").render()))
        (state("line-long-labels", LineChart::new("Long names", &long).id("line-long").render()))
        (state("line-legend-off", LineChart::new("Without a legend", &two).id("line-nolegend").legend(Legend::Off).render()))
        (state("line-no-values-table", LineChart::new("Without a table", &two).id("line-notable").values_table(false).render()))
    }
}

// ---- bar charts --------------------------------------------------------------------------------

fn ranked_rows(count: usize) -> Vec<BarRow> {
    (0..count)
        .map(|k| {
            let v = ((k as f64 * 1.7).sin() * 4.0 * 10.0).round() / 10.0;
            let row = BarRow::new(format!("r{k}"), NAMES[k % 12], Slot::nth(k), Some(v));
            row.marker(Some(((v * 0.6) * 10.0).round() / 10.0))
        })
        .collect()
}

fn bars_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let ranked = BarSpec::new(
        lang,
        BarLayout::Ranked {
            rows: vec![
                BarRow::new("alpha", "Alpha", Slot(1), Some(4.2)).marker(Some(3.0)),
                BarRow::new("beta", "Beta", Slot(2), Some(1.5)),
                BarRow::new("gamma", "Gamma", Slot(3), Some(-2.0)).marker(Some(-0.5)),
                BarRow::new("delta", "Delta", Slot(4), None),
                BarRow::new("epsilon", "Epsilon", Slot(5), Some(0.0)),
            ],
        },
    )
    .unit(pct_unit(lang));
    let twelve_rows = BarSpec::new(
        lang,
        BarLayout::Ranked {
            rows: ranked_rows(12),
        },
    )
    .unit(pct_unit(lang));
    let long = BarSpec::new(
        lang,
        BarLayout::Ranked {
            rows: vec![
                BarRow::new(
                    "a",
                    "A very long label of a row that needs the room above its bar",
                    Slot(1),
                    Some(3.0),
                ),
                BarRow::new("b", "Short", Slot(2), Some(-1.0)),
            ],
        },
    )
    .unit(pct_unit(lang));
    let grouped = BarSpec::new(
        lang,
        BarLayout::Grouped {
            categories: months(),
            series: vec![
                Series::new(
                    "in",
                    "In",
                    Slot(1),
                    some(&[
                        1200.0, 1500.0, 900.0, 2000.0, 1750.0, 1600.0, 1900.0, 2100.0, 1300.0,
                        1450.0, 1800.0, 2200.0,
                    ]),
                ),
                Series::new(
                    "out",
                    "Out",
                    Slot(2),
                    vec![
                        Some(1000.0),
                        None,
                        Some(1100.0),
                        Some(800.0),
                        Some(1250.0),
                        Some(1700.0),
                        Some(1500.0),
                        Some(1650.0),
                        Some(900.0),
                        Some(1350.0),
                        Some(1400.0),
                        Some(1950.0),
                    ],
                ),
            ],
        },
    )
    .digits(0)
    .unit(num_unit(lang));
    let grouped_negative = BarSpec::new(
        lang,
        BarLayout::Grouped {
            categories: months().into_iter().take(6).collect(),
            series: vec![Series::new(
                "net",
                "Net",
                Slot(1),
                some(&[400.0, -250.0, 100.0, -50.0, 320.0, -410.0]),
            )],
        },
    )
    .digits(0)
    .unit(num_unit(lang));
    let grouped_three = BarSpec::new(
        lang,
        BarLayout::Grouped {
            categories: months().into_iter().take(4).collect(),
            series: plain_series(3, 4),
        },
    )
    .unit(pct_unit(lang));
    let empty = BarSpec::new(
        lang,
        BarLayout::Ranked {
            rows: vec![BarRow::new("a", "A", Slot(1), None)],
        },
    );
    html! {
        (state("bars-ranked", BarChart::new("Leaderboard", &ranked)
            .id("bars-ranked").heading("Name").marker_heading("Last month").render()))
        (state("bars-ranked-tips", BarChart::new("Leaderboard with tips", &ranked)
            .id("bars-tips").key(Slot(1), "Team A").key(Slot(2), "Team B")
            .tip("alpha", html! { p { "Since " b { "March" } } }).render()))
        (state("bars-ranked-twelve", BarChart::new("Twelve rows", &twelve_rows)
            .id("bars-twelve").heading("Name").marker_heading("Last month").render()))
        (state("bars-ranked-long-labels", BarChart::new("Long labels", &long)
            .id("bars-long").heading("Name").render()))
        (state("bars-ranked-no-table", BarChart::new("Without a table", &ranked)
            .id("bars-notable").values_table(false).render()))
        (state("bars-grouped", BarChart::new("Money in and out", &grouped)
            .id("bars-grouped").heading("Month").render()))
        (state("bars-grouped-negative", BarChart::new("Net", &grouped_negative)
            .id("bars-negative").heading("Month").render()))
        (state("bars-grouped-three", BarChart::new("Three series", &grouped_three)
            .id("bars-three").heading("Month").render()))
        (state("bars-empty", BarChart::new("Nothing yet", &empty).id("bars-empty").render()))
    }
}

// ---- sparkline, dot pair, share bar, heat tiles ------------------------------------------------

fn small_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let dots = DotPair::new(lang, "Against last month", "This month", "Last month")
        .id("dots")
        .unit(pct_unit(lang))
        .row("Alpha", Some(2.0), Some(-1.0))
        .row("Beta", Some(0.5), None)
        .row("Cedar", None, Some(1.5))
        .row(
            "A long label of a row that needs the room above its track",
            Some(3.0),
            Some(3.0),
        );
    let dots_domain = DotPair::new(lang, "A fixed scale", "Mine", "Theirs")
        .id("dots-domain")
        .domain((-5.0, 5.0))
        .unit(pct_unit(lang))
        .row("Alpha", Some(2.0), Some(-1.0))
        .row("Beta", Some(-4.5), Some(4.5));
    let dots_lead = DotPair::new(lang, "Team A against Team B", "Team A", "Team B")
        .id("dots-lead")
        .unit(pct_unit(lang))
        .lead(aba_core::chart::Better::Higher)
        .row("Item 1", Some(1.0), Some(3.5))
        .row("Item 2", Some(4.0), Some(2.0))
        .row("Item 3", Some(2.0), Some(2.0))
        .row("Item 4", Some(2.0), None)
        .row_with_tip(
            "Item 5",
            Some(0.5),
            Some(1.5),
            html! { p { "Seen in " b { "3" } " places" } },
        );
    let dots_lower = DotPair::new(lang, "Lower is better", "Team A", "Team B")
        .id("dots-lower")
        .unit(pct_unit(lang))
        .lead(aba_core::chart::Better::Lower)
        .tips()
        .row("Item 1", Some(1.0), Some(3.5))
        .row("Item 2", Some(4.0), Some(2.0));
    let dots_empty = DotPair::new(lang, "Nothing yet", "Mine", "Theirs")
        .id("dots-empty")
        .row("Alpha", None, None);
    let spending = [
        Part::new("Rent", 60.0, Slot(1)),
        Part::new("Food", 25.0, Slot(2)),
        Part::new("Nothing", 0.0, Slot(3)),
        Part::new("Rest", 15.0, Slot(4)),
    ];
    let twelve: Vec<Part> = (0..12)
        .map(|k| Part::new(NAMES[k], 12.0 - k as f64 * 0.8, Slot::nth(k)))
        .collect();
    let one = [Part::new("Everything", 100.0, Slot(1))];
    let none = [Part::new("Rent", 0.0, Slot(1))];
    html! {
        (state("spark-line", html! {
            p { "A line with a gap spanned, beside its value: " strong { "+2.1%" } " " (sparkline(&[Some(1.0), Some(3.0), None, Some(2.0), Some(4.0)])) }
        }))
        (state("spark-trend", html! {
            p { (sparkline(&wave(1, 30))) " " (sparkline(&wave(6, 30))) " " (sparkline_sized(&wave(3, 30), 160.0, 40.0)) }
        }))
        (state("spark-negative", html! {
            p { (sparkline(&some(&[-1.0, -3.0, -2.5, -6.0, -4.0]))) }
        }))
        (state("spark-one-point", html! { p { (sparkline(&[Some(2.0)])) } }))
        (state("spark-empty", html! { p { (sparkline(&[None, None])) } }))
        (state("dot-pair", dots.render()))
        (state("dot-pair-lead", dots_lead.render()))
        (state("dot-pair-lead-lower", dots_lower.render()))
        (state("dot-pair-domain", dots_domain.render()))
        (state("dot-pair-empty", dots_empty.render()))
        (state("share-bar", ShareBar::new(lang, "Spending", &spending).id("share").digits(0).render()))
        (state("share-twelve", ShareBar::new(lang, "Twelve parts", &twelve).id("share-twelve").digits(1).render()))
        (state("share-one", ShareBar::new(lang, "One part", &one).id("share-one").digits(0).render()))
        (state("share-empty", ShareBar::new(lang, "Nothing", &none).id("share-empty").render()))
        (state("heat-signed", HeatTiles::new(Heat::Signed)
            .tile("Alpha", "+3.2 %", 3, Some("/maud/charts-small#state-heat-signed"))
            .tile("Beta", "+2.1 %", 2, Some("/maud/charts-small#state-heat-signed"))
            .tile("Cedar", "+0.6 %", 1, Some("/maud/charts-small#state-heat-signed"))
            .tile("Delta", "0.0 %", 0, None)
            .tile("Ember", "\u{2212}0.5 %", -1, Some("/maud/charts-small#state-heat-signed"))
            .tile("Fjord", "\u{2212}1.4 %", -2, Some("/maud/charts-small#state-heat-signed"))
            .tile("Garnet", "\u{2212}4.0 %", -3, None)
            .render()))
        (state("heat-tips", HeatTiles::new(Heat::Signed)
            .id("heat-tips")
            .tile_with_tip("Item 1", "+3.2 %", 3, Some("/maud/charts-small#state-heat-tips"),
                html! { p { "Item 1, a made-up name" } })
            .tile_with_tip("Item 2", "+0.6 %", 1, None,
                html! { p { "Item 2, a made-up name" } })
            .tile("Item 3", "0.0 %", 0, None)
            .tile_with_tip("Item 4", "\u{2212}1.4 %", -2, None,
                html! { p { "Item 4, a made-up name" } })
            .tile_with_tip("Item 5", "\u{2212}4.0 %", -3, None,
                html! { p { "Item 5, a made-up name" } })
            .render()))
        (state("heat-level", HeatTiles::new(Heat::Level)
            .tile("Mon", "0", 0, None)
            .tile("Tue", "12 min", 1, Some("/maud/charts-small#state-heat-level"))
            .tile("Wed", "25 min", 2, Some("/maud/charts-small#state-heat-level"))
            .tile("Thu", "35 min", 3, Some("/maud/charts-small#state-heat-level"))
            .tile("Fri", "45 min", 4, Some("/maud/charts-small#state-heat-level"))
            .render()))
    }
}

// ---- Stat and Stats, delta and money -----------------------------------------------------------

fn stats_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let up = delta(lang, DeltaValue::Pct(2.1), Better::Higher);
    html! {
        (state("stat", Stat::new("Balance", money(lang, Money::eur(120_450))).render()))
        (state("stat-full", Stat::new("Return", format::percent(lang, 12.4, 1))
            .delta(up)
            .note("since Monday")
            .spark(sparkline(&wave(2, 30)))
            .render()))
        (state("stat-delta-tones", html! {
            (Stats::new([
                Stat::new("Profit", money(lang, Money::eur(84_200)))
                    .delta(delta(lang, DeltaValue::Money(Money::eur(1_250)), Better::Higher)),
                Stat::new("Cost", money(lang, Money::eur(31_000)))
                    .delta(delta(lang, DeltaValue::Money(Money::eur(-1_250)), Better::Lower)),
                Stat::new("Cost up", money(lang, Money::eur(32_500)))
                    .delta(delta(lang, DeltaValue::Money(Money::eur(1_500)), Better::Lower)),
                Stat::new("Count", "42").delta(delta_digits(lang, DeltaValue::Abs(0.0), Better::Higher, 0)),
            ]))
        }))
        (state("stats-six", Stats::new((0..6).map(|k| {
            let v = [2.1_f64, -0.8, 5.5, 0.0, -3.2, 1.4][k];
            Stat::new(NAMES[k], format::percent(lang, v + 10.0, 1))
                .delta(delta(lang, DeltaValue::Pct(v), Better::Higher))
                .spark(sparkline(&wave(k, 20)))
        })).render()))
    }
}

fn values_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    html! {
        (state("delta-percent", html! {
            p class="gallery-row" {
                (delta(lang, DeltaValue::Pct(2.1), Better::Higher))
                (delta(lang, DeltaValue::Pct(-2.1), Better::Higher))
                (delta(lang, DeltaValue::Pct(0.0), Better::Higher))
            }
        }))
        (state("delta-lower-is-better", html! {
            p class="gallery-row" {
                (delta(lang, DeltaValue::Pct(-3.4), Better::Lower))
                (delta(lang, DeltaValue::Pct(3.4), Better::Lower))
                (delta(lang, DeltaValue::Pct(0.0), Better::Lower))
            }
        }))
        (state("delta-abs", html! {
            p class="gallery-row" {
                (delta(lang, DeltaValue::Abs(3.0), Better::Higher))
                (delta(lang, DeltaValue::Abs(-0.5), Better::Higher))
                (delta_digits(lang, DeltaValue::Abs(0.04), Better::Higher, 1))
            }
        }))
        (state("delta-money", html! {
            p class="gallery-row" {
                (delta(lang, DeltaValue::Money(Money::eur(125_000)), Better::Higher))
                (delta(lang, DeltaValue::Money(Money::eur(-5)), Better::Higher))
                (delta_digits(lang, DeltaValue::Abs(12.0), Better::Higher, 0))
            }
        }))
        (state("money", html! {
            p class="gallery-row" {
                (money(lang, Money::eur(123_456)))
                (money(lang, Money::eur(-5)))
                (money(lang, Money::eur(0)))
                (money(lang, Money::eur(10_000_000_000)))
            }
        }))
        (state("money-sign-always", html! {
            p class="gallery-row" {
                (money_with(lang, Money::eur(250), Sign::Always))
                (money_with(lang, Money::eur(-250), Sign::Always))
                (money_with(lang, Money::eur(-250), Sign::Never))
            }
        }))
    }
}

// ---- controls ----------------------------------------------------------------------------------

fn controls_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let chips = |current: &str| {
        link_chips(
            "Generation",
            [("g1", "Gen 1"), ("g2", "Gen 2"), ("all", "All")].map(|(key, text)| {
                LinkChip::new(text, format!("?generation={key}")).current(key == current)
            }),
        )
    };
    let range = |current: &&str| {
        range_presets(
            lang,
            None,
            current,
            [
                ("d", "Today"),
                ("w", "Week"),
                ("m", "Month"),
                ("all", "All"),
            ],
            |key| format!("?range={key}"),
        )
    };
    let this_month = Month::new(2026, 12);
    let stepper = |month: Month| MonthStepper::new(lang, month, |m| format!("?month={}", m.iso()));
    html! {
        (state("filter-bar", FilterBar::new(lang).item(range(&"w")).item(chips("all")).render()))
        (state("filter-bar-many", FilterBar::new(lang)
            .item(range(&"m"))
            .item(chips("g2"))
            .item(link_chips("Sort", [
                LinkChip::new("Return", "?sort=return").current(true),
                LinkChip::new("Name", "?sort=name"),
                LinkChip::new("Trades", "?sort=trades"),
                LinkChip::new("Drawdown", "?sort=drawdown"),
            ]))
            .render()))
        (state("filter-bar-sticky", html! {
            p class="muted" { "The bar sticks below the page's top while the list under it scrolls." }
            (FilterBar::new(lang).sticky(true).item(range(&"w")).item(chips("g1")))
            ol class="gallery-tall" {
                @for k in 1..=60 {
                    li { "Row " (k) }
                }
            }
        }))
        (state("month-stepper", stepper(this_month).render()))
        (state("month-stepper-min", stepper(Month::new(2026, 1)).min(Month::new(2026, 1)).render()))
        (state("month-stepper-max", stepper(this_month).max(this_month).render()))
        (state("month-stepper-clamped", stepper(Month::new(2027, 6)).max(this_month).render()))
        (state("month-stepper-new-year", stepper(Month::new(2027, 1)).render()))
        (state("range-presets", range(&"w")))
        (state("range-presets-all", range(&"all")))
    }
}

// ---- tables ------------------------------------------------------------------------------------

fn tables_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let rows = [
        ("Alpha", 4.2_f64, 120_450_i64),
        ("Bravo", -1.5, -8_000),
        ("Cedar", 0.0, 0),
        ("Delta", 2.8, 55_500),
    ];
    let tone = |v: f64| {
        if v > 0.0 {
            CellTone::Up
        } else if v < 0.0 {
            CellTone::Down
        } else {
            CellTone::Flat
        }
    };
    let table = |sort: Option<(usize, Sort)>| {
        let pick = |column: usize| sort.filter(|(c, _)| *c == column).map(|(_, dir)| dir);
        let mut table = Table::new("Bots")
            .id("table-bots")
            .sort_column("Name", "?sort=name", pick(0))
            .numeric_sort_column("Return", "?sort=return", pick(1))
            .numeric_sort_column("Profit", "?sort=profit", pick(2));
        for (name, ret, cents) in rows {
            table = table.row_cells([
                Cell::new(name),
                Cell::new(format::signed_percent(lang, ret, 1)).tone(tone(ret)),
                Cell::new(money(lang, Money::eur(cents))),
            ]);
        }
        table
    };
    let with_headers = Table::new("Bots by name")
        .id("table-headers")
        .row_header("Name")
        .numeric_column("Return")
        .numeric_column("Profit")
        .row_cells([
            Cell::new("Alpha"),
            Cell::new(format::signed_percent(lang, 4.2, 1)).tone(CellTone::Up),
            Cell::new(money(lang, Money::eur(120_450))),
        ])
        .row_cells([
            Cell::new(
                "Bravo with a name long enough to wrap in the readable minimum width of the column",
            ),
            Cell::new(format::signed_percent(lang, -1.5, 1)).tone(CellTone::Down),
            Cell::new(money(lang, Money::eur(-8_000))),
        ])
        .footer_cells([
            Cell::new("Total"),
            Cell::new(format::signed_percent(lang, 2.0, 1)).tone(CellTone::Up),
            Cell::new(money(lang, Money::eur(167_950))),
        ]);
    let spanning = Table::new("A reference row")
        .id("table-span")
        .row_header("Name")
        .numeric_column("Return")
        .numeric_column("Profit")
        .row_cells([
            Cell::new("Alpha"),
            Cell::new(format::signed_percent(lang, 4.2, 1)).tone(CellTone::Up),
            Cell::new(money(lang, Money::eur(120_450))),
        ])
        .row_cells([Cell::new("Reference: no trades in this range").span(3)]);
    let hidden = Table::new("The same values as the chart")
        .id("table-hidden")
        .hidden_caption()
        .row_header("Day")
        .numeric_column("Value")
        .row(["1 Dec", "1.5"])
        .row(["2 Dec", "2.5"]);
    html! {
        (state("table-sorted-ascending", table(Some((0, Sort::Ascending))).render()))
        (state("table-sorted-descending", table(Some((2, Sort::Descending))).render()))
        (state("table-unsorted", table(None).render()))
        (state("table-row-header-footer", with_headers.render()))
        (state("table-span", spanning.render()))
        (state("table-hidden-caption", hidden.render()))
        (state("table-stacked", table(None).stacked().render()))
    }
}

// ---- day groups --------------------------------------------------------------------------------

fn days_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let first = Day::from_ymd(2026, 12, 16).expect("a real day");
    let rows = |n: usize| (1..=n).map(|k| format!("Entry {k}")).collect::<Vec<_>>();
    let groups = |sticky: bool, n: usize| {
        let mut groups = DayGroups::new(lang).sticky(sticky);
        for back in 0..n {
            groups = groups.day(first.plus(-(back as i32)), rows(3 + back % 3));
        }
        groups
    };
    html! {
        (state("day-groups", groups(false, 3).render()))
        (state("day-groups-sticky", html! {
            p class="muted" { "The heading of the day being read stays at the top of its group." }
            (groups(true, 8))
        }))
        (state("day-groups-single", DayGroups::new(lang).day(first, rows(1)).render()))
    }
}

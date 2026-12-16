//! The gallery pages of the 0.6.0 charts (`/charts/<slug>`): `LineChart`, `BarChart`, `Sparkline`,
//! `DotPair`, `ShareBar` and `HeatTiles` in every state, German and English (the gallery's
//! language switch), on invented data with twelve series, negatives, gaps and a 77-point day axis.
//!
//! | Page | Holds |
//! |---|---|
//! | `/charts/line` | two, three and twelve series, a 77-day axis, gaps (spanned and broken), negatives, an area, a 7-day average, one point, nothing, long names, no legend, no Values table, 320 px, and two live states (the data changes, the legend writes a signal) |
//! | `/charts/bars` | ranked bars (markers, negatives, gaps, twelve rows, long names) and grouped bars (a gap, negatives, three series), nothing, 320 px |
//! | `/charts/small` | sparkline, dot pair, share bar and heat tiles |
//!
//! The states carry the names of the maud twins' pages (`crates/aba-browser-tests/src/maud_pages/
//! charts.rs`, the same data), and each section has the id `state-<name>`, so
//! `/charts/line#state-line-gaps-break` leads to one state.

use aba_core::chart::{
    BarLayout, BarRow, BarSpec, Better, Dash, Day, Gaps, LineSpec, Series, Size, Slot, Unit, XAxis,
    moving_average,
};
use aba_core::format;
use aba_ui::{
    BarChart, Button, DotPair, DotPairRow, Heat, HeatTile, HeatTiles, Lang, LineChart, Part,
    ShareBar, Sparkline, use_lang,
};
use leptos::prelude::*;

use super::{Area, Frame, PageDef};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Charts => vec![
            PageDef {
                slug: "line",
                title: "Line charts",
                about: "Two, three and twelve series, a 77-day axis, gaps, negatives, an area, one point, nothing (0.6.0).",
                frame: Frame::Gallery,
                view: line_page,
            },
            PageDef {
                slug: "bars",
                title: "Bar charts",
                about: "Ranked and grouped bars: markers, negatives, gaps, twelve rows, long names, nothing (0.6.0).",
                frame: Frame::Gallery,
                view: bars_page,
            },
            PageDef {
                slug: "small",
                title: "Sparkline, dot pair, share bar, heat tiles",
                about: "The small charts in every state (0.6.0).",
                frame: Frame::Gallery,
                view: small_page,
            },
        ],
        _ => Vec::new(),
    }
}

/// A state: the page's [`state`](super::state) section, plus the id `state-<name>` an address
/// can lead to.
pub(super) fn state(name: &'static str, body: impl IntoView + 'static) -> impl IntoView {
    view! {
        <section class="gallery-state" data-state=name id=format!("state-{name}")>
            <h2>{name}</h2>
            {body}
        </section>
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
pub(super) fn wave(k: usize, n: usize) -> Vec<Option<f64>> {
    (0..n)
        .map(|i| {
            let x = i as f64 * 0.31 + k as f64 * 0.8;
            Some(((x.sin() * 2.0 + k as f64 * 0.35 - 2.0) * 10.0).round() / 10.0)
        })
        .collect()
}

pub(super) const NAMES: [&str; 12] = [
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

/// A change in percent: `+2.1%` with the real minus.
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

/// A spec that follows the gallery's language: built again when the switch changes.
fn line_spec(build: impl Fn(Lang) -> LineSpec + Send + Sync + 'static) -> Signal<LineSpec> {
    let lang = use_lang();
    Signal::derive(move || build(lang.get()))
}

fn bar_spec(build: impl Fn(Lang) -> BarSpec + Send + Sync + 'static) -> Signal<BarSpec> {
    let lang = use_lang();
    Signal::derive(move || build(lang.get()))
}

// ---- line charts -------------------------------------------------------------------------------

fn two_series(lang: Lang) -> LineSpec {
    LineSpec::new(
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
    .size(Size::new(320.0, 200.0))
}

fn gaps_spec(lang: Lang, gaps: Gaps) -> LineSpec {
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
    .size(Size::new(320.0, 200.0))
}

fn line_page() -> AnyView {
    let narrow = Size::new(320.0, 200.0);
    let visible = RwSignal::new(Vec::<bool>::new());
    let which = RwSignal::new(false);
    view! {
        {state(
            "line-two-series",
            view! { <LineChart title="Returns" spec=line_spec(two_series) id="line-two" /> },
        )}
        {state(
            "line-three-series",
            view! {
                <LineChart
                    title="Three bots"
                    spec=line_spec(|lang| {
                        LineSpec::new(lang, days(0, 30), series(3, 30))
                            .unit(pct_unit(lang))
                            .size(Size::new(480.0, 220.0))
                    })
                    id="line-three"
                />
            },
        )}
        {state(
            "line-twelve-series",
            view! {
                <LineChart
                    title="Twelve bots"
                    spec=line_spec(|lang| {
                        LineSpec::new(lang, days(0, 30), series(12, 30))
                            .unit(pct_unit(lang))
                            .size(Size::new(480.0, 260.0))
                    })
                    id="line-twelve"
                />
            },
        )}
        {state(
            "line-day-77",
            view! {
                <LineChart
                    title="77 days"
                    spec=line_spec(|lang| {
                        LineSpec::new(lang, days(0, 77), series(2, 77))
                            .unit(pct_unit(lang))
                            .size(Size::new(720.0, 240.0))
                    })
                    id="line-77"
                />
            },
        )}
        {state(
            "line-gaps-span",
            view! {
                <LineChart
                    title="Gaps spanned"
                    spec=line_spec(|lang| gaps_spec(lang, Gaps::Span))
                    id="line-span"
                />
            },
        )}
        {state(
            "line-gaps-break",
            view! {
                <LineChart
                    title="Gaps broken"
                    spec=line_spec(|lang| gaps_spec(lang, Gaps::Break))
                    id="line-break"
                />
            },
        )}
        {state(
            "line-negative",
            view! {
                <LineChart
                    title="Below zero"
                    spec=line_spec(move |lang| {
                        LineSpec::new(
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
                            .size(narrow)
                    })
                    id="line-negative"
                />
            },
        )}
        {state(
            "line-area",
            view! {
                <LineChart
                    title="Balance"
                    heading="Month"
                    spec=line_spec(move |lang| {
                        LineSpec::new(
                                lang,
                                XAxis::Labels(months()),
                                vec![
                                    Series::new(
                                        "balance",
                                        "Balance",
                                        Slot(1),
                                        some(
                                            &[
                                                1200.0,
                                                1800.0,
                                                900.0,
                                                2400.0,
                                                3100.0,
                                                2800.0,
                                                3600.0,
                                                3300.0,
                                                4200.0,
                                                3900.0,
                                                4800.0,
                                                5200.0,
                                            ],
                                        ),
                                    ),
                                ],
                            )
                            .area(true)
                            .zero(true)
                            .digits(0)
                            .unit(num_unit(lang))
                            .size(narrow)
                    })
                    id="line-area"
                />
            },
        )}
        {state(
            "line-moving-average",
            view! {
                <LineChart
                    title="Weight and its 7-day average"
                    spec=line_spec(|lang| {
                        let daily = wave(2, 40);
                        let average = moving_average(&daily, 7);
                        LineSpec::new(
                                lang,
                                days(0, 40),
                                vec![
                                    Series::new("daily", "Daily", Slot(1), daily),
                                    Series::new("avg", "7-day average", Slot(1), average)
                                        .dash(Dash::Dashed),
                                ],
                            )
                            .size(Size::new(480.0, 220.0))
                    })
                    id="line-average"
                />
            },
        )}
        {state(
            "line-one-point",
            view! {
                <LineChart
                    title="Single"
                    spec=line_spec(move |lang| {
                        LineSpec::new(
                                lang,
                                days(15, 1),
                                vec![Series::new("alpha", "Alpha", Slot(1), some(&[1.5]))],
                            )
                            .size(narrow)
                    })
                    id="line-one"
                />
            },
        )}
        {state(
            "line-empty",
            view! {
                <LineChart
                    title="Nothing yet"
                    spec=line_spec(|lang| {
                        LineSpec::new(
                            lang,
                            days(9, 3),
                            vec![Series::new("alpha", "Alpha", Slot(1), vec![None, None, None])],
                        )
                    })
                    id="line-empty"
                />
            },
        )}
        {state(
            "line-long-labels",
            view! {
                <LineChart
                    title="Long names"
                    spec=line_spec(|lang| {
                        LineSpec::new(
                                lang,
                                XAxis::Labels(
                                    vec![
                                        "A very long first label of an x".into(),
                                        "Second".into(),
                                        "A very long third label of an x".into(),
                                    ],
                                ),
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
                            .size(Size::new(220.0, 160.0))
                    })
                    id="line-long"
                />
            },
        )}
        {state(
            "line-legend-off",
            view! {
                <LineChart
                    title="Without a legend"
                    spec=line_spec(two_series)
                    legend=false
                    id="line-nolegend"
                />
            },
        )}
        {state(
            "line-no-values-table",
            view! {
                <LineChart
                    title="Without a table"
                    spec=line_spec(two_series)
                    values_table=false
                    id="line-notable"
                />
            },
        )}
        {state(
            "line-reactive",
            view! {
                <p>
                    <Button
                        label=Signal::derive(move || {
                            if which.get() { "Show the first data".to_string() } else { "Show other data".to_string() }
                        })
                        id="line-reactive-switch"
                        on_click=Callback::new(move |()| which.update(|w| *w = !*w))
                    />
                </p>
                <LineChart
                    title="Changes with the button"
                    spec=line_spec(move |lang| {
                        let k = if which.get() { 5 } else { 1 };
                        LineSpec::new(lang, days(0, 14), series(2, 14).into_iter().map(|mut s| {
                                s.values = wave(k + s.slot.get() as usize, 14);
                                s
                            }).collect())
                            .unit(pct_unit(lang))
                            .size(narrow)
                    })
                    id="line-reactive"
                />
            },
        )}
        {state(
            "line-visible",
            view! {
                <p id="line-visible-state">
                    {move || {
                        let shown: Vec<String> = visible
                            .get()
                            .iter()
                            .map(|v| (if *v { "on" } else { "off" }).to_string())
                            .collect();
                        format!("Legend state: {}", shown.join(" "))
                    }}
                </p>
                <LineChart
                    title="The legend writes a signal"
                    spec=line_spec(two_series)
                    visible=visible
                    id="line-visible"
                />
            },
        )}
    }
    .into_any()
}

// ---- bar charts --------------------------------------------------------------------------------

fn ranked_rows(count: usize) -> Vec<BarRow> {
    (0..count)
        .map(|k| {
            let v = ((k as f64 * 1.7).sin() * 4.0 * 10.0).round() / 10.0;
            BarRow::new(format!("r{k}"), NAMES[k % 12], Slot::nth(k), Some(v))
                .marker(Some(((v * 0.6) * 10.0).round() / 10.0))
        })
        .collect()
}

fn ranked_spec(lang: Lang) -> BarSpec {
    BarSpec::new(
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
    .unit(pct_unit(lang))
}

fn grouped_spec(lang: Lang) -> BarSpec {
    BarSpec::new(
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
    .unit(num_unit(lang))
}

fn bars_page() -> AnyView {
    view! {
        {state(
            "bars-ranked",
            view! {
                <BarChart
                    title="Leaderboard"
                    spec=bar_spec(ranked_spec)
                    heading="Name"
                    marker_heading="Last month"
                    id="bars-ranked"
                />
            },
        )}
        {state(
            "bars-ranked-tips",
            view! {
                <BarChart
                    title="Leaderboard with tips"
                    spec=bar_spec(ranked_spec)
                    keys=vec![(Slot(1), "Team A".to_string()), (Slot(2), "Team B".to_string())]
                    tip=Callback::new(|id: String| {
                        (id == "alpha")
                            .then(|| view! { <p>"Since " <b>"March"</b></p> }.into_any())
                    })
                    id="bars-tips"
                />
            },
        )}
        {state(
            "bars-ranked-twelve",
            view! {
                <BarChart
                    title="Twelve rows"
                    spec=bar_spec(|lang| {
                        BarSpec::new(lang, BarLayout::Ranked { rows: ranked_rows(12) })
                            .unit(pct_unit(lang))
                    })
                    heading="Name"
                    marker_heading="Last month"
                    id="bars-twelve"
                />
            },
        )}
        {state(
            "bars-ranked-long-labels",
            view! {
                <BarChart
                    title="Long labels"
                    spec=bar_spec(|lang| {
                        BarSpec::new(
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
                            .unit(pct_unit(lang))
                    })
                    heading="Name"
                    id="bars-long"
                />
            },
        )}
        {state(
            "bars-ranked-no-table",
            view! {
                <BarChart
                    title="Without a table"
                    spec=bar_spec(ranked_spec)
                    values_table=false
                    id="bars-notable"
                />
            },
        )}
        {state(
            "bars-grouped",
            view! {
                <BarChart
                    title="Money in and out"
                    spec=bar_spec(grouped_spec)
                    heading="Month"
                    id="bars-grouped"
                />
            },
        )}
        {state(
            "bars-grouped-negative",
            view! {
                <BarChart
                    title="Net"
                    spec=bar_spec(|lang| {
                        BarSpec::new(
                                lang,
                                BarLayout::Grouped {
                                    categories: months().into_iter().take(6).collect(),
                                    series: vec![
                                        Series::new(
                                            "net",
                                            "Net",
                                            Slot(1),
                                            some(&[400.0, -250.0, 100.0, -50.0, 320.0, -410.0]),
                                        ),
                                    ],
                                },
                            )
                            .digits(0)
                            .unit(num_unit(lang))
                    })
                    heading="Month"
                    id="bars-negative"
                />
            },
        )}
        {state(
            "bars-grouped-three",
            view! {
                <BarChart
                    title="Three series"
                    spec=bar_spec(|lang| {
                        BarSpec::new(
                                lang,
                                BarLayout::Grouped {
                                    categories: months().into_iter().take(4).collect(),
                                    series: plain_series(3, 4),
                                },
                            )
                            .unit(pct_unit(lang))
                    })
                    heading="Month"
                    id="bars-three"
                />
            },
        )}
        {state(
            "bars-empty",
            view! {
                <BarChart
                    title="Nothing yet"
                    spec=bar_spec(|lang| {
                        BarSpec::new(
                            lang,
                            BarLayout::Ranked {
                                rows: vec![BarRow::new("a", "A", Slot(1), None)],
                            },
                        )
                    })
                    id="bars-empty"
                />
            },
        )}
    }
    .into_any()
}

// ---- sparkline, dot pair, share bar, heat tiles ------------------------------------------------

/// A view built again when the gallery's language changes (the dot pair and the share bar take a
/// unit that is written once).
fn by_lang(build: impl Fn(Lang) -> AnyView + Send + Sync + 'static) -> impl IntoView {
    let lang = use_lang();
    move || build(lang.get())
}

fn small_page() -> AnyView {
    let lang = use_lang();
    let twelve_parts: Vec<Part> = (0..12)
        .map(|k| Part::new(NAMES[k], 12.0 - k as f64 * 0.8, Slot::nth(k)))
        .collect();
    let signed_tiles = Signal::derive(move || {
        let lang = lang.get();
        let tile = |label: &str, v: f64, step: i8, linked: bool| {
            let tile = HeatTile::new(label, format::signed_percent(lang, v, 1), step);
            if linked {
                tile.href("/charts/small#state-heat-signed")
            } else {
                tile
            }
        };
        vec![
            tile("Alpha", 3.2, 3, true),
            tile("Beta", 2.1, 2, true),
            tile("Cedar", 0.6, 1, true),
            tile("Delta", 0.0, 0, false),
            tile("Ember", -0.5, -1, true),
            tile("Fjord", -1.4, -2, true),
            tile("Garnet", -4.0, -3, false),
        ]
    });
    let level_tiles = Signal::derive(|| {
        vec![
            HeatTile::new("Mon", "0", 0),
            HeatTile::new("Tue", "12 min", 1).href("/charts/small#state-heat-level"),
            HeatTile::new("Wed", "25 min", 2).href("/charts/small#state-heat-level"),
            HeatTile::new("Thu", "35 min", 3).href("/charts/small#state-heat-level"),
            HeatTile::new("Fri", "45 min", 4).href("/charts/small#state-heat-level"),
        ]
    });
    view! {
        {state(
            "spark-line",
            view! {
                <p>
                    "A line with a gap spanned, beside its value: " <strong>"+2.1%"</strong> " "
                    <Sparkline values=vec![Some(1.0), Some(3.0), None, Some(2.0), Some(4.0)] />
                </p>
            },
        )}
        {state(
            "spark-trend",
            view! {
                <p>
                    <Sparkline values=wave(1, 30) /> " " <Sparkline values=wave(6, 30) /> " "
                    <Sparkline values=wave(3, 30) width=160.0 height=40.0 />
                </p>
            },
        )}
        {state(
            "spark-negative",
            view! {
                <p>
                    <Sparkline values=some(&[-1.0, -3.0, -2.5, -6.0, -4.0]) />
                </p>
            },
        )}
        {state("spark-one-point", view! { <p><Sparkline values=vec![Some(2.0)] /></p> })}
        {state("spark-empty", view! { <p><Sparkline values=vec![None, None] /></p> })}
        {state(
            "dot-pair",
            by_lang(|lang| {
                view! {
                    <DotPair
                        title="Against last month"
                        a_name="This month"
                        b_name="Last month"
                        unit=pct_unit(lang)
                        id="dots"
                        rows=vec![
                            DotPairRow::new("Alpha", Some(2.0), Some(-1.0)),
                            DotPairRow::new("Beta", Some(0.5), None),
                            DotPairRow::new("Cedar", None, Some(1.5)),
                            DotPairRow::new(
                                "A long label of a row that needs the room above its track",
                                Some(3.0),
                                Some(3.0),
                            ),
                        ]
                    />
                }
                .into_any()
            }),
        )}
        {state(
            "dot-pair-lead",
            by_lang(|lang| {
                view! {
                    <DotPair
                        title="Team A against Team B"
                        a_name="Team A"
                        b_name="Team B"
                        unit=pct_unit(lang)
                        lead=Better::Higher
                        row_tip=Callback::new(|i: usize| {
                            (i == 4)
                                .then(|| {
                                    view! { <p>"Seen in " <b>"3"</b> " places"</p> }.into_any()
                                })
                        })
                        id="dots-lead"
                        rows=vec![
                            DotPairRow::new("Item 1", Some(1.0), Some(3.5)),
                            DotPairRow::new("Item 2", Some(4.0), Some(2.0)),
                            DotPairRow::new("Item 3", Some(2.0), Some(2.0)),
                            DotPairRow::new("Item 4", Some(2.0), None),
                            DotPairRow::new("Item 5", Some(0.5), Some(1.5)),
                        ]
                    />
                }
                .into_any()
            }),
        )}
        {state(
            "dot-pair-lead-lower",
            by_lang(|lang| {
                view! {
                    <DotPair
                        title="Lower is better"
                        a_name="Team A"
                        b_name="Team B"
                        unit=pct_unit(lang)
                        lead=Better::Lower
                        tips=true
                        id="dots-lower"
                        rows=vec![
                            DotPairRow::new("Item 1", Some(1.0), Some(3.5)),
                            DotPairRow::new("Item 2", Some(4.0), Some(2.0)),
                        ]
                    />
                }
                .into_any()
            }),
        )}
        {state(
            "dot-pair-domain",
            by_lang(|lang| {
                view! {
                    <DotPair
                        title="A fixed scale"
                        a_name="Mine"
                        b_name="Theirs"
                        domain=(-5.0, 5.0)
                        unit=pct_unit(lang)
                        id="dots-domain"
                        rows=vec![
                            DotPairRow::new("Alpha", Some(2.0), Some(-1.0)),
                            DotPairRow::new("Beta", Some(-4.5), Some(4.5)),
                        ]
                    />
                }
                .into_any()
            }),
        )}
        {state(
            "dot-pair-empty",
            view! {
                <DotPair
                    title="Nothing yet"
                    a_name="Mine"
                    b_name="Theirs"
                    id="dots-empty"
                    rows=vec![DotPairRow::new("Alpha", None, None)]
                />
            },
        )}
        {state(
            "share-bar",
            view! {
                <ShareBar
                    title="Spending"
                    digits=0
                    id="share"
                    parts=vec![
                        Part::new("Rent", 60.0, Slot(1)),
                        Part::new("Food", 25.0, Slot(2)),
                        Part::new("Nothing", 0.0, Slot(3)),
                        Part::new("Rest", 15.0, Slot(4)),
                    ]
                />
            },
        )}
        {state(
            "share-twelve",
            view! {
                <ShareBar
                    title="Twelve parts"
                    id="share-twelve"
                    parts=twelve_parts
                />
            },
        )}
        {state(
            "share-one",
            view! {
                <ShareBar
                    title="One part"
                    digits=0
                    id="share-one"
                    parts=vec![Part::new("Everything", 100.0, Slot(1))]
                />
            },
        )}
        {state(
            "share-empty",
            view! {
                <ShareBar
                    title="Nothing"
                    id="share-empty"
                    parts=vec![Part::new("Rent", 0.0, Slot(1))]
                />
            },
        )}
        {state("heat-signed", view! { <HeatTiles tiles=signed_tiles mode=Heat::Signed /> })}
        {state(
            "heat-tips",
            view! {
                <HeatTiles
                    tiles=vec![
                        HeatTile::new("Item 1", "+3.2 %", 3).href("/charts/small#state-heat-tips"),
                        HeatTile::new("Item 2", "+0.6 %", 1),
                        HeatTile::new("Item 3", "0.0 %", 0),
                        HeatTile::new("Item 4", "\u{2212}1.4 %", -2),
                        HeatTile::new("Item 5", "\u{2212}4.0 %", -3),
                    ]
                    tile_tip=Callback::new(|i: usize| {
                        (i != 2)
                            .then(|| {
                                view! { <p>{format!("Item {}, a made-up name", i + 1)}</p> }
                                    .into_any()
                            })
                    })
                    id="heat-tips"
                />
            },
        )}
        {state("heat-level", view! { <HeatTiles tiles=level_tiles mode=Heat::Level /> })}
    }
    .into_any()
}

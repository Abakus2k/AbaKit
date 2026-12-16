//! The markup contract of the Leptos chart twins (docs/charts.md): each chart rendered to HTML on
//! the host (Leptos' `ssr`, in `aba_ui::in_lang`) and compared with the fixture in
//! tests/contract/charts/ that the maud twins (tests/contract_maud/charts.rs) match too, by
//! `aba_contract::assert_fixture`. Each test also checks that nothing inline is in the markup (the
//! CSP, no `style` attribute, no script) and that every class has a rule in the theme.
//!
//! The specs are the maud tests' specs, invented; every chart gets the id `chartid`, which a
//! fixture writes as the placeholder `{{id}}`. The states a chart gets in the browser (hover, tap,
//! keys) are tested by the pure functions in `src/chart/line.rs` and by the browser tests.

use aba_ui::geometry::{
    BarLayout, BarRow, BarSpec, Better, Dash, Day, Gaps, LineSpec, Series, Size, Slot, Unit, XAxis,
};
use aba_ui::*;
use leptos::prelude::*;

const ID: &str = "chartid";

/// Every fixture this file compares, as `charts/<name>`.
const TESTED: &[&str] = &[
    "charts/bars-empty",
    "charts/bars-grouped",
    "charts/bars-grouped-negative",
    "charts/bars-ranked",
    "charts/bars-ranked-german",
    "charts/bars-ranked-tips",
    "charts/dot-pair",
    "charts/dot-pair-empty",
    "charts/dot-pair-lead",
    "charts/heat-level",
    "charts/heat-signed",
    "charts/heat-tiles-tips",
    "charts/line-empty",
    "charts/line-gaps-negative",
    "charts/line-german",
    "charts/line-legend-off",
    "charts/line-long-labels",
    "charts/line-one-point",
    "charts/line-one-series-area",
    "charts/line-twelve-series",
    "charts/line-two-series",
    "charts/share-bar",
    "charts/share-empty",
    "charts/spark-empty",
    "charts/spark-line",
    "charts/spark-one-point",
];

/// Renders `build` in `lang`: the HTML, which nothing inline may be in and every class of which
/// has a rule in the theme.
fn render<V: IntoView + 'static>(lang: Lang, build: impl FnOnce() -> V) -> String {
    let html = in_lang(lang, || build().to_html());
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[]);
    assert!(!html.contains("style="), "a style attribute: {html}");
    assert!(!html.contains("<script"), "a script: {html}");
    html
}

/// `build` in English against the fixture `name`.
fn check<V: IntoView + 'static>(name: &str, build: impl FnOnce() -> V) -> String {
    let html = render(Lang::English, build);
    aba_contract::assert_fixture(name, &html);
    html
}

#[test]
fn every_chart_fixture_is_compared() {
    aba_contract::assert_every_fixture_tested("charts", TESTED);
}

fn day(d: u32) -> Day {
    Day::from_ymd(2026, 12, d).expect("a real day")
}

fn days(from: u32, to: u32) -> XAxis {
    XAxis::Days((from..=to).map(day).collect())
}

fn pct_unit() -> Unit {
    Unit::new(|v, digits| {
        let sign = if v > 0.0 { "+" } else { "" };
        format!("{sign}{v:.0$} %", usize::from(digits))
    })
}

fn some(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().copied().map(Some).collect()
}

fn two_series() -> LineSpec {
    LineSpec::new(
        Lang::English,
        days(10, 16),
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
    .unit(pct_unit())
    .size(Size::new(320.0, 200.0))
}

// ---- LineChart ---------------------------------------------------------------------------------

#[test]
fn line_two_series() {
    check("charts/line-two-series", || {
        view! { <LineChart title="Returns" spec=two_series() id=ID /> }
    });
}

#[test]
fn line_german() {
    let mut spec = two_series();
    spec.lang = Lang::German;
    let html = render(Lang::German, || {
        view! { <LineChart title="Erträge" spec=spec id=ID /> }
    });
    aba_contract::assert_fixture("charts/line-german", &html);
}

#[test]
fn line_legend_off() {
    check("charts/line-legend-off", || {
        view! { <LineChart title="Returns" spec=two_series() id=ID legend=false values_table=false /> }
    });
}

#[test]
fn line_one_series_area() {
    let spec = LineSpec::new(
        Lang::English,
        XAxis::Labels(vec!["Jan".into(), "Feb".into(), "Mar".into(), "Apr".into()]),
        vec![Series::new(
            "balance",
            "Balance",
            Slot(1),
            some(&[120.0, 180.0, 90.0, 240.0]),
        )],
    )
    .area(true)
    .zero(true)
    .digits(0);
    check("charts/line-one-series-area", || {
        view! { <LineChart title="Balance" spec=spec id=ID /> }
    });
}

#[test]
fn line_one_point() {
    let spec = LineSpec::new(
        Lang::English,
        days(16, 16),
        vec![Series::new("alpha", "Alpha", Slot(1), some(&[1.5]))],
    );
    check("charts/line-one-point", || {
        view! { <LineChart title="Single" spec=spec id=ID /> }
    });
}

#[test]
fn line_gaps_negative() {
    let spec = LineSpec::new(
        Lang::English,
        days(10, 16),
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
                    Some(2.0),
                ],
            ),
            Series::new("flat", "Context", Slot(0), some(&[0.0; 7])),
        ],
    )
    .gaps(Gaps::Break)
    .zero(true);
    check("charts/line-gaps-negative", || {
        view! { <LineChart title="Gaps" spec=spec id=ID /> }
    });
}

#[test]
fn line_empty() {
    let spec = LineSpec::new(
        Lang::English,
        days(10, 12),
        vec![Series::new(
            "alpha",
            "Alpha",
            Slot(1),
            vec![None, None, None],
        )],
    );
    check("charts/line-empty", || {
        view! { <LineChart title="Nothing yet" spec=spec id=ID /> }
    });
}

fn twelve_series() -> LineSpec {
    let series: Vec<Series> = (0..12)
        .map(|k| {
            let base = k as f64;
            Series::new(
                format!("s{k}"),
                format!("Series {k}"),
                Slot::nth(k),
                some(&[base, base + 1.0, base - 0.5]),
            )
        })
        .collect();
    LineSpec::new(
        Lang::English,
        XAxis::Labels(vec!["Mon".into(), "Tue".into(), "Wed".into()]),
        series,
    )
}

#[test]
fn line_twelve_series() {
    check("charts/line-twelve-series", || {
        view! { <LineChart title="Twelve" spec=twelve_series() id=ID /> }
    });
}

#[test]
fn line_long_labels() {
    let spec = LineSpec::new(
        Lang::English,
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
    check("charts/line-long-labels", || {
        view! { <LineChart title="Long names" spec=spec id=ID /> }
    });
}

// ---- BarChart ----------------------------------------------------------------------------------

fn ranked_rows() -> Vec<BarRow> {
    vec![
        BarRow::new("alpha", "Alpha", Slot(1), Some(4.2)).marker(Some(3.0)),
        BarRow::new("beta", "Beta", Slot(2), Some(1.5)),
        BarRow::new("gamma", "Gamma", Slot(3), Some(-2.0)).marker(Some(-0.5)),
        BarRow::new("delta", "Delta", Slot(4), None),
        BarRow::new("epsilon", "Epsilon", Slot(5), Some(0.0)),
    ]
}

#[test]
fn bars_ranked() {
    let spec = BarSpec::new(
        Lang::English,
        BarLayout::Ranked {
            rows: ranked_rows(),
        },
    )
    .unit(pct_unit());
    check("charts/bars-ranked", || {
        view! { <BarChart title="Leaderboard" spec=spec id=ID heading="Name" marker_heading="Last month" /> }
    });
}

#[test]
fn bars_ranked_german() {
    let spec = BarSpec::new(
        Lang::German,
        BarLayout::Ranked {
            rows: ranked_rows(),
        },
    )
    .unit(pct_unit());
    let html = render(Lang::German, || {
        view! { <BarChart title="Rangliste" spec=spec id=ID /> }
    });
    aba_contract::assert_fixture("charts/bars-ranked-german", &html);
}

fn months() -> Vec<String> {
    ["Jan", "Feb", "Mar", "Apr"]
        .iter()
        .map(|m| m.to_string())
        .collect()
}

#[test]
fn bars_grouped() {
    let spec = BarSpec::new(
        Lang::English,
        BarLayout::Grouped {
            categories: months(),
            series: vec![
                Series::new("in", "In", Slot(1), some(&[120.0, 150.0, 90.0, 200.0])),
                Series::new(
                    "out",
                    "Out",
                    Slot(2),
                    vec![Some(100.0), None, Some(110.0), Some(80.0)],
                ),
            ],
        },
    )
    .digits(0);
    check("charts/bars-grouped", || {
        view! { <BarChart title="Money" spec=spec id=ID heading="Month" /> }
    });
}

#[test]
fn bars_grouped_negative() {
    let spec = BarSpec::new(
        Lang::English,
        BarLayout::Grouped {
            categories: months(),
            series: vec![Series::new(
                "net",
                "Net",
                Slot(1),
                some(&[40.0, -25.0, 10.0, -5.0]),
            )],
        },
    )
    .digits(0);
    check("charts/bars-grouped-negative", || {
        view! { <BarChart title="Net" spec=spec id=ID values_table=false /> }
    });
}

#[test]
fn bars_empty() {
    let spec = BarSpec::new(
        Lang::English,
        BarLayout::Ranked {
            rows: vec![BarRow::new("a", "A", Slot(1), None)],
        },
    );
    check("charts/bars-empty", || {
        view! { <BarChart title="Nothing yet" spec=spec id=ID /> }
    });
}

// ---- the small charts --------------------------------------------------------------------------

#[test]
fn sparklines() {
    check("charts/spark-line", || {
        view! { <Sparkline values=vec![Some(1.0), Some(3.0), None, Some(2.0), Some(4.0)] /> }
    });
    check("charts/spark-one-point", || {
        view! { <Sparkline values=vec![Some(2.0)] /> }
    });
    check("charts/spark-empty", || {
        view! { <Sparkline values=vec![None, None] /> }
    });
}

#[test]
fn dot_pair() {
    let rows = vec![
        DotPairRow::new("Alpha", Some(2.0), Some(-1.0)),
        DotPairRow::new("Beta", Some(0.5), None),
        DotPairRow::new(
            "A long label of a row that needs the room above its track",
            Some(3.0),
            Some(3.0),
        ),
    ];
    check("charts/dot-pair", || {
        view! { <DotPair title="Duel" a_name="Mine" b_name="Theirs" rows=rows unit=pct_unit() id=ID /> }
    });
}

#[test]
fn dot_pair_empty() {
    let rows = vec![DotPairRow::new("Alpha", None, None)];
    check("charts/dot-pair-empty", || {
        view! { <DotPair title="Duel" a_name="Mine" b_name="Theirs" rows=rows id=ID /> }
    });
}

#[test]
fn share_bar() {
    let parts = vec![
        Part::new("Rent", 60.0, Slot(1)),
        Part::new("Food", 25.0, Slot(2)),
        Part::new("Nothing", 0.0, Slot(3)),
        Part::new("Rest", 15.0, Slot(4)),
    ];
    check("charts/share-bar", || {
        view! { <ShareBar title="Spending" parts=parts digits=0 id=ID /> }
    });
}

#[test]
fn share_empty() {
    let parts = vec![Part::new("Rent", 0.0, Slot(1))];
    check("charts/share-empty", || {
        view! { <ShareBar title="Spending" parts=parts id=ID /> }
    });
}

#[test]
fn heat_tiles() {
    check("charts/heat-signed", || {
        let tiles = vec![
            HeatTile::new("Alpha", "+3.2 %", 3).href("/alpha"),
            HeatTile::new("Beta", "+0.6 %", 1).href("/beta"),
            HeatTile::new("Gamma", "0.0 %", 0),
            HeatTile::new("Delta", "\u{2212}1.4 %", -2).href("/delta"),
            HeatTile::new("Epsilon", "\u{2212}4.0 %", -3),
        ];
        view! { <HeatTiles tiles=tiles mode=Heat::Signed /> }
    });
    check("charts/heat-level", || {
        let tiles = vec![
            HeatTile::new("Mon", "0", 0),
            HeatTile::new("Tue", "12 min", 2).href("/tue"),
            HeatTile::new("Wed", "45 min", 4).href("/wed"),
        ];
        view! { <HeatTiles tiles=tiles mode=Heat::Level /> }
    });
}

#[test]
fn dot_pair_lead() {
    let rows = vec![
        DotPairRow::new("Alpha", Some(1.0), Some(3.5)),
        DotPairRow::new("Beta", Some(4.0), Some(2.0)),
        DotPairRow::new("Gamma", Some(2.0), Some(2.0)),
        DotPairRow::new("Delta", Some(2.0), None),
        DotPairRow::new("Epsilon", Some(0.5), Some(1.5)),
    ];
    // only the last row has markup of the app in its tip
    let row_tip = Callback::new(|i: usize| {
        (i == 4).then(|| view! { <p>"Seen in " <b>"3"</b> " places"</p> }.into_any())
    });
    check("charts/dot-pair-lead", || {
        view! {
            <DotPair
                title="Duel"
                a_name="First"
                b_name="Second"
                rows=rows
                unit=pct_unit()
                lead=Better::Higher
                row_tip=row_tip
                id=ID
            />
        }
    });
}

#[test]
fn bars_ranked_tips() {
    let spec = BarSpec::new(
        Lang::English,
        BarLayout::Ranked {
            rows: ranked_rows(),
        },
    )
    .unit(pct_unit());
    let tip = Callback::new(|id: String| {
        (id == "alpha").then(|| view! { <p>"Since " <b>"March"</b></p> }.into_any())
    });
    let keys = vec![
        (Slot(1), "First".to_string()),
        (Slot(2), "Second".to_string()),
    ];
    check("charts/bars-ranked-tips", || {
        view! { <BarChart title="Leaderboard" spec=spec id=ID keys=keys tip=tip /> }
    });
}

#[test]
fn heat_tiles_tips() {
    let tiles = vec![
        HeatTile::new("Alpha", "+3.2 %", 3).href("/alpha"),
        HeatTile::new("Beta", "+0.6 %", 1).href("/beta"),
        HeatTile::new("Gamma", "\u{2212}1.4 %", -2),
    ];
    let tile_tip = Callback::new(|i: usize| match i {
        0 => Some(view! { <p>"Alpha Corp, a made-up name"</p> }.into_any()),
        2 => Some(view! { <p>"Gamma Ltd, a made-up name"</p> }.into_any()),
        _ => None,
    });
    check("charts/heat-tiles-tips", || {
        view! { <HeatTiles tiles=tiles mode=Heat::Signed tile_tip=tile_tip id=ID /> }
    });
}

#[test]
fn charts_without_tips_or_lead_are_as_before() {
    let rows = vec![DotPairRow::new("Alpha", Some(1.0), Some(3.5))];
    let tiles = vec![HeatTile::new("Alpha", "+3.2 %", 3)];
    let html = render(Lang::English, || {
        view! {
            <DotPair title="Duel" a_name="First" b_name="Second" rows=rows id=ID />
            <HeatTiles tiles=tiles />
        }
    });
    for absent in [
        "lead",
        "has-tips",
        "tabindex",
        "data-i",
        "<template",
        "chart-tip",
        "heat-wrap",
    ] {
        assert!(!html.contains(absent), "{absent}: {html}");
    }
}

#[test]
fn a_german_dot_pair_says_who_is_ahead_in_german() {
    let rows = vec![
        DotPairRow::new("Lauf", Some(10.0), Some(8.0)),
        DotPairRow::new("Sprung", Some(2.0), Some(2.0)),
    ];
    let html = render(Lang::German, || {
        view! {
            <DotPair title="Zeiten" a_name="Alt" b_name="Neu" rows=rows lead=Better::Lower id=ID />
        }
    });
    // lower is better: 8 beats 10
    assert!(html.contains("Neu vorn um 2.0"), "{html}");
    assert!(html.contains("gleichauf"), "{html}");
    assert!(html.contains("dot-row lead-second"), "{html}");
    assert!(html.contains("dot-row lead-even"), "{html}");
}

// ---- what the fixtures do not fix --------------------------------------------------------------

#[test]
fn the_legend_checkboxes_follow_the_visible_signal() {
    let html = render(Lang::English, || {
        let visible = RwSignal::new(vec![true, false]);
        view! { <LineChart title="Returns" spec=two_series() visible=visible id=ID /> }
    });
    // two checkboxes, only the first one checked
    assert_eq!(html.matches("chart-toggle").count(), 2, "{html}");
    let checked = html
        .split("<input")
        .skip(1)
        .filter(|input| {
            input
                .split('>')
                .next()
                .is_some_and(|tag| tag.contains("checked"))
        })
        .count();
    assert_eq!(checked, 1, "{html}");
}

#[test]
fn a_key_from_the_seventeenth_series_has_no_checkbox() {
    let series: Vec<Series> = (0..18)
        .map(|k| {
            Series::new(
                format!("s{k}"),
                format!("S{k}"),
                Slot::nth(k),
                some(&[k as f64, k as f64 + 1.0]),
            )
        })
        .collect();
    let spec = LineSpec::new(
        Lang::English,
        XAxis::Labels(vec!["a".into(), "b".into()]),
        series,
    );
    let html = render(Lang::English, || {
        view! { <LineChart title="Many" spec=spec id=ID /> }
    });
    assert_eq!(html.matches("chart-toggle").count(), 16);
    // the 18th series' key (index 17) is a swatch and a name, without a control
    let key = html
        .split("<label")
        .find(|part| part.contains("data-s=\"17\""))
        .expect("the 18th key");
    let key = key.split("</label>").next().unwrap_or(key);
    assert!(
        !key.contains("<input"),
        "a control that does nothing: {key}"
    );
}

#[test]
fn a_chart_renders_from_a_signal_spec() {
    let owner = Owner::new();
    owner.with(|| {
        provide_lang(Lang::English);
        let spec = RwSignal::new(LineSpec::new(
            Lang::English,
            XAxis::Labels(vec!["a".into(), "b".into()]),
            vec![Series::new(
                "a",
                "Alpha",
                Slot(1),
                vec![Some(1.0), Some(2.0)],
            )],
        ));
        let html = view! { <LineChart title="T" spec=spec id=ID /> }.to_html();
        assert!(html.contains("chart-lines"), "{html}");
        assert!(!html.contains("chart-empty"), "{html}");
    });
}

#[test]
fn empty_small_charts_follow_the_provided_language_unless_told_otherwise() {
    let rows = vec![DotPairRow::new("Alpha", None, None)];
    let parts = vec![Part::new("Rent", 0.0, Slot(1))];
    let (r2, p2) = (rows.clone(), parts.clone());
    let en = render(Lang::English, || {
        view! {
            <DotPair title="Duel" a_name="A" b_name="B" rows=rows />
            <ShareBar title="Spending" parts=parts />
        }
    });
    assert_eq!(en.matches("No values yet.").count(), 2, "{en}");
    let de = render(Lang::German, || {
        view! {
            <DotPair title="Duel" a_name="A" b_name="B" rows=r2 />
            <ShareBar title="Spending" parts=p2 />
        }
    });
    assert_eq!(de.matches("Noch keine Werte.").count(), 2, "{de}");
}

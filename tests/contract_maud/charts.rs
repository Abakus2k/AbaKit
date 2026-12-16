//! The maud chart twins against their fixtures in tests/contract/charts/ (docs/charts.md), as
//! the tests in `contract_maud.rs` do. Start with `use super::*;` to get `check` and `EN`.
//!
//! The specs are invented (no real series). Every chart is given the id `chartid`, which a
//! fixture writes as the placeholder `{{id}}`, so the Leptos twin may take any id.

use super::*;
use aba_core::chart::{
    BarRow, BarSpec, Better, Day, Gaps, LineSpec, Series, Size, Slot, Unit, XAxis,
};
use aba_kit::ui::{
    BarChart, DotPair, Heat, HeatTiles, Legend, LineChart, Part, ShareBar, sparkline,
};

/// Every fixture this file compares, as `charts/<name>`; `contract_maud.rs` checks that the
/// `charts/` folder is covered completely.
pub(super) const TESTED: &[&str] = &[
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

const ID: &str = "chartid";

/// Classes of the 0.8.0 tips and lead colours that the stylesheet gets with the charts' behaviour
/// package; until then they have no rule (and the markup is still the contract).
const NOT_STYLED_YET: &[&str] = &[
    "has-tips",
    "heat-wrap",
    "lead-even",
    "lead-first",
    "lead-key",
    "lead-row",
    "lead-second",
    "chart-tip-extra",
];

/// Like `check`, and for a chart also: no style attribute and no script (the CSP), whatever
/// the fixture says. `_note` is what the fixture's first line says (the fixtures are the contract;
/// the note is here so a reader of the test sees what each one holds).
#[track_caller]
fn chart(name: &str, _note: &str, markup: Markup) {
    let html = markup.into_string();
    assert_fixture(name, &html);
    assert_csp_clean(&html);
    assert_styled(&html, CSS, NOT_STYLED_YET);
    assert!(!html.contains("style="), "a style attribute in {name}");
    assert!(!html.contains("<script"), "a script in {name}");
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
            .dash(aba_core::chart::Dash::Dashed),
        ],
    )
    .unit(pct_unit())
    .size(Size::new(320.0, 200.0))
}

#[test]
fn line_two_series() {
    let spec = two_series();
    chart(
        "charts/line-two-series",
        "LineChart, two series over seven days (the second dashed), legend toggles, end labels, hover bands, read-out templates and the Values disclosure.",
        LineChart::new("Returns", &spec).id(ID).render(),
    );
}

#[test]
fn line_german() {
    let mut spec = two_series();
    spec.lang = Lang::German;
    chart(
        "charts/line-german",
        "The same chart in German: the summary, the day labels, the legend name and the Values texts.",
        LineChart::new("Erträge", &spec).id(ID).render(),
    );
}

#[test]
fn line_legend_off() {
    let spec = two_series();
    chart(
        "charts/line-legend-off",
        "LineChart with the legend off and no Values table (the app draws its own).",
        LineChart::new("Returns", &spec)
            .id(ID)
            .legend(Legend::Off)
            .values_table(false)
            .render(),
    );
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
    chart(
        "charts/line-one-series-area",
        "One series on a category axis with an area down to zero: no legend, an end label, a Values table headed by the title.",
        LineChart::new("Balance", &spec).id(ID).render(),
    );
}

#[test]
fn line_one_point() {
    let spec = LineSpec::new(
        Lang::English,
        days(16, 16),
        vec![Series::new("alpha", "Alpha", Slot(1), some(&[1.5]))],
    );
    chart(
        "charts/line-one-point",
        "One value: a zero-length path (the round cap draws a dot), one band over the whole plot.",
        LineChart::new("Single", &spec).id(ID).render(),
    );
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
    chart(
        "charts/line-gaps-negative",
        "Gaps that break the line, negative values with the zero line, a missing value shown as a dash in the table, a neutral context line.",
        LineChart::new("Gaps", &spec).id(ID).render(),
    );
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
    chart(
        "charts/line-empty",
        "A chart without a value: its caption and the no-values sentence, no plot.",
        LineChart::new("Nothing yet", &spec).id(ID).render(),
    );
}

#[test]
fn line_twelve_series() {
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
    let spec = LineSpec::new(
        Lang::English,
        XAxis::Labels(vec!["Mon".into(), "Tue".into(), "Wed".into()]),
        series,
    );
    chart(
        "charts/line-twelve-series",
        "Twelve series: slots 1 to 8, then neutral context lines; a toggle for each, no end labels.",
        LineChart::new("Twelve", &spec).id(ID).render(),
    );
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
    chart(
        "charts/line-long-labels",
        "Long series names and x labels on a narrow plot: the end label is clipped, the legend and the read-out keep the full name.",
        LineChart::new("Long names", &spec).id(ID).render(),
    );
}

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
        aba_core::chart::BarLayout::Ranked {
            rows: ranked_rows(),
        },
    )
    .unit(pct_unit());
    chart(
        "charts/bars-ranked",
        "Ranked bars from a zero line: a negative bar, a marker (last month), a missing value and a zero (no path), the Values table with a marker column.",
        BarChart::new("Leaderboard", &spec)
            .id(ID)
            .heading("Name")
            .marker_heading("Last month")
            .render(),
    );
}

#[test]
fn bars_ranked_german() {
    let spec = BarSpec::new(
        Lang::German,
        aba_core::chart::BarLayout::Ranked {
            rows: ranked_rows(),
        },
    )
    .unit(pct_unit());
    chart(
        "charts/bars-ranked-german",
        "The ranked chart in German: the summary and the Values texts; no marker column without a marker heading.",
        BarChart::new("Rangliste", &spec).id(ID).render(),
    );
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
        aba_core::chart::BarLayout::Grouped {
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
    chart(
        "charts/bars-grouped",
        "Grouped bars, a group per category and a bar per series: a static legend, hover bands with titles, one missing bar, the Values table.",
        BarChart::new("Money", &spec)
            .id(ID)
            .heading("Month")
            .render(),
    );
}

#[test]
fn bars_grouped_negative() {
    let spec = BarSpec::new(
        Lang::English,
        aba_core::chart::BarLayout::Grouped {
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
    chart(
        "charts/bars-grouped-negative",
        "Grouped bars of one series with negatives hanging from the zero line: no legend.",
        BarChart::new("Net", &spec)
            .id(ID)
            .values_table(false)
            .render(),
    );
}

#[test]
fn bars_empty() {
    let spec = BarSpec::new(
        Lang::English,
        aba_core::chart::BarLayout::Ranked {
            rows: vec![BarRow::new("a", "A", Slot(1), None)],
        },
    );
    chart(
        "charts/bars-empty",
        "A bar chart without a value: its caption and the no-values sentence.",
        BarChart::new("Nothing yet", &spec).id(ID).render(),
    );
}

#[test]
fn sparklines() {
    chart(
        "charts/spark-line",
        "Sparkline: a line through the values (a gap is spanned) and a dot at the last one, decorative.",
        sparkline(&[Some(1.0), Some(3.0), None, Some(2.0), Some(4.0)]),
    );
    chart(
        "charts/spark-one-point",
        "Sparkline of one value: a dot in the middle, no line.",
        sparkline(&[Some(2.0)]),
    );
    chart(
        "charts/spark-empty",
        "Sparkline without a value: an empty box.",
        sparkline(&[None, None]),
    );
}

#[test]
fn dot_pair() {
    let pair = DotPair::new(Lang::English, "Duel", "Mine", "Theirs")
        .id(ID)
        .unit(pct_unit())
        .row("Alpha", Some(2.0), Some(-1.0))
        .row("Beta", Some(0.5), None)
        .row(
            "A long label of a row that needs the room above its track",
            Some(3.0),
            Some(3.0),
        );
    chart(
        "charts/dot-pair",
        "Dot pair: a legend of two dots (slots 1 and 2), a track per row with the zero line, the link and the dots, an aria-label naming both values (a missing one left out).",
        pair.render(),
    );
}

#[test]
fn dot_pair_empty() {
    let pair = DotPair::new(Lang::English, "Duel", "Mine", "Theirs")
        .id(ID)
        .row("Alpha", None, None);
    chart(
        "charts/dot-pair-empty",
        "A dot pair without a value: its caption and the no-values sentence.",
        pair.render(),
    );
}

#[test]
fn share_bar() {
    let parts = [
        Part::new("Rent", 60.0, Slot(1)),
        Part::new("Food", 25.0, Slot(2)),
        Part::new("Nothing", 0.0, Slot(3)),
        Part::new("Rest", 15.0, Slot(4)),
    ];
    chart(
        "charts/share-bar",
        "Share bar: a segment per part above zero (a part at zero has none), a legend with each value, a summary for the screen reader.",
        ShareBar::new(Lang::English, "Spending", &parts)
            .id(ID)
            .digits(0)
            .render(),
    );
}

#[test]
fn share_empty() {
    let parts = [Part::new("Rent", 0.0, Slot(1))];
    chart(
        "charts/share-empty",
        "A share bar of nothing: its caption and the no-values sentence.",
        ShareBar::new(Lang::English, "Spending", &parts)
            .id(ID)
            .render(),
    );
}

#[test]
fn heat_tiles() {
    chart(
        "charts/heat-signed",
        "Signed heat tiles: seven steps (step-m3 to step-p3), a tile with a link and one without (a span), the sign kept in the text.",
        HeatTiles::new(Heat::Signed)
            .tile("Alpha", "+3.2 %", 3, Some("/alpha"))
            .tile("Beta", "+0.6 %", 1, Some("/beta"))
            .tile("Gamma", "0.0 %", 0, None)
            .tile("Delta", "\u{2212}1.4 %", -2, Some("/delta"))
            .tile("Epsilon", "\u{2212}4.0 %", -3, None)
            .render(),
    );
    chart(
        "charts/heat-level",
        "Level heat tiles: five steps (level-0 to level-4) of one hue.",
        HeatTiles::new(Heat::Level)
            .tile("Mon", "0", 0, None)
            .tile("Tue", "12 min", 2, Some("/tue"))
            .tile("Wed", "45 min", 4, Some("/wed"))
            .render(),
    );
}

#[test]
fn dot_pair_lead() {
    let extra = html! { p { "Seen in " b { "3" } " places" } };
    let pair = DotPair::new(Lang::English, "Duel", "First", "Second")
        .id(ID)
        .unit(pct_unit())
        .lead(Better::Higher)
        .row("Alpha", Some(1.0), Some(3.5))
        .row("Beta", Some(4.0), Some(2.0))
        .row("Gamma", Some(2.0), Some(2.0))
        .row("Delta", Some(2.0), None)
        .row_with_tip("Epsilon", Some(0.5), Some(1.5), extra);
    chart(
        "charts/dot-pair-lead",
        "Dot pair with the lead: a lead class on every row with two values (lead-second, lead-first, lead-even; none where a value is missing), two lead keys after the two dots, the lead as the last words of each aria-label, tips (data-i on the rows, the tip box and live region, one template per row with both values, the lead row and the app's extra markup) and a focusable figure.",
        pair.render(),
    );
}

#[test]
fn bars_ranked_tips() {
    let spec = BarSpec::new(
        Lang::English,
        aba_core::chart::BarLayout::Ranked {
            rows: ranked_rows(),
        },
    )
    .unit(pct_unit());
    let extra = html! { p { "Since " b { "March" } } };
    chart(
        "charts/bars-ranked-tips",
        "Ranked bars with tips: a static legend above the board, a default tip per row (its label and value; none for a row without a value), the app's extra markup in one row's tip, the figure focusable.",
        BarChart::new("Leaderboard", &spec)
            .id(ID)
            .key(Slot(1), "First")
            .key(Slot(2), "Second")
            .tip("alpha", extra)
            .render(),
    );
}

#[test]
fn heat_tiles_tips() {
    chart(
        "charts/heat-tiles-tips",
        "Heat tiles where two tiles have a tip: the list in a focusable wrapper with the tip box, the live region and a template per tile with a tip (its label, its value, the app's markup); a tile without a tip is as before.",
        HeatTiles::new(Heat::Signed)
            .id(ID)
            .tile_with_tip(
                "Alpha",
                "+3.2 %",
                3,
                Some("/alpha"),
                html! { p { "Alpha Corp, a made-up name" } },
            )
            .tile("Beta", "+0.6 %", 1, Some("/beta"))
            .tile_with_tip(
                "Gamma",
                "\u{2212}1.4 %",
                -2,
                None,
                html! { p { "Gamma Ltd, a made-up name" } },
            )
            .render(),
    );
}

#[test]
fn a_dot_pair_without_lead_or_tips_is_as_before() {
    let html = DotPair::new(Lang::English, "Duel", "First", "Second")
        .id(ID)
        .row("Alpha", Some(1.0), Some(3.5))
        .render()
        .into_string();
    for absent in [
        "lead",
        "has-tips",
        "tabindex",
        "data-i",
        "<template",
        "chart-tip",
    ] {
        assert!(!html.contains(absent), "{absent}: {html}");
    }
}

#[test]
fn the_lead_follows_better_and_the_language() {
    let pair = |lang, better| {
        DotPair::new(lang, "Zeiten", "Alt", "Neu")
            .id(ID)
            .lead(better)
            .row("Lauf", Some(10.0), Some(8.0))
            .row("Sprung", Some(2.0), Some(2.0))
            .render()
            .into_string()
    };
    // lower is better: 8 beats 10
    let lower = pair(Lang::German, Better::Lower);
    assert!(lower.contains("dot-row lead-second"), "{lower}");
    assert!(lower.contains("dot-row lead-even"), "{lower}");
    assert!(
        lower.contains(r#"aria-label="Lauf: Alt 10.0, Neu 8.0, Neu vorn um 2.0""#),
        "{lower}"
    );
    assert!(
        lower.contains(r#"aria-label="Sprung: Alt 2.0, Neu 2.0, gleichauf""#),
        "{lower}"
    );
    assert!(
        lower.contains("Neu vorn") && lower.contains("Alt vorn"),
        "{lower}"
    );
    // higher is better: 10 beats 8
    let higher = pair(Lang::English, Better::Higher);
    assert!(higher.contains("dot-row lead-first"), "{higher}");
    assert!(
        higher.contains(r#"aria-label="Lauf: Alt 10.0, Neu 8.0, Alt ahead by 2.0""#),
        "{higher}"
    );
    assert!(higher.contains(", even\""), "{higher}");
}

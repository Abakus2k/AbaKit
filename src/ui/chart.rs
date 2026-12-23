//! The maud chart twins (LineChart, BarChart, Sparkline, DotPair, ShareBar, HeatTiles) on
//! `aba_core::chart`; the markup is docs/charts.md, the fixtures `tests/contract/charts/`.
//!
//! Each chart takes its geometry from `aba_core::chart` and only turns it into markup: every
//! number goes through [`chart::coord`], every built-in text comes from `texts(lang).charts`, and
//! nothing here writes a `style` attribute, an inline script or an inline handler (the CSP).
//!
//! | Twin | Builds | Fixtures |
//! |---|---|---|
//! | [`LineChart`] | `figure.chart.chart-line`: legend toggles, plot, hover bands, read-out templates, Values table | `charts/line-*` |
//! | [`LiveChart`] | `figure.chart.chart-now`: a few series over seconds with marks and limits (0.10.0) | `live/chart*` |
//! | [`BarChart`] | `figure.chart.chart-bars` ranked (horizontal) or grouped (vertical) | `charts/bars-*` |
//! | [`sparkline`], [`sparkline_sized`] | `svg.spark` (decorative: the value is text beside it) | `charts/spark-*` |
//! | [`DotPair`] | `figure.chart.dot-pair`: two dots per row on one scale | `charts/dot-pair-*` |
//! | [`ShareBar`] | `figure.chart.share-bar`: one 100 % bar with a legend | `charts/share-*` |
//! | [`HeatTiles`] | `ul.heat-tiles`: signed or level tiles | `charts/heat-*` |
//!
//! Without a script a chart still works: a legend checkbox hides its line (CSS `:has()`), a hover
//! shows the crosshair and the band's `<title>`, and the Values table holds every number. The
//! kit script `/aba/aba-chart.js` adds the styled tooltip and the keys.
//!
//! ```
//! use aba_kit::{Lang, ui::{LineChart, Legend}};
//! use aba_kit::ui::chart_spec::{LineSpec, Series, Slot, XAxis};
//! use maud::Render;
//!
//! let spec = LineSpec::new(
//!     Lang::English,
//!     XAxis::Labels(vec!["Mon".into(), "Tue".into(), "Wed".into()]),
//!     vec![Series::new("a", "Alpha", Slot(1), vec![Some(1.0), Some(3.0), Some(2.0)])],
//! );
//! let html = LineChart::new("Weekly", &spec).legend(Legend::Off).id("c1").render().into_string();
//! assert!(html.starts_with(r#"<figure class="chart chart-line" id="c1""#));
//! assert!(!html.contains("style="));
//! ```

use aba_core::chart::{
    self, BarGeom, BarLayout, BarSpec, Better, Dash, DotPairGeom, Lead, LineGeom, LineSpec, Slot,
    Unit, XAxis, coord,
};
use aba_core::{Lang, fill, texts};
use maud::{Markup, Render, html};

use super::blocks::Disclosure;
use super::table::Table;
use super::util::{class_list, rendered, uid};

/// Only the first this many series of a chart get a legend checkbox (the CSS has a rule for each
/// index); a series from the next on is a grey context line, named in the legend without a
/// control that would do nothing.
const TOGGLES: usize = 16;

/// The value of an attribute that is a number in the plot's view box.
fn c(v: f64) -> String {
    coord(v)
}

/// A number as a percentage of its box.
pub(super) fn pct(v: f64) -> String {
    format!("{}%", coord(v))
}

/// `text-anchor` of a tick label on a value axis, by where it sits (0 to 100 percent).
fn anchor(pct: f64) -> &'static str {
    if pct <= 0.5 {
        "start"
    } else if pct >= 99.5 {
        "end"
    } else {
        "middle"
    }
}

/// `base`, the slot's class and the dash's class, as one `class` value.
pub(super) fn series_class(base: &str, slot: Slot, dash: Dash) -> String {
    class_list(&format!("{base} {}", slot.class()), &[dash.class()])
}

/// The shapes of a legend swatch: a short line (line charts), a box (bars, shares), a dot
/// (dot pairs). Coloured by `currentColor` from the `s-N` class around it.
#[derive(Clone, Copy)]
pub(super) enum Swatch {
    Line,
    Box,
    Dot,
}

pub(super) fn swatch(kind: Swatch, dash: Dash) -> Markup {
    let base = match kind {
        Swatch::Line => "chart-swatch",
        Swatch::Box => "chart-swatch swatch-box",
        Swatch::Dot => "chart-swatch swatch-dot",
    };
    let class = class_list(base, &[dash.class()]);
    html! {
        svg class=(class) viewBox="0 0 16 8" aria-hidden="true" focusable="false" {
            @match kind {
                Swatch::Line => { line x1="0" y1="4" x2="16" y2="4" {} }
                Swatch::Box => { rect x="0" y="0" width="16" height="8" rx="2" {} }
                Swatch::Dot => { circle cx="8" cy="4" r="4" {} }
            }
        }
    }
}

/// The two elements a chart with tips ends its plot with: the tip box the chart script fills from
/// a template, and the live region it writes the read-out into (docs/charts.md, section 2).
fn tip_shell() -> Markup {
    html! {
        div class="chart-tip" aria-hidden="true" hidden {}
        div class="chart-live sr-only" role="status" aria-live="polite" {}
    }
}

/// The extra markup an app gives a tip, after the chart's own rows.
fn tip_extra(extra: Option<&Markup>) -> Markup {
    html! {
        @if let Some(extra) = extra {
            div class="chart-tip-extra" { (extra) }
        }
    }
}

/// A chart without a value: its caption and the "no values" sentence, no plot.
fn empty_figure(class: &str, id: &str, title: &Markup, summary: &str) -> Markup {
    let title_id = format!("{id}-title");
    html! {
        figure class=(class) id=(id) aria-labelledby=(title_id) {
            figcaption class="chart-title" id=(title_id) { (title) }
            p class="chart-empty" { (summary) }
        }
    }
}

/// The Values disclosure: the table of every number of a chart, its caption hidden (the chart's
/// title names it).
fn values_disclosure(lang: Lang, id: &str, table: Table) -> Markup {
    let table = table.id(format!("{id}-values")).hidden_caption();
    Disclosure::new(texts(lang).charts.values, table)
        .class("chart-values")
        .render()
}

// ---- LineChart ----------------------------------------------------------------------------------

/// Whether a chart with two series or more gets a legend whose checkboxes show and hide the lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Legend {
    /// A legend with one checkbox per series (the default; none for one series).
    #[default]
    Toggles,
    /// No legend (the app draws its own, or the lines are named by their end labels).
    Off,
}

/// A line chart: one or more lines over a time or category axis, a hover read-out, the legend
/// toggles and the Values table (markup: docs/charts.md, fixtures `charts/line-*`).
///
/// The figure is keyboard focusable (`tabindex="0"`); without the chart script it still shows the
/// crosshair on hover (CSS) and each band's `<title>`. An empty chart (no finite value) is its
/// caption and the "no values" sentence.
#[derive(Debug, Clone)]
pub struct LineChart<'a> {
    title: Markup,
    spec: &'a LineSpec,
    legend: Legend,
    values_table: bool,
    heading: Option<Markup>,
    id: Option<String>,
    class: Option<String>,
}

impl<'a> LineChart<'a> {
    /// A chart named `title` (its visible caption and its accessible name) of `spec`.
    pub fn new(title: impl Render, spec: &'a LineSpec) -> LineChart<'a> {
        LineChart {
            title: rendered(title),
            spec,
            legend: Legend::Toggles,
            values_table: true,
            heading: None,
            id: None,
            class: None,
        }
    }

    /// The legend: [`Legend::Toggles`] (default) or [`Legend::Off`].
    pub fn legend(mut self, legend: Legend) -> LineChart<'a> {
        self.legend = legend;
        self
    }

    /// The Values table inside a disclosure (default yes). An app that shows one shared Values
    /// disclosure for a whole page turns it off per chart.
    pub fn values_table(mut self, on: bool) -> LineChart<'a> {
        self.values_table = on;
        self
    }

    /// The head of the Values table's first column. By default "When" on a time axis and the
    /// chart's title on a category axis.
    pub fn heading(mut self, heading: impl Render) -> LineChart<'a> {
        self.heading = Some(rendered(heading));
        self
    }

    /// The chart's id (its caption and summary ids derive from it); else one is made.
    pub fn id(mut self, id: impl Into<String>) -> LineChart<'a> {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app on the figure, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> LineChart<'a> {
        self.class = Some(class.into());
        self
    }

    fn table(&self, geom: &LineGeom) -> Table {
        let spec = self.spec;
        let heading = self.heading.clone().unwrap_or_else(|| match spec.x {
            XAxis::Days(_) => rendered(texts(spec.lang).charts.when),
            XAxis::Labels(_) => self.title.clone(),
        });
        let mut table = Table::new(self.title.clone()).column(heading);
        for series in &spec.series {
            table = table.numeric_column(series.label.as_str());
        }
        for slot in &geom.slots {
            let mut cells = vec![rendered(slot.label.as_str())];
            for series in &spec.series {
                cells.push(rendered(match series.at(slot.i) {
                    Some(v) => spec.unit.write(v, spec.digits),
                    None => "\u{2013}".to_string(),
                }));
            }
            table = table.row(cells);
        }
        table
    }
}

impl Render for LineChart<'_> {
    fn render(&self) -> Markup {
        let spec = self.spec;
        let geom = chart::line(spec);
        let id = self.id.clone().unwrap_or_else(|| uid("chart"));
        let class = class_list("chart chart-line", &[self.class.as_deref()]);
        if geom.empty {
            return empty_figure(&class, &id, &self.title, &geom.summary);
        }
        let t = texts(spec.lang).charts;
        let (title_id, sum_id) = (format!("{id}-title"), format!("{id}-sum"));
        let h = geom.height;
        let legend = self.legend == Legend::Toggles && spec.series.len() >= 2;
        let ends = !geom.ends.is_empty();
        html! {
            figure class=(class) id=(id) tabindex="0" aria-labelledby=(title_id) {
                figcaption class="chart-title" id=(title_id) { (self.title) }
                p class="sr-only" id=(sum_id) { (geom.summary) }
                @if legend {
                    fieldset class="chart-legend" {
                        legend class="sr-only" { (t.legend) }
                        @for s in &geom.series {
                            label class=(format!("chart-key {}", s.slot.class())) data-s=(s.index) {
                                @if s.index < TOGGLES {
                                    input type="checkbox" class="chart-toggle" checked;
                                }
                                (swatch(Swatch::Line, s.dash))
                                span class="chart-key-name" { (s.label) }
                                @if let (true, Some(last)) = (ends, s.last_text.as_deref()) {
                                    span class="chart-key-value" { (last) }
                                }
                            }
                        }
                    }
                }
                div class="chart-grid" {
                    svg class="chart-y" width="52" height=(c(h)) aria-hidden="true" {
                        @for tick in &geom.y_ticks {
                            text x="46" y=(c(tick.y)) dy="0.32em" text-anchor="end" { (tick.text) }
                        }
                    }
                    div class="chart-plot" {
                        svg class="chart-lines" viewBox=(geom.view_box()) preserveAspectRatio="none"
                            width="100%" height=(c(h)) role="img"
                            aria-labelledby=(format!("{title_id} {sum_id}")) {
                            @for tick in &geom.y_ticks {
                                line class=(if tick.zero { "chart-gridline chart-zero" } else { "chart-gridline" })
                                    x1="0" x2=(c(chart::PLOT_W)) y1=(c(tick.y)) y2=(c(tick.y)) {}
                            }
                            @for s in &geom.series {
                                g class=(series_class("chart-series", s.slot, s.dash)) data-s=(s.index) {
                                    @if let Some(area) = &s.area {
                                        path class="chart-area" d=(area) {}
                                    }
                                    @if !s.d.is_empty() {
                                        path class="chart-path" d=(s.d) {}
                                    }
                                }
                            }
                            @for slot in &geom.slots {
                                g class="chart-hit" data-i=(slot.i) {
                                    rect class="chart-band" x=(c(slot.x0)) y="0"
                                        width=(c(slot.x1 - slot.x0)) height=(c(h)) {
                                        title { (slot.title) }
                                    }
                                    line class="chart-cross" x1=(c(slot.x)) x2=(c(slot.x)) y1="0" y2=(c(h)) {}
                                    @for row in &slot.rows {
                                        line class=(format!("chart-dot {}", row.slot.class())) data-s=(row.series)
                                            x1=(c(slot.x)) x2=(c(slot.x)) y1=(c(row.y)) y2=(c(row.y)) {}
                                    }
                                }
                            }
                        }
                        div class="chart-tip" aria-hidden="true" hidden {}
                    }
                    @if ends {
                        svg class="chart-ends" width=(c(geom.ends_width)) height=(c(h)) aria-hidden="true" {
                            @for end in &geom.ends {
                                text class=(format!("chart-end {}", end.slot.class())) data-s=(end.series)
                                    x="6" y=(c(end.y)) dy="0.32em" { (end.text) }
                            }
                        }
                    }
                    svg class="chart-x" width="100%" height="18" aria-hidden="true" {
                        @for tick in &geom.x_ticks {
                            text class=[tick.phone.then_some("chart-minor")] x=(pct(tick.pct)) y="13"
                                text-anchor=(tick.anchor.as_str()) { (tick.text) }
                        }
                    }
                }
                div class="chart-live sr-only" role="status" aria-live="polite" {}
                @for slot in &geom.slots {
                    template data-i=(slot.i) {
                        p class="chart-tip-head" { (slot.label) }
                        @if !slot.rows.is_empty() {
                            ul class="chart-tip-rows" {
                                @for row in &slot.rows {
                                    li class=(format!("chart-tip-row {}", row.slot.class())) data-s=(row.series) {
                                        (swatch(Swatch::Line, row.dash))
                                        span class="chart-tip-name" { (row.label) }
                                        span class="chart-tip-value" { (row.text) }
                                    }
                                }
                            }
                        }
                    }
                }
                @if self.values_table {
                    (values_disclosure(spec.lang, &id, self.table(&geom)))
                }
            }
        }
    }
}

// ---- LiveChart ----------------------------------------------------------------------------------

/// Values over seconds, as they were when the page was rendered (0.10.0): the twin of aba-ui's
/// `LiveChart`, without its pause button (fixtures `live/chart*`). The specs are in
/// [`super::chart_spec`].
///
/// ```
/// use aba_kit::{Lang, ui::LiveChart};
/// use aba_kit::ui::chart_spec::{Dash, LiveLine, LiveSpec, Slot};
/// use maud::Render;
///
/// let points = [(0.0, 1.0), (1.0, 2.5), (2.0, 2.0)];
/// let line = LiveLine { label: "Altitude", slot: Slot(1), dash: Dash::Solid, points: &points };
/// let spec = LiveSpec { unit: "m".into(), ..LiveSpec::new(Lang::English) };
/// let html = LiveChart::new("Altitude", &spec, &[line]).render().into_string();
/// assert!(html.contains("last 2.0 m"));
/// ```
#[derive(Debug, Clone)]
pub struct LiveChart<'a> {
    title: Markup,
    spec: &'a chart::LiveSpec,
    lines: &'a [chart::LiveLine<'a>],
    head: bool,
    id: Option<String>,
    class: Option<String>,
}

impl<'a> LiveChart<'a> {
    /// A chart named `title` of `lines`.
    pub fn new(
        title: impl Render,
        spec: &'a chart::LiveSpec,
        lines: &'a [chart::LiveLine<'a>],
    ) -> LiveChart<'a> {
        LiveChart {
            title: rendered(title),
            spec,
            lines,
            head: true,
            id: None,
            class: None,
        }
    }

    /// `false`: the title and the legend are for screen readers only and take no room (0.12.0).
    /// The chart keeps its name. With two series or more the page itself says which line is
    /// which.
    pub fn head(mut self, on: bool) -> LiveChart<'a> {
        self.head = on;
        self
    }

    /// The chart's id; else one is made.
    pub fn id(mut self, id: impl Into<String>) -> LiveChart<'a> {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app on the figure, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> LiveChart<'a> {
        self.class = Some(class.into());
        self
    }
}

impl Render for LiveChart<'_> {
    fn render(&self) -> Markup {
        let geom = chart::live(self.spec, self.lines);
        let id = self.id.clone().unwrap_or_else(|| uid("chart"));
        let (title_id, sum_id) = (format!("{id}-title"), format!("{id}-sum"));
        let h = c(geom.height);
        html! {
            figure class=(class_list("chart chart-now", &[self.class.as_deref()])) id=(id)
                aria-labelledby=(title_id) {
                figcaption class=(if self.head { "chart-title chart-head" } else { "chart-title chart-head sr-only" }) {
                    span id=(title_id) { (self.title) }
                }
                p class="sr-only" id=(sum_id) { (geom.summary) }
                @if self.lines.len() >= 2 {
                    ul class=(if self.head { "chart-legend" } else { "chart-legend sr-only" }) {
                        @for (index, line) in self.lines.iter().enumerate() {
                            li class=(format!("chart-key {}", line.slot.class())) data-s=(index) {
                                (swatch(Swatch::Line, line.dash))
                                span class="chart-key-name" { (line.label) }
                            }
                        }
                    }
                }
                div class="chart-grid" {
                    svg class="chart-y" width="52" height=(h) aria-hidden="true" {
                        @for tick in geom.y_ticks.iter().filter(|tick| !tick.text.is_empty()) {
                            text x="46" y=(c(tick.y)) dy="0.32em" text-anchor="end" { (tick.text) }
                        }
                    }
                    div class="chart-plot" {
                        svg class="chart-lines" viewBox=(format!("0 0 1000 {h}")) preserveAspectRatio="none"
                            width="100%" height=(h) role="img"
                            aria-labelledby=(format!("{title_id} {sum_id}")) {
                            @for tick in &geom.y_ticks {
                                line class=(if tick.zero { "chart-gridline chart-zero" } else { "chart-gridline" })
                                    x1="0" x2="1000" y1=(c(tick.y)) y2=(c(tick.y)) {}
                            }
                            @for limit in &geom.limits {
                                line class="chart-limit" x1="0" x2="1000" y1=(c(limit.y)) y2=(c(limit.y)) {}
                            }
                            @for mark in &geom.marks {
                                line class="chart-mark" x1=(c(mark.x)) x2=(c(mark.x))
                                    y1=(c(mark.text_y.map_or(0.0, |y| y - 9.0))) y2=(h) {}
                            }
                            @for (index, line) in geom.series.iter().enumerate() {
                                g class=(series_class("chart-series", line.slot, line.dash)) data-s=(index) {
                                    path class="chart-path" d=(line.d) {}
                                }
                            }
                        }
                        svg class="chart-over" width="100%" height=(h) aria-hidden="true" {
                            @for mark in &geom.marks {
                                @if let Some(y) = mark.text_y {
                                    text class="chart-note" x=(pct(mark.x / 10.0))
                                        dx=(if mark.before { "-4" } else { "4" }) y=(c(y))
                                        text-anchor=(if mark.before { "end" } else { "start" }) { (mark.label) }
                                }
                            }
                            @for limit in &geom.limits {
                                text class="chart-note" x="0" dx="4" y=(c(limit.text_y)) { (limit.label) }
                            }
                            @for line in &geom.series {
                                @if let Some((x, y, _)) = &line.last {
                                    circle class=(format!("chart-newest {}", line.slot.class()))
                                        cx=(pct(x / 10.0)) cy=(c(*y)) r="4" {}
                                }
                            }
                        }
                        @if geom.empty {
                            p class="chart-empty" aria-hidden="true" { (texts(self.spec.lang).charts.no_values) }
                        }
                    }
                    svg class="chart-ends" width=(c(geom.ends_width)) height=(h) aria-hidden="true" {
                        @for end in &geom.ends {
                            text class=(format!("chart-end {}", end.slot.class())) data-s=(end.series)
                                x="6" y=(c(end.y)) dy="0.32em" { (end.text) }
                        }
                    }
                    svg class="chart-x" width="100%" height="18" aria-hidden="true" {
                        @for tick in &geom.x_ticks {
                            text x=(pct(tick.pct)) y="13" text-anchor="middle" { (tick.text) }
                        }
                    }
                }
            }
        }
    }
}

// ---- BarChart -----------------------------------------------------------------------------------

/// A bar chart: horizontal ranked bars from a zero line (a leaderboard, categories against last
/// month: [`BarLayout::Ranked`]) or vertical grouped bars, a group per category
/// ([`BarLayout::Grouped`]) (markup: docs/charts.md, fixtures `charts/bars-*`).
///
/// A bar without a value, or at zero, writes no path. The Values table lists every number.
#[derive(Debug, Clone)]
pub struct BarChart<'a> {
    title: Markup,
    spec: &'a BarSpec,
    values_table: bool,
    heading: Option<Markup>,
    marker_heading: Option<Markup>,
    tips: bool,
    tip_extras: Vec<(String, Markup)>,
    keys: Vec<(Slot, String)>,
    id: Option<String>,
    class: Option<String>,
}

impl<'a> BarChart<'a> {
    /// A chart named `title` of `spec`.
    pub fn new(title: impl Render, spec: &'a BarSpec) -> BarChart<'a> {
        BarChart {
            title: rendered(title),
            spec,
            values_table: true,
            heading: None,
            marker_heading: None,
            tips: false,
            tip_extras: Vec::new(),
            keys: Vec::new(),
            id: None,
            class: None,
        }
    }

    /// The Values table inside a disclosure (default yes).
    pub fn values_table(mut self, on: bool) -> BarChart<'a> {
        self.values_table = on;
        self
    }

    /// The head of the Values table's first column (the category or the row's name); by default
    /// the chart's title.
    pub fn heading(mut self, heading: impl Render) -> BarChart<'a> {
        self.heading = Some(rendered(heading));
        self
    }

    /// A ranked chart whose rows have markers (last month): the head of the extra Values column
    /// that holds them ("Last month"). Without it the table has no marker column.
    pub fn marker_heading(mut self, heading: impl Render) -> BarChart<'a> {
        self.marker_heading = Some(rendered(heading));
        self
    }

    /// Tips on a ranked chart: hovering, tapping or focusing a row shows its label and value in the
    /// styled tip (the chart script), as a line chart does. A grouped chart has its band titles
    /// and ignores this.
    pub fn tips(mut self) -> BarChart<'a> {
        self.tips = true;
        self
    }

    /// Extra markup in the tip of the ranked row whose [`aba_core::chart::BarRow::id`] is `id`
    /// (below the label and the value). Turns the tips on.
    pub fn tip(mut self, id: impl Into<String>, extra: impl Render) -> BarChart<'a> {
        self.tips = true;
        self.tip_extras.push((id.into(), rendered(extra)));
        self
    }

    /// A static legend above a ranked chart: one key per call, in order (a swatch in `slot`'s
    /// colour and `label`), written as a grouped chart's legend is. For a chart whose rows
    /// share a few colours (two groups, three kinds).
    pub fn key(mut self, slot: Slot, label: impl Into<String>) -> BarChart<'a> {
        self.keys.push((slot, label.into()));
        self
    }

    /// The chart's id; else one is made.
    pub fn id(mut self, id: impl Into<String>) -> BarChart<'a> {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app on the figure, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> BarChart<'a> {
        self.class = Some(class.into());
        self
    }

    fn table(&self) -> Table {
        let spec = self.spec;
        let heading = self.heading.clone().unwrap_or_else(|| self.title.clone());
        let missing = || rendered("\u{2013}");
        let mut table = Table::new(self.title.clone()).column(heading);
        match &spec.layout {
            BarLayout::Ranked { rows } => {
                let markers =
                    self.marker_heading.is_some() && rows.iter().any(|r| r.marker.is_some());
                table = table.numeric_column(texts(spec.lang).charts.values);
                if let (true, Some(head)) = (markers, &self.marker_heading) {
                    table = table.numeric_column(head.clone());
                }
                for row in rows {
                    let write = |v: Option<f64>| match v.filter(|v| v.is_finite()) {
                        Some(v) => rendered(spec.unit.write(v, spec.digits)),
                        None => missing(),
                    };
                    let mut cells = vec![rendered(row.label.as_str()), write(row.value)];
                    if markers {
                        cells.push(write(row.marker));
                    }
                    table = table.row(cells);
                }
            }
            BarLayout::Grouped { categories, series } => {
                for s in series {
                    table = table.numeric_column(s.label.as_str());
                }
                for (i, category) in categories.iter().enumerate() {
                    let mut cells = vec![rendered(category.as_str())];
                    for s in series {
                        cells.push(match s.at(i) {
                            Some(v) => rendered(spec.unit.write(v, spec.digits)),
                            None => missing(),
                        });
                    }
                    table = table.row(cells);
                }
            }
        }
        table
    }

    fn ranked(&self, geom: &BarGeom, id: &str, class: &str) -> Markup {
        let (title_id, sum_id) = (format!("{id}-title"), format!("{id}-sum"));
        let h = geom.height;
        let tips = self.tips;
        html! {
            figure class=(class) id=(id) tabindex=[tips.then_some("0")] aria-labelledby=(title_id) {
                figcaption class="chart-title" id=(title_id) { (self.title) }
                p class="sr-only" id=(sum_id) { (geom.summary) }
                @if !self.keys.is_empty() {
                    ul class="chart-legend" {
                        @for (index, (slot, label)) in self.keys.iter().enumerate() {
                            li class=(format!("chart-key {}", slot.class())) data-s=(index) {
                                (swatch(Swatch::Box, Dash::Solid))
                                span class="chart-key-name" { (label) }
                            }
                        }
                    }
                }
                div class="chart-board" {
                    ol class="chart-names" {
                        @for bar in &geom.bars {
                            li class="chart-name" data-i=(bar.group) {
                                span class="chart-name-text" { (bar.label) }
                                span class="chart-name-value" { (bar.text) }
                            }
                        }
                    }
                    div class="chart-plot" {
                        svg class="chart-bars-plot" viewBox=(geom.view_box()) preserveAspectRatio="none"
                            width="100%" height=(c(h)) role="img"
                            aria-labelledby=(format!("{title_id} {sum_id}")) {
                            @for tick in &geom.ticks {
                                line class=(if tick.zero { "chart-gridline chart-zero" } else { "chart-gridline" })
                                    x1=(c(tick.at)) x2=(c(tick.at)) y1="0" y2=(c(h)) {}
                            }
                            @for bar in &geom.bars {
                                @if !bar.d.is_empty() || bar.marker.is_some() {
                                    g class=(format!("chart-series {}", bar.slot.class())) data-s=(bar.series) data-i=(bar.group) {
                                        @if !bar.d.is_empty() {
                                            path class="chart-bar" d=(bar.d) { title { (bar.title) } }
                                        }
                                        @if let (Some(x), Some((y1, y2))) = (bar.marker, bar.marker_span) {
                                            line class="chart-marker" x1=(c(x)) x2=(c(x)) y1=(c(y1)) y2=(c(y2)) {}
                                        }
                                    }
                                }
                            }
                        }
                        svg class="chart-x" width="100%" height="18" aria-hidden="true" {
                            @for tick in &geom.ticks {
                                text class=[tick.phone.then_some("chart-minor")] x=(pct(tick.pct)) y="13"
                                    text-anchor=(anchor(tick.pct)) { (tick.text) }
                            }
                        }
                    }
                }
                @if tips {
                    (tip_shell())
                    @for bar in &geom.bars {
                        template data-i=(bar.group) {
                            p class="chart-tip-head" { (bar.label) }
                            @if !bar.text.is_empty() {
                                ul class="chart-tip-rows" {
                                    li class=(format!("chart-tip-row {}", bar.slot.class())) data-s=(bar.series) {
                                        (swatch(Swatch::Box, bar.dash))
                                        span class="chart-tip-value" { (bar.text) }
                                    }
                                }
                            }
                            (tip_extra(self.tip_extras.iter().find(|(id, _)| *id == bar.id).map(|(_, m)| m)))
                        }
                    }
                }
                @if self.values_table {
                    (values_disclosure(self.spec.lang, id, self.table()))
                }
            }
        }
    }

    fn grouped(&self, geom: &BarGeom, id: &str, class: &str) -> Markup {
        let (title_id, sum_id) = (format!("{id}-title"), format!("{id}-sum"));
        let h = geom.height;
        let series = match &self.spec.layout {
            BarLayout::Grouped { series, .. } => series.as_slice(),
            BarLayout::Ranked { .. } => &[],
        };
        html! {
            figure class=(class) id=(id) aria-labelledby=(title_id) {
                figcaption class="chart-title" id=(title_id) { (self.title) }
                p class="sr-only" id=(sum_id) { (geom.summary) }
                @if series.len() >= 2 {
                    ul class="chart-legend" {
                        @for (index, s) in series.iter().enumerate() {
                            li class=(format!("chart-key {}", s.slot.class())) data-s=(index) {
                                (swatch(Swatch::Box, s.dash))
                                span class="chart-key-name" { (s.label) }
                            }
                        }
                    }
                }
                div class="chart-grid" {
                    svg class="chart-y" width="52" height=(c(h)) aria-hidden="true" {
                        @for tick in &geom.ticks {
                            text x="46" y=(c(tick.at)) dy="0.32em" text-anchor="end" { (tick.text) }
                        }
                    }
                    div class="chart-plot" {
                        svg class="chart-bars-plot" viewBox=(geom.view_box()) preserveAspectRatio="none"
                            width="100%" height=(c(h)) role="img"
                            aria-labelledby=(format!("{title_id} {sum_id}")) {
                            @for tick in &geom.ticks {
                                line class=(if tick.zero { "chart-gridline chart-zero" } else { "chart-gridline" })
                                    x1="0" x2=(c(chart::PLOT_W)) y1=(c(tick.at)) y2=(c(tick.at)) {}
                            }
                            @for band in &geom.bands {
                                g class="chart-hit" data-i=(band.index) {
                                    rect class="chart-band" x=(c(band.start)) y="0" width=(c(band.size())) height=(c(h)) {
                                        title { (self.band_title(geom, band.index)) }
                                    }
                                    @for bar in geom.bars.iter().filter(|b| b.group == band.index && !b.d.is_empty()) {
                                        path class=(format!("chart-bar {}", bar.slot.class())) data-s=(bar.series) d=(bar.d) {
                                            title { (bar.title) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    svg class="chart-x" width="100%" height="18" aria-hidden="true" {
                        @for label in &geom.categories {
                            text class=[label.phone.then_some("chart-minor")] x=(pct(label.pct)) y="13"
                                text-anchor=(label.anchor.as_str()) { (label.text) }
                        }
                    }
                }
                @if self.values_table {
                    (values_disclosure(self.spec.lang, id, self.table()))
                }
            }
        }
    }

    /// The group's `<title>`: its category, then each bar's value and series, in series order.
    fn band_title(&self, geom: &BarGeom, index: usize) -> String {
        let name = match &self.spec.layout {
            BarLayout::Grouped { categories, .. } => {
                categories.get(index).cloned().unwrap_or_default()
            }
            BarLayout::Ranked { .. } => String::new(),
        };
        let mut title = name;
        for bar in geom
            .bars
            .iter()
            .filter(|b| b.group == index && b.value.is_some())
        {
            title.push('\n');
            title.push_str(&bar.text);
            title.push_str("  ");
            title.push_str(&bar.label);
        }
        title
    }
}

impl Render for BarChart<'_> {
    fn render(&self) -> Markup {
        let geom = chart::bars(self.spec);
        let id = self.id.clone().unwrap_or_else(|| uid("chart"));
        let base = if geom.ranked && self.tips {
            "chart chart-bars ranked has-tips"
        } else if geom.ranked {
            "chart chart-bars ranked"
        } else {
            "chart chart-bars grouped"
        };
        let class = class_list(base, &[self.class.as_deref()]);
        if geom.empty {
            return empty_figure(&class, &id, &self.title, &geom.summary);
        }
        if geom.ranked {
            self.ranked(&geom, &id, &class)
        } else {
            self.grouped(&geom, &id, &class)
        }
    }
}

// ---- Sparkline ----------------------------------------------------------------------------------

/// A sparkline of `values` in the default 64 by 20 px box: a line through the finite values (a
/// gap is spanned) and a dot at the last one. It is `aria-hidden`: the value is text beside it
/// (fixtures `charts/spark-*`).
pub fn sparkline(values: &[Option<f64>]) -> Markup {
    sparkline_sized(values, 64.0, 20.0)
}

/// [`sparkline`] in a `w` by `h` px box.
pub fn sparkline_sized(values: &[Option<f64>], w: f64, h: f64) -> Markup {
    let geom = chart::spark(values, w, h);
    // the geometry's view box is "0 0 w h" with the sizes it settled on
    let mut size = geom.view_box.split_whitespace().skip(2);
    let (width, height) = (size.next().unwrap_or("64"), size.next().unwrap_or("20"));
    html! {
        svg class="spark" viewBox=(geom.view_box) preserveAspectRatio="none" width=(width) height=(height)
            aria-hidden="true" focusable="false" {
            @if !geom.d.is_empty() {
                path class="spark-line" d=(geom.d) {}
            }
            @if let Some((x, y)) = geom.last {
                line class="spark-dot" x1=(c(x)) x2=(c(x)) y1=(c(y)) y2=(c(y)) {}
            }
        }
    }
}

// ---- DotPair ------------------------------------------------------------------------------------

/// Two dots per row on one shared scale, joined by a line (a duel: this against that): slot 1 for
/// the first value, slot 2 for the second (fixtures `charts/dot-pair-*`). Positions are percent of
/// the track, so a dot stays round on any width; each track names both values in its `aria-label`.
#[derive(Debug, Clone)]
pub struct DotPair {
    lang: Lang,
    title: Markup,
    names: (String, String),
    rows: Vec<(String, Option<f64>, Option<f64>)>,
    /// Extra tip markup per row, in step with `rows`.
    extras: Vec<Option<Markup>>,
    domain: Option<(f64, f64)>,
    unit: Unit,
    digits: u8,
    lead: Option<Better>,
    tips: bool,
    id: Option<String>,
    class: Option<String>,
}

impl DotPair {
    /// A dot pair named `title`; `first` and `second` name the two dots in the legend.
    pub fn new(
        lang: Lang,
        title: impl Render,
        first: impl Into<String>,
        second: impl Into<String>,
    ) -> DotPair {
        DotPair {
            lang,
            title: rendered(title),
            names: (first.into(), second.into()),
            rows: Vec::new(),
            extras: Vec::new(),
            domain: None,
            unit: Unit::plain(),
            digits: 1,
            lead: None,
            tips: false,
            id: None,
            class: None,
        }
    }

    /// A row: its label and the two values (`None` where one is missing).
    pub fn row(mut self, label: impl Into<String>, a: Option<f64>, b: Option<f64>) -> DotPair {
        self.rows.push((label.into(), a, b));
        self.extras.push(None);
        self
    }

    /// A row like [`DotPair::row`] whose tip also holds `extra` (markup of the app, below the two
    /// values). Turns the tips on.
    pub fn row_with_tip(
        mut self,
        label: impl Into<String>,
        a: Option<f64>,
        b: Option<f64>,
        extra: impl Render,
    ) -> DotPair {
        self.rows.push((label.into(), a, b));
        self.extras.push(Some(rendered(extra)));
        self.tips = true;
        self
    }

    /// Tips: hovering, tapping or focusing a row shows its two values (and who leads) in the
    /// styled tip (the chart script), as a line chart does.
    pub fn tips(mut self) -> DotPair {
        self.tips = true;
        self
    }

    /// Colour each row's link by who is ahead (`lead-first`, `lead-second` or `lead-even` on the
    /// row), name the lead in the row's `aria-label`, and add two legend keys that say what the
    /// colours mean. `better` says which way is better: the second value is ahead when it is
    /// higher ([`Better::Higher`]) or lower ([`Better::Lower`]) than the first.
    pub fn lead(mut self, better: Better) -> DotPair {
        self.lead = Some(better);
        self
    }

    /// The scale's ends; else round ticks around every value and zero.
    pub fn domain(mut self, domain: (f64, f64)) -> DotPair {
        self.domain = Some(domain);
        self
    }

    /// How a value is written on the axis and in a label (plain numbers by default).
    pub fn unit(mut self, unit: Unit) -> DotPair {
        self.unit = unit;
        self
    }

    /// Decimals of a row's value text.
    pub fn digits(mut self, digits: u8) -> DotPair {
        self.digits = digits;
        self
    }

    /// The chart's id; else one is made.
    pub fn id(mut self, id: impl Into<String>) -> DotPair {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app on the figure, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> DotPair {
        self.class = Some(class.into());
        self
    }

    fn geom(&self) -> DotPairGeom {
        let rows: Vec<(Option<f64>, Option<f64>)> = self.rows.iter().map(|r| (r.1, r.2)).collect();
        chart::dot_pair_by(
            &rows,
            self.domain,
            &self.unit,
            self.digits,
            self.lead.unwrap_or_default(),
        )
    }

    /// "A_NAME ahead by DELTA", "even", or nothing where the row has no lead (the row's accessible
    /// text and the lead row of its tip use the pieces of this).
    fn lead_text(&self, row: &chart::DotRow) -> Option<String> {
        let t = texts(self.lang).charts;
        match row.lead? {
            Lead::First => Some(fill(
                t.ahead_by,
                &[("name", &self.names.0), ("delta", &row.delta_text)],
            )),
            Lead::Second => Some(fill(
                t.ahead_by,
                &[("name", &self.names.1), ("delta", &row.delta_text)],
            )),
            Lead::Even => Some(t.even.to_string()),
        }
    }
}

impl Render for DotPair {
    fn render(&self) -> Markup {
        let id = self.id.clone().unwrap_or_else(|| uid("chart"));
        let tips = self.tips;
        let base = if tips {
            "chart dot-pair has-tips"
        } else {
            "chart dot-pair"
        };
        let class = class_list(base, &[self.class.as_deref()]);
        let has_value = self
            .rows
            .iter()
            .any(|r| r.1.is_some_and(f64::is_finite) || r.2.is_some_and(f64::is_finite));
        if !has_value {
            return empty_figure(&class, &id, &self.title, texts(self.lang).charts.no_values);
        }
        let geom = self.geom();
        let t = texts(self.lang).charts;
        let title_id = format!("{id}-title");
        let (a, b) = (&self.names.0, &self.names.1);
        html! {
            figure class=(class) id=(id) tabindex=[tips.then_some("0")] aria-labelledby=(title_id) {
                figcaption class="chart-title" id=(title_id) { (self.title) }
                ul class="chart-legend" {
                    li class="chart-key s-1" data-s="0" { (swatch(Swatch::Dot, Dash::Solid)) span class="chart-key-name" { (a) } }
                    li class="chart-key s-2" data-s="1" { (swatch(Swatch::Dot, Dash::Solid)) span class="chart-key-name" { (b) } }
                    @if self.lead.is_some() {
                        li class="chart-key lead-key lead-second" {
                            (swatch(Swatch::Line, Dash::Solid))
                            span class="chart-key-name" { (fill(t.ahead, &[("name", b)])) }
                        }
                        li class="chart-key lead-key lead-first" {
                            (swatch(Swatch::Line, Dash::Solid))
                            span class="chart-key-name" { (fill(t.ahead, &[("name", a)])) }
                        }
                    }
                }
                ul class="dot-rows" {
                    @for (i, ((label, ..), row)) in self.rows.iter().zip(&geom.rows).enumerate() {
                        li class=(self.row_class(row)) data-i=[tips.then_some(i)] {
                            span class="dot-label" { (label) }
                            svg class="dot-track" width="100%" height="22" role="img"
                                aria-label=(self.row_label(label, row)) {
                                @if let Some(zero) = geom.zero {
                                    line class="dot-zero" x1=(pct(zero)) x2=(pct(zero)) y1="0" y2="22" {}
                                }
                                @if let Some((lo, hi)) = row.link {
                                    line class="dot-link" x1=(pct(lo)) x2=(pct(hi)) y1="11" y2="11" {}
                                }
                                @if let Some(at) = row.a {
                                    circle class="dot s-1" cx=(pct(at)) cy="11" r="6" {}
                                }
                                @if let Some(at) = row.b {
                                    circle class="dot s-2" cx=(pct(at)) cy="11" r="6" {}
                                }
                            }
                        }
                    }
                }
                svg class="chart-x" width="100%" height="18" aria-hidden="true" {
                    @for tick in &geom.ticks {
                        text class=[tick.phone.then_some("chart-minor")] x=(pct(tick.pct)) y="13"
                            text-anchor=(anchor(tick.pct)) { (tick.text) }
                    }
                }
                @if tips {
                    (tip_shell())
                    @for (i, ((label, ..), row)) in self.rows.iter().zip(&geom.rows).enumerate() {
                        template data-i=(i) {
                            p class="chart-tip-head" { (label) }
                            ul class="chart-tip-rows" {
                                @if !row.a_text.is_empty() {
                                    li class="chart-tip-row s-1" data-s="0" {
                                        (swatch(Swatch::Dot, Dash::Solid))
                                        span class="chart-tip-name" { (a) }
                                        span class="chart-tip-value" { (row.a_text) }
                                    }
                                }
                                @if !row.b_text.is_empty() {
                                    li class="chart-tip-row s-2" data-s="1" {
                                        (swatch(Swatch::Dot, Dash::Solid))
                                        span class="chart-tip-name" { (b) }
                                        span class="chart-tip-value" { (row.b_text) }
                                    }
                                }
                                @if let (Some(_), Some(lead)) = (self.lead, row.lead) {
                                    (self.lead_row(lead, row))
                                }
                            }
                            (tip_extra(self.extras[i].as_ref()))
                        }
                    }
                }
            }
        }
    }
}

impl DotPair {
    /// A row's classes: `dot-row`, and with a lead its `lead-first`, `lead-second` or `lead-even`.
    fn row_class(&self, row: &chart::DotRow) -> String {
        match (self.lead, row.lead) {
            (Some(_), Some(Lead::First)) => "dot-row lead-first".to_string(),
            (Some(_), Some(Lead::Second)) => "dot-row lead-second".to_string(),
            (Some(_), Some(Lead::Even)) => "dot-row lead-even".to_string(),
            _ => "dot-row".to_string(),
        }
    }

    /// "LABEL: A_NAME A_TEXT, B_NAME B_TEXT", leaving out a value the row does not have, and
    /// with a lead its text as the last part.
    fn row_label(&self, label: &str, row: &chart::DotRow) -> String {
        let mut text = row_label(label, &self.names.0, &self.names.1, row);
        if self.lead.is_some()
            && let Some(lead) = self.lead_text(row)
        {
            text.push_str(", ");
            text.push_str(&lead);
        }
        text
    }

    /// The last row of a tip: who is ahead (a line swatch in the leader's colour) and by how much.
    fn lead_row(&self, lead: Lead, row: &chart::DotRow) -> Markup {
        let t = texts(self.lang).charts;
        let (class, name) = match lead {
            Lead::First => ("lead-first", fill(t.ahead, &[("name", &self.names.0)])),
            Lead::Second => ("lead-second", fill(t.ahead, &[("name", &self.names.1)])),
            Lead::Even => ("lead-even", t.even.to_string()),
        };
        html! {
            li class=(format!("chart-tip-row lead-row {class}")) {
                @if lead != Lead::Even {
                    (swatch(Swatch::Line, Dash::Solid))
                }
                span class="chart-tip-name" { (name) }
                @if lead != Lead::Even {
                    span class="chart-tip-value" { (row.delta_text) }
                }
            }
        }
    }
}

/// "LABEL: A_NAME A_TEXT, B_NAME B_TEXT", leaving out a value the row does not have.
fn row_label(label: &str, a: &str, b: &str, row: &chart::DotRow) -> String {
    let parts: Vec<String> = [(a, &row.a_text), (b, &row.b_text)]
        .into_iter()
        .filter(|(_, text)| !text.is_empty())
        .map(|(name, text)| format!("{name} {text}"))
        .collect();
    format!("{label}: {}", parts.join(", "))
}

// ---- ShareBar -----------------------------------------------------------------------------------

/// One part of a [`ShareBar`]: its label, its value (what the share is made of) and its colour.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    label: String,
    value: f64,
    slot: Slot,
}

impl Part {
    /// A part of `value` (a value at or below zero, or not finite, has no segment) in `slot`.
    pub fn new(label: impl Into<String>, value: f64, slot: Slot) -> Part {
        Part {
            label: label.into(),
            value,
            slot,
        }
    }
}

/// One 100 % stacked bar with a legend that names every part and its value (instead of a donut;
/// fixtures `charts/share-*`). The 2 px gaps between segments are the CSS.
#[derive(Debug, Clone)]
pub struct ShareBar {
    lang: Lang,
    title: Markup,
    parts: Vec<Part>,
    unit: Unit,
    digits: u8,
    id: Option<String>,
    class: Option<String>,
}

impl ShareBar {
    /// A share bar named `title` of `parts`.
    pub fn new(lang: Lang, title: impl Render, parts: &[Part]) -> ShareBar {
        ShareBar {
            lang,
            title: rendered(title),
            parts: parts.to_vec(),
            unit: Unit::plain(),
            digits: 1,
            id: None,
            class: None,
        }
    }

    /// How a part's value is written in the legend and the `<title>`.
    pub fn unit(mut self, unit: Unit) -> ShareBar {
        self.unit = unit;
        self
    }

    /// Decimals of a part's value text.
    pub fn digits(mut self, digits: u8) -> ShareBar {
        self.digits = digits;
        self
    }

    /// The chart's id; else one is made.
    pub fn id(mut self, id: impl Into<String>) -> ShareBar {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app on the figure, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> ShareBar {
        self.class = Some(class.into());
        self
    }
}

impl Render for ShareBar {
    fn render(&self) -> Markup {
        let id = self.id.clone().unwrap_or_else(|| uid("chart"));
        let class = class_list("chart share-bar", &[self.class.as_deref()]);
        let values: Vec<f64> = self.parts.iter().map(|p| p.value).collect();
        let segs = chart::share(&values);
        if segs.is_empty() {
            return empty_figure(&class, &id, &self.title, texts(self.lang).charts.no_values);
        }
        let (title_id, sum_id) = (format!("{id}-title"), format!("{id}-sum"));
        // (segment, part, value text), in order
        let shown: Vec<_> = segs
            .iter()
            .map(|seg| {
                let part = &self.parts[seg.index];
                (seg, part, self.unit.write(part.value, self.digits))
            })
            .collect();
        let summary = shown
            .iter()
            .map(|(_, part, text)| format!("{} {text}", part.label))
            .collect::<Vec<_>>()
            .join(", ");
        html! {
            figure class=(class) id=(id) aria-labelledby=(title_id) {
                figcaption class="chart-title" id=(title_id) { (self.title) }
                svg class="share" width="100%" height="16" role="img" aria-labelledby=(format!("{title_id} {sum_id}")) {
                    @for (seg, part, text) in &shown {
                        rect class=(format!("share-seg {}", part.slot.class())) data-s=(seg.index)
                            x=(pct(seg.x_pct)) y="0" width=(pct(seg.w_pct)) height="16" {
                            title { (part.label) ": " (text) }
                        }
                    }
                }
                p class="sr-only" id=(sum_id) { (summary) }
                ul class="chart-legend" {
                    @for (seg, part, text) in &shown {
                        li class=(format!("chart-key {}", part.slot.class())) data-s=(seg.index) {
                            (swatch(Swatch::Box, Dash::Solid))
                            span class="chart-key-name" { (part.label) }
                            span class="chart-key-value" { (text) }
                        }
                    }
                }
            }
        }
    }
}

// ---- HeatTiles ----------------------------------------------------------------------------------

/// What the colour of a heat tile says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heat {
    /// Up or down (`chart::heat_step`, -3 to 3): the danger side, a grey middle, the ok side. The
    /// tile's text keeps the sign.
    Signed,
    /// How much (`chart::heat_level`, 0 to 4): one hue in five steps.
    Level,
}

/// One tile: its label, its value text, its step, its link and its tip.
type TileParts = (Markup, Markup, i8, Option<String>, Option<Markup>);

/// A grid of tiles, each coloured by a step (fixtures `charts/heat-*`). The step comes from the
/// app (`aba_core::chart::heat_step` or `heat_level`); the value is always text in the tile, never
/// colour alone.
#[derive(Debug, Clone)]
pub struct HeatTiles {
    mode: Heat,
    tiles: Vec<TileParts>,
    id: Option<String>,
    label: Option<String>,
    lang: Lang,
    class: Option<String>,
}

impl HeatTiles {
    /// A grid of signed or level tiles.
    pub fn new(mode: Heat) -> HeatTiles {
        HeatTiles {
            mode,
            tiles: Vec::new(),
            id: None,
            label: None,
            lang: Lang::default(),
            class: None,
        }
    }

    /// A tile: its label, its value as text, its step (`-3..=3` signed, `0..=4` level; anything
    /// else is held to the range) and its link (a tile without one is not a link).
    pub fn tile(
        mut self,
        label: impl Render,
        value_text: impl Render,
        step: i8,
        href: Option<&str>,
    ) -> HeatTiles {
        self.tiles.push((
            rendered(label),
            rendered(value_text),
            step,
            href.map(str::to_string),
            None,
        ));
        self
    }

    /// A tile like [`HeatTiles::tile`] with a tip: hovering, tapping or focusing it shows its
    /// label, its value and `tip` (markup of the app) in the styled tip (the chart script). The
    /// list is then wrapped in a `div.heat-wrap.has-tips` that holds the tip and the templates.
    pub fn tile_with_tip(
        mut self,
        label: impl Render,
        value_text: impl Render,
        step: i8,
        href: Option<&str>,
        tip: impl Render,
    ) -> HeatTiles {
        self.tiles.push((
            rendered(label),
            rendered(value_text),
            step,
            href.map(str::to_string),
            Some(rendered(tip)),
        ));
        self
    }

    /// The id of the wrapper of a list with tips; else one is made.
    pub fn id(mut self, id: impl Into<String>) -> HeatTiles {
        self.id = Some(id.into());
        self
    }

    /// The name of the wrapper of a list with tips (`aria-label` of the `role="group"` a screen
    /// reader announces); a built-in text, in [`HeatTiles::lang`], that says the arrow keys move
    /// between the tiles when not set.
    pub fn label(mut self, label: impl Into<String>) -> HeatTiles {
        self.label = Some(label.into());
        self
    }

    /// The language of that built-in name (German by default, like every built-in text).
    pub fn lang(mut self, lang: Lang) -> HeatTiles {
        self.lang = lang;
        self
    }

    /// Extra classes of the app on the list, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> HeatTiles {
        self.class = Some(class.into());
        self
    }

    fn step_class(&self, step: i8) -> String {
        match self.mode {
            Heat::Signed => match step.clamp(-3, 3) {
                0 => "step-0".to_string(),
                n if n < 0 => format!("step-m{}", -n),
                n => format!("step-p{n}"),
            },
            Heat::Level => format!("level-{}", step.clamp(0, 4)),
        }
    }
}

impl Render for HeatTiles {
    fn render(&self) -> Markup {
        let base = match self.mode {
            Heat::Signed => "heat-tiles signed",
            Heat::Level => "heat-tiles level",
        };
        let tips = self.tiles.iter().any(|t| t.4.is_some());
        let list = html! {
            ul class=(class_list(base, &[self.class.as_deref()])) {
                @for (i, (label, value, step, href, tip)) in self.tiles.iter().enumerate() {
                    li class=(format!("heat-tile {}", self.step_class(*step))) data-i=[tip.as_ref().map(|_| i)] {
                        @if let Some(href) = href {
                            a href=(href) {
                                span class="heat-label" { (label) }
                                span class="heat-value" { (value) }
                            }
                        } @else {
                            span {
                                span class="heat-label" { (label) }
                                span class="heat-value" { (value) }
                            }
                        }
                    }
                }
            }
        };
        if !tips {
            return list;
        }
        let id = self.id.clone().unwrap_or_else(|| uid("chart"));
        let name = self
            .label
            .clone()
            .unwrap_or_else(|| texts(self.lang).charts.tiles_keys.to_string());
        html! {
            div class="heat-wrap has-tips" id=(id) tabindex="0" role="group" aria-label=(name) {
                (list)
                (tip_shell())
                @for (i, (label, value, _, _, tip)) in self.tiles.iter().enumerate() {
                    @if let Some(tip) = tip {
                        template data-i=(i) {
                            p class="chart-tip-head" { (label) }
                            ul class="chart-tip-rows" {
                                li class="chart-tip-row" {
                                    span class="chart-tip-value" { (value) }
                                }
                            }
                            div class="chart-tip-extra" { (tip) }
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
    use aba_core::chart::{BarRow, Series};

    fn line_spec(values: Vec<Option<f64>>) -> LineSpec {
        let x = XAxis::Labels((0..values.len()).map(|i| format!("D{i}")).collect());
        LineSpec::new(
            Lang::English,
            x,
            vec![Series::new("a", "Alpha", Slot(1), values)],
        )
    }

    #[test]
    fn a_line_chart_writes_no_style_attribute_and_no_script() {
        let spec = line_spec(vec![Some(1.0), Some(2.0), None, Some(4.0)]);
        let html = LineChart::new("T", &spec).render().into_string();
        for forbidden in ["style=", "<script", "onclick", "javascript:"] {
            assert!(!html.contains(forbidden), "{forbidden}");
        }
    }

    #[test]
    fn an_empty_line_chart_is_its_caption_and_the_sentence() {
        let spec = line_spec(vec![None, None]);
        let html = LineChart::new("T", &spec).id("c").render().into_string();
        assert!(
            html.contains(r#"<p class="chart-empty">No values yet.</p>"#),
            "{html}"
        );
        for part in ["<svg", "<template", "tabindex", "<details"] {
            assert!(!html.contains(part), "{part}: {html}");
        }
    }

    #[test]
    fn the_legend_needs_two_series_and_a_checkbox_stops_at_sixteen() {
        let one = line_spec(vec![Some(1.0), Some(2.0)]);
        assert!(
            !LineChart::new("T", &one)
                .render()
                .into_string()
                .contains("chart-legend")
        );
        let many: Vec<Series> = (0..18)
            .map(|k| {
                Series::new(
                    format!("s{k}"),
                    format!("S{k}"),
                    Slot::nth(k),
                    vec![Some(k as f64), Some(k as f64 + 1.0)],
                )
            })
            .collect();
        let spec = LineSpec::new(
            Lang::English,
            XAxis::Labels(vec!["a".into(), "b".into()]),
            many,
        );
        let html = LineChart::new("T", &spec).render().into_string();
        assert_eq!(html.matches("chart-toggle").count(), TOGGLES);
        assert_eq!(html.matches(r#"<label class="chart-key"#).count(), 18);
        let off = LineChart::new("T", &spec)
            .legend(Legend::Off)
            .render()
            .into_string();
        assert!(!off.contains("chart-legend"));
    }

    #[test]
    fn the_values_table_can_be_left_to_the_app() {
        let spec = line_spec(vec![Some(1.0), Some(2.0)]);
        let with = LineChart::new("T", &spec).render().into_string();
        assert!(
            with.contains("chart-values") && with.contains(r#"class="sr-only""#),
            "{with}"
        );
        let without = LineChart::new("T", &spec)
            .values_table(false)
            .render()
            .into_string();
        assert!(!without.contains("chart-values"));
    }

    #[test]
    fn a_ranked_bar_without_a_value_or_at_zero_writes_no_path() {
        let spec = BarSpec::new(
            Lang::English,
            BarLayout::Ranked {
                rows: vec![
                    BarRow::new("a", "A", Slot(1), Some(3.0)),
                    BarRow::new("b", "B", Slot(2), Some(0.0)),
                    BarRow::new("c", "C", Slot(3), None),
                ],
            },
        );
        let html = BarChart::new("T", &spec).render().into_string();
        assert_eq!(
            html.matches(r#"<path class="chart-bar""#).count(),
            1,
            "{html}"
        );
        assert_eq!(html.matches("chart-name\"").count(), 3, "{html}");
        assert!(!html.contains("style="));
    }

    #[test]
    fn heat_steps_are_classes_and_a_tile_without_href_is_not_a_link() {
        let html = HeatTiles::new(Heat::Signed)
            .tile("A", "+2.0 %", 2, Some("/a"))
            .tile("B", "-1.0 %", -1, None)
            .tile("C", "0.0 %", 0, None)
            .tile("D", "+9 %", 9, None)
            .render()
            .into_string();
        for class in ["step-p2", "step-m1", "step-0", "step-p3"] {
            assert!(html.contains(class), "{class}: {html}");
        }
        assert_eq!(html.matches("<a ").count(), 1);
        let level = HeatTiles::new(Heat::Level)
            .tile("A", "3", 3, None)
            .tile("B", "7", 7, None);
        let level = level.render().into_string();
        assert!(
            level.contains("level-3") && level.contains("level-4"),
            "{level}"
        );
    }

    #[test]
    fn a_sparkline_is_decorative_and_has_the_size_it_settled_on() {
        let html = sparkline(&[Some(1.0), Some(3.0), Some(2.0)]).into_string();
        assert!(
            html.contains(r#"aria-hidden="true""#) && html.contains(r#"viewBox="0 0 64 20""#),
            "{html}"
        );
        assert!(html.contains(r#"width="64" height="20""#), "{html}");
        let none = sparkline_sized(&[], 0.0, 0.0).into_string();
        assert!(!none.contains("<path") && !none.contains("<line"), "{none}");
    }
}

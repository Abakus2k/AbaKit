//! The other charts' geometry: [`bars`] (vertical grouped bars, or horizontal ranked bars from a
//! zero line with an optional marker per bar), [`spark`] (a sparkline), [`dot_pair`] (two dots
//! per row on one shared scale), [`share`] (a 100 % stacked bar) and the heat steps
//! [`heat_step`] (diverging, seven steps) and [`heat_level`] (sequential, five steps).

use super::path::{self, End, coord};
use super::scale::{Anchor, Linear, anchor_at, crowded, minor, nice_ticks, text_px, tick_digits};
use super::{Dash, PHONE_PLOT_PX, PLOT_PAD, PLOT_W, Series, Size, Slot, Unit, clip, finite};
use crate::{Lang, fill, plural, texts};

/// A ranked bar chart's row pitch in px: each row is this high.
pub const ROW_PITCH: f64 = 20.0;

/// A ranked bar's thickness in px (centred in its row).
pub const ROW_BAR: f64 = 10.0;

/// The share of a group's width the bars of a grouped chart take (the rest is air between
/// groups).
pub const GROUP_FILL: f64 = 0.7;

/// One bar of a ranked chart: id, label, colour slot, value and an optional marker (where the
/// bar stood before: last month).
#[derive(Debug, Clone, PartialEq)]
pub struct BarRow {
    pub id: String,
    pub label: String,
    pub slot: Slot,
    pub value: Option<f64>,
    pub marker: Option<f64>,
}

impl BarRow {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        slot: Slot,
        value: Option<f64>,
    ) -> BarRow {
        BarRow {
            id: id.into(),
            label: label.into(),
            slot,
            value,
            marker: None,
        }
    }

    pub fn marker(mut self, marker: Option<f64>) -> BarRow {
        self.marker = marker;
        self
    }
}

/// How the bars stand.
#[derive(Debug, Clone, PartialEq)]
pub enum BarLayout {
    /// Vertical bars, one group per category, one bar per series in each group (12 months of
    /// money in and out).
    Grouped {
        categories: Vec<String>,
        series: Vec<Series>,
    },
    /// Horizontal bars from a zero line, one row each, in the order given (a leaderboard,
    /// categories against last month).
    Ranked { rows: Vec<BarRow> },
}

/// What a bar chart shows.
#[derive(Debug, Clone, PartialEq)]
pub struct BarSpec {
    pub lang: Lang,
    pub layout: BarLayout,
    pub unit: Unit,
    /// Decimals of a bar's value text.
    pub digits: u8,
    /// `width` is the plot's width the labels must fit; `height` the plot's height of a grouped
    /// chart (a ranked chart is [`ROW_PITCH`] per row).
    pub size: Size,
    /// About how many value ticks (one more at most: [`nice_ticks`] rounds the ends outward).
    pub ticks: usize,
}

impl BarSpec {
    /// Plain numbers, one decimal, 300 by 200 px, about five ticks.
    pub fn new(lang: Lang, layout: BarLayout) -> BarSpec {
        BarSpec {
            lang,
            layout,
            unit: Unit::plain(),
            digits: 1,
            size: Size::default(),
            ticks: 5,
        }
    }

    pub fn unit(mut self, unit: Unit) -> BarSpec {
        self.unit = unit;
        self
    }

    pub fn digits(mut self, digits: u8) -> BarSpec {
        self.digits = digits;
        self
    }

    pub fn size(mut self, size: Size) -> BarSpec {
        self.size = size;
        self
    }

    pub fn ticks(mut self, ticks: usize) -> BarSpec {
        self.ticks = ticks;
        self
    }
}

/// A tick of a value axis: its value, where it sits along the axis in the view box (a y in a
/// grouped chart, an x in a ranked one), the same in percent of the axis (for a label SVG that
/// keeps its size), its text, whether it is the zero line and whether a phone hides its label.
#[derive(Debug, Clone, PartialEq)]
pub struct ValueTick {
    pub value: f64,
    pub at: f64,
    pub pct: f64,
    pub text: String,
    pub zero: bool,
    pub phone: bool,
}

/// One bar: its group (the category, or the row of a ranked chart: `data-i`), its series (`data-s`;
/// 0 in a ranked chart), id, label, slot and dash, value and value text ("" without a value),
/// path data (empty without a value or at zero), the marker's place along the value axis and
/// where its line runs across it (`y1`, `y2` of a ranked chart's marker: the bar and
/// [`MARKER_OVER`] px either side), and the text of its `<title>`.
#[derive(Debug, Clone, PartialEq)]
pub struct BarItem {
    pub group: usize,
    pub series: usize,
    pub id: String,
    pub label: String,
    pub slot: Slot,
    pub dash: Dash,
    pub value: Option<f64>,
    pub text: String,
    pub d: String,
    pub marker: Option<f64>,
    pub marker_span: Option<(f64, f64)>,
    pub title: String,
}

/// How far a ranked bar's marker reaches past the bar on either side, in px.
pub const MARKER_OVER: f64 = 3.0;

/// A category's band along the category axis: a grouped chart's whole group (`x` from `start`
/// to `end` in the view box: its `rect.chart-band`), or a ranked chart's row (`y` in px, the row
/// top and bottom).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub index: usize,
    pub start: f64,
    pub end: f64,
}

impl Band {
    pub fn size(&self) -> f64 {
        self.end - self.start
    }
}

/// A category's label (grouped: under its group, `at` an x) or a row's name (ranked: `at` the
/// row's middle y), and whether a phone hides it.
#[derive(Debug, Clone, PartialEq)]
pub struct CategoryLabel {
    pub index: usize,
    pub text: String,
    pub at: f64,
    pub pct: f64,
    pub anchor: Anchor,
    pub phone: bool,
}

/// A bar chart's geometry. The plot's view box is `0 0 1000 height`.
#[derive(Debug, Clone, PartialEq)]
pub struct BarGeom {
    pub ranked: bool,
    pub height: f64,
    /// No finite value at all: the twins show the summary (the "no values" text) and no plot.
    pub empty: bool,
    pub ticks: Vec<ValueTick>,
    /// Where zero is along the value axis.
    pub zero: f64,
    pub bars: Vec<BarItem>,
    /// One per category (grouped) or row (ranked), in order.
    pub bands: Vec<Band>,
    pub categories: Vec<CategoryLabel>,
    pub summary: String,
}

impl BarGeom {
    /// The plot's `viewBox` value.
    pub fn view_box(&self) -> String {
        format!("0 0 {} {}", coord(PLOT_W), coord(self.height))
    }
}

/// The geometry of the bar chart `spec` describes.
pub fn bars(spec: &BarSpec) -> BarGeom {
    match &spec.layout {
        BarLayout::Ranked { rows } => ranked(spec, rows),
        BarLayout::Grouped { categories, series } => grouped(spec, categories, series),
    }
}

fn plot_width(size: Size) -> f64 {
    if size.width.is_finite() && size.width > 0.0 {
        size.width
    } else {
        300.0
    }
}

fn empty_bars(lang: Lang, ranked: bool, height: f64) -> BarGeom {
    BarGeom {
        ranked,
        height,
        empty: true,
        ticks: Vec::new(),
        zero: 0.0,
        bars: Vec::new(),
        bands: Vec::new(),
        categories: Vec::new(),
        summary: texts(lang).charts.no_values.to_string(),
    }
}

/// The value ticks from zero and the values, and the axis' scale onto `range`.
fn value_axis(values: &[f64], target: usize, range: (f64, f64)) -> (Vec<f64>, Linear, u8) {
    let lo = values.iter().copied().fold(0.0, f64::min);
    let hi = values.iter().copied().fold(0.0, f64::max);
    let ticks = nice_ticks(lo, hi, target);
    let scale = Linear::new((ticks[0], ticks[ticks.len() - 1]), range);
    let digits = tick_digits(&ticks);
    (ticks, scale, digits)
}

fn ranked(spec: &BarSpec, rows: &[BarRow]) -> BarGeom {
    let t = texts(spec.lang).charts;
    let height = rows.len() as f64 * ROW_PITCH;
    let values = finite(rows.iter().flat_map(|r| [r.value, r.marker].into_iter()));
    if rows.is_empty() || finite(rows.iter().map(|r| r.value)).is_empty() {
        return empty_bars(spec.lang, true, height);
    }
    let (ticks, scale, digits) = value_axis(&values, spec.ticks, (0.0, PLOT_W));
    let x = |v: f64| scale.at(v);
    let zero = x(0.0);
    let last = ticks.len() - 1;
    let ticks = ticks
        .iter()
        .enumerate()
        .map(|(k, &value)| ValueTick {
            value,
            at: x(value),
            pct: x(value) / PLOT_W * 100.0,
            text: spec.unit.write(value, digits),
            zero: value == 0.0,
            // a phone labels the ends of the axis only; the zero line shows where 0 is
            phone: k != 0 && k != last,
        })
        .collect();
    let bars = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let value = r.value.filter(|v| v.is_finite());
            let top = i as f64 * ROW_PITCH + (ROW_PITCH - ROW_BAR) / 2.0;
            let d = match value {
                Some(v) if v > 0.0 => path::bar(zero, top, x(v) - zero, ROW_BAR, End::Right),
                Some(v) if v < 0.0 => path::bar(x(v), top, zero - x(v), ROW_BAR, End::Left),
                _ => String::new(),
            };
            let text = value
                .map(|v| spec.unit.write(v, spec.digits))
                .unwrap_or_default();
            BarItem {
                group: i,
                series: 0,
                id: r.id.clone(),
                label: r.label.clone(),
                slot: r.slot,
                dash: Dash::Solid,
                value,
                title: title(&r.label, &text),
                text,
                d,
                marker: r.marker.filter(|m| m.is_finite()).map(x),
                marker_span: r
                    .marker
                    .filter(|m| m.is_finite())
                    .map(|_| (top - MARKER_OVER, top + ROW_BAR + MARKER_OVER)),
            }
        })
        .collect::<Vec<_>>();
    let bands = (0..rows.len())
        .map(|i| Band {
            index: i,
            start: i as f64 * ROW_PITCH,
            end: (i + 1) as f64 * ROW_PITCH,
        })
        .collect();
    let categories = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let at = i as f64 * ROW_PITCH + ROW_PITCH / 2.0;
            CategoryLabel {
                index: i,
                text: r.label.clone(),
                at,
                pct: if height > 0.0 {
                    at / height * 100.0
                } else {
                    0.0
                },
                anchor: Anchor::Start,
                phone: false,
            }
        })
        .collect();
    let counted = bars.iter().filter(|b| b.value.is_some()).count();
    BarGeom {
        ranked: true,
        height,
        empty: false,
        ticks,
        zero,
        summary: bar_summary(
            spec.lang,
            t.summary_bars_one,
            t.summary_bars_other,
            counted,
            &bars,
        ),
        bars,
        bands,
        categories,
    }
}

fn grouped(spec: &BarSpec, categories: &[String], series: &[Series]) -> BarGeom {
    let t = texts(spec.lang).charts;
    let n = categories.len();
    let height = if spec.size.height.is_finite() && spec.size.height > 2.0 * PLOT_PAD + 1.0 {
        spec.size.height
    } else {
        200.0
    };
    let at = |s: &Series, i: usize| if i < n { s.at(i) } else { None };
    let values = finite(series.iter().flat_map(|s| (0..n).map(move |i| at(s, i))));
    if n == 0 || values.is_empty() {
        return empty_bars(spec.lang, false, height);
    }
    let (ticks, scale, digits) = value_axis(&values, spec.ticks, (height - PLOT_PAD, PLOT_PAD));
    let y = |v: f64| scale.at(v);
    let zero = y(0.0);
    let ticks = ticks
        .iter()
        .map(|&value| ValueTick {
            value,
            at: y(value),
            pct: y(value) / height * 100.0,
            text: spec.unit.write(value, digits),
            zero: value == 0.0,
            phone: false,
        })
        .collect();
    let group = PLOT_W / n as f64;
    let inner = group * GROUP_FILL;
    let bar_w = inner / series.len().max(1) as f64;
    let mut bars = Vec::new();
    for (i, category) in categories.iter().enumerate() {
        for (k, s) in series.iter().enumerate() {
            let value = at(s, i);
            let left = i as f64 * group + (group - inner) / 2.0 + k as f64 * bar_w;
            let d = match value {
                Some(v) if v > 0.0 => path::bar(left, y(v), bar_w, zero - y(v), End::Top),
                Some(v) if v < 0.0 => path::bar(left, zero, bar_w, y(v) - zero, End::Bottom),
                _ => String::new(),
            };
            let text = value
                .map(|v| spec.unit.write(v, spec.digits))
                .unwrap_or_default();
            bars.push(BarItem {
                group: i,
                series: k,
                id: s.id.clone(),
                label: s.label.clone(),
                slot: s.slot,
                dash: s.dash,
                value,
                title: title(&format!("{}, {}", category, s.label), &text),
                text,
                d,
                marker: None,
                marker_span: None,
            });
        }
    }
    let bands = (0..n)
        .map(|i| Band {
            index: i,
            start: i as f64 * group,
            end: (i + 1) as f64 * group,
        })
        .collect();
    // the category labels under their groups, thinned like a time axis
    let width = plot_width(spec.size);
    let marks: Vec<(f64, Anchor, f64)> = (0..n)
        .map(|i| {
            let at = (i as f64 + 0.5) / n as f64;
            (at, Anchor::Middle, text_px(&categories[i]))
        })
        .collect();
    let dropped = crowded(&marks, width, vec![false; n]);
    let phone: Vec<bool> = (0..n).map(|k| dropped[k] || minor(k, n)).collect();
    let phone = crowded(&marks, PHONE_PLOT_PX.min(width), phone);
    let labels = (0..n)
        .filter(|k| !dropped[*k])
        .map(|i| CategoryLabel {
            index: i,
            text: categories[i].clone(),
            at: marks[i].0 * PLOT_W,
            pct: marks[i].0 * 100.0,
            anchor: anchor_at(marks[i].0, true),
            phone: phone[i],
        })
        .collect();
    let counted = n;
    BarGeom {
        ranked: false,
        height,
        empty: false,
        ticks,
        zero,
        summary: bar_summary(
            spec.lang,
            t.summary_groups_one,
            t.summary_groups_other,
            counted,
            &bars,
        ),
        bars,
        bands,
        categories: labels,
    }
}

fn title(label: &str, text: &str) -> String {
    if text.is_empty() {
        label.to_string()
    } else {
        format!("{label}: {text}")
    }
}

fn bar_summary(lang: Lang, one: &str, other: &str, count: usize, bars: &[BarItem]) -> String {
    let t = texts(lang).charts;
    let mut parts = vec![plural(count as i64, one, other)];
    let top = bars
        .iter()
        .filter_map(|b| b.value.map(|v| (v, b)))
        .max_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then(b.1.group.cmp(&a.1.group))
                .then(b.1.series.cmp(&a.1.series))
        });
    if let Some((_, b)) = top {
        parts.push(fill(
            t.summary_highest,
            &[("name", &clip(&b.label, 40)), ("value", &b.text)],
        ));
    }
    parts.join(", ")
}

/// A sparkline's geometry in a `w` by `h` box (its view box `0 0 w h`): the line through the
/// finite values (a gap is spanned), and where the last value sits (for a dot).
#[derive(Debug, Clone, PartialEq)]
pub struct SparkGeom {
    pub d: String,
    pub last: Option<(f64, f64)>,
    pub view_box: String,
}

/// The room above and below a sparkline, in px, so its stroke is not cut.
pub const SPARK_PAD: f64 = 2.0;

/// A sparkline of `values` in a `w` by `h` box. A flat line runs through the middle; one value
/// is a dot in the middle; no value is an empty path.
pub fn spark(values: &[Option<f64>], w: f64, h: f64) -> SparkGeom {
    let (w, h) = (
        if w.is_finite() && w > 0.0 { w } else { 64.0 },
        if h.is_finite() && h > 2.0 * SPARK_PAD {
            h
        } else {
            20.0
        },
    );
    let n = values.len();
    let ok = finite(values.iter().copied());
    let lo = ok.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = ok.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let y = Linear::new((lo, hi), (h - SPARK_PAD, SPARK_PAD));
    let x = |i: usize| {
        if n <= 1 {
            w / 2.0
        } else {
            i as f64 * w / (n - 1) as f64
        }
    };
    let points: Vec<Option<(f64, f64)>> = values
        .iter()
        .enumerate()
        .map(|(i, v)| v.filter(|v| v.is_finite()).map(|v| (x(i), y.at(v))))
        .collect();
    SparkGeom {
        d: path::line(&points, path::Gaps::Span),
        last: points.iter().rev().find_map(|p| *p),
        view_box: format!("0 0 {} {}", coord(w), coord(h)),
    }
}

/// Which way a dot pair's values are better: a higher value (a return, a score) or a lower one
/// (a time, a price paid, a cost).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Better {
    #[default]
    Higher,
    Lower,
}

/// Which dot of a row is ahead (the better value, by [`Better`]), or neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lead {
    First,
    Second,
    /// The two values are the same at the digits shown.
    Even,
}

/// One row of a dot pair: where its two dots sit and the link between them, in percent of the
/// track (none where a value is missing), the two values' texts ("" where one is missing) for the
/// track's `aria-label`, which dot leads ([`Lead`], `None` where a value is missing) and by how
/// much: `delta_text` is the distance between the two values (never negative) as the unit writes
/// it with the row's digits ("" where a value is missing). Two values that are the same at those
/// digits are [`Lead::Even`].
#[derive(Debug, Clone, PartialEq)]
pub struct DotRow {
    pub a: Option<f64>,
    pub b: Option<f64>,
    pub link: Option<(f64, f64)>,
    pub a_text: String,
    pub b_text: String,
    pub lead: Option<Lead>,
    pub delta_text: String,
}

/// The dot pairs on one shared scale: its ticks (in percent, their texts written by the unit),
/// where zero is (when it is on the scale) and the rows.
#[derive(Debug, Clone, PartialEq)]
pub struct DotPairGeom {
    pub ticks: Vec<ValueTick>,
    pub zero: Option<f64>,
    pub rows: Vec<DotRow>,
}

/// Two values per row on one scale shared by all rows: `domain` when given (values outside it
/// sit on its edge), else round ticks around every value and zero. Positions are percent of the
/// track, so a circle placed by them stays round on any width. `unit` writes the ticks (with the
/// decimals their step needs) and the rows' values (with `digits` decimals), as on the other
/// charts.
pub fn dot_pair(
    rows: &[(Option<f64>, Option<f64>)],
    domain: Option<(f64, f64)>,
    unit: &Unit,
    digits: u8,
) -> DotPairGeom {
    dot_pair_by(rows, domain, unit, digits, Better::Higher)
}

/// [`dot_pair`] where each row's lead is judged by `better` (the geometry is the same).
pub fn dot_pair_by(
    rows: &[(Option<f64>, Option<f64>)],
    domain: Option<(f64, f64)>,
    unit: &Unit,
    digits: u8,
    better: Better,
) -> DotPairGeom {
    let values = finite(rows.iter().flat_map(|(a, b)| [*a, *b]));
    let ticks = match domain.filter(|(a, b)| a.is_finite() && b.is_finite() && a != b) {
        Some((a, b)) => {
            let (lo, hi) = if a < b { (a, b) } else { (b, a) };
            let inside: Vec<f64> = nice_ticks(lo, hi, 5)
                .into_iter()
                .filter(|t| *t >= lo - 1e-9 && *t <= hi + 1e-9)
                .collect();
            (lo, hi, inside)
        }
        None => {
            let lo = values.iter().copied().fold(0.0, f64::min);
            let hi = values.iter().copied().fold(0.0, f64::max);
            let ticks = nice_ticks(lo, hi, 5);
            (ticks[0], ticks[ticks.len() - 1], ticks)
        }
    };
    let (lo, hi, ticks) = ticks;
    let scale = Linear::new((lo, hi), (0.0, 100.0));
    let pct = |v: f64| scale.at(v.clamp(lo, hi));
    let tick_dp = tick_digits(&ticks);
    let last = ticks.len().saturating_sub(1);
    DotPairGeom {
        ticks: ticks
            .iter()
            .enumerate()
            .map(|(k, &value)| ValueTick {
                value,
                at: pct(value),
                pct: pct(value),
                text: unit.write(value, tick_dp),
                zero: value == 0.0,
                phone: k != 0 && k != last,
            })
            .collect(),
        zero: (lo..=hi).contains(&0.0).then(|| pct(0.0)),
        rows: rows
            .iter()
            .map(|(a, b)| {
                let (a, b) = (a.filter(|v| v.is_finite()), b.filter(|v| v.is_finite()));
                let text = |v: Option<f64>| v.map(|v| unit.write(v, digits)).unwrap_or_default();
                let (a_text, b_text) = (text(a), text(b));
                let (lead, delta_text) = match a.zip(b) {
                    Some((a, b)) => {
                        let delta = unit.write((b - a).abs(), digits);
                        // the words follow the text: a gap the unit writes as zero is even
                        // (an exact half rounds one way here and another in `format!`)
                        let lead = if delta == unit.write(0.0, digits) {
                            Lead::Even
                        } else {
                            lead_of(a, b, digits, better)
                        };
                        (Some(lead), delta)
                    }
                    None => (None, String::new()),
                };
                let (a, b) = (a.map(pct), b.map(pct));
                DotRow {
                    a,
                    b,
                    link: a.zip(b).map(|(a, b)| (a.min(b), a.max(b))),
                    a_text,
                    b_text,
                    lead,
                    delta_text,
                }
            })
            .collect(),
    }
}

/// Which of `a` and `b` is better by `better`; neither when they differ by less than half a unit
/// of the last digit written (so the text never says "ahead by 0.0").
fn lead_of(a: f64, b: f64, digits: u8, better: Better) -> Lead {
    let gap = b - a;
    if (gap * 10f64.powi(i32::from(digits))).round() == 0.0 {
        return Lead::Even;
    }
    match (better, gap > 0.0) {
        (Better::Higher, true) | (Better::Lower, false) => Lead::Second,
        (Better::Higher, false) | (Better::Lower, true) => Lead::First,
    }
}

/// One segment of a share bar: the part's index, where it starts and how wide it is (percent of
/// the bar) and its share (0..=1).
#[derive(Debug, Clone, PartialEq)]
pub struct ShareSeg {
    pub index: usize,
    pub x_pct: f64,
    pub w_pct: f64,
    pub share: f64,
}

/// The gap between two segments of a share bar, in px (the twins draw it: docs/charts.md).
pub const SHARE_GAP_PX: f64 = 2.0;

/// A 100 % stacked bar of `parts`: one segment per part above zero, in order. A part below
/// zero or not finite counts as zero; nothing above zero gives no segment.
pub fn share(parts: &[f64]) -> Vec<ShareSeg> {
    let clean: Vec<f64> = parts
        .iter()
        .map(|p| if p.is_finite() && *p > 0.0 { *p } else { 0.0 })
        .collect();
    let total: f64 = clean.iter().sum();
    if total <= 0.0 || !total.is_finite() {
        return Vec::new();
    }
    let mut x = 0.0;
    clean
        .iter()
        .enumerate()
        .filter(|(_, p)| **p > 0.0)
        .map(|(index, p)| {
            let share = p / total;
            let seg = ShareSeg {
                index,
                x_pct: x * 100.0,
                w_pct: share * 100.0,
                share,
            };
            x += share;
            seg
        })
        .collect()
}

/// The diverging heat step of `value` against the largest move `max_abs`: -3 to 3 (seven
/// steps, 0 the grey middle). Not finite, or `max_abs` not above zero, is 0.
pub fn heat_step(value: f64, max_abs: f64) -> i8 {
    if !value.is_finite() || !max_abs.is_finite() || max_abs <= 0.0 {
        return 0;
    }
    (value / max_abs * 3.0).round().clamp(-3.0, 3.0) as i8
}

/// The sequential heat level of `value` against the largest `max`: 0 (nothing) to 4. A value
/// above zero is at least 1; not finite, at or below zero, or `max` not above zero, is 0.
pub fn heat_level(value: f64, max: f64) -> u8 {
    if !value.is_finite() || !max.is_finite() || max <= 0.0 || value <= 0.0 {
        return 0;
    }
    (value / max * 4.0).ceil().clamp(1.0, 4.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranked_spec(rows: Vec<BarRow>) -> BarSpec {
        BarSpec::new(Lang::English, BarLayout::Ranked { rows })
    }

    #[test]
    fn ranked_bars_grow_both_ways_from_the_zero_line() {
        let geom = bars(&ranked_spec(vec![
            BarRow::new("up", "up", Slot(1), Some(2.0)),
            BarRow::new("down", "down", Slot(2), Some(-1.0)).marker(Some(-0.5)),
            BarRow::new("none", "none", Slot(3), None),
            BarRow::new("nan", "nan", Slot(4), Some(f64::NAN)),
        ]));
        assert!(geom.ranked && !geom.empty);
        assert_eq!(geom.height, 80.0);
        let values: Vec<f64> = geom.ticks.iter().map(|t| t.value).collect();
        assert_eq!(values.first(), Some(&-1.0));
        assert_eq!(values.last(), Some(&2.0));
        let zero = geom.zero;
        assert!(geom.bars[0].d.starts_with(&format!("M{} 5 H", coord(zero))));
        assert!(
            geom.bars[1]
                .d
                .starts_with(&format!("M{} 25 H", coord(zero)))
        );
        assert!(geom.bars[1].marker.unwrap() < zero);
        assert_eq!(geom.bars[2].d, "");
        assert_eq!(geom.bars[3].value, None);
        assert_eq!(geom.bars[0].title, "up: 2.0");
        assert_eq!(geom.bars[2].title, "none");
        // a phone labels the ends of the value axis only
        let phone: Vec<bool> = geom.ticks.iter().map(|t| t.phone).collect();
        assert!(!phone[0] && !phone[phone.len() - 1]);
        assert!(phone[1..phone.len() - 1].iter().all(|p| *p));
        assert_eq!(geom.summary, "2 bars, highest up 2.0");
        assert_eq!(geom.categories[1].at, 30.0);
        // the rows and the marker's line, so the twins only print
        assert_eq!(geom.bands.len(), 4);
        assert_eq!((geom.bands[1].start, geom.bands[1].end), (20.0, 40.0));
        assert_eq!(geom.bars[1].marker_span, Some((22.0, 38.0)));
        assert_eq!(geom.bars[0].marker_span, None);
    }

    #[test]
    fn an_empty_bar_chart_says_so() {
        for spec in [
            ranked_spec(vec![]),
            ranked_spec(vec![BarRow::new("a", "a", Slot(1), None)]),
            BarSpec::new(
                Lang::English,
                BarLayout::Grouped {
                    categories: vec![],
                    series: vec![],
                },
            ),
        ] {
            let geom = bars(&spec);
            assert!(geom.empty && geom.bars.is_empty());
            assert_eq!(geom.summary, "No values yet.");
        }
    }

    #[test]
    fn grouped_bars_stand_side_by_side() {
        let months: Vec<String> = (1..=12).map(|m| format!("M{m}")).collect();
        let series = vec![
            Series::new(
                "in",
                "in",
                Slot(1),
                (1..=12).map(|m| Some(m as f64)).collect(),
            ),
            Series::new(
                "out",
                "out",
                Slot(2),
                (1..=12).map(|m| Some(-(m as f64) / 2.0)).collect(),
            ),
        ];
        let geom = bars(&BarSpec::new(
            Lang::English,
            BarLayout::Grouped {
                categories: months,
                series,
            },
        ));
        assert_eq!(geom.bars.len(), 24);
        // one band per month, side by side across the plot
        assert_eq!(geom.bands.len(), 12);
        assert_eq!(geom.bands[0].start, 0.0);
        assert!((geom.bands[11].end - PLOT_W).abs() < 1e-9);
        assert!(geom.bands.windows(2).all(|w| w[0].end == w[1].start));
        assert!((geom.bands[3].size() - PLOT_W / 12.0).abs() < 1e-9);
        // an income bar rounds its top, a spending bar its bottom
        assert!(geom.bars[0].d.contains(" 0 0 1 "));
        assert!(geom.bars[1].d.contains(" 0 0 0 "));
        assert!(geom.bars.iter().all(|b| !b.d.is_empty()));
        let zero = geom.ticks.iter().find(|t| t.zero).unwrap();
        assert_eq!(zero.at, geom.zero);
        // twelve labels on 300 px: some go, the first and last stay
        assert_eq!(geom.categories.first().unwrap().text, "M1");
        assert_eq!(geom.categories.last().unwrap().text, "M12");
        assert!(geom.categories.iter().any(|c| c.phone));
        assert_eq!(geom.summary, "12 groups, highest in 12.0");
        assert_eq!(geom.bars[1].title, "M1, out: -0.5");
    }

    #[test]
    fn a_sparkline_spans_its_box() {
        let geom = spark(&[Some(1.0), None, Some(3.0), Some(2.0)], 60.0, 20.0);
        assert_eq!(geom.d, "M0 18 L40 2 L60 10");
        assert_eq!(geom.last, Some((60.0, 10.0)));
        assert_eq!(geom.view_box, "0 0 60 20");
        assert_eq!(spark(&[Some(5.0)], 60.0, 20.0).d, "M30 10 h0");
        assert_eq!(spark(&[Some(2.0), Some(2.0)], 60.0, 20.0).d, "M0 10 L60 10");
        assert_eq!(spark(&[], 60.0, 20.0).d, "");
        assert_eq!(spark(&[None, Some(f64::NAN)], 60.0, 20.0).last, None);
    }

    #[test]
    fn dot_pairs_share_one_scale() {
        let plain = Unit::plain();
        let geom = dot_pair(
            &[(Some(-2.0), Some(4.0)), (Some(1.0), None)],
            None,
            &plain,
            1,
        );
        assert_eq!(geom.ticks.first().unwrap().value, -2.0);
        assert_eq!(geom.ticks.last().unwrap().value, 4.0);
        assert_eq!(geom.rows[0].a, Some(0.0));
        assert_eq!(geom.rows[0].b, Some(100.0));
        assert_eq!(geom.rows[0].link, Some((0.0, 100.0)));
        assert_eq!(geom.rows[1].link, None);
        assert!((geom.zero.unwrap() - 100.0 / 3.0).abs() < 1e-9);
        // a fixed domain clamps what lies outside
        let fixed = dot_pair(&[(Some(-50.0), Some(5.0))], Some((0.0, 10.0)), &plain, 1);
        assert_eq!(fixed.rows[0].a, Some(0.0));
        assert_eq!(fixed.rows[0].b, Some(50.0));
        assert_eq!(
            (fixed.rows[0].a_text.as_str(), fixed.rows[0].b_text.as_str()),
            ("-50.0", "5.0")
        );
        assert_eq!(geom.rows[1].b_text, "");
        // no value: still a scale
        assert!(!dot_pair(&[], None, &plain, 1).ticks.is_empty());
        // the unit writes the ticks and the values: a German percent
        let percent = Unit::new(|v, d| format!("{:.1$} %", v, usize::from(d)).replace('.', ","));
        let german = dot_pair(&[(Some(0.5), Some(1.5))], None, &percent, 1);
        let ticks: Vec<&str> = german.ticks.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(ticks, ["0,0 %", "0,5 %", "1,0 %", "1,5 %"]);
        assert_eq!(german.rows[0].b_text, "1,5 %");
    }

    #[test]
    fn a_dot_row_knows_who_leads_and_by_how_much() {
        let plain = Unit::plain();
        let rows = [
            (Some(1.0), Some(3.5)),
            (Some(4.0), Some(2.0)),
            (Some(2.0), Some(2.0)),
            (Some(2.0), Some(2.04)),
            (Some(2.0), None),
            (None, None),
            (Some(f64::NAN), Some(1.0)),
        ];
        let higher = dot_pair(&rows, None, &plain, 1);
        let leads: Vec<Option<Lead>> = higher.rows.iter().map(|r| r.lead).collect();
        assert_eq!(
            leads,
            [
                Some(Lead::Second),
                Some(Lead::First),
                Some(Lead::Even),
                Some(Lead::Even),
                None,
                None,
                None
            ]
        );
        let deltas: Vec<&str> = higher.rows.iter().map(|r| r.delta_text.as_str()).collect();
        assert_eq!(deltas, ["2.5", "2.0", "0.0", "0.0", "", "", ""]);
        // the same geometry, the other way round where lower is better
        let lower = dot_pair_by(&rows, None, &plain, 1, Better::Lower);
        let leads: Vec<Option<Lead>> = lower.rows.iter().map(|r| r.lead).collect();
        assert_eq!(
            leads,
            [
                Some(Lead::First),
                Some(Lead::Second),
                Some(Lead::Even),
                Some(Lead::Even),
                None,
                None,
                None
            ]
        );
        assert_eq!(lower.rows[0].link, higher.rows[0].link);
        assert_eq!(lower.rows[0].delta_text, "2.5");
        // an exact half gap at no decimals: the text says 0, so the row is even
        let half = dot_pair(&[(Some(2.0), Some(2.5))], None, &plain, 0);
        assert_eq!(half.rows[0].delta_text, "0");
        assert_eq!(half.rows[0].lead, Some(Lead::Even));
        // two decimals see the small gap that one decimal calls even
        let fine = dot_pair(&rows[3..4], None, &plain, 2);
        assert_eq!(fine.rows[0].lead, Some(Lead::Second));
        assert_eq!(fine.rows[0].delta_text, "0.04");
        // the unit writes the delta: a signed unit shows its plus
        let signed = Unit::new(|v, d| {
            let sign = if v < 0.0 { "\u{2212}" } else { "+" };
            format!("{sign}{:.1$} pp", v.abs(), usize::from(d))
        });
        let geom = dot_pair(&rows[..1], None, &signed, 1);
        assert_eq!(geom.rows[0].delta_text, "+2.5 pp");
        assert_eq!(Better::default(), Better::Higher);
    }

    #[test]
    fn a_share_bar_adds_up_to_the_whole() {
        let segs = share(&[1.0, 0.0, 3.0, -2.0, f64::NAN]);
        assert_eq!(segs.len(), 2);
        assert_eq!(
            (segs[0].index, segs[0].x_pct, segs[0].w_pct),
            (0, 0.0, 25.0)
        );
        assert_eq!(
            (segs[1].index, segs[1].x_pct, segs[1].w_pct),
            (2, 25.0, 75.0)
        );
        assert!(share(&[0.0, -1.0]).is_empty());
        assert!(share(&[]).is_empty());
    }

    #[test]
    fn heat_has_seven_and_five_steps() {
        assert_eq!(heat_step(0.0, 5.0), 0);
        assert_eq!(heat_step(5.0, 5.0), 3);
        assert_eq!(heat_step(-9.0, 5.0), -3);
        assert_eq!(heat_step(1.0, 5.0), 1);
        assert_eq!(heat_step(-0.5, 5.0), 0);
        assert_eq!(heat_step(f64::NAN, 5.0), 0);
        assert_eq!(heat_step(2.0, 0.0), 0);
        assert_eq!(heat_level(0.0, 10.0), 0);
        assert_eq!(heat_level(0.1, 10.0), 1);
        assert_eq!(heat_level(10.0, 10.0), 4);
        assert_eq!(heat_level(50.0, 10.0), 4);
        assert_eq!(heat_level(-1.0, 10.0), 0);
        assert_eq!(heat_level(f64::INFINITY, 10.0), 0);
    }
}

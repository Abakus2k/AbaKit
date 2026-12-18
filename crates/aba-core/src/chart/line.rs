//! The line chart's geometry: [`line()`](fn@line) turns a [`LineSpec`] into a [`LineGeom`]
//! (the y and x ticks with their texts, one path per series and an area if asked, the end
//! labels, one hover slot per x with its read-out sorted high to low, and the summary sentence
//! a screen reader reads). [`moving_average`] is the helper for an average line (a 7-day line
//! drawn dashed beside the measured one).

use super::path::{self, Gaps, coord};
use super::scale::{
    Anchor, Day, Linear, anchor_at, crowded, date_tick_label, date_ticks, day_label,
    day_label_long, minor, nice_ticks, text_px, thin_labels, tick_digits,
};
use super::{Dash, PHONE_PLOT_PX, PLOT_PAD, PLOT_W, Series, Size, Slot, Unit, XAxis, clip, finite};
use crate::{Lang, fill, plural, texts};

/// At most this many series get a label at their line's end (more would only crowd).
pub const MAX_END_LABELS: usize = 4;

/// The least distance between two end labels, in px (an 11 px label and 2 px air).
pub const END_GAP: f64 = 13.0;

/// An end label shows at most this many characters of a series' name.
pub const END_NAME_CHARS: usize = 20;

/// What a line chart shows. Build it with [`LineSpec::new`] and the setters.
#[derive(Debug, Clone, PartialEq)]
pub struct LineSpec {
    /// The language of the summary and the date labels.
    pub lang: Lang,
    pub x: XAxis,
    pub series: Vec<Series>,
    /// How the y ticks, the read-outs and the end labels write a value.
    pub unit: Unit,
    pub size: Size,
    /// Decimals of a value in a read-out and an end label (the ticks take what their step needs).
    pub digits: u8,
    /// An area under every line, down to zero (or to the bottom when zero is not on the axis).
    pub area: bool,
    pub gaps: Gaps,
    /// Zero is always on the y axis (a balance, an amount); else the axis fits the values.
    pub zero: bool,
    /// About how many y ticks (one more at most: [`nice_ticks`] rounds the ends outward).
    pub y_ticks: usize,
}

impl LineSpec {
    /// A chart of `series` over `x` in `lang`: plain numbers, one decimal, 300 by 200 px, lines
    /// that span a gap, no area, about five y ticks.
    pub fn new(lang: Lang, x: XAxis, series: Vec<Series>) -> LineSpec {
        LineSpec {
            lang,
            x,
            series,
            unit: Unit::plain(),
            size: Size::default(),
            digits: 1,
            area: false,
            gaps: Gaps::Span,
            zero: false,
            y_ticks: 5,
        }
    }

    pub fn unit(mut self, unit: Unit) -> LineSpec {
        self.unit = unit;
        self
    }

    pub fn size(mut self, size: Size) -> LineSpec {
        self.size = size;
        self
    }

    pub fn digits(mut self, digits: u8) -> LineSpec {
        self.digits = digits;
        self
    }

    pub fn area(mut self, area: bool) -> LineSpec {
        self.area = area;
        self
    }

    pub fn gaps(mut self, gaps: Gaps) -> LineSpec {
        self.gaps = gaps;
        self
    }

    pub fn zero(mut self, zero: bool) -> LineSpec {
        self.zero = zero;
        self
    }

    pub fn y_ticks(mut self, y_ticks: usize) -> LineSpec {
        self.y_ticks = y_ticks;
        self
    }
}

/// A y tick: its value, its y in the plot, its text, and whether it is the zero line.
#[derive(Debug, Clone, PartialEq)]
pub struct YTick {
    pub value: f64,
    pub y: f64,
    pub text: String,
    pub zero: bool,
}

/// An x tick: its x in the view box (0..=1000), the same in percent for the label SVG, its text
/// and anchor, and whether a phone hides it (class `chart-minor`).
#[derive(Debug, Clone, PartialEq)]
pub struct XTick {
    pub x: f64,
    pub pct: f64,
    pub text: String,
    pub anchor: Anchor,
    pub phone: bool,
}

/// One series as drawn: its index in the spec (`data-s`), id, label, slot and dash, the line's
/// path data (`d`), the area's path data when the spec asks for one, and its last value with
/// that value's text.
#[derive(Debug, Clone, PartialEq)]
pub struct SeriesGeom {
    pub index: usize,
    pub id: String,
    pub label: String,
    pub slot: Slot,
    pub dash: Dash,
    pub d: String,
    pub area: Option<String>,
    pub last: Option<(usize, f64)>,
    pub last_text: Option<String>,
}

/// The label at a line's end: the series (`data-s`), its slot, its y (pushed apart from the
/// others) and its text (the name, clipped, and the last value).
#[derive(Debug, Clone, PartialEq)]
pub struct EndLabel {
    pub series: usize,
    pub slot: Slot,
    pub y: f64,
    pub text: String,
}

/// One row of a read-out: a series that has a value at this x.
#[derive(Debug, Clone, PartialEq)]
pub struct HoverRow {
    pub series: usize,
    pub label: String,
    pub slot: Slot,
    pub dash: Dash,
    pub value: f64,
    pub text: String,
    /// Where its marker sits in the plot.
    pub y: f64,
}

/// One x's hover slot (`data-i`): the band it answers in (`x0..x1` in the view box), the x of
/// its crosshair, the x's long label, the read-out rows (highest value first) and the same as
/// one text for the SVG `<title>` (the read-out without a script).
#[derive(Debug, Clone, PartialEq)]
pub struct HoverSlot {
    pub i: usize,
    pub x0: f64,
    pub x1: f64,
    pub x: f64,
    pub label: String,
    pub rows: Vec<HoverRow>,
    pub title: String,
}

/// A line chart's geometry: everything its markup needs, every number already decided.
#[derive(Debug, Clone, PartialEq)]
pub struct LineGeom {
    /// The plot's height in px; its view box is `0 0 1000 height` (`view_box`).
    pub height: f64,
    /// No finite value at all: the twins show [`LineGeom::summary`] (the "no values" text) and
    /// no plot.
    pub empty: bool,
    pub y_ticks: Vec<YTick>,
    pub x_ticks: Vec<XTick>,
    pub series: Vec<SeriesGeom>,
    /// Empty with more than [`MAX_END_LABELS`] series.
    pub ends: Vec<EndLabel>,
    /// The width of the end labels' column in px (0 without end labels).
    pub ends_width: f64,
    pub slots: Vec<HoverSlot>,
    /// One sentence for a screen reader: "3 lines, 12 Dec to 16 Dec, highest series-a 2.1".
    pub summary: String,
}

impl LineGeom {
    /// The plot's `viewBox` value.
    pub fn view_box(&self) -> String {
        format!("0 0 {} {}", coord(PLOT_W), coord(self.height))
    }
}

/// The geometry of the line chart `spec` describes.
pub fn line(spec: &LineSpec) -> LineGeom {
    let lang = spec.lang;
    let t = texts(lang).charts;
    let n = spec.x.len();
    let height = if spec.size.height.is_finite() && spec.size.height > 2.0 * PLOT_PAD + 1.0 {
        spec.size.height
    } else {
        200.0
    };
    let width = if spec.size.width.is_finite() && spec.size.width > 0.0 {
        spec.size.width
    } else {
        300.0
    };
    // only the values that have an x
    let at = |s: &Series, i: usize| if i < n { s.at(i) } else { None };
    let mut values = finite(
        spec.series
            .iter()
            .flat_map(|s| (0..n).map(move |i| at(s, i))),
    );
    let none = LineGeom {
        height,
        empty: true,
        y_ticks: Vec::new(),
        x_ticks: Vec::new(),
        series: Vec::new(),
        ends: Vec::new(),
        ends_width: 0.0,
        slots: Vec::new(),
        summary: t.no_values.to_string(),
    };
    if n == 0 || values.is_empty() {
        return none;
    }
    if spec.zero {
        values.push(0.0);
    }
    let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let ticks = nice_ticks(lo, hi, spec.y_ticks);
    let (start, end) = (ticks[0], ticks[ticks.len() - 1]);
    let y_scale = Linear::new((start, end), (height - PLOT_PAD, PLOT_PAD));
    let y = |v: f64| y_scale.at(v);
    let y_digits = tick_digits(&ticks);
    let y_ticks = ticks
        .iter()
        .map(|&value| YTick {
            value,
            y: y(value),
            text: spec.unit.write(value, y_digits),
            zero: value == 0.0,
        })
        .collect();

    // x of every index
    let xs: Vec<f64> = match &spec.x {
        XAxis::Labels(_) => (0..n)
            .map(|i| {
                if n == 1 {
                    PLOT_W / 2.0
                } else {
                    i as f64 * PLOT_W / (n - 1) as f64
                }
            })
            .collect(),
        XAxis::Days(days) => {
            let first = days.iter().min().copied().unwrap_or(Day(0));
            let last = days.iter().max().copied().unwrap_or(Day(0));
            let scale = Linear::new((f64::from(first.0), f64::from(last.0)), (0.0, PLOT_W));
            days.iter().map(|d| scale.at(f64::from(d.0))).collect()
        }
    };
    // the indexes from left to right: days the app did not sort still draw one line forward
    // and bands that never overlap (`data-i` stays the index the app gave)
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| xs[*a].total_cmp(&xs[*b]).then(a.cmp(b)));
    let first_i = order[0];
    let last_i = order[n - 1];
    let x_label = |i: usize| -> String {
        match &spec.x {
            XAxis::Labels(labels) => labels[i].clone(),
            XAxis::Days(days) => day_label_long(lang, days[i]),
        }
    };

    let x_ticks = x_ticks(spec, &xs, width);

    let baseline = y(0f64.max(start).min(end));
    let series: Vec<SeriesGeom> = spec
        .series
        .iter()
        .enumerate()
        .map(|(index, s)| {
            let points: Vec<Option<(f64, f64)>> = order
                .iter()
                .map(|&i| at(s, i).map(|v| (xs[i], y(v))))
                .collect();
            let last = order.iter().rev().find_map(|&i| at(s, i).map(|v| (i, v)));
            SeriesGeom {
                index,
                id: s.id.clone(),
                label: s.label.clone(),
                slot: s.slot,
                dash: s.dash,
                d: path::line(&points, spec.gaps),
                area: spec
                    .area
                    .then(|| path::area(&points, baseline, spec.gaps))
                    .filter(|d| !d.is_empty()),
                last,
                last_text: last.map(|(_, v)| spec.unit.write(v, spec.digits)),
            }
        })
        .collect();

    // the end labels, pushed apart, kept inside the plot
    let drawn: Vec<&SeriesGeom> = series.iter().filter(|s| s.last.is_some()).collect();
    let mut ends: Vec<EndLabel> = if drawn.len() <= MAX_END_LABELS {
        drawn
            .iter()
            .filter_map(|s| {
                let (_, v) = s.last?;
                Some(EndLabel {
                    series: s.index,
                    slot: s.slot,
                    y: y(v),
                    text: format!(
                        "{} {}",
                        clip(&s.label, END_NAME_CHARS),
                        s.last_text.clone().unwrap_or_default()
                    ),
                })
            })
            .collect()
    } else {
        Vec::new()
    };
    ends.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.series.cmp(&b.series)));
    for k in 1..ends.len() {
        ends[k].y = ends[k].y.max(ends[k - 1].y + END_GAP);
    }
    if let Some(lowest) = ends.last_mut() {
        lowest.y = lowest.y.min(height - PLOT_PAD / 2.0);
    }
    for k in (0..ends.len().saturating_sub(1)).rev() {
        ends[k].y = ends[k].y.min(ends[k + 1].y - END_GAP);
    }
    // and never above the plot: on a plot too low for them all the lowest ones go below it
    if let Some(highest) = ends.first_mut() {
        highest.y = highest.y.max(PLOT_PAD / 2.0);
    }
    for k in 1..ends.len() {
        ends[k].y = ends[k].y.max(ends[k - 1].y + END_GAP);
    }
    // 6 px before the text, a tenth more than the estimate for a wider font
    let ends_width = ends
        .iter()
        .map(|e| (text_px(&e.text) * 1.1 + 6.0).ceil())
        .fold(0.0, f64::max);

    // where each index stands from the left
    let mut rank = vec![0; n];
    for (p, &i) in order.iter().enumerate() {
        rank[i] = p;
    }
    let slots = (0..n)
        .map(|i| {
            let p = rank[i];
            let (x0, x1) = if n == 1 {
                (0.0, PLOT_W)
            } else {
                (
                    if p == 0 {
                        0.0
                    } else {
                        (xs[order[p - 1]] + xs[i]) / 2.0
                    },
                    if p + 1 == n {
                        PLOT_W
                    } else {
                        (xs[i] + xs[order[p + 1]]) / 2.0
                    },
                )
            };
            let mut rows: Vec<HoverRow> = spec
                .series
                .iter()
                .enumerate()
                .filter_map(|(index, s)| {
                    at(s, i).map(|value| HoverRow {
                        series: index,
                        label: s.label.clone(),
                        slot: s.slot,
                        dash: s.dash,
                        value,
                        text: spec.unit.write(value, spec.digits),
                        y: y(value),
                    })
                })
                .collect();
            rows.sort_by(|a, b| b.value.total_cmp(&a.value).then(a.series.cmp(&b.series)));
            let label = x_label(i);
            let mut title = label.clone();
            for row in &rows {
                title.push('\n');
                title.push_str(&row.text);
                title.push_str("  ");
                title.push_str(&row.label);
            }
            HoverSlot {
                i,
                x0,
                x1,
                x: xs[i],
                label,
                rows,
                title,
            }
        })
        .collect();

    // the summary
    let short = |i: usize| -> String {
        match &spec.x {
            XAxis::Labels(labels) => labels[i].clone(),
            XAxis::Days(days) => day_label(lang, days[i]),
        }
    };
    let mut parts = vec![plural(
        drawn.len() as i64,
        t.summary_lines_one,
        t.summary_lines_other,
    )];
    parts.push(if n == 1 {
        short(0)
    } else {
        fill(
            t.summary_range,
            &[("first", &short(first_i)), ("last", &short(last_i))],
        )
    });
    let top = drawn
        .iter()
        .filter_map(|s| s.last.map(|(_, v)| (v, *s)))
        .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.index.cmp(&a.1.index)));
    if let Some((_, s)) = top {
        let value = s.last_text.clone().unwrap_or_default();
        parts.push(if drawn.len() == 1 {
            fill(t.summary_last, &[("value", &value)])
        } else {
            fill(t.summary_highest, &[("name", &s.label), ("value", &value)])
        });
    }

    LineGeom {
        height,
        empty: false,
        y_ticks,
        x_ticks,
        series,
        ends,
        ends_width,
        slots,
        summary: parts.join(", "),
    }
}

/// The x ticks: which labels show at the plot's width (the rest are dropped) and which of those
/// a phone hides as well.
fn x_ticks(spec: &LineSpec, xs: &[f64], width: f64) -> Vec<XTick> {
    let n = xs.len();
    // (x, text)
    let picked: Vec<(f64, String)> = match &spec.x {
        XAxis::Labels(labels) => thin_labels(n, width, 54.0)
            .into_iter()
            .map(|i| (xs[i], labels[i].clone()))
            .collect(),
        XAxis::Days(days) => {
            let first = days.iter().min().copied().unwrap_or(Day(0));
            let last = days.iter().max().copied().unwrap_or(Day(0));
            let scale = Linear::new((f64::from(first.0), f64::from(last.0)), (0.0, PLOT_W));
            date_ticks(first, last, width)
                .into_iter()
                .map(|tick| {
                    (
                        scale.at(f64::from(tick.day.0)),
                        date_tick_label(spec.lang, tick),
                    )
                })
                .collect()
        }
    };
    let alone = picked.len() == 1;
    let marks: Vec<(f64, Anchor, f64)> = picked
        .iter()
        .map(|(x, text)| {
            let at = x / PLOT_W;
            (at, anchor_at(at, alone), text_px(text))
        })
        .collect();
    let count = marks.len();
    let dropped = crowded(&marks, width, vec![false; count]);
    let phone: Vec<bool> = (0..count).map(|k| dropped[k] || minor(k, count)).collect();
    let phone = crowded(&marks, PHONE_PLOT_PX.min(width), phone);
    picked
        .into_iter()
        .enumerate()
        .filter(|(k, _)| !dropped[*k])
        .map(|(k, (x, text))| XTick {
            x,
            pct: x / PLOT_W * 100.0,
            text,
            anchor: marks[k].1,
            phone: phone[k],
        })
        .collect()
}

/// For every value, the mean of the finite values among the last `n` entries (it and the `n - 1`
/// entries before it); none where the value itself is missing, so the average line has a point
/// where the measured one has. `n` of 0 is read as 1.
///
/// It counts entries, not days: a 7-day average needs one entry per day (a missing day as
/// `None`). On an [`XAxis::Days`](super::XAxis::Days) axis that skips days, 7 entries cover
/// more than 7 days; fill the skipped days with `None` first.
pub fn moving_average(values: &[Option<f64>], n: usize) -> Vec<Option<f64>> {
    let n = n.max(1);
    (0..values.len())
        .map(|i| {
            values[i].filter(|v| v.is_finite())?;
            let window = finite(values[i + 1 - n.min(i + 1)..=i].iter().copied());
            Some(window.iter().sum::<f64>() / window.len() as f64)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::scale::Day;

    fn labels(n: usize) -> XAxis {
        XAxis::Labels((1..=n).map(|d| format!("{d}.11.")).collect())
    }

    fn s(id: &str, slot: u8, values: &[Option<f64>]) -> Series {
        Series::new(id, id, Slot(slot), values.to_vec())
    }

    #[test]
    fn an_empty_chart_says_so() {
        for spec in [
            LineSpec::new(Lang::English, labels(0), vec![]),
            LineSpec::new(Lang::English, labels(3), vec![]),
            LineSpec::new(Lang::English, labels(3), vec![s("a", 1, &[None, None])]),
            LineSpec::new(
                Lang::English,
                labels(2),
                vec![s("a", 1, &[Some(f64::NAN), Some(f64::INFINITY)])],
            ),
        ] {
            let geom = line(&spec);
            assert!(geom.empty);
            assert_eq!(geom.summary, "No values yet.");
            assert!(geom.series.is_empty() && geom.slots.is_empty());
        }
        let german = line(&LineSpec::new(Lang::German, labels(0), vec![]));
        assert_eq!(german.summary, "Noch keine Werte.");
    }

    #[test]
    fn one_point_sits_in_the_middle() {
        let spec = LineSpec::new(Lang::English, labels(1), vec![s("a", 1, &[Some(2.0)])]);
        let geom = line(&spec);
        assert!(!geom.empty);
        assert_eq!(geom.series[0].d, "M500 100 h0");
        assert_eq!(geom.slots.len(), 1);
        assert_eq!((geom.slots[0].x0, geom.slots[0].x1), (0.0, 1000.0));
        assert_eq!(geom.x_ticks.len(), 1);
        assert_eq!(geom.x_ticks[0].anchor, Anchor::Middle);
        assert_eq!(geom.summary, "1 line, 1.11., last value 2.0");
        // a flat series gets room either side
        assert!(geom.y_ticks.first().unwrap().value < 2.0);
        assert!(geom.y_ticks.last().unwrap().value > 2.0);
    }

    #[test]
    fn gaps_span_or_break_and_nan_is_refused() {
        let values = [Some(1.0), None, Some(f64::NAN), Some(3.0), Some(2.0)];
        let spec = LineSpec::new(Lang::English, labels(5), vec![s("a", 1, &values)]);
        let span = line(&spec);
        assert_eq!(span.series[0].d.matches('M').count(), 1);
        let broken = line(&spec.clone().gaps(Gaps::Break));
        assert_eq!(broken.series[0].d.matches('M').count(), 2);
        assert!(broken.series[0].d.starts_with("M0 "));
        for geom in [&span, &broken] {
            let text = format!("{geom:?}");
            assert!(!text.contains("NaN") && !text.contains("inf"), "{text}");
            // no read-out row where there is no value
            assert!(geom.slots[1].rows.is_empty() && geom.slots[2].rows.is_empty());
        }
    }

    #[test]
    fn negatives_get_a_zero_line_and_the_area_closes_on_it() {
        let spec = LineSpec::new(
            Lang::English,
            labels(3),
            vec![s("a", 1, &[Some(-1.3), Some(0.5), Some(4.2)])],
        )
        .y_ticks(7)
        .area(true);
        let geom = line(&spec);
        let values: Vec<f64> = geom.y_ticks.iter().map(|t| t.value).collect();
        assert_eq!(values, [-2.0, -1.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
        let zero: Vec<&YTick> = geom.y_ticks.iter().filter(|t| t.zero).collect();
        assert_eq!(zero.len(), 1);
        let area = geom.series[0].area.as_ref().unwrap();
        assert!(
            area.starts_with(&format!("M0 {}", coord(zero[0].y))),
            "{area}"
        );
        // ticks top to bottom: the highest value has the smallest y
        assert!(geom.y_ticks.first().unwrap().y > geom.y_ticks.last().unwrap().y);
        assert_eq!(geom.y_ticks.last().unwrap().y, PLOT_PAD);
    }

    #[test]
    fn zero_on_the_axis_when_asked() {
        let spec = LineSpec::new(
            Lang::English,
            labels(2),
            vec![s("a", 1, &[Some(1200.0), Some(1500.0)])],
        );
        assert!(line(&spec).y_ticks[0].value > 0.0);
        assert_eq!(line(&spec.zero(true)).y_ticks[0].value, 0.0);
    }

    #[test]
    fn the_read_out_is_sorted_high_to_low() {
        let spec = LineSpec::new(
            Lang::English,
            labels(2),
            vec![
                s("low", 1, &[Some(0.0), Some(-1.0)]),
                s("high", 2, &[Some(1.0), Some(2.5)]),
                s("mid", 3, &[None, Some(0.5)]),
            ],
        );
        let geom = line(&spec);
        let order: Vec<&str> = geom.slots[1]
            .rows
            .iter()
            .map(|r| r.label.as_str())
            .collect();
        assert_eq!(order, ["high", "mid", "low"]);
        assert_eq!(geom.slots[1].title, "2.11.\n2.5  high\n0.5  mid\n-1.0  low");
        assert_eq!(geom.slots[0].rows.len(), 2);
        // the bands meet half way and cover the plot
        assert_eq!((geom.slots[0].x0, geom.slots[0].x1), (0.0, 500.0));
        assert_eq!((geom.slots[1].x0, geom.slots[1].x1), (500.0, 1000.0));
        assert_eq!(geom.summary, "3 lines, 1.11. to 2.11., highest high 2.5");
    }

    #[test]
    fn end_labels_keep_apart_and_stay_in_the_plot() {
        let spec = LineSpec::new(
            Lang::English,
            labels(2),
            vec![
                s("a", 1, &[Some(0.0), Some(1.0)]),
                s("b", 2, &[Some(0.0), Some(1.01)]),
                s("c", 3, &[Some(0.0), Some(1.02)]),
                s("d", 4, &[Some(0.0), Some(-5.0)]),
            ],
        );
        let geom = line(&spec);
        assert_eq!(geom.ends.len(), 4);
        for pair in geom.ends.windows(2) {
            assert!(pair[1].y - pair[0].y >= END_GAP - 1e-9, "{pair:?}");
        }
        assert!(geom.ends.iter().all(|e| e.y >= 0.0 && e.y <= geom.height));
        assert!(geom.ends_width > 0.0);
        // the lowest value sits at the bottom
        assert_eq!(geom.ends.last().unwrap().series, 3);
        // a plot too low for four labels: none above it, still apart
        let low = line(&spec.size(Size::new(300.0, 20.0)));
        assert_eq!(low.height, 20.0);
        assert!(low.ends.iter().all(|e| e.y >= 0.0), "{:?}", low.ends);
        for pair in low.ends.windows(2) {
            assert!(pair[1].y - pair[0].y >= END_GAP - 1e-9, "{pair:?}");
        }
    }

    #[test]
    fn extreme_values_never_panic_or_write_nan() {
        for values in [[f64::MAX, -f64::MAX], [1e300, 1e300], [0.0, 1e-10]] {
            let spec = LineSpec::new(
                Lang::English,
                labels(2),
                vec![s("a", 1, &[Some(values[0]), Some(values[1])])],
            )
            .area(true);
            let geom = line(&spec);
            assert!(
                geom.y_ticks
                    .iter()
                    .all(|t| t.value.is_finite() && t.y.is_finite())
            );
            let text = format!("{geom:?}");
            assert!(!text.contains("NaN"), "{text}");
        }
    }

    #[test]
    fn days_out_of_order_still_draw_forward() {
        let days: Vec<Day> = ["2026-12-10", "2026-12-05", "2026-12-12"]
            .iter()
            .map(|d| Day::parse(d).unwrap())
            .collect();
        let spec = LineSpec::new(
            Lang::English,
            XAxis::Days(days),
            vec![s("a", 1, &[Some(1.0), Some(2.0), Some(3.0)])],
        );
        let geom = line(&spec);
        // the path runs left to right: 5, 10, then 12 Dec
        let d = &geom.series[0].d;
        assert!(d.starts_with("M0 "), "{d}");
        assert!(d.ends_with(&format!("L1000 {}", coord(PLOT_PAD))), "{d}");
        // the bands never overlap and cover the plot; data-i stays the index given
        let mut bands: Vec<(f64, f64)> = geom.slots.iter().map(|s| (s.x0, s.x1)).collect();
        assert!(bands.iter().all(|(a, b)| a <= b));
        bands.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(bands.first().unwrap().0, 0.0);
        assert_eq!(bands.last().unwrap().1, PLOT_W);
        assert!(bands.windows(2).all(|w| w[0].1 == w[1].0));
        assert_eq!(geom.slots[1].x0, 0.0);
        assert_eq!(geom.series[0].last, Some((2, 3.0)));
        assert!(geom.summary.contains("5 Dec to 12 Dec"), "{}", geom.summary);
    }

    #[test]
    fn a_long_name_is_clipped_at_the_end_only() {
        let long = "a series with a name far too long for a phone";
        let spec = LineSpec::new(
            Lang::English,
            labels(2),
            vec![Series::new("x", long, Slot(1), vec![Some(1.0), Some(2.0)])],
        );
        let geom = line(&spec);
        assert_eq!(geom.ends[0].text, "a series with a nam… 2.0");
        assert!(geom.ends_width < 160.0, "{}", geom.ends_width);
        assert_eq!(geom.series[0].label, long);
        assert!(geom.slots[0].title.contains(long));
    }

    #[test]
    fn twelve_series_draw_without_end_labels() {
        let series: Vec<Series> = (0..12)
            .map(|k| {
                Series::new(
                    format!("bot-{k}"),
                    format!("bot-{k}"),
                    Slot::nth(k),
                    (0..30).map(|i| Some((i * k) as f64 / 10.0 - 3.0)).collect(),
                )
            })
            .collect();
        let geom = line(&LineSpec::new(Lang::English, labels(30), series));
        assert_eq!(geom.series.len(), 12);
        assert!(geom.ends.is_empty());
        assert_eq!(geom.ends_width, 0.0);
        assert_eq!(geom.slots.len(), 30);
        assert!(geom.slots.iter().all(|slot| slot.rows.len() == 12));
        assert_eq!(geom.series[8].slot, Slot::NEUTRAL);
        assert!(geom.summary.starts_with("12 lines, "));
    }

    #[test]
    fn days_are_placed_by_their_date() {
        let days: Vec<Day> = ["2026-12-01", "2026-12-02", "2026-12-11"]
            .iter()
            .map(|d| Day::parse(d).unwrap())
            .collect();
        let spec = LineSpec::new(
            Lang::German,
            XAxis::Days(days),
            vec![s("a", 1, &[Some(1.0), Some(2.0), Some(3.0)])],
        );
        let geom = line(&spec);
        assert_eq!(geom.slots[1].x, 100.0);
        assert_eq!(geom.slots[1].label, "2. Dez. 2026");
        assert!(
            geom.summary.contains("1. Dez. bis 11. Dez."),
            "{}",
            geom.summary
        );
        assert_eq!(geom.x_ticks.last().unwrap().text, "11. Dez.");
        assert_eq!(geom.x_ticks.last().unwrap().anchor, Anchor::End);
    }

    #[test]
    fn a_week_thinned_to_one_label_ends_at_the_right_edge() {
        let days: Vec<Day> = (11..=17)
            .map(|d| Day::parse(&format!("2026-12-{d}")).unwrap())
            .collect();
        let values: Vec<Option<f64>> = (0..7).map(|i| Some(f64::from(i))).collect();
        let spec = LineSpec::new(Lang::English, XAxis::Days(days), vec![s("a", 1, &values)])
            .size(Size::new(300.0, 120.0));
        let geom = line(&spec);
        // a narrow plot keeps one week tick: the last day, at the right edge
        assert_eq!(geom.x_ticks.len(), 1);
        assert!((geom.x_ticks[0].pct - 100.0).abs() < 1e-6);
        assert_eq!(geom.x_ticks[0].anchor, Anchor::End);
    }

    #[test]
    fn a_phone_hides_crowded_x_labels() {
        let mut names = vec!["prev. close".to_string()];
        names.extend(
            (0..78).map(|k| format!("{:02}:{:02}", 9 + (30 + 5 * k) / 60, (30 + 5 * k) % 60)),
        );
        let values: Vec<Option<f64>> = (0..names.len()).map(|i| Some(i as f64)).collect();
        let spec = LineSpec::new(
            Lang::English,
            XAxis::Labels(names),
            vec![s("a", 1, &values)],
        );
        let geom = line(&spec);
        assert_eq!(geom.x_ticks.first().unwrap().text, "prev. close");
        assert!(!geom.x_ticks.first().unwrap().phone);
        assert!(!geom.x_ticks.last().unwrap().phone);
        assert!(geom.x_ticks.iter().any(|t| t.phone));
        // the shown ones never overlap on the plot's width
        let wide: Vec<&XTick> = geom.x_ticks.iter().collect();
        for pair in wide.windows(2) {
            let right = pair[0].pct / 100.0 * 300.0
                + match pair[0].anchor {
                    Anchor::Start => text_px(&pair[0].text),
                    _ => text_px(&pair[0].text) / 2.0,
                };
            let left = pair[1].pct / 100.0 * 300.0
                - match pair[1].anchor {
                    Anchor::End => text_px(&pair[1].text),
                    _ => text_px(&pair[1].text) / 2.0,
                };
            assert!(right + 2.0 <= left, "{pair:?}");
        }
    }

    #[test]
    fn coordinates_are_stable() {
        let spec = LineSpec::new(
            Lang::English,
            labels(3),
            vec![s("a", 1, &[Some(0.0), Some(1.0 / 3.0), Some(1.0)])],
        );
        let geom = line(&spec);
        assert_eq!(geom.series[0].d, "M0 192 L500 130.7 L1000 8");
        assert_eq!(geom.view_box(), "0 0 1000 200");
        assert_eq!(line(&spec), geom);
    }

    #[test]
    fn a_moving_average_follows_the_points() {
        let values = [
            Some(1.0),
            Some(3.0),
            None,
            Some(5.0),
            Some(f64::NAN),
            Some(7.0),
        ];
        assert_eq!(
            moving_average(&values, 3),
            [Some(1.0), Some(2.0), None, Some(4.0), None, Some(6.0)]
        );
        assert_eq!(moving_average(&values, 0)[1], Some(3.0));
        assert_eq!(moving_average(&[], 7), Vec::<Option<f64>>::new());
    }
}

//! The geometry of a chart that grows while it is shown (0.10.0): [`live()`](fn@live) turns up to a
//! few long series over seconds into one path each, however many points they have.
//!
//! What keeps it cheap: only the points inside the window are looked at (found by a binary
//! search), and a path never holds more than four points per [`BUCKETS`]th of the plot, the first,
//! the lowest, the highest and the last of each, so no peak is lost. The buckets lie on fixed
//! seconds, so a line that moves to the left keeps its shape.

use super::line::{END_GAP, EndLabel, YTick};
use super::path::{self, Gaps};
use super::scale::{Linear, nice_ticks, text_px, tick_digits};
use super::{Dash, PLOT_PAD, PLOT_W, Size, Slot};
use crate::format::{self, relative_time};
use crate::{Lang, fill, texts};

/// Into how many pieces of equal time a plot is cut to thin a line out.
pub const BUCKETS: f64 = 500.0;

/// The rows the labels of the marks may take over the plot, each [`END_GAP`] high.
const MARK_ROWS: usize = 3;

/// The lowest plot a live chart draws, in px (0.12.0; it was 80).
pub const LIVE_LEAST_HEIGHT: f64 = 40.0;

/// The least room between two labels of the value axis, in px: closer ones are thinned out.
const LABEL_APART: f64 = 12.0;

/// The height of the plot a live chart draws where `height` px are asked for: never under
/// [`LIVE_LEAST_HEIGHT`], and the default height for one that is not a number.
pub fn live_height(height: f64) -> f64 {
    if height.is_finite() {
        height.max(LIVE_LEAST_HEIGHT)
    } else {
        Size::default().height
    }
}

/// Values that reach no farther below a tick than this part of a step get no whole step for it:
/// the axis starts at the lowest value instead.
const SLIVER: f64 = 0.25;

/// One series: `(seconds, value)`, the seconds ascending. A value that is not finite is a hole.
#[derive(Debug, Clone, Copy)]
pub struct LiveLine<'a> {
    pub label: &'a str,
    pub slot: Slot,
    pub dash: Dash,
    pub points: &'a [(f64, f64)],
}

/// Something that happened at a second: a vertical line with a short label over the plot.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveMark {
    pub x: f64,
    pub label: String,
}

impl LiveMark {
    pub fn new(x: f64, label: impl Into<String>) -> LiveMark {
        let label = label.into();
        LiveMark { x, label }
    }
}

/// A value to compare with: a dashed horizontal line with a label. It is always in the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveLimit {
    pub y: f64,
    pub label: String,
}

impl LiveLimit {
    pub fn new(y: f64, label: impl Into<String>) -> LiveLimit {
        let label = label.into();
        LiveLimit { y, label }
    }
}

/// What a live chart shows beside its lines.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveSpec {
    pub lang: Lang,
    /// Written after the last values ("m").
    pub unit: String,
    /// Decimals of the last values.
    pub digits: u8,
    /// The last so many seconds; everything without it.
    pub window: Option<f64>,
    /// Exactly these seconds (a zoomed chart), instead of the window.
    pub range: Option<(f64, f64)>,
    /// The end of the time axis where it is later than the last point (a feed that stopped).
    pub now: Option<f64>,
    /// Two points farther apart than this many seconds are not joined.
    pub gap: f64,
    pub marks: Vec<LiveMark>,
    pub limits: Vec<LiveLimit>,
    /// `width` is the plot's real width where it is known: the time labels are picked for it.
    pub size: Size,
    /// The least room for the last values, in px: a page that redraws gives the width of the
    /// drawing before, so the plot never gets wider and narrower by turns.
    pub ends_width: f64,
    /// The value axis never goes below this (0.11.0). A value under it is drawn at the lower
    /// edge and still written as it is.
    pub floor: Option<f64>,
    /// The series (0-based) that get no last value beside the plot (0.11.0). A series whose last
    /// value is older than `gap` gets none in any case.
    pub no_end_label: Vec<usize>,
}

impl LiveSpec {
    /// No unit, one decimal, everything, holes from two seconds on, a plot 300 by 200 px.
    pub fn new(lang: Lang) -> LiveSpec {
        LiveSpec {
            lang,
            unit: String::new(),
            digits: 1,
            window: None,
            range: None,
            now: None,
            gap: 2.0,
            marks: Vec::new(),
            limits: Vec::new(),
            size: Size::default(),
            ends_width: 0.0,
            floor: None,
            no_end_label: Vec::new(),
        }
    }

    /// A value with the spec's decimals and its unit.
    fn write(&self, value: f64) -> String {
        let number = format::number(self.lang, value, self.digits);
        match self.unit.as_str() {
            "" => number,
            unit => format!("{number} {unit}"),
        }
    }
}

/// A label on the time axis: where, in percent of the plot, and the time as a clock.
#[derive(Debug, Clone, PartialEq)]
pub struct TimeTick {
    pub pct: f64,
    pub text: String,
}

/// A series as it is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct LivePath {
    pub slot: Slot,
    pub dash: Dash,
    /// The path in the plot's view box; empty without a value in the window.
    pub d: String,
    /// The last value's place (x in view-box units, y in px) and its text with the unit.
    pub last: Option<(f64, f64, String)>,
}

/// A mark as it is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkLine {
    /// In view-box units.
    pub x: f64,
    /// Where its label stands: the baseline in px, and whether it ends at the line instead of
    /// starting there. None where the labels of other marks leave no room.
    pub text_y: Option<f64>,
    pub before: bool,
    pub label: String,
}

/// A limit as it is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct LimitLine {
    pub y: f64,
    /// The baseline of its label.
    pub text_y: f64,
    pub label: String,
}

/// Everything a live chart draws.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveGeom {
    pub height: f64,
    /// No series has a value at all.
    pub empty: bool,
    /// The ticks of the value axis. Where two labels would lie on each other, `text` is empty:
    /// the line is drawn, the label is not.
    pub y_ticks: Vec<YTick>,
    pub x_ticks: Vec<TimeTick>,
    pub series: Vec<LivePath>,
    pub ends: Vec<EndLabel>,
    pub ends_width: f64,
    pub marks: Vec<MarkLine>,
    pub limits: Vec<LimitLine>,
    /// The seconds the time axis shows; both 0 in an empty chart.
    pub shown: (f64, f64),
    /// The first and the last second any series has.
    pub whole: (f64, f64),
    /// The values the plot's top and bottom stand for, and where they are in px.
    y: Linear,
    /// The spec's floor: nothing is drawn under it.
    floor: Option<f64>,
    /// What a screen reader reads in the place of the picture.
    pub summary: String,
}

/// A series at the cursor.
#[derive(Debug, Clone, PartialEq)]
pub struct CursorRow {
    pub slot: Slot,
    pub dash: Dash,
    pub label: String,
    /// The value with its unit; a dash where the series has none there.
    pub text: String,
    /// The value's place in px; none without a value.
    pub y: Option<f64>,
}

/// A chart's values at one second.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveCursor {
    /// In view-box units.
    pub x: f64,
    pub time: String,
    pub rows: Vec<CursorRow>,
}

impl LiveCursor {
    /// "0:45: Measured 12.3 m, Estimate 12.1 m": what a screen reader is told.
    pub fn text(&self) -> String {
        let rows: Vec<String> = self
            .rows
            .iter()
            .map(|row| format!("{} {}", row.label, row.text))
            .collect();
        format!("{}: {}", self.time, rows.join(", "))
    }
}

/// The point nearest to the second `at`, no farther from it than `gap`.
fn nearest(points: &[(f64, f64)], at: f64, gap: f64) -> Option<(f64, f64)> {
    let next = points.partition_point(|p| p.0 < at);
    let around = points.get(next.saturating_sub(1)..(next + 1).min(points.len()))?;
    around
        .iter()
        .filter(|p| p.1.is_finite() && (p.0 - at).abs() <= gap)
        .min_by(|a, b| (a.0 - at).abs().total_cmp(&(b.0 - at).abs()))
        .copied()
}

/// The values of `lines` at the second `at` in a chart drawn as `geom`; none outside of what it
/// shows. It looks each value up, so a cursor that follows a finger draws no line again.
pub fn live_cursor(
    spec: &LiveSpec,
    geom: &LiveGeom,
    lines: &[LiveLine<'_>],
    at: f64,
) -> Option<LiveCursor> {
    let (x0, x1) = geom.shown;
    if geom.empty || !(x0..=x1).contains(&at) {
        return None;
    }
    let digits = u8::from(x1 - x0 <= 120.0);
    Some(LiveCursor {
        x: Linear::new((x0, x1), (0.0, PLOT_W)).at(at),
        time: time_text(spec.lang, at, digits),
        rows: lines
            .iter()
            .map(|line| {
                let value = nearest(line.points, at, spec.gap).map(|p| p.1);
                CursorRow {
                    slot: line.slot,
                    dash: line.dash,
                    label: line.label.to_string(),
                    text: value.map_or("\u{2013}".to_string(), |v| spec.write(v)),
                    y: value.map(|v| geom.y.at(above(geom.floor, v))),
                }
            })
            .collect(),
    })
}

/// The part of a time axis that is shown when it is `factor` times larger around `at`, inside
/// `whole`; none when that is all of it.
pub fn zoomed_range(
    shown: (f64, f64),
    whole: (f64, f64),
    factor: f64,
    at: f64,
) -> Option<(f64, f64)> {
    let all = whole.1 - whole.0;
    let sound = all.is_finite() && all > 0.0 && factor.is_finite() && factor > 0.0;
    if !sound || !at.is_finite() {
        return None;
    }
    let was = (shown.1 - shown.0).max(f64::MIN_POSITIVE);
    // A thousandth of it is as near as it goes, and a second where that is less.
    let is = (was / factor).max((all / 1000.0).max(1.0));
    // A window shorter than that stays as it is: zooming in never shows more.
    let is = if factor > 1.0 { is.min(was) } else { is };
    if is >= all * 0.999 {
        return None;
    }
    let part = ((at - shown.0) / was).clamp(0.0, 1.0);
    let from = (at - part * is).clamp(whole.0, whole.1 - is);
    Some((from, from + is))
}

/// The shown part moved by `by` seconds, and not out of `whole`.
pub fn moved_range(shown: (f64, f64), whole: (f64, f64), by: f64) -> (f64, f64) {
    let long = shown.1 - shown.0;
    let by = if by.is_finite() { by } else { 0.0 };
    let from = (shown.0 + by).min(whole.1 - long).max(whole.0);
    (from, from + long)
}

/// The round steps of a time axis, in seconds.
const TIME_STEPS: [f64; 20] = [
    0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0, 600.0, 900.0, 1800.0,
    3600.0, 7200.0, 14_400.0, 43_200.0, 86_400.0,
];

/// A second as a chart writes it: `0:45`, `12:05`, `−0:10`, with `digits` decimals.
pub fn time_text(lang: Lang, secs: f64, digits: u8) -> String {
    let text = relative_time(lang, "", secs, digits);
    text.strip_prefix('+').map(String::from).unwrap_or(text)
}

/// The labels of a time axis from `x0` to `x1` on `width` px: at whole steps, 64 px apart at
/// least.
fn time_ticks(lang: Lang, x0: f64, x1: f64, width: f64) -> Vec<TimeTick> {
    let span = x1 - x0;
    let fit = (width / 64.0).floor().clamp(2.0, 12.0);
    let days = (span / fit / 86_400.0).ceil().max(1.0) * 86_400.0;
    let step = TIME_STEPS
        .into_iter()
        .find(|step| span / step <= fit)
        .unwrap_or(days);
    let digits = u8::from(step < 1.0);
    let first = (x0 / step - 1e-6).ceil() as i64;
    let last = (x1 / step + 1e-6).floor() as i64;
    (first..=last)
        .map(|k| {
            let at = k as f64 * step;
            TimeTick {
                pct: ((at - x0) / span * 100.0).clamp(0.0, 100.0),
                text: time_text(lang, at, digits),
            }
        })
        .collect()
}

/// The points of one bucket worth drawing.
struct Bucket {
    index: f64,
    first: (f64, f64),
    low: (f64, f64),
    high: (f64, f64),
    last: (f64, f64),
}

impl Bucket {
    fn write(self, out: &mut Vec<Option<(f64, f64)>>) {
        let mut inner = [self.low, self.high];
        if inner[0].0 > inner[1].0 {
            inner.swap(0, 1);
        }
        let mut before = None;
        for point in [self.first, inner[0], inner[1], self.last] {
            if before != Some(point) {
                out.push(Some(point));
            }
            before = Some(point);
        }
    }
}

/// The points of a line between `x0` and `x1`, thinned out to what a bucket of `width` seconds
/// needs, `None` at a hole. A line that comes in from the left starts at the edge.
fn thinned(
    points: &[(f64, f64)],
    x0: f64,
    x1: f64,
    gap: f64,
    width: f64,
) -> Vec<Option<(f64, f64)>> {
    let from = points.partition_point(|(x, _)| *x < x0);
    let to = points.partition_point(|(x, _)| *x <= x1);
    let mut out = Vec::new();
    let mut open: Option<Bucket> = None;
    let mut before: Option<f64> = None;
    let mut add = |point: (f64, f64), before: &mut Option<f64>, open: &mut Option<Bucket>| {
        let hole = before.is_some_and(|x| point.0 - x > gap);
        if !point.0.is_finite() || !point.1.is_finite() || hole {
            if let Some(bucket) = open.take() {
                bucket.write(&mut out);
            }
            out.push(None);
            *before = None;
            if !point.0.is_finite() || !point.1.is_finite() {
                return;
            }
        }
        *before = Some(point.0);
        let index = (point.0 / width).floor();
        match open {
            Some(bucket) if bucket.index == index => {
                bucket.last = point;
                if point.1 < bucket.low.1 {
                    bucket.low = point;
                }
                if point.1 > bucket.high.1 {
                    bucket.high = point;
                }
            }
            _ => {
                let new = Bucket {
                    index,
                    first: point,
                    low: point,
                    high: point,
                    last: point,
                };
                if let Some(bucket) = open.replace(new) {
                    bucket.write(&mut out);
                }
            }
        }
    };
    let inside = points.get(from..to.max(from)).unwrap_or_default();
    // Where the line crosses the second `x`, on its way from the point before `i` to the point
    // `i`; none where the two are not joined. So a window starts and ends at its edges, also one
    // that holds no point at all.
    let crossing = |i: usize, x: f64| -> Option<(f64, f64)> {
        let a = points.get(i.checked_sub(1)?)?;
        let b = points.get(i)?;
        let long = b.0 - a.0;
        let y = a.1 + (x - a.0) / long * (b.1 - a.1);
        (long > 0.0 && long <= gap && y.is_finite()).then_some((x, y))
    };
    if let Some(edge) = crossing(from, x0) {
        add(edge, &mut before, &mut open);
    }
    for point in inside {
        add(*point, &mut before, &mut open);
    }
    if let Some(edge) = crossing(to, x1) {
        add(edge, &mut before, &mut open);
    }
    if let Some(bucket) = open {
        bucket.write(&mut out);
    }
    out
}

/// The last point with a value.
fn last_of(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    let good = |(x, y): &&(f64, f64)| x.is_finite() && y.is_finite();
    points.iter().rev().find(good).copied()
}

/// Pushes labels apart (their `y` ascending) and keeps them between `top` and `bottom`.
fn spread(ends: &mut [EndLabel], top: f64, bottom: f64) {
    ends.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.series.cmp(&b.series)));
    let n = ends.len();
    for (k, end) in ends.iter_mut().enumerate() {
        end.y = end.y.min(bottom - END_GAP * (n - 1 - k) as f64);
    }
    let mut free = top;
    for end in ends {
        end.y = end.y.max(free);
        free = end.y + END_GAP;
    }
}

/// A value as it is drawn: not under the floor.
fn above(floor: Option<f64>, value: f64) -> f64 {
    floor.map_or(value, |floor| value.max(floor))
}

/// The ticks of the value axis for values from `low` to `high`, and the value the lower edge of
/// the plot stands for.
///
/// Round ticks reach a whole step beyond the values. A step that only a sliver of them reaches
/// into is left out: values from -1 to 990 get the ticks 0 to 1000 and an axis that starts at
/// -1, not at -250. With a `floor` the axis never starts below it.
fn value_axis(low: f64, high: f64, floor: Option<f64>) -> (Vec<f64>, f64) {
    let (low, high) = (above(floor, low), above(floor, high));
    let mut ticks = nice_ticks(low, high, 5);
    let mut bottom = ticks[0];
    if ticks.len() > 2 {
        let (step, next) = (ticks[1] - ticks[0], ticks[1]);
        if low < next && next - low <= SLIVER * step && high > next {
            ticks = nice_ticks(next, high, 5);
            bottom = ticks[0].min(low);
        }
    }
    if let Some(floor) = floor {
        bottom = bottom.max(floor);
        let slack = (ticks[1] - ticks[0]) * 1e-6;
        ticks.retain(|tick| *tick >= floor - slack);
        if ticks.last().is_none_or(|top| *top <= bottom) {
            ticks = vec![bottom, bottom + bottom.abs().max(1.0)];
        }
    }
    (ticks, bottom)
}

/// Where the labels of the value axis would be under [`LABEL_APART`] px apart, every other one is
/// left out (or more), the lowest and the highest stay. A tick whose label is left out has an
/// empty text; its line is drawn as before. The ticks are evenly spaced, ascending in value.
fn thin_labels(ticks: &mut [YTick]) {
    let [first, second, ..] = ticks else {
        return;
    };
    let apart = (first.y - second.y).abs();
    if apart >= LABEL_APART - 1e-9 || apart <= 0.0 {
        return;
    }
    let stride = (LABEL_APART / apart).ceil() as usize;
    let last = ticks.len() - 1;
    for (index, tick) in ticks.iter_mut().enumerate() {
        let clear_of_last = (last - index) as f64 * apart >= LABEL_APART - 1e-9;
        if index != last && !(index % stride == 0 && clear_of_last) {
            tick.text.clear();
        }
    }
}

/// Keeps the labels of limits that lie close together [`END_GAP`] apart, none below `bottom`.
fn spread_limits(limits: &mut [LimitLine], bottom: f64) {
    let mut order: Vec<usize> = (0..limits.len()).collect();
    order.sort_by(|a, b| limits[*a].text_y.total_cmp(&limits[*b].text_y));
    let mut free = f64::NEG_INFINITY;
    for i in &order {
        limits[*i].text_y = limits[*i].text_y.max(free);
        free = limits[*i].text_y + END_GAP;
    }
    let mut free = bottom;
    for i in order.iter().rev() {
        limits[*i].text_y = limits[*i].text_y.min(free);
        free = limits[*i].text_y - END_GAP;
    }
}

/// The marks inside the window with the rows their labels take, and how many rows that is.
pub(crate) fn place_marks(marks: &[LiveMark], x: &Linear, width: f64) -> (Vec<MarkLine>, usize) {
    place_marks_in(marks, x, width, MARK_ROWS)
}

/// [`place_marks`] with at most `most` rows for the labels.
fn place_marks_in(
    marks: &[LiveMark],
    x: &Linear,
    width: f64,
    most: usize,
) -> (Vec<MarkLine>, usize) {
    let mut rows: Vec<Vec<(f64, f64)>> = vec![Vec::new(); most];
    let mut used = 0;
    let mut out = Vec::new();
    for mark in marks {
        let at = x.at(mark.x);
        if !mark.x.is_finite() || !(0.0..=PLOT_W).contains(&at) {
            continue;
        }
        let px = at / PLOT_W * width;
        let long = text_px(&mark.label) * 1.1 + 4.0;
        let before = px + long > width && px > width / 2.0;
        let place = if before {
            (px - long, px)
        } else {
            (px, px + long)
        };
        let row = rows
            .iter()
            .position(|taken| taken.iter().all(|t| place.1 < t.0 || place.0 > t.1));
        if let Some(row) = row {
            rows[row].push(place);
            used = used.max(row + 1);
        }
        out.push(MarkLine {
            x: at,
            text_y: row.map(|row| 11.0 + row as f64 * END_GAP),
            before,
            label: mark.label.clone(),
        });
    }
    (out, used)
}

/// The geometry of a live chart. `lines` are borrowed: nothing copies the points.
pub fn live(spec: &LiveSpec, lines: &[LiveLine<'_>]) -> LiveGeom {
    let lang = spec.lang;
    let height = live_height(spec.size.height);
    let width = if spec.size.width.is_finite() && spec.size.width > 0.0 {
        spec.size.width
    } else {
        Size::default().width
    };
    let lasts: Vec<Option<(f64, f64)>> = lines.iter().map(|l| last_of(l.points)).collect();
    // The axis ends at the last second any series tells of, also one without a value.
    let ends = lines.iter().filter_map(|l| l.points.last()).map(|p| p.0);
    let end = ends
        .chain(spec.now)
        .filter(|x| x.is_finite())
        .fold(f64::NEG_INFINITY, f64::max);
    let start = lines
        .iter()
        .filter_map(|l| l.points.iter().map(|p| p.0).find(|x| x.is_finite()))
        .fold(f64::INFINITY, f64::min);
    if lasts.iter().all(Option::is_none) || !end.is_finite() || !start.is_finite() {
        return LiveGeom {
            height,
            empty: true,
            y_ticks: Vec::new(),
            x_ticks: Vec::new(),
            series: lines
                .iter()
                .map(|l| LivePath {
                    slot: l.slot,
                    dash: l.dash,
                    d: String::new(),
                    last: None,
                })
                .collect(),
            ends: Vec::new(),
            ends_width: spec.ends_width.max(0.0),
            marks: Vec::new(),
            limits: Vec::new(),
            shown: (0.0, 0.0),
            whole: (0.0, 0.0),
            y: Linear::new((0.0, 1.0), (height, 0.0)),
            floor: None,
            summary: texts(lang).charts.no_values.to_string(),
        };
    }
    // A line shorter than the window grows into it from the left, then the window moves.
    let range = (spec.range).filter(|r| r.0.is_finite() && r.1.is_finite() && r.1 > r.0);
    let window = spec.window.filter(|w| w.is_finite() && *w > 0.0);
    let window = if range.is_some() { None } else { window };
    let (x0, x1) = match window {
        None if range.is_some() => range.unwrap_or_default(),
        Some(window) if end - start < window => (start, start + window),
        Some(window) => (end - window, end),
        None => (start, end.max(start + 1.0)),
    };
    let bucket = window.unwrap_or(x1 - x0) / BUCKETS;
    let x = Linear::new((x0, x1), (0.0, PLOT_W));

    // A low plot keeps room for its lines: fewer rows of labels over it, under 45 px none.
    let free = height - 2.0 * PLOT_PAD - 16.0;
    let most = ((free / END_GAP).floor().max(0.0) as usize).min(MARK_ROWS);
    let (marks, rows) = place_marks_in(&spec.marks, &x, width, most);
    let top = PLOT_PAD + rows as f64 * END_GAP;

    let paths: Vec<Vec<Option<(f64, f64)>>> = lines
        .iter()
        .map(|l| thinned(l.points, x0, x1, spec.gap, bucket))
        .collect();
    let limits = spec.limits.iter().filter(|limit| limit.y.is_finite());
    let values = paths.iter().flatten().flatten().map(|p| p.1);
    let (low, high) = values
        .chain(limits.clone().map(|limit| limit.y))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| {
            (low.min(v), high.max(v))
        });
    // A zoomed part without a value still has an axis.
    let (low, high) = if low <= high { (low, high) } else { (0.0, 1.0) };
    let floor = spec.floor.filter(|floor| floor.is_finite());
    let (ticks, bottom) = value_axis(low, high, floor);
    let y = Linear::new((bottom, ticks[ticks.len() - 1]), (height - PLOT_PAD, top));
    let y_digits = tick_digits(&ticks);
    let mut y_ticks: Vec<YTick> = ticks
        .iter()
        .map(|&value| YTick {
            value,
            y: y.at(value),
            text: format::number(lang, value, y_digits),
            zero: value == 0.0,
        })
        .collect();
    thin_labels(&mut y_ticks);

    let write = |value: f64| spec.write(value);
    let series: Vec<LivePath> = lines
        .iter()
        .zip(&paths)
        .zip(&lasts)
        .map(|((line, points), last)| {
            let points: Vec<_> = points
                .iter()
                .map(|p| p.map(|(px, py)| (x.at(px), y.at(above(floor, py)))))
                .collect();
            LivePath {
                slot: line.slot,
                dash: line.dash,
                d: path::line(&points, Gaps::Break),
                last: last
                    .filter(|(lx, _)| (x0..=x1).contains(lx))
                    .map(|(lx, ly)| (x.at(lx), y.at(above(floor, ly)), write(ly))),
            }
        })
        .collect();
    // The right edge reads as "now": a series that ended earlier has no value there. In a part
    // of the time asked for, the edge is that part's end, also where this chart's points stop
    // before it.
    let newest = if range.is_some() { end.max(x1) } else { end };
    let ended = |index: usize| lasts[index].is_some_and(|last| newest - last.0 > spec.gap);
    let mut ends: Vec<EndLabel> = series
        .iter()
        .enumerate()
        .filter(|(index, _)| !ended(*index) && !spec.no_end_label.contains(index))
        .filter_map(|(index, s)| {
            s.last.as_ref().map(|(_, y, text)| EndLabel {
                series: index,
                slot: s.slot,
                y: *y,
                text: text.clone(),
            })
        })
        .collect();
    spread(&mut ends, PLOT_PAD, height - PLOT_PAD / 2.0);
    let ends_width = ends
        .iter()
        .map(|end| (text_px(&end.text) * 1.1 + 8.0).ceil())
        .fold(spec.ends_width.max(0.0), f64::max);
    let mut limits: Vec<LimitLine> = limits
        .map(|limit| {
            let at = y.at(above(floor, limit.y));
            LimitLine {
                y: at,
                text_y: if at - 14.0 < top { at + 12.0 } else { at - 4.0 },
                label: limit.label.clone(),
            }
        })
        .collect();
    spread_limits(&mut limits, height - 2.0);

    LiveGeom {
        height,
        empty: false,
        y_ticks,
        x_ticks: time_ticks(lang, x0, x1, width),
        series,
        ends,
        ends_width,
        marks,
        limits,
        shown: (x0, x1),
        whole: (start, end.max(start)),
        y,
        floor,
        // The seconds with something in them; all of the part where the data end before it.
        summary: {
            let until = if end < x0 { x1 } else { x1.min(end) };
            summary(spec, lines, &paths, &lasts, (x0, until), &write)
        },
    }
}

/// "Altitude: last 12.0 m, 0.0 m to 14.5 m in view. Time 0:00 to 1:30. Start at 0:05."
fn summary(
    spec: &LiveSpec,
    lines: &[LiveLine<'_>],
    paths: &[Vec<Option<(f64, f64)>>],
    lasts: &[Option<(f64, f64)>],
    (x0, x1): (f64, f64),
    write: &dyn Fn(f64) -> String,
) -> String {
    let t = texts(spec.lang).charts;
    let time = |x: f64| time_text(spec.lang, x, 0);
    let mut parts = Vec::new();
    for ((line, points), last) in lines.iter().zip(paths).zip(lasts) {
        let (low, high) = points
            .iter()
            .flatten()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), p| {
                (low.min(p.1), high.max(p.1))
            });
        parts.push(match last {
            Some((_, value)) if low <= high => fill(
                t.live_line,
                &[
                    ("name", line.label),
                    ("value", &write(*value)),
                    ("low", &write(low)),
                    ("high", &write(high)),
                ],
            ),
            _ => fill(t.live_line_none, &[("name", line.label)]),
        });
    }
    parts.push(fill(
        t.live_time,
        &[("first", &time(x0)), ("last", &time(x1))],
    ));
    for limit in spec.limits.iter().filter(|limit| limit.y.is_finite()) {
        parts.push(format!("{}: {}.", limit.label, write(limit.y)));
    }
    for mark in &spec.marks {
        if (x0..=x1).contains(&mark.x) {
            parts.push(fill(
                t.live_mark,
                &[("label", &mark.label), ("time", &time(mark.x))],
            ));
        }
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(spec: &LiveSpec, points: &[(f64, f64)]) -> LiveGeom {
        live(
            spec,
            &[LiveLine {
                label: "Altitude",
                slot: Slot(1),
                dash: Dash::Solid,
                points,
            }],
        )
    }

    fn feed(n: usize, step: f64, f: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
        (0..n).map(|i| i as f64 * step).map(|x| (x, f(x))).collect()
    }

    fn spec() -> LiveSpec {
        LiveSpec::new(Lang::English)
    }

    #[test]
    fn a_quarter_of_an_hour_at_ten_a_second_is_a_short_path_that_keeps_its_peaks() {
        let mut points = feed(9000, 0.1, |x| (x * 0.7).sin() * 10.0);
        points[4321].1 = 500.0;
        points[6789].1 = -500.0;
        let geom = draw(&spec(), &points);
        let d = &geom.series[0].d;
        let drawn = d.matches(['M', 'L']).count();
        assert!(drawn <= 4 * BUCKETS as usize + 8, "{drawn} points");
        let (low, high) = (
            geom.y_ticks[0].value,
            geom.y_ticks[geom.y_ticks.len() - 1].value,
        );
        assert!(low <= -500.0 && high >= 500.0, "{low} to {high}");
        assert_eq!(d.matches('M').count(), 1, "one line without a break");
    }

    #[test]
    fn few_points_are_drawn_as_they_are() {
        let geom = draw(&spec(), &[(0.0, 0.0), (1.0, 10.0), (2.0, 5.0)]);
        assert_eq!(geom.series[0].d, "M0 192 L500 8 L1000 100");
        assert_eq!(
            geom.series[0].last,
            Some((1000.0, 100.0, "5.0".to_string()))
        );
    }

    #[test]
    fn a_hole_is_not_bridged_in_time_or_by_a_value_that_is_missing() {
        let points = [
            (0.0, 1.0),
            (1.0, 2.0),
            (6.0, 2.0),
            (7.0, 1.0),
            (8.0, f64::NAN),
            (9.0, 1.0),
            (10.0, 2.0),
        ];
        let geom = draw(&spec(), &points);
        assert_eq!(geom.series[0].d.matches('M').count(), 3);
        let joined = LiveSpec {
            gap: f64::INFINITY,
            ..spec()
        };
        assert_eq!(draw(&joined, &points).series[0].d.matches('M').count(), 2);
    }

    #[test]
    fn a_range_shows_exactly_its_seconds_also_an_empty_one() {
        let points = feed(100, 1.0, |x| x);
        let part = LiveSpec {
            range: Some((20.0, 40.0)),
            window: Some(5.0),
            ..spec()
        };
        let geom = draw(&part, &points);
        assert_eq!((geom.shown, geom.whole), ((20.0, 40.0), (0.0, 99.0)));
        assert!(geom.series[0].d.starts_with("M0 ") && geom.ends.is_empty());
        assert_eq!(geom.y_ticks[0].value, 20.0);
        let beyond = LiveSpec {
            range: Some((200.0, 210.0)),
            ..spec()
        };
        let geom = draw(&beyond, &points);
        assert!(geom.series[0].d.is_empty() && geom.y_ticks.len() > 1);
        let odd = LiveSpec {
            range: Some((9.0, 9.0)),
            ..spec()
        };
        assert_eq!(draw(&odd, &points).shown, (0.0, 99.0));
    }

    #[test]
    fn a_cursor_reads_the_nearest_value_and_none_in_a_hole() {
        let points = [
            (0.0, 0.0),
            (1.0, 10.0),
            (2.0, 20.0),
            (8.0, 80.0),
            (10.0, 100.0),
        ];
        let spec = LiveSpec {
            unit: "m".into(),
            ..spec()
        };
        let lines = [LiveLine {
            label: "Altitude",
            slot: Slot(1),
            dash: Dash::Solid,
            points: &points,
        }];
        let geom = live(&spec, &lines);
        let read = |at| live_cursor(&spec, &geom, &lines, at);
        let near = read(1.2).expect("inside");
        assert_eq!((near.x, near.time.as_str()), (120.0, "0:01.2"));
        assert_eq!(near.rows[0].text, "10.0 m");
        assert_eq!(near.text(), "0:01.2: Altitude 10.0 m");
        let top = read(10.0).and_then(|c| c.rows[0].y);
        assert_eq!(top, geom.series[0].last.as_ref().map(|l| l.1));
        let hole = read(5.0).expect("inside");
        assert_eq!(
            (hole.rows[0].text.as_str(), hole.rows[0].y),
            ("\u{2013}", None)
        );
        assert!(read(-0.1).is_none() && read(10.1).is_none() && read(f64::NAN).is_none());
    }

    #[test]
    fn a_zoom_stays_around_its_second_and_inside_the_whole() {
        let whole = (0.0, 600.0);
        assert_eq!(zoomed_range(whole, whole, 2.0, 300.0), Some((150.0, 450.0)));
        assert_eq!(zoomed_range(whole, whole, 2.0, 0.0), Some((0.0, 300.0)));
        assert_eq!(zoomed_range((0.0, 300.0), whole, 0.5, 100.0), None, "all");
        assert_eq!(
            zoomed_range((10.0, 20.0), whole, 0.5, 10.0),
            Some((10.0, 30.0))
        );
        let least = zoomed_range((10.0, 11.0), whole, 9.0, 10.5).expect("a part");
        assert!((least.1 - least.0 - 1.0).abs() < 1e-9);
        assert_eq!(zoomed_range(whole, (0.0, 0.0), 2.0, 0.0), None);
        assert_eq!(moved_range((10.0, 20.0), whole, -50.0), (0.0, 10.0));
        assert_eq!(moved_range((10.0, 20.0), whole, 5.0), (15.0, 25.0));
        assert_eq!(moved_range((10.0, 20.0), whole, 9e9), (590.0, 600.0));
    }

    #[test]
    fn a_window_fills_from_the_left_and_then_moves() {
        let spec = LiveSpec {
            window: Some(30.0),
            ..spec()
        };
        let young = draw(&spec, &feed(11, 1.0, |x| x));
        let (x, _, _) = young.series[0].last.clone().expect("a last value");
        assert!((x - 1000.0 / 3.0).abs() < 1e-6, "a third of it: {x}");
        assert_eq!(young.x_ticks[0].text, "0:00");
        let old = draw(&spec, &feed(101, 1.0, |x| x));
        assert_eq!(old.series[0].last.clone().map(|l| l.0), Some(1000.0));
        assert!(old.series[0].d.starts_with("M0 "), "it starts at the edge");
        // Only what is in the window counts for the y axis.
        assert_eq!(old.y_ticks[0].value, 70.0);
        // A window between two points still starts at the edge, on the line between them.
        let half = draw(&spec, &feed(101, 1.5, |x| x));
        assert!(half.series[0].d.starts_with("M0 "));
    }

    #[test]
    fn a_line_that_moves_keeps_the_points_it_is_drawn_with() {
        let points = feed(9000, 0.1, |x| (x * 13.7).sin() * 10.0);
        let at = |n: usize| {
            let end = points[n].0;
            thinned(&points[..=n], end - 120.0, end, 2.0, 120.0 / BUCKETS)
        };
        let (a, b) = (at(5000), at(5007));
        // All but the two ends of the shared part are the same points.
        let shared: Vec<_> = b[12..b.len() - 24].iter().flatten().collect();
        assert!(shared.len() > 900, "{}", shared.len());
        assert!(shared.iter().all(|p| a.iter().flatten().any(|q| &q == p)));
    }

    #[test]
    fn the_axis_goes_on_while_the_feed_is_silent() {
        let spec = LiveSpec {
            window: Some(10.0),
            now: Some(20.0),
            ..spec()
        };
        let geom = draw(&spec, &feed(16, 1.0, |x| x));
        let (x, _, text) = geom.series[0].last.clone().expect("still in view");
        assert!((x - 500.0).abs() < 1e-6 && text == "15.0", "{x} {text}");
        let gone = LiveSpec {
            now: Some(99.0),
            ..spec
        };
        let geom = draw(&gone, &feed(16, 1.0, |x| x));
        assert!(!geom.empty && geom.series[0].d.is_empty() && geom.ends.is_empty());
        assert!(
            geom.summary.contains("no value in view"),
            "{}",
            geom.summary
        );
    }

    fn labelled(geom: &LiveGeom) -> Vec<usize> {
        let mut series: Vec<usize> = geom.ends.iter().map(|end| end.series).collect();
        series.sort_unstable();
        series
    }

    #[test]
    fn a_series_that_ended_or_asks_for_it_has_no_last_value_beside_the_plot() {
        let live_one = feed(101, 1.0, |x| x);
        let ended = feed(41, 1.0, |_| 79.0);
        // Its values go on as "no value": the last one there was counts.
        let mut silent = feed(41, 1.0, |_| 50.0);
        silent.extend((41..101).map(|x| (f64::from(x), f64::NAN)));
        let barely = feed(99, 1.0, |_| 30.0);
        let line = |points| LiveLine {
            label: "A",
            slot: Slot(1),
            dash: Dash::Solid,
            points,
        };
        let lines = [line(&live_one), line(&ended), line(&silent), line(&barely)];
        let geom = live(&spec(), &lines);
        assert_eq!(labelled(&geom), [0, 3], "98 of 100 is within the gap");
        // The dot at its end stays, and the cursor reads it.
        assert!(geom.series[1].last.is_some());
        let read = live_cursor(&spec(), &geom, &lines, 20.0).expect("inside");
        assert_eq!(read.rows[1].text, "79.0");
        let quiet = LiveSpec {
            no_end_label: vec![0, 2],
            ..spec()
        };
        assert_eq!(labelled(&live(&quiet, &lines)), [3]);
        // A feed that stopped: the axis goes on, and nothing at its end reads as now.
        let later = LiveSpec {
            now: Some(130.0),
            ..spec()
        };
        assert!(live(&later, &lines).ends.is_empty());
        // In a part asked for, its end is the edge: this chart's points stop before it.
        let part = LiveSpec {
            range: Some((20.0, 90.0)),
            ..spec()
        };
        assert!(live(&part, &[line(&ended)]).ends.is_empty());
        let close = LiveSpec {
            range: Some((20.0, 41.0)),
            ..spec()
        };
        assert_eq!(labelled(&live(&close, &[line(&ended)])), [0]);
    }

    #[test]
    fn a_sliver_below_zero_takes_no_whole_step() {
        for (low, high) in [(-1.0, 990.0), (-1.0, 1001.0), (-100.0, 990.0), (-0.01, 7.0)] {
            let geom = draw(&spec(), &[(0.0, high), (1.0, low)]);
            assert_eq!(geom.y_ticks[0].value, 0.0, "{low} to {high}");
            assert!(geom.y_ticks[geom.y_ticks.len() - 1].value >= high);
            // The value under the lowest tick is still inside the plot, at its lower edge.
            let (_, y, _) = geom.series[0].last.clone().expect("a last value");
            assert!((y - (geom.height - PLOT_PAD)).abs() < 1e-6, "{y}");
            assert!(geom.y_ticks[0].y <= y);
        }
        // More than a sliver keeps its round step.
        let geom = draw(&spec(), &[(0.0, -200.0), (1.0, 990.0)]);
        assert_eq!(geom.y_ticks[0].value, -500.0);
        // A flat series keeps its room on both sides.
        let flat = draw(&spec(), &[(0.0, 5.0), (1.0, 5.0)]);
        assert!(flat.y_ticks[0].value < 5.0);
    }

    #[test]
    fn a_floor_keeps_the_axis_and_clips_what_is_below_it() {
        let floored = LiveSpec {
            floor: Some(0.0),
            limits: vec![LiveLimit::new(-50.0, "Under")],
            ..spec()
        };
        let points = [(0.0, 100.0), (1.0, -30.0), (2.0, 40.0)];
        let lines = [LiveLine {
            label: "A",
            slot: Slot(1),
            dash: Dash::Solid,
            points: &points,
        }];
        let geom = live(&floored, &lines);
        assert_eq!(geom.y_ticks[0].value, 0.0);
        let edge = geom.height - PLOT_PAD;
        assert_eq!(geom.series[0].d, format!("M0 8 L500 {edge} L1000 118.4"));
        assert_eq!(geom.limits[0].y, edge);
        let read = live_cursor(&floored, &geom, &lines, 1.0).expect("inside");
        assert_eq!(
            (read.rows[0].text.as_str(), read.rows[0].y),
            ("\u{2212}30.0", Some(edge))
        );
        assert!(
            geom.summary.contains("\u{2212}30.0"),
            "the words keep the true value: {}",
            geom.summary
        );
        // All of it below, a floor between two ticks, and a floor that is no number.
        for floor in [500.0, 3.3, f64::NAN] {
            let geom = live(
                &LiveSpec {
                    floor: Some(floor),
                    ..spec()
                },
                &lines,
            );
            assert!(geom.y_ticks.len() > 1, "{floor}");
            let low = geom.y_ticks[0].value;
            assert!(floor.is_nan() || low >= floor, "{low} under {floor}");
        }
    }

    #[test]
    fn a_window_between_two_points_is_drawn_from_edge_to_edge() {
        let part = LiveSpec {
            range: Some((0.5, 1.5)),
            ..spec()
        };
        let geom = draw(&part, &[(0.0, 0.0), (2.0, 10.0)]);
        let d = &geom.series[0].d;
        assert!(d.starts_with("M0 ") && d.contains(" L1000 "), "{d}");
        // Also the right edge of a part with points in it.
        let more = draw(&part, &[(0.0, 0.0), (1.0, 4.0), (2.0, 10.0)]);
        assert!(more.series[0].d.contains(" L1000 "), "{}", more.series[0].d);
        // Not across a hole.
        let hole = draw(&part, &[(0.0, 0.0), (9.0, 10.0)]);
        assert!(hole.series[0].d.is_empty());
    }

    #[test]
    fn the_names_of_close_limits_do_not_print_over_each_other() {
        let spec = LiveSpec {
            limits: vec![
                LiveLimit::new(50.0, "A"),
                LiveLimit::new(50.5, "B"),
                LiveLimit::new(0.0, "C"),
                LiveLimit::new(0.2, "D"),
            ],
            ..spec()
        };
        let geom = draw(&spec, &[(0.0, 0.0), (1.0, 100.0)]);
        let mut at: Vec<f64> = geom.limits.iter().map(|l| l.text_y).collect();
        at.sort_by(f64::total_cmp);
        assert!(
            at.windows(2).all(|w| w[1] - w[0] >= END_GAP - 1e-9),
            "{at:?}"
        );
        assert!(at.iter().all(|y| *y <= geom.height), "{at:?}");
    }

    #[test]
    fn a_part_after_the_last_value_is_not_read_backwards() {
        let part = LiveSpec {
            range: Some((150.0, 300.0)),
            ..spec()
        };
        let geom = draw(&part, &[(0.0, 1.0), (99.9, 2.0)]);
        assert!(
            geom.summary.contains("Time 2:30 to 5:00."),
            "{}",
            geom.summary
        );
    }

    #[test]
    fn zooming_in_on_a_short_window_of_a_long_record_shows_no_more_than_it() {
        let (from, to) =
            zoomed_range((7195.0, 7200.0), (0.0, 7200.0), 2.0, 7200.0).expect("a part");
        assert!(
            (to - from - 5.0).abs() < 1e-9 && to == 7200.0,
            "{from} {to}"
        );
    }

    #[test]
    fn nothing_yet_is_empty() {
        for points in [vec![], vec![(0.0, f64::NAN)]] {
            let geom = draw(&spec(), &points);
            assert!(geom.empty);
            assert_eq!(geom.summary, "No values yet.");
        }
    }

    #[test]
    fn limits_are_always_in_the_picture_and_marks_only_inside_the_window() {
        let spec = LiveSpec {
            window: Some(10.0),
            unit: "m".into(),
            limits: vec![LiveLimit::new(50.0, "Limit"), LiveLimit::new(f64::NAN, "x")],
            marks: vec![
                LiveMark::new(2.0, "Gone"),
                LiveMark::new(12.0, "Start"),
                LiveMark::new(12.5, "Valve open"),
                LiveMark::new(19.9, "Late"),
            ],
            ..spec()
        };
        let geom = draw(&spec, &feed(21, 1.0, |x| x));
        assert!(geom.y_ticks[geom.y_ticks.len() - 1].value >= 50.0);
        assert_eq!(geom.limits.len(), 1);
        let marks: Vec<_> = geom
            .marks
            .iter()
            .map(|m| (m.label.as_str(), m.text_y, m.before))
            .collect();
        assert_eq!(
            marks,
            [
                ("Start", Some(11.0), false),
                ("Valve open", Some(24.0), false),
                ("Late", Some(11.0), true)
            ]
        );
        // The labels stand over the lines.
        let top = geom.y_ticks[geom.y_ticks.len() - 1].y;
        assert_eq!(top, PLOT_PAD + 2.0 * END_GAP);
        assert_eq!(
            geom.summary,
            "Altitude: last 20.0 m, 10.0 m to 20.0 m in view. Time 0:10 to 0:20. Limit: 50.0 m. \
             Start at 0:12. Valve open at 0:13. Late at 0:20."
        );
    }

    #[test]
    fn the_last_values_stand_apart_and_their_room_only_grows() {
        let points = [(0.0, 5.0), (1.0, 5.0)];
        let line = |label| LiveLine {
            label,
            slot: Slot(1),
            dash: Dash::Solid,
            points: &points,
        };
        let geom = live(&spec(), &[line("A"), line("B"), line("C")]);
        let gaps: Vec<f64> = geom.ends.windows(2).map(|w| w[1].y - w[0].y).collect();
        assert!(gaps.iter().all(|g| *g >= END_GAP - 1e-9), "{gaps:?}");
        let wide = LiveSpec {
            ends_width: 90.0,
            ..spec()
        };
        assert_eq!(draw(&wide, &points).ends_width, 90.0);
    }

    #[test]
    fn the_time_axis_has_round_steps_that_fit() {
        let texts = |x0, x1, width| -> Vec<String> {
            time_ticks(Lang::English, x0, x1, width)
                .into_iter()
                .map(|t| t.text)
                .collect()
        };
        assert_eq!(texts(0.0, 90.0, 200.0), ["0:00", "0:30", "1:00", "1:30"]);
        assert_eq!(texts(-10.0, 10.0, 150.0), ["\u{2212}0:10", "0:00", "0:10"]);
        assert_eq!(texts(0.0, 0.4, 200.0), ["0:00.0", "0:00.2", "0:00.4"]);
        assert_eq!(texts(0.0, 900.0, 260.0), ["0:00", "5:00", "10:00", "15:00"]);
        for span in [1.0, 7.0, 61.0, 899.0, 5000.0, 90_000.0, 3e6] {
            let n = texts(3.0, 3.0 + span, 320.0).len();
            assert!((1..=6).contains(&n), "{span}: {n}");
        }
    }

    // ---- low plots (0.12.0) ------------------------------------------------------------------

    #[test]
    fn a_plot_is_as_low_as_it_is_asked_to_be_down_to_forty_px() {
        for (asked, drawn) in [
            (0.0, 40.0),
            (-7.0, 40.0),
            (40.0, 40.0),
            (60.0, 60.0),
            (79.0, 79.0),
            (80.0, 80.0),
            (f64::NAN, 200.0),
            (f64::INFINITY, 200.0),
        ] {
            let mut spec = spec();
            spec.size = Size::new(300.0, asked);
            let full = draw(&spec, &[(0.0, 0.0), (1.0, 10.0)]);
            assert_eq!(full.height, drawn, "asked {asked}");
            assert_eq!(draw(&spec, &[]).height, drawn, "empty, asked {asked}");
            assert_eq!(live_height(asked), drawn);
        }
    }

    /// The labels of the axis that are written, from the lowest up.
    fn written(geom: &LiveGeom) -> Vec<(f64, f64)> {
        let labels = geom.y_ticks.iter().filter(|t| !t.text.is_empty());
        labels.map(|t| (t.value, t.y)).collect()
    }

    #[test]
    fn no_two_value_labels_lie_on_each_other_at_any_height() {
        let marks: Vec<LiveMark> = ["Start", "Valve open", "Cut-off"]
            .iter()
            .enumerate()
            .map(|(k, label)| LiveMark::new(k as f64 * 0.01, *label))
            .collect();
        let ranges = [
            (0.0, 10.0),
            (-3.0, 997.0),
            (0.0, 0.0),
            (5.0, 5.3),
            (-1e6, 2e6),
        ];
        for height in (40..=200).map(f64::from) {
            for (low, high) in ranges {
                for (floor, marked) in [(None, false), (Some(0.0), false), (None, true)] {
                    let mut spec = spec();
                    spec.size = Size::new(300.0, height);
                    spec.floor = floor;
                    if marked {
                        spec.marks = marks.clone();
                    }
                    let geom = draw(&spec, &[(0.0, low), (1.0, high)]);
                    let labels = written(&geom);
                    let told = format!("{height} px, {low} to {high}, {floor:?}, {marked}");
                    assert!(labels.len() >= 2, "{told}: {labels:?}");
                    for pair in labels.windows(2) {
                        assert!(pair[0].1 - pair[1].1 >= 12.0 - 1e-6, "{told}: {labels:?}");
                    }
                    let all = &geom.y_ticks;
                    assert_eq!(labels[0].0, all[0].value, "the lowest, {told}");
                    let highest = all[all.len() - 1].value;
                    assert_eq!(labels[labels.len() - 1].0, highest, "the highest, {told}");
                    // The plot is never upside down, and nothing is drawn under it.
                    assert!(all[0].y > all[all.len() - 1].y, "{told}: {all:?}");
                    assert!(
                        all.iter().all(|t| t.y >= 0.0 && t.y <= height),
                        "{told}: {all:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_plot_with_room_keeps_every_value_label() {
        let geom = draw(&spec(), &[(0.0, 0.0), (1.0, 100.0)]);
        assert!(geom.y_ticks.len() >= 5 && geom.y_ticks.iter().all(|t| !t.text.is_empty()));
    }
}

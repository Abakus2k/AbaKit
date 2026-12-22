//! A long thing drawn to scale from the side (0.11.0): closed outlines and lines in metres,
//! named marks at places along its axis, a ruler and the sentence a screen reader gets. Both
//! twins draw what this module works out, as SVG attributes and percentages only, so a
//! server-rendered page draws the same under the apps' CSP and needs no script.
//!
//! **The axis.** A point is `(along, across)` in metres: `along` counts from the tip of the thing
//! (0), `across` from its axis. Lying, the tip is on the left and a positive `across` is up;
//! standing, the drawing is turned a quarter clockwise: the tip is at the top and a positive
//! `across` is to the right. A metre is as long in both directions.
//!
//! **What never overlaps.** The labels of the marks. Lying, they stand in rows above and below
//! the drawing, chosen for the narrowest width the drawing can have, so a wider one only moves
//! them apart. Standing, they are spread down the side for the lowest height it can have (240 px),
//! and that has an end: from about 17 labels on one line, or 9 on two, they are squeezed until they
//! cover each other (twice as many at 480 px). The screen reader's sentence keeps every name.

use crate::chart::{coord, text_px};
use crate::format;
use crate::lang::{Lang, fill};
use crate::texts::texts;

/// What an outline is; each kind has a line of its own (not by colour alone).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OutlineKind {
    /// The outer shape: a solid line.
    #[default]
    Outside,
    /// Something inside it: a dashed line.
    Inside,
    /// The part that matters now: a thick line.
    Highlighted,
}

impl OutlineKind {
    /// The classes of the outline's path.
    const fn class(self, closed: bool) -> &'static str {
        match (self, closed) {
            (OutlineKind::Outside, true) => "sideview-line outside closed",
            (OutlineKind::Outside, false) => "sideview-line outside",
            (OutlineKind::Inside, true) => "sideview-line inside closed",
            (OutlineKind::Inside, false) => "sideview-line inside",
            (OutlineKind::Highlighted, true) => "sideview-line highlighted closed",
            (OutlineKind::Highlighted, false) => "sideview-line highlighted",
        }
    }
}

/// A shape or a line: its points `(along, across)` in metres. A point that is not finite is left
/// out; fewer than two points draw nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    pub kind: OutlineKind,
    pub points: Vec<(f64, f64)>,
    /// The last point is joined to the first, and the shape is filled.
    pub closed: bool,
}

impl Outline {
    /// A closed shape of `kind`.
    pub fn new(kind: OutlineKind, points: impl Into<Vec<(f64, f64)>>) -> Outline {
        Outline {
            kind,
            points: points.into(),
            closed: true,
        }
    }

    pub fn outside(points: impl Into<Vec<(f64, f64)>>) -> Outline {
        Outline::new(OutlineKind::Outside, points)
    }

    pub fn inside(points: impl Into<Vec<(f64, f64)>>) -> Outline {
        Outline::new(OutlineKind::Inside, points)
    }

    pub fn highlighted(points: impl Into<Vec<(f64, f64)>>) -> Outline {
        Outline::new(OutlineKind::Highlighted, points)
    }

    /// A line in the place of a closed shape.
    pub fn open(mut self) -> Outline {
        self.closed = false;
        self
    }
}

/// The shape of a mark on the axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AxisMarkKind {
    /// A ring with a dot.
    #[default]
    Circle,
    /// A ring with two quarters filled (the sign of a centre of mass).
    Quartered,
    Diamond,
    Triangle,
}

impl AxisMarkKind {
    /// The path of the shape, around its own origin, and the path of what is filled inside it.
    pub const fn paths(self) -> (&'static str, &'static str) {
        match self {
            AxisMarkKind::Circle => (
                "M-7 0A7 7 0 1 0 7 0A7 7 0 1 0-7 0Z",
                "M-2.5 0A2.5 2.5 0 1 0 2.5 0A2.5 2.5 0 1 0-2.5 0Z",
            ),
            AxisMarkKind::Quartered => (
                "M-7 0A7 7 0 1 0 7 0A7 7 0 1 0-7 0Z",
                "M0 0V-7A7 7 0 0 1 7 0ZM0 0V7A7 7 0 0 1-7 0Z",
            ),
            AxisMarkKind::Diamond => ("M0-8L8 0L0 8L-8 0Z", ""),
            AxisMarkKind::Triangle => ("M0-8L8 6H-8Z", ""),
        }
    }
}

/// A named place on the axis.
#[derive(Debug, Clone, PartialEq)]
pub struct AxisMark {
    /// Metres from the tip.
    pub at: f64,
    pub label: String,
    pub kind: AxisMarkKind,
}

impl AxisMark {
    pub fn new(at: f64, label: impl Into<String>, kind: AxisMarkKind) -> AxisMark {
        AxisMark {
            at,
            label: label.into(),
            kind,
        }
    }
}

/// The narrowest width in px the lying drawing has when it follows its box (narrower boxes show
/// it standing; aba-theme.css switches at 500 px).
pub const ROOM_FOLLOWING: f64 = 460.0;
/// The narrowest width of a drawing that was set to lie: the narrowest figure (240 px) less the
/// 10 px at each side.
pub const ROOM_LYING: f64 = 220.0;
/// The narrowest figure (aba-theme.css: `min-width`).
const NARROWEST: f64 = 240.0;
/// The lowest height of the standing drawing (the stylesheet's `min-height`).
const ROOM_STANDING: f64 = 240.0;
/// The height of one row of labels, in px.
const ROW: u32 = 20;
/// And of a label on two lines.
const TWO_ROWS: u32 = 36;
/// The labels are 12 px, 14 px in the legible look; [`text_px`] is for 11 px.
const TEXT: f64 = 14.0 / 11.0;
/// Numbers beyond this are taken as not given: no drawing is a million kilometres long.
const LIMIT: f64 = 1e9;
/// The length of the drawing's viewBox.
const UNITS: f64 = 1000.0;
/// The thickness as a part of the length: at least this (a line still has room for its stroke),
const THINNEST: f64 = 0.06;
/// at most this lying, and
const THICKEST_LYING: f64 = 0.5;
/// at most this standing (the stylesheet counts on it: `200cqw` is half the box at this ratio).
const THICKEST_STANDING: f64 = 0.25;

/// One outline, ready to draw.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeDraw {
    pub class: &'static str,
    pub d: String,
}

/// One mark on the axis: where it is in the drawing (percentages) and its shape.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkDraw {
    pub x: String,
    pub y: String,
    pub shape: &'static str,
    pub ink: &'static str,
}

/// The label of a mark beside the lying drawing: its text and its leader line.
#[derive(Debug, Clone, PartialEq)]
pub struct Flag {
    /// The place along the drawing.
    pub x: String,
    /// The baseline of the text, from the top of its band, in px.
    pub y: u32,
    /// The leader line, from and to, in px of the band.
    pub line: (u32, u32),
    /// The text starts here (`start`) or ends here (`end`), with `dx` px beside the line.
    pub anchor: &'static str,
    pub dx: &'static str,
    /// The label, cut with "…" when it is longer than its room.
    pub text: String,
}

/// A band of labels above or below the lying drawing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Band {
    /// In px; 0 without a label.
    pub height: u32,
    pub flags: Vec<Flag>,
}

/// The label of a mark beside the standing drawing.
#[derive(Debug, Clone, PartialEq)]
pub struct SideFlag {
    /// Where the mark is (percent of the height).
    pub from: String,
    /// Where its label stands.
    pub to: String,
    /// Where the leader starts in the drawing (percent of its width).
    pub axis: String,
    /// The label: one line, or two where it is longer than its room.
    pub text: String,
    pub second: Option<String>,
}

/// One tick of the ruler.
#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    /// Percent along the drawing.
    pub at: String,
    pub text: String,
    /// `start`, `middle` or `end`, so the first and the last number stay inside.
    pub anchor: &'static str,
}

/// The ruler: a line from the first tick to the last one, and the ticks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ruler {
    pub from: String,
    pub to: String,
    pub ticks: Vec<Tick>,
}

/// The lying drawing.
#[derive(Debug, Clone, PartialEq)]
pub struct Lying {
    pub view_box: String,
    pub shapes: Vec<ShapeDraw>,
    pub marks: Vec<MarkDraw>,
    /// Where the axis runs (percent of the drawing's height): a leader line ends there.
    pub axis: String,
    pub above: Band,
    pub below: Band,
    pub ruler: Ruler,
}

/// The standing drawing.
#[derive(Debug, Clone, PartialEq)]
pub struct Standing {
    pub view_box: String,
    pub shapes: Vec<ShapeDraw>,
    pub marks: Vec<MarkDraw>,
    pub flags: Vec<SideFlag>,
    pub ruler: Ruler,
}

fn usable(v: f64) -> bool {
    v.is_finite() && v.abs() <= LIMIT
}

fn usable_point((along, across): (f64, f64)) -> bool {
    usable(along) && usable(across)
}

fn points(outline: &Outline) -> impl Iterator<Item = (f64, f64)> + '_ {
    outline.points.iter().copied().filter(|p| usable_point(*p))
}

fn extent(values: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    values.fold(None, |all, v| match all {
        None => Some((v, v)),
        Some((lo, hi)) => Some((lo.min(v), hi.max(v))),
    })
}

/// How long the outlines are, in metres; `None` without one that can be drawn.
pub fn length(outlines: &[Outline]) -> Option<f64> {
    extent(
        outlines
            .iter()
            .filter(|o| points(o).count() >= 2)
            .flat_map(|o| points(o).map(|(along, _)| along)),
    )
    .map(|(lo, hi)| hi - lo)
    .filter(|l| *l > 0.0)
}

/// Whether there is anything to draw: an outline with two points or a mark with a place.
pub fn has_drawing(outlines: &[Outline], marks: &[AxisMark]) -> bool {
    outlines.iter().any(|o| points(o).count() >= 2) || marks.iter().any(|m| usable(m.at))
}

/// The part of the ground the drawing shows, in metres.
#[derive(Debug, Clone, Copy)]
struct Frame {
    along: (f64, f64),
    across: (f64, f64),
}

impl Frame {
    /// Everything that is drawn and every mark, and the axis itself; never thicker than
    /// `thickest` of its length (then it is padded along, and the drawing sits in the middle).
    fn new(outlines: &[Outline], marks: &[AxisMark], thickest: f64) -> Frame {
        let drawn = || outlines.iter().filter(|o| points(o).count() >= 2);
        let along = extent(
            drawn()
                .flat_map(|o| points(o).map(|p| p.0))
                .chain(marks.iter().map(|m| m.at).filter(|at| usable(*at))),
        );
        let across =
            extent(drawn().flat_map(|o| points(o).map(|p| p.1)).chain([0.0])).unwrap_or((0.0, 0.0));
        let (mut lo, mut hi) = along.unwrap_or((0.0, 1.0));
        // A length that is none (one place): a metre around it.
        if hi - lo <= 1e-9 * lo.abs().max(1.0) {
            (lo, hi) = (lo - 0.5, lo + 0.5);
        }
        let (mut down, mut up) = across;
        let thick = up - down;
        if thick > (hi - lo) * thickest {
            let pad = (thick / thickest - (hi - lo)) / 2.0;
            (lo, hi) = (lo - pad, hi + pad);
        }
        let thinnest = (hi - lo) * THINNEST;
        if up - down < thinnest {
            let pad = (thinnest - (up - down)) / 2.0;
            (down, up) = (down - pad, up + pad);
        }
        Frame {
            along: (lo, hi),
            across: (down, up),
        }
    }

    fn length(self) -> f64 {
        self.along.1 - self.along.0
    }

    fn thickness(self) -> f64 {
        self.across.1 - self.across.0
    }

    /// The part of the length before `along`, from 0 to 1.
    fn part(self, along: f64) -> f64 {
        ((along - self.along.0) / self.length()).clamp(0.0, 1.0)
    }

    /// The outlines' paths: outside first, then inside, then the highlighted ones on top.
    fn shapes(self, outlines: &[Outline], at: impl Fn((f64, f64)) -> (f64, f64)) -> Vec<ShapeDraw> {
        let mut sorted: Vec<&Outline> = outlines.iter().collect();
        sorted.sort_by_key(|o| match o.kind {
            OutlineKind::Outside => 0,
            OutlineKind::Inside => 1,
            OutlineKind::Highlighted => 2,
        });
        sorted
            .into_iter()
            .filter_map(|outline| {
                let mut d = String::new();
                let mut count = 0;
                for p in points(outline) {
                    let (x, y) = at(p);
                    d.push(if count == 0 { 'M' } else { 'L' });
                    d.push_str(&format!("{} {}", coord(x), coord(y)));
                    count += 1;
                }
                if count < 2 {
                    return None;
                }
                if outline.closed {
                    d.push('Z');
                }
                Some(ShapeDraw {
                    class: outline.kind.class(outline.closed),
                    d,
                })
            })
            .collect()
    }
}

/// A part (0 to 1) as a percentage with at most two decimals.
fn percent(part: f64) -> String {
    let text = format!("{:.2}", part * 100.0);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!("{}%", if text == "-0" { "0" } else { text })
}

/// About how wide a label is, in px, at the larger (legible) size.
fn label_px(text: &str) -> f64 {
    text_px(text) * TEXT
}

/// `text`, cut with "…" so that it is at most `room` px wide.
fn cut(text: &str, room: f64) -> String {
    let text = text.trim();
    if label_px(text) <= room {
        return text.to_string();
    }
    let mut short: String = text.to_string();
    while short.pop().is_some() {
        let with = format!("{}…", short.trim_end());
        if label_px(&with) <= room {
            return with;
        }
    }
    "…".to_string()
}

/// A mark's label on its way to a row: where, how wide, on which side of its line.
#[derive(Debug, Clone)]
struct Placed {
    /// The mark's place in px of the narrowest drawing.
    x: f64,
    /// The box of the text.
    from: f64,
    to: f64,
    end: bool,
    above: bool,
    row: u32,
    text: String,
    part: f64,
}

impl Placed {
    /// Whether a line at `x` would run through this label, at this width or a wider one: a
    /// wider drawing moves the lines apart while the text stays as long as it is, so everything
    /// from the label's own line to the far end of its text counts.
    fn holds(&self, x: f64) -> bool {
        const SAME: f64 = 1e-6;
        if self.end {
            x > self.from - 1.0 && x < self.x - SAME
        } else {
            x > self.x + SAME && x < self.to + 1.0
        }
    }
}

const BESIDE: f64 = 4.0;
/// Between two labels of one row.
const GAP: f64 = 6.0;

/// Gives each label a row above or below the drawing, so that no two labels overlap and no
/// leader line runs through a label, at `room` px and therefore at every width from there on.
///
/// Most labels start at their line; one that would leave the drawing on the right ends there.
/// Each of the two sorts is placed in an order in which a later label always finds a row: the
/// ones that end at their line from the left, the others from the right, so a later one's line
/// stands where no earlier label of a lower row is. When both sorts occur, each has its own side
/// of the drawing, so they cannot get into each other's way.
fn rows(marks: &[(f64, String)], room: f64) -> Vec<Placed> {
    // One of the two sides of a line always has this much.
    let widest = (room / 2.0 - BESIDE - GAP).max(20.0);
    let mut labels: Vec<Placed> = marks
        .iter()
        .filter(|(_, text)| !text.trim().is_empty())
        .map(|(part, text)| {
            let x = part * room;
            let text = cut(text, widest);
            let wide = label_px(&text);
            let end = x + BESIDE + wide > room;
            Placed {
                x,
                from: if end { x - BESIDE - wide } else { x + BESIDE },
                to: if end { x - BESIDE } else { x + BESIDE + wide },
                end,
                above: true,
                row: 0,
                text,
                part: *part,
            }
        })
        .collect();
    let both_sorts = labels.iter().any(|l| l.end) && labels.iter().any(|l| !l.end);
    labels.sort_by(|a, b| {
        b.end.cmp(&a.end).then(if a.end {
            a.x.total_cmp(&b.x)
        } else {
            b.x.total_cmp(&a.x)
        })
    });
    let mut done: Vec<Placed> = Vec::with_capacity(labels.len());
    for mut label in labels {
        // A row above all that are taken is always free and clear, so this many are enough.
        let count = done.len() as u32 + 1;
        let sides: &[bool] = match (both_sorts, label.end) {
            (false, _) => &[true, false],
            (true, false) => &[true],
            (true, true) => &[false],
        };
        let slots = (0..count).flat_map(|row| sides.iter().map(move |above| (*above, row)));
        let free = |above: bool, row: u32| {
            done.iter()
                .filter(|p| p.above == above && p.row == row)
                .all(|p| label.to + GAP <= p.from || p.to + GAP <= label.from)
        };
        let clear = |above: bool, row: u32| {
            done.iter().filter(|p| p.above == above).all(|p| {
                let through_it = p.row < row && p.holds(label.x);
                let through_me = p.row > row && label.holds(p.x);
                !through_it && !through_me
            })
        };
        let (above, row) = slots
            .into_iter()
            .find(|&(a, r)| free(a, r) && clear(a, r))
            .unwrap_or((sides[0], count));
        label.above = above;
        label.row = row;
        done.push(label);
    }
    done
}

fn band(placed: &[Placed], above: bool) -> Band {
    let own: Vec<&Placed> = placed.iter().filter(|p| p.above == above).collect();
    let Some(rows) = own.iter().map(|p| p.row + 1).max() else {
        return Band::default();
    };
    let height = rows * ROW + 4;
    let mut own = own;
    own.sort_by(|a, b| a.x.total_cmp(&b.x));
    let flags = own
        .into_iter()
        .map(|p| {
            // Row 0 is the one nearest the drawing.
            let top = if above {
                height - 4 - (p.row + 1) * ROW
            } else {
                4 + p.row * ROW
            };
            Flag {
                x: percent(p.part),
                y: top + 14,
                line: if above {
                    (top + 3, height)
                } else {
                    (0, top + 17)
                },
                anchor: if p.end { "end" } else { "start" },
                dx: if p.end { "-4" } else { "4" },
                text: p.text.clone(),
            }
        })
        .collect();
    Band { height, flags }
}

/// A round step so that `length` holds at most `count` of them: 1, 2 or 5 times a power of ten.
fn round_step(length: f64, count: f64) -> f64 {
    let least = length / count.max(1.0);
    let power = 10f64.powf(least.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * power)
        .find(|step| *step >= least * (1.0 - 1e-9))
        .unwrap_or(10.0 * power)
}

/// The decimals a number needs, up to three.
fn decimals(value: f64) -> u8 {
    (0..3u8)
        .find(|d| {
            let scaled = value * 10f64.powi(i32::from(*d));
            (scaled - scaled.round()).abs() < 1e-6
        })
        .unwrap_or(3)
}

/// The ruler over the frame, with at most `count` steps.
fn ruler(lang: Lang, frame: Frame, count: f64) -> Ruler {
    let (lo, hi) = frame.along;
    let step = round_step(frame.length(), count);
    let (unit, per) = if frame.length() < 1.0 {
        ("cm", 100.0)
    } else if frame.length() < 5000.0 {
        ("m", 1.0)
    } else {
        ("km", 0.001)
    };
    let digits = decimals(step * per);
    let first = (lo / step - 1e-9).ceil();
    let last = (hi / step + 1e-9).floor();
    let many = (last - first).clamp(-1.0, 64.0) as i64;
    let ticks: Vec<Tick> = (0..=many)
        .map(|k| {
            let value = (first + k as f64) * step;
            let part = frame.part(value);
            let mut text = format::number(lang, value * per, digits);
            if k == many {
                text = format!("{text} {unit}");
            }
            Tick {
                at: percent(part),
                text,
                anchor: if part < 0.06 {
                    "start"
                } else if part > 0.94 {
                    "end"
                } else {
                    "middle"
                },
            }
        })
        .collect();
    Ruler {
        from: ticks.first().map(|t| t.at.clone()).unwrap_or_default(),
        to: ticks.last().map(|t| t.at.clone()).unwrap_or_default(),
        ticks,
    }
}

/// The marks that have a place, from the tip on.
fn placed_marks(marks: &[AxisMark]) -> Vec<&AxisMark> {
    let mut all: Vec<&AxisMark> = marks.iter().filter(|m| usable(m.at)).collect();
    all.sort_by(|a, b| a.at.total_cmp(&b.at));
    all
}

/// The lying drawing for a width of at least `room` px ([`ROOM_FOLLOWING`] or [`ROOM_LYING`]).
pub fn lying(lang: Lang, outlines: &[Outline], marks: &[AxisMark], room: f64) -> Lying {
    let frame = Frame::new(outlines, marks, THICKEST_LYING);
    let k = UNITS / frame.length();
    let (lo, up) = (frame.along.0, frame.across.1);
    let shapes = frame.shapes(outlines, |(along, across)| {
        ((along - lo) * k, (up - across) * k)
    });
    let axis = percent(up / frame.thickness());
    let sorted = placed_marks(marks);
    let drawn = sorted
        .iter()
        .map(|m| {
            let (shape, ink) = m.kind.paths();
            MarkDraw {
                x: percent(frame.part(m.at)),
                y: axis.clone(),
                shape,
                ink,
            }
        })
        .collect();
    let labels: Vec<(f64, String)> = sorted
        .iter()
        .map(|m| (frame.part(m.at), m.label.clone()))
        .collect();
    let placed = rows(&labels, room);
    Lying {
        view_box: format!("0 0 {} {}", coord(UNITS), coord(frame.thickness() * k)),
        shapes,
        marks: drawn,
        axis,
        above: band(&placed, true),
        below: band(&placed, false),
        ruler: ruler(lang, frame, (room / 64.0).floor()),
    }
}

/// A label on one line, or on two where it is longer than `room`: broken at the last space that
/// leaves a first line that fits, and cut only where that is not enough.
fn wrap(text: &str, room: f64) -> (String, Option<String>) {
    let text = text.trim();
    if label_px(text) <= room {
        return (text.to_string(), None);
    }
    text.match_indices(' ')
        .map(|(at, _)| (text[..at].trim_end(), text[at..].trim_start()))
        .rfind(|(first, _)| label_px(first) <= room)
        .map_or_else(
            || (cut(text, room), None),
            |(first, rest)| (first.to_string(), Some(cut(rest, room))),
        )
}

/// Places in percent of the height for labels that are `tall` (percent each), moved apart so
/// that none covers another one and all are inside. More than fits is squeezed evenly.
fn spread(wanted: &[f64], tall: &[f64]) -> Vec<f64> {
    let squeeze = (100.0 / tall.iter().sum::<f64>()).min(1.0);
    let half: Vec<f64> = tall.iter().map(|t| t * squeeze / 2.0).collect();
    let mut out = wanted.to_vec();
    let mut floor = 0.0;
    for (place, half) in out.iter_mut().zip(&half) {
        *place = place.max(floor + half);
        floor = *place + half;
    }
    let mut ceiling = 100.0;
    for (place, half) in out.iter_mut().zip(&half).rev() {
        *place = place.min(ceiling - half);
        ceiling = *place - half;
    }
    out
}

/// The standing drawing.
pub fn standing(lang: Lang, outlines: &[Outline], marks: &[AxisMark]) -> Standing {
    let frame = Frame::new(outlines, marks, THICKEST_STANDING);
    let k = UNITS / frame.length();
    let (lo, left) = (frame.along.0, frame.across.0);
    let shapes = frame.shapes(outlines, |(along, across)| {
        ((across - left) * k, (along - lo) * k)
    });
    let axis = percent(-left / frame.thickness());
    let sorted = placed_marks(marks);
    let drawn = sorted
        .iter()
        .map(|m| {
            let (shape, ink) = m.kind.paths();
            MarkDraw {
                x: axis.clone(),
                y: percent(frame.part(m.at)),
                shape,
                ink,
            }
        })
        .collect();
    // The room for a label beside the drawing on the narrowest box: the ruler, the drawing at
    // its default height and the leader take the rest.
    let ratio = frame.thickness() / frame.length();
    let room = (NARROWEST - 56.0 - 480.0 * ratio - 24.0).max(46.0);
    let named: Vec<&&AxisMark> = sorted
        .iter()
        .filter(|m| !m.label.trim().is_empty())
        .collect();
    let wanted: Vec<f64> = named.iter().map(|m| frame.part(m.at) * 100.0).collect();
    let lines: Vec<(String, Option<String>)> = named.iter().map(|m| wrap(&m.label, room)).collect();
    let tall: Vec<f64> = lines
        .iter()
        .map(|(_, second)| {
            let px = if second.is_some() { TWO_ROWS } else { ROW };
            f64::from(px) / ROOM_STANDING * 100.0
        })
        .collect();
    let flags = named
        .iter()
        .zip(spread(&wanted, &tall))
        .zip(lines)
        .map(|((m, to), (text, second))| SideFlag {
            from: percent(frame.part(m.at)),
            to: percent(to / 100.0),
            axis: axis.clone(),
            text,
            second,
        })
        .collect();
    Standing {
        view_box: format!("0 0 {} {}", coord(frame.thickness() * k), coord(UNITS)),
        shapes,
        marks: drawn,
        flags,
        ruler: ruler(lang, frame, (ROOM_STANDING / 32.0).floor()),
    }
}

/// A length as the sentence says it: centimetres below a metre, else metres.
pub fn measure(lang: Lang, metres: f64) -> String {
    let (value, unit) = if metres != 0.0 && metres.abs() < 0.9995 {
        (metres * 100.0, "cm")
    } else {
        (metres, "m")
    };
    let most = if unit == "cm" { 1 } else { 2 };
    let rounded = (value * 10f64.powi(most)).round() / 10f64.powi(most);
    let digits = decimals(rounded).min(most as u8);
    format!("{} {unit}", format::number(lang, rounded, digits))
}

/// What a screen reader is told in the place of the drawing: the title, the length, each mark's
/// place from the tip, the distance between neighbouring marks and the app's own `description`.
pub fn said(
    lang: Lang,
    title: &str,
    outlines: &[Outline],
    marks: &[AxisMark],
    description: Option<&str>,
) -> String {
    let t = texts(lang).live;
    let mut out = vec![fill(t.side_of, &[("title", title)])];
    if let Some(long) = length(outlines) {
        out.push(fill(t.side_length, &[("length", &measure(lang, long))]));
    }
    let sorted = placed_marks(marks);
    let name = |m: &AxisMark| m.label.trim().to_string();
    let named: Vec<&&AxisMark> = sorted.iter().filter(|m| !name(m).is_empty()).collect();
    if !named.is_empty() {
        out.push(t.side_from_tip.to_string());
    }
    for m in &named {
        out.push(fill(
            t.side_mark,
            &[("name", &name(m)), ("place", &measure(lang, m.at))],
        ));
    }
    for pair in named.windows(2) {
        out.push(fill(
            t.side_between,
            &[
                ("a", &name(pair[0])),
                ("b", &name(pair[1])),
                ("distance", &measure(lang, pair[1].at - pair[0].at)),
            ],
        ));
    }
    if let Some(more) = description.map(str::trim).filter(|d| !d.is_empty()) {
        out.push(more.to_string());
    }
    out.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EN: Lang = Lang::English;

    /// A thing 2 m long and 10 cm thick with a part inside.
    fn body() -> Vec<Outline> {
        vec![
            Outline::outside([
                (0.0, 0.0),
                (0.2, 0.05),
                (2.0, 0.05),
                (2.0, -0.05),
                (0.2, -0.05),
            ]),
            Outline::inside([(0.5, 0.03), (1.0, 0.03), (1.0, -0.03), (0.5, -0.03)]),
        ]
    }

    fn marks(places: &[(f64, &str)]) -> Vec<AxisMark> {
        places
            .iter()
            .map(|(at, label)| AxisMark::new(*at, *label, AxisMarkKind::Circle))
            .collect()
    }

    fn numbers(d: &str) -> Vec<f64> {
        d.split(['M', 'L', 'Z', ' '])
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect()
    }

    fn view(view_box: &str) -> (f64, f64) {
        let v: Vec<f64> = view_box.split(' ').map(|s| s.parse().unwrap()).collect();
        (v[2], v[3])
    }

    #[test]
    fn a_metre_is_as_long_along_and_across_lying_and_standing() {
        let square = [Outline::outside([
            (0.0, 0.0),
            (4.0, 0.0),
            (4.0, 0.5),
            (0.0, 0.5),
        ])];
        let l = lying(EN, &square, &[], ROOM_FOLLOWING);
        assert_eq!(view(&l.view_box), (1000.0, 125.0));
        // Lying: the tip left, the positive side up (y 0).
        assert_eq!(
            numbers(&l.shapes[0].d),
            [0.0, 125.0, 1000.0, 125.0, 1000.0, 0.0, 0.0, 0.0]
        );
        let s = standing(EN, &square, &[]);
        assert_eq!(view(&s.view_box), (125.0, 1000.0));
        // Standing: the tip at the top, the positive side to the right.
        assert_eq!(
            numbers(&s.shapes[0].d),
            [0.0, 0.0, 0.0, 1000.0, 125.0, 1000.0, 125.0, 0.0]
        );
    }

    #[test]
    fn a_thick_thing_is_padded_along_and_keeps_its_scale() {
        // A square: as thick as long.
        let square = [Outline::outside([
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
        ])];
        for (view_box, shapes, side) in [
            {
                let s = standing(EN, &square, &[]);
                (s.view_box, s.shapes, 4.0)
            },
            {
                let l = lying(EN, &square, &[], ROOM_FOLLOWING);
                (l.view_box, l.shapes, 2.0)
            },
        ] {
            let (w, h) = view(&view_box);
            assert_eq!(w.max(h), 1000.0);
            assert_eq!(w.min(h), 1000.0 / side);
            let n = numbers(&shapes[0].d);
            let xs: Vec<f64> = n.iter().copied().step_by(2).collect();
            let ys: Vec<f64> = n.iter().copied().skip(1).step_by(2).collect();
            let size = |v: &[f64]| {
                let (lo, hi) = extent(v.iter().copied()).unwrap();
                hi - lo
            };
            assert!((size(&xs) - size(&ys)).abs() < 0.11, "{n:?}");
        }
    }

    #[test]
    fn a_mark_outside_the_thing_widens_the_drawing_and_stays_inside() {
        let l = lying(
            EN,
            &body(),
            &marks(&[(-1.0, "Before"), (3.0, "Behind")]),
            460.0,
        );
        assert_eq!(l.marks[0].x, "0%");
        assert_eq!(l.marks[1].x, "100%");
        // The thing is in the middle half now.
        assert!(numbers(&l.shapes[0].d)[0] == 250.0, "{}", l.shapes[0].d);
    }

    #[test]
    fn nothing_and_nonsense_draw_nothing_outside_the_box() {
        let bad = [
            Outline::outside([]),
            Outline::outside([(1.0, 1.0)]),
            Outline::outside([(f64::NAN, 0.0), (f64::INFINITY, 1.0), (1e300, 0.0)]),
            Outline::inside([(2.0, 0.0), (2.0, 0.0)]),
        ];
        let wild = marks(&[
            (f64::NAN, "not a place"),
            (f64::INFINITY, "far"),
            (1e300, "further"),
        ]);
        for outlines in [&[][..], &bad[..]] {
            let l = lying(EN, outlines, &wild, ROOM_LYING);
            let s = standing(EN, outlines, &wild);
            for view_box in [&l.view_box, &s.view_box] {
                let (w, h) = view(view_box);
                assert!(
                    w > 0.0 && h > 0.0 && w <= 1000.0 && h <= 1000.0,
                    "{view_box}"
                );
            }
            assert!(l.marks.is_empty() && s.marks.is_empty());
            assert!(l.above.flags.is_empty() && s.flags.is_empty());
            for shape in l.shapes.iter().chain(&s.shapes) {
                assert!(
                    numbers(&shape.d).iter().all(|n| (0.0..=1000.0).contains(n)),
                    "{}",
                    shape.d
                );
            }
            assert_eq!(
                said(EN, "Thing", outlines, &wild, None),
                "Side view: Thing."
            );
        }
        assert!(!has_drawing(&[], &[]));
        assert!(!has_drawing(&bad[..3], &wild));
        assert!(has_drawing(&[], &marks(&[(1.0, "a")])));
        // One mark alone, and marks all at one place.
        let one = lying(
            EN,
            &[],
            &marks(&[(5.0, "a"), (5.0, "b"), (5.0, "c")]),
            260.0,
        );
        assert!(one.marks.iter().all(|m| m.x == "50%"), "{:?}", one.marks);
        assert!(!one.ruler.ticks.is_empty());
    }

    /// A label's baseline, the two ends of its text, its line's place and the line's extent.
    type Seen = (u32, f64, f64, f64, (u32, u32));

    /// The boxes of a band's labels at `room` px, with their rows and lines.
    fn boxes(band: &Band, room: f64) -> Vec<Seen> {
        band.flags
            .iter()
            .map(|f| {
                let x = f.x.trim_end_matches('%').parse::<f64>().unwrap() / 100.0 * room;
                let wide = label_px(&f.text);
                let (from, to) = if f.anchor == "end" {
                    (x - 4.0 - wide, x - 4.0)
                } else {
                    (x + 4.0, x + 4.0 + wide)
                };
                (f.y, from, to, x, f.line)
            })
            .collect()
    }

    /// No label covers another one, no line runs through a label, and all stay inside.
    fn assert_apart(l: &Lying, room: f64, context: &str) {
        for band in [&l.above, &l.below] {
            let all = boxes(band, room);
            for (i, a) in all.iter().enumerate() {
                // A percentage has two decimals: allow that much.
                assert!(a.1 > -0.1 && a.2 < room + 0.1, "{context}: {a:?} outside");
                for (j, b) in all.iter().enumerate() {
                    if i == j {
                        continue;
                    }
                    if a.0 == b.0 {
                        assert!(
                            a.2 <= b.1 + 0.1 || b.2 <= a.1 + 0.1,
                            "{context}: {a:?} {b:?}"
                        );
                    }
                    let crosses = b.3 > a.1 + 0.1 && b.3 < a.2 - 0.1;
                    let (top, bottom) = b.4;
                    let through = a.0 > top && a.0 - 10 < bottom;
                    assert!(
                        !(crosses && through),
                        "{context}: line of {b:?} through {a:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn two_marks_close_together_have_labels_that_do_not_cover_each_other() {
        let two = marks(&[(1.20, "Centre of mass"), (1.23, "Centre of buoyancy")]);
        for room in [ROOM_LYING, ROOM_FOLLOWING] {
            let l = lying(EN, &body(), &two, room);
            assert_eq!(l.above.flags.len() + l.below.flags.len(), 2);
            for wide in [room, room * 1.7, 1900.0] {
                assert_apart(&l, wide, &format!("{room} at {wide}"));
            }
        }
    }

    #[test]
    fn many_marks_anywhere_stay_apart_at_every_width() {
        let names = [
            "Tip",
            "A longer name of a place",
            "Fin",
            "Centre of buoyancy",
        ];
        // A fixed scramble, the same on every run.
        let mut seed: u64 = 7;
        let mut next = move || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            seed >> 33
        };
        for round in 0..300 {
            let n = 2 + next() % 6;
            let all: Vec<AxisMark> = (0..n)
                .map(|_| {
                    let at = (next() % 201) as f64 / 100.0;
                    AxisMark::new(at, names[(next() % 4) as usize], AxisMarkKind::Diamond)
                })
                .collect();
            for room in [ROOM_LYING, ROOM_FOLLOWING] {
                let l = lying(EN, &body(), &all, room);
                assert_apart(&l, room, &format!("round {round} {all:?}"));
                assert_apart(&l, room * 2.5, &format!("round {round} wide"));
            }
            let s = standing(EN, &body(), &all);
            let at: Vec<f64> = s
                .flags
                .iter()
                .map(|f| f.to.trim_end_matches('%').parse().unwrap())
                .collect();
            for pair in at.windows(2) {
                // 20 px of the lowest drawing (240 px).
                assert!(pair[1] - pair[0] > 8.3, "round {round}: {at:?}");
            }
            assert!(at.iter().all(|p| (4.1..=95.9).contains(p)), "{at:?}");
        }
    }

    #[test]
    fn a_label_longer_than_its_room_is_cut() {
        let long = "An extremely long name that no drawing on a phone has room for";
        let l = lying(EN, &body(), &marks(&[(0.1, long)]), ROOM_LYING);
        let flag = &l.above.flags[0];
        assert!(
            flag.text.ends_with('…') && flag.text.starts_with("An extr"),
            "{}",
            flag.text
        );
        assert!(label_px(&flag.text) <= ROOM_LYING / 2.0);
    }

    #[test]
    fn a_standing_label_takes_two_lines_before_it_is_cut() {
        let s = standing(
            EN,
            &body(),
            &marks(&[(1.0, "Centre of mass"), (1.05, "Centre of buoyancy")]),
        );
        assert_eq!(
            (s.flags[0].text.as_str(), s.flags[0].second.as_deref()),
            ("Centre of mass", None)
        );
        // A thick thing leaves the labels little room.
        let thick = [Outline::outside([
            (0.0, 0.2),
            (2.0, 0.2),
            (2.0, -0.2),
            (0.0, -0.2),
        ])];
        let s = standing(
            EN,
            &thick,
            &marks(&[(1.0, "Centre of mass"), (1.05, "Centre of buoyancy")]),
        );
        let lines: Vec<(&str, Option<&str>)> = s
            .flags
            .iter()
            .map(|f| (f.text.as_str(), f.second.as_deref()))
            .collect();
        assert_eq!(
            lines,
            [("Centre of", Some("mass")), ("Centre of", Some("buoyancy"))]
        );
        // Two lines each: 36 px of the lowest drawing apart.
        let to: Vec<f64> = s
            .flags
            .iter()
            .map(|f| f.to.trim_end_matches('%').parse().unwrap())
            .collect();
        assert!(to[1] - to[0] >= 14.99, "{to:?}");
    }

    #[test]
    fn the_ruler_has_round_steps_from_the_tip_and_one_unit() {
        let l = lying(EN, &body(), &[], ROOM_FOLLOWING);
        let texts: Vec<&str> = l.ruler.ticks.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(texts, ["0.0", "0.5", "1.0", "1.5", "2.0 m"]);
        assert_eq!((l.ruler.from.as_str(), l.ruler.to.as_str()), ("0%", "100%"));
        assert_eq!(l.ruler.ticks[0].anchor, "start");
        assert_eq!(l.ruler.ticks[4].anchor, "end");
        // German, and centimetres for something small.
        let small = [Outline::outside([(0.0, 0.0), (0.3, 0.01), (0.3, -0.01)])];
        let l = lying(Lang::German, &small, &[], ROOM_LYING);
        let texts: Vec<&str> = l.ruler.ticks.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(texts, ["0", "10", "20", "30 cm"]);
        // Never more ticks than there is room for.
        for long in [0.013, 0.9, 1.0, 7.0, 99.0, 1234.0, 5e8] {
            let thing = [Outline::outside([(0.0, 0.0), (long, 0.0)])];
            let n = standing(EN, &thing, &[]).ruler.ticks.len();
            assert!((2..=8).contains(&n), "{long}: {n}");
        }
    }

    #[test]
    fn the_sentence_names_the_places_and_the_distance_between_neighbours() {
        let two = marks(&[(1.55, "Centre of buoyancy"), (1.2, "Centre of mass")]);
        assert_eq!(
            said(EN, "Tube", &body(), &two, Some("Stable.")),
            "Side view: Tube. 2 m long. Places are measured from the tip. \
             Centre of mass at 1.2 m. Centre of buoyancy at 1.55 m. \
             Centre of mass to Centre of buoyancy: 35 cm. Stable."
        );
        assert_eq!(
            said(Lang::German, "Teil", &[], &marks(&[(0.125, "Loch")]), None),
            "Seitenansicht: Teil. Die Stellen zählen ab der Spitze. Loch bei 12,5 cm."
        );
    }
}

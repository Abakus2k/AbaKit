//! The geometry of a plan view in metres around an origin (0.10.0): a track, markers, a circle of
//! doubt, range rings, a scale. North is up, a metre is as long in both directions, and the picture
//! stands still while the track grows inside it: its size and its middle move in round steps.
//!
//! Since 0.11.0 also named areas ([`TrackArea`]), a cloud of dots, moving marks
//! ([`MarkerKind::Moving`]) and an arrow at the edge for a marker outside the picture.

use crate::bearing::{bearing_of, compass_word, distance_text, normal};
use crate::chart::path::{Gaps, coord, line};
use crate::chart::text_px;
use crate::format;
use crate::lang::{Lang, fill, plural};
use crate::texts::texts;
use crate::tiles::{MapTile, TileLayer, tiles};

/// The size of the plot in px where the real one is unknown.
pub const TRACK_SIZE: f64 = 320.0;

/// How far the plot zooms: each step doubles the scale, 0 shows everything.
pub const ZOOM: std::ops::RangeInclusive<i32> = -2..=6;

/// How many areas a plot draws; later ones are left out.
pub const MOST_AREAS: usize = 6;

/// How many dots of a cloud a plot draws; later ones are left out.
pub const MOST_DOTS: usize = 300;

/// The least extent of a picture, in metres.
const LEAST_SPAN: f64 = 20.0;

/// An area or a dot farther from the origin than this (metres) is no place on a plan.
const FARTHEST: f64 = 1e9;

/// How far inside the plot's edge the arrow toward a marker outside it stands.
const EDGE_IN: f64 = 10.0;

/// What a marker stands for; each kind has a shape of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MarkerKind {
    /// A place: a square.
    #[default]
    Place,
    /// Where something is now: a dot in a ring.
    Position,
    /// Where it should go: a diamond.
    Target,
    /// Something that moves: an arrow head along its [`TrackMarker::course`], a hexagon without
    /// one. Its name is left out where it would cover another one's.
    Moving,
}

impl MarkerKind {
    /// The class beside `.track-marker`.
    pub const fn class(self) -> &'static str {
        match self {
            MarkerKind::Place => "place",
            MarkerKind::Position => "position",
            MarkerKind::Target => "target",
            MarkerKind::Moving => "moving",
        }
    }

    /// The drawing, around 0 0; for [`MarkerKind::Moving`] the arrow head that points north.
    pub const fn path(self) -> &'static str {
        match self {
            MarkerKind::Place => "M-5 -5 H5 V5 H-5 Z",
            MarkerKind::Position => {
                "M-7 0 A7 7 0 1 0 7 0 A7 7 0 1 0 -7 0 Z M-3 0 A3 3 0 1 0 3 0 A3 3 0 1 0 -3 0 Z"
            }
            MarkerKind::Target => "M0 -8 L8 0 L0 8 L-8 0 Z",
            MarkerKind::Moving => "M0 -9 L6.5 7.5 L0 3.5 L-6.5 7.5 Z",
        }
    }
}

/// The drawing of a moving mark whose course is unknown.
const MOVING_PLAIN: &str = "M-3.5 -6 H3.5 L7 0 L3.5 6 H-3.5 L-7 0 Z";

/// A named place, in metres east and north of the origin.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackMarker {
    pub east: f64,
    pub north: f64,
    pub label: String,
    pub kind: MarkerKind,
    /// Where a moving mark goes, in degrees clockwise from north.
    pub course: Option<f64>,
    /// What it says is old: it is drawn dimmed.
    pub old: bool,
    /// It does not count for the fitted picture: outside it, an arrow at the edge stands for it.
    pub outside_fit: bool,
}

impl TrackMarker {
    pub fn new(kind: MarkerKind, east: f64, north: f64, label: impl Into<String>) -> TrackMarker {
        TrackMarker {
            east,
            north,
            label: label.into(),
            kind,
            course: None,
            old: false,
            outside_fit: false,
        }
    }

    /// Where it goes, in degrees clockwise from north; `None` (or a number that is not finite)
    /// for unknown. Only a [`MarkerKind::Moving`] mark turns with it.
    pub fn course(mut self, degrees: impl Into<Option<f64>>) -> TrackMarker {
        self.course = degrees.into();
        self
    }

    /// What it says is old.
    pub fn old(mut self, old: bool) -> TrackMarker {
        self.old = old;
        self
    }

    /// It does not count for the fitted picture, so a far one does not shrink it.
    pub fn outside_fit(mut self) -> TrackMarker {
        self.outside_fit = true;
        self
    }
}

/// The circle something is in, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Doubt {
    pub east: f64,
    pub north: f64,
    pub radius: f64,
}

/// The outline of an area, in metres east and north of the origin.
#[derive(Debug, Clone, PartialEq)]
pub enum AreaShape {
    /// An ellipse around a middle: `half_a` and `half_b` are its half axes, `direction` where the
    /// `half_a` axis points, in degrees clockwise from north.
    Ellipse {
        east: f64,
        north: f64,
        half_a: f64,
        half_b: f64,
        direction: f64,
    },
    /// Corners in their order; the last one is joined to the first.
    Polygon(Vec<(f64, f64)>),
}

/// How an area's outline is drawn; the three are told apart without colour. There are up to six
/// areas and the plot does not name them: give each area its own stroke, or its own stroke and
/// [`TrackArea::old`], where the key has to say which is which.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AreaStroke {
    /// Thick and unbroken.
    #[default]
    Strong,
    /// A fine unbroken line.
    Thin,
    /// Broken into dashes.
    Dashed,
}

impl AreaStroke {
    /// The class beside `.track-area`.
    pub const fn class(self) -> &'static str {
        match self {
            AreaStroke::Strong => "strong",
            AreaStroke::Thin => "thin",
            AreaStroke::Dashed => "dashed",
        }
    }
}

/// A named area of the ground.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackArea {
    pub shape: AreaShape,
    /// Its name in the key under the plot.
    pub label: String,
    pub stroke: AreaStroke,
    /// What it says is old: it is drawn dimmed, and the key says so.
    pub old: bool,
}

impl TrackArea {
    pub fn new(shape: AreaShape, label: impl Into<String>) -> TrackArea {
        TrackArea {
            shape,
            label: label.into(),
            stroke: AreaStroke::default(),
            old: false,
        }
    }

    /// How its outline is drawn ([`AreaStroke::Strong`] without this).
    pub fn stroke(mut self, stroke: AreaStroke) -> TrackArea {
        self.stroke = stroke;
        self
    }

    /// What it says is old.
    pub fn old(mut self, old: bool) -> TrackArea {
        self.old = old;
        self
    }
}

/// The part of the ground a person moved the plot to, in metres around the origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackView {
    /// The middle.
    pub east: f64,
    pub north: f64,
    /// From edge to edge.
    pub span: f64,
}

/// How near and how far a moved plot goes, in metres from edge to edge.
pub const VIEW_SPAN: std::ops::RangeInclusive<f64> = 10.0..=2_000_000.0;

impl TrackView {
    /// The ground moved by a finger or a mouse that went (`dx`, `dy`) px on a plot `size` px wide.
    pub fn moved(self, dx: f64, dy: f64, size: f64) -> TrackView {
        let metres = self.span / size;
        TrackView {
            east: self.east - dx * metres,
            north: self.north + dy * metres,
            ..self
        }
    }

    /// `factor` times larger; what lies at `at` (px from the top left corner) stays there.
    pub fn zoomed(self, factor: f64, at: (f64, f64), size: f64) -> TrackView {
        let factor = if factor.is_finite() && factor > 0.0 {
            factor
        } else {
            1.0
        };
        let span = (self.span / factor).clamp(*VIEW_SPAN.start(), *VIEW_SPAN.end());
        let (x, y) = (at.0 / size - 0.5, at.1 / size - 0.5);
        TrackView {
            east: self.east + x * (self.span - span),
            north: self.north - y * (self.span - span),
            span,
        }
    }

    /// Two fingers that went from `from` to `to`: the ground stays under them.
    pub fn pinched(self, from: [(f64, f64); 2], to: [(f64, f64); 2], size: f64) -> TrackView {
        let apart = |[a, b]: [(f64, f64); 2]| (a.0 - b.0).hypot(a.1 - b.1).max(1.0);
        let between = |[a, b]: [(f64, f64); 2]| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let (was, is) = (between(from), between(to));
        self.moved(is.0 - was.0, is.1 - was.1, size)
            .zoomed(apart(to) / apart(from), is, size)
    }
}

/// What a plot shows.
#[derive(Debug, Clone, Copy)]
pub struct TrackSpec<'a> {
    pub lang: Lang,
    /// Metres east and north of the origin, in the order of time. A point that is not finite is a
    /// hole.
    pub track: &'a [(f64, f64)],
    pub markers: &'a [TrackMarker],
    pub doubt: Option<Doubt>,
    /// Named areas, the first [`MOST_AREAS`] that can be drawn.
    pub areas: &'a [TrackArea],
    /// A cloud of places without names, the first [`MOST_DOTS`].
    pub dots: &'a [(f64, f64)],
    /// The radii of the rings around the origin; round ones that fit the picture without them.
    pub rings: Option<&'a [f64]>,
    /// The origin's name; the built-in word without it.
    pub origin: Option<&'a str>,
    /// Where the origin is, is known. Without it there is no picture.
    pub known: bool,
    /// A step of [`ZOOM`].
    pub zoom: i32,
    /// Where a person moved the plot to, instead of the fitted picture and its zoom.
    pub view: Option<TrackView>,
    /// The map under the plot.
    pub map: Option<&'a TileLayer>,
    /// The plot's side in px.
    pub size: f64,
}

/// A text in the plot.
#[derive(Debug, Clone, PartialEq)]
pub struct PlotLabel {
    pub x: f64,
    pub y: f64,
    /// `start`, `middle` or `end`.
    pub anchor: &'static str,
    pub text: String,
}

/// A marker as it is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkerGeom {
    pub x: f64,
    pub y: f64,
    pub kind: MarkerKind,
    /// The way a moving mark points, between 0 and 360.
    pub course: Option<f64>,
    pub old: bool,
    /// None where a moving mark's name would cover another one.
    pub label: Option<PlotLabel>,
}

/// The classes of a drawn mark: `base`, its kind and `old`.
fn mark_class(base: &str, kind: MarkerKind, old: bool) -> String {
    let old = if old { " old" } else { "" };
    format!("{base} {}{old}", kind.class())
}

impl MarkerGeom {
    /// The classes of its `path`.
    pub fn class(&self) -> String {
        mark_class("track-marker", self.kind, self.old)
    }

    /// Its drawing, around 0 0.
    pub fn path(&self) -> &'static str {
        match (self.kind, self.course) {
            (MarkerKind::Moving, None) => MOVING_PLAIN,
            (kind, _) => kind.path(),
        }
    }

    /// Where it stands and, for a moving mark, where it points.
    pub fn transform(&self) -> String {
        let at = format!("translate({} {})", coord(self.x), coord(self.y));
        match (self.kind, self.course) {
            (MarkerKind::Moving, Some(course)) => format!("{at} rotate({})", coord(course)),
            _ => at,
        }
    }
}

/// The arrow at the plot's edge toward a marker, or the track's newest point, outside the
/// picture.
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeGeom {
    pub x: f64,
    pub y: f64,
    /// Which way the arrow points, in degrees clockwise from up.
    pub toward: f64,
    /// The marker's kind; none for the arrow toward the track's newest point.
    pub kind: Option<MarkerKind>,
    pub old: bool,
    /// The marker's name and its distance from the origin, or the distance alone (always so for
    /// the newest point); none where neither has room.
    pub label: Option<PlotLabel>,
}

impl EdgeGeom {
    /// The arrow, pointing up, around 0 0.
    pub const PATH: &'static str = "M0 -8 L6 5 L-6 5 Z";

    /// The classes of its `path`.
    pub fn class(&self) -> String {
        match self.kind {
            Some(kind) => mark_class("track-edge", kind, self.old),
            None => "track-edge head".to_string(),
        }
    }

    pub fn transform(&self) -> String {
        format!(
            "translate({} {}) rotate({})",
            coord(self.x),
            coord(self.y),
            coord(self.toward)
        )
    }
}

/// An area as it is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct AreaGeom {
    /// Its outline.
    pub d: String,
    pub label: String,
    pub stroke: AreaStroke,
    pub old: bool,
}

impl AreaGeom {
    /// The classes of its `path`.
    pub fn class(&self) -> String {
        let old = if self.old { " old" } else { "" };
        format!("track-area {}{old}", self.stroke.class())
    }
}

/// Everything a plot draws, in px of a square `size` wide.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackGeom {
    pub size: f64,
    /// There is no origin: nothing is drawn.
    pub empty: bool,
    /// The part of the ground it shows.
    pub view: TrackView,
    /// The map under it; nothing without one.
    pub tiles: Vec<MapTile>,
    pub path: String,
    /// The newest point of the track.
    pub head: Option<(f64, f64)>,
    /// The markers in the picture, the moving ones first, so that the others lie over them.
    pub markers: Vec<MarkerGeom>,
    /// The arrows toward the markers outside it.
    pub edges: Vec<EdgeGeom>,
    pub areas: Vec<AreaGeom>,
    /// The cloud of dots as one path; empty without one.
    pub dots: String,
    pub doubt: Option<(f64, f64, f64)>,
    pub origin: (f64, f64),
    pub origin_label: Option<PlotLabel>,
    /// The rings' radii in px.
    pub rings: Vec<f64>,
    pub ring_labels: Vec<PlotLabel>,
    /// The length of the scale bar in px, and its text.
    pub scale: (f64, String),
    pub summary: String,
}

impl TrackGeom {
    pub fn view_box(&self) -> String {
        format!("0 0 {0} {0}", coord(self.size))
    }
}

/// The first of 1, 2, 5, 10, 20, ... that is `least` or more.
fn round_up(least: f64) -> f64 {
    let power = 10f64.powf(least.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|f| f * power)
        .find(|v| *v >= least * (1.0 - 1e-9))
        .unwrap_or(10.0 * power)
}

/// The last of 1, 2, 5, 10, 20, ... that is `most` or less.
fn round_down(most: f64) -> f64 {
    let power = 10f64.powf(most.log10().floor());
    [5.0, 2.0]
        .into_iter()
        .map(|f| f * power)
        .find(|v| *v <= most * (1.0 + 1e-9))
        .unwrap_or(power)
}

/// A round length without needless decimals: "0.5 m", "250 m", "2 km", "2.5 km".
fn length_text(lang: Lang, metres: f64) -> String {
    let (value, unit) = if metres.abs() < 1000.0 {
        (metres, "m")
    } else {
        (metres / 1000.0, "km")
    };
    let digits = (0..3)
        .find(|d| {
            let scaled = value * 10f64.powi(*d);
            (scaled - scaled.round()).abs() < 1e-6
        })
        .unwrap_or(3);
    format!("{} {unit}", format::number(lang, value, digits as u8))
}

fn finite((east, north): (f64, f64)) -> bool {
    east.is_finite() && north.is_finite()
}

/// A place of an area or a dot: finite and not beyond any plan.
fn on_a_plan((east, north): (f64, f64)) -> bool {
    east.abs() <= FARTHEST && north.abs() <= FARTHEST
}

/// The box (west, south, east, north) of an area; none for one that cannot be drawn.
fn area_bounds(shape: &AreaShape) -> Option<[f64; 4]> {
    match shape {
        &AreaShape::Ellipse {
            east,
            north,
            half_a,
            half_b,
            direction,
        } => {
            let sound = |half: f64| half > 0.0 && half <= FARTHEST;
            if !on_a_plan((east, north))
                || !sound(half_a)
                || !sound(half_b)
                || !direction.is_finite()
            {
                return None;
            }
            let (sin, cos) = normal(direction).to_radians().sin_cos();
            let wide = (half_a * sin).hypot(half_b * cos);
            let high = (half_a * cos).hypot(half_b * sin);
            Some([east - wide, north - high, east + wide, north + high])
        }
        AreaShape::Polygon(points) => {
            let mut corners = points.iter().copied().filter(|p| on_a_plan(*p));
            let (e, n) = corners.next()?;
            let mut bounds = [e, n, e, n];
            let mut count = 1;
            for (e, n) in corners {
                bounds = [
                    bounds[0].min(e),
                    bounds[1].min(n),
                    bounds[2].max(e),
                    bounds[3].max(n),
                ];
                count += 1;
            }
            (count >= 3).then_some(bounds)
        }
    }
}

/// The outline of an area that [`area_bounds`] accepts, in the plot's px.
fn area_path(shape: &AreaShape, scale: f64, place: impl Fn((f64, f64)) -> (f64, f64)) -> String {
    let at = |(x, y): (f64, f64)| format!("{} {}", coord(x), coord(y));
    match shape {
        &AreaShape::Ellipse {
            east,
            north,
            half_a,
            half_b,
            direction,
        } => {
            let (cx, cy) = place((east, north));
            let (sin, cos) = normal(direction).to_radians().sin_cos();
            // The half axes in px: `a` along the direction, `b` a quarter turn right of it.
            let a = (half_a * scale * sin, -half_a * scale * cos);
            let b = (half_b * scale * cos, half_b * scale * sin);
            // Four cubic curves: an arc of half a turn would have no sure middle once rounded.
            const K: f64 = 0.552_284_749_830_793_4;
            let point = |u: f64, v: f64| at((cx + u * a.0 + v * b.0, cy + u * a.1 + v * b.1));
            let curve = |c1: (f64, f64), c2: (f64, f64), end: (f64, f64)| {
                format!(
                    "C{} {} {}",
                    point(c1.0, c1.1),
                    point(c2.0, c2.1),
                    point(end.0, end.1)
                )
            };
            format!(
                "M{} {} {} {} {} Z",
                point(1.0, 0.0),
                curve((1.0, K), (K, 1.0), (0.0, 1.0)),
                curve((-K, 1.0), (-1.0, K), (-1.0, 0.0)),
                curve((-1.0, -K), (-K, -1.0), (0.0, -1.0)),
                curve((K, -1.0), (1.0, -K), (1.0, 0.0)),
            )
        }
        AreaShape::Polygon(points) => {
            let corners: Vec<String> = points
                .iter()
                .copied()
                .filter(|p| on_a_plan(*p))
                .map(|p| at(place(p)))
                .collect();
            format!("M{} Z", corners.join(" L"))
        }
    }
}

/// The middle and the extent (metres from edge to edge) that show all of `boxes`
/// (west, south, east, north).
fn fit(boxes: impl Iterator<Item = [f64; 4]>) -> ((f64, f64), f64) {
    let mut all = [0.0_f64; 4];
    for b in boxes {
        all = [
            all[0].min(b[0]),
            all[1].min(b[1]),
            all[2].max(b[2]),
            all[3].max(b[3]),
        ];
    }
    let middle = ((all[0] + all[2]) / 2.0, (all[1] + all[3]) / 2.0);
    let needed = (all[2] - all[0]).max(all[3] - all[1]);
    // 1, 1.5, 2, 3, 5, 7.5, 10: the picture changes its scale seldom, and fills it well.
    let mut span = LEAST_SPAN;
    let steps = [1.0, 1.5, 2.0, 3.0, 5.0, 7.5];
    'find: for power in 1..12 {
        for step in steps {
            span = step * 10f64.powi(power);
            // An eighth for the middle's own steps, and an eighth of air for the labels.
            if span >= LEAST_SPAN && span * 0.75 >= needed {
                break 'find;
            }
        }
    }
    let grid = span / 8.0;
    let on_grid = |v: f64| (v / grid).round() * grid;
    ((on_grid(middle.0), on_grid(middle.1)), span)
}

/// Whether two boxes (left, top, right, bottom) overlap.
fn meet(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// A place a text may stand: its `x`, `y` and anchor, and the box it covers there.
type Spot = (f64, f64, &'static str, [f64; 4]);

/// How long a text of the plot is in px.
fn long_px(text: &str) -> f64 {
    // `text_px` is for 11 px; the plot writes 12 px.
    text_px(text) * 1.2
}

/// Whether a box lies in a plot `size` wide.
fn within(b: &[f64; 4], size: f64) -> bool {
    b[0] >= 0.0 && b[1] >= 0.0 && b[2] <= size && b[3] <= size
}

fn label_at(spot: &Spot, text: &str) -> PlotLabel {
    PlotLabel {
        x: spot.0,
        y: spot.1,
        anchor: spot.2,
        text: text.to_string(),
    }
}

/// The text in the first spot that is inside the plot and covers nothing in `taken`.
fn free(spots: &[Spot], text: &str, size: f64, taken: &mut Vec<[f64; 4]>) -> Option<PlotLabel> {
    let spot = spots
        .iter()
        .find(|p| within(&p.3, size) && !taken.iter().any(|t| meet(*t, p.3)))?;
    taken.push(spot.3);
    Some(label_at(spot, text))
}

/// The spots beside a point: right, left, above, below.
fn around(x: f64, y: f64, text: &str) -> [Spot; 4] {
    let long = long_px(text);
    [
        (
            x + 11.0,
            y + 4.0,
            "start",
            [x + 9.0, y - 8.0, x + 13.0 + long, y + 8.0],
        ),
        (
            x - 11.0,
            y + 4.0,
            "end",
            [x - 13.0 - long, y - 8.0, x - 9.0, y + 8.0],
        ),
        (
            x,
            y - 12.0,
            "middle",
            [x - long / 2.0, y - 24.0, x + long / 2.0, y - 9.0],
        ),
        (
            x,
            y + 21.0,
            "middle",
            [x - long / 2.0, y + 9.0, x + long / 2.0, y + 25.0],
        ),
    ]
}

/// Puts `text` beside a point where it covers nothing in `taken` and stays inside the plot; right
/// (or left at the right edge) when all are taken: what a fixed marker is called is always said.
fn beside(x: f64, y: f64, text: &str, size: f64, taken: &mut Vec<[f64; 4]>) -> PlotLabel {
    let spots = around(x, y, text);
    free(&spots, text, size, taken).unwrap_or_else(|| {
        let spot = spots
            .iter()
            .find(|p| within(&p.3, size))
            .unwrap_or(&spots[0]);
        taken.push(spot.3);
        label_at(spot, text)
    })
}

/// The edge of the plot an arrow stands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// Two arrows whose places are nearer than this along both axes would lie on one another.
const EDGE_APART: f64 = 16.0;

/// The stretch of an edge an arrow may stand on: clear of the north arrow, the zoom buttons
/// (`buttons` px high) and the scale bar.
fn stretch(side: Side, size: f64, buttons: f64) -> (f64, f64) {
    match side {
        Side::Right => (44.0 + EDGE_IN, size - buttons - EDGE_IN),
        Side::Left => (EDGE_IN, size - 30.0 - EDGE_IN),
        Side::Top => (EDGE_IN, size - 34.0 - EDGE_IN),
        Side::Bottom => (size * 0.42 + EDGE_IN, size - 54.0 - EDGE_IN),
    }
}

/// The place (`x`, `y`) of an arrow on the edge `side`, moved along the edge to the nearest free
/// one where one of `others` stands there already.
fn apart(
    (x, y): (f64, f64),
    side: Side,
    size: f64,
    buttons: f64,
    others: &[EdgeGeom],
) -> (f64, f64) {
    let (lo, hi) = stretch(side, size, buttons);
    let upright = matches!(side, Side::Left | Side::Right);
    (0..=20)
        .flat_map(|k| [-k, k])
        .filter_map(|k| {
            let by = f64::from(k) * EDGE_APART;
            let along = if upright { y } else { x } + by;
            (k == 0 || (lo..=hi).contains(&along)).then_some(if upright {
                (x, along)
            } else {
                (along, y)
            })
        })
        .find(|(x, y)| {
            !others
                .iter()
                .any(|e| (e.x - x).abs() < EDGE_APART && (e.y - y).abs() < EDGE_APART)
        })
        // More arrows than the edge holds: where it would stand.
        .unwrap_or((x, y))
}

/// Where the arrow toward the point (`x`, `y`) outside the plot stands, and which way it points:
/// on the inner edge toward it, clear of the north arrow, the zoom buttons (`buttons` px high)
/// and the scale bar.
fn at_edge(x: f64, y: f64, size: f64, buttons: f64) -> Option<(f64, f64, Side, f64)> {
    let middle = size / 2.0;
    let (dx, dy) = (x - middle, y - middle);
    let far = dx.abs().max(dy.abs());
    if !far.is_finite() || far <= 0.0 {
        return None;
    }
    let half = middle - EDGE_IN;
    let (mut px, mut py) = (middle + dx / far * half, middle + dy / far * half);
    // Not `clamp`, which panics where a small plot leaves no room between the two.
    let held = |v: f64, lo: f64, hi: f64| v.min(hi).max(lo);
    let side = if dx.abs() >= dy.abs() {
        if dx > 0.0 { Side::Right } else { Side::Left }
    } else if dy > 0.0 {
        Side::Bottom
    } else {
        Side::Top
    };
    let (lo, hi) = stretch(side, size, buttons);
    match side {
        Side::Left | Side::Right => py = held(py, lo, hi),
        Side::Top | Side::Bottom => px = held(px, lo, hi),
    }
    Some((px, py, side, bearing_of(dx, -dy)))
}

/// The spots inward of an arrow on an edge.
fn inward(x: f64, y: f64, side: Side, text: &str, size: f64) -> [Spot; 3] {
    let long = long_px(text);
    match side {
        Side::Left | Side::Right => [0.0, -18.0, 18.0].map(|down: f64| {
            let y = y + down;
            if side == Side::Right {
                let end = x - 11.0;
                (
                    end,
                    y + 4.0,
                    "end",
                    [end - long - 2.0, y - 8.0, end, y + 8.0],
                )
            } else {
                let start = x + 11.0;
                (
                    start,
                    y + 4.0,
                    "start",
                    [start, y - 8.0, start + long + 2.0, y + 8.0],
                )
            }
        }),
        Side::Top | Side::Bottom => [0.0, -1.0, 1.0].map(|along: f64| {
            // Over the arrow's middle, or to one side of it, and never past the plot's edge.
            let at = x + along * (long / 2.0 + 6.0);
            let at = at.min(size - long / 2.0).max(long / 2.0);
            let top = if side == Side::Top { y + 8.0 } else { y - 24.0 };
            (
                at,
                top + 12.0,
                "middle",
                [at - long / 2.0, top, at + long / 2.0, top + 16.0],
            )
        }),
    }
}

/// The geometry of a plot.
pub fn track(spec: &TrackSpec<'_>) -> TrackGeom {
    let lang = spec.lang;
    let t = texts(lang).live;
    let size = if spec.size.is_finite() && spec.size >= 100.0 {
        spec.size
    } else {
        TRACK_SIZE
    };
    let mut geom = TrackGeom {
        size,
        empty: !spec.known,
        view: TrackView {
            east: 0.0,
            north: 0.0,
            span: LEAST_SPAN,
        },
        tiles: Vec::new(),
        path: String::new(),
        head: None,
        markers: Vec::new(),
        edges: Vec::new(),
        areas: Vec::new(),
        dots: String::new(),
        doubt: None,
        origin: (size / 2.0, size / 2.0),
        origin_label: None,
        rings: Vec::new(),
        ring_labels: Vec::new(),
        scale: (0.0, String::new()),
        summary: t.no_origin.to_string(),
    };
    if !spec.known {
        return geom;
    }
    let markers: Vec<&TrackMarker> = spec
        .markers
        .iter()
        .filter(|m| finite((m.east, m.north)))
        .collect();
    let areas: Vec<(&TrackArea, [f64; 4])> = spec
        .areas
        .iter()
        .filter_map(|a| area_bounds(&a.shape).map(|b| (a, b)))
        .take(MOST_AREAS)
        .collect();
    let dots: Vec<(f64, f64)> = spec
        .dots
        .iter()
        .copied()
        .filter(|p| on_a_plan(*p))
        .take(MOST_DOTS)
        .collect();
    let doubt = spec
        .doubt
        .filter(|d| finite((d.east, d.north)) && d.radius.is_finite() && d.radius > 0.0);
    let head = spec.track.iter().rev().copied().find(|p| finite(*p));

    let point = |(east, north): (f64, f64)| [east, north, east, north];
    let (mut middle, span) = fit((spec.track.iter().copied().filter(|p| finite(*p)))
        .chain((markers.iter().filter(|m| !m.outside_fit)).map(|m| (m.east, m.north)))
        .chain(dots.iter().copied())
        .map(point)
        .chain(areas.iter().map(|(_, bounds)| *bounds))
        .chain(doubt.map(|d| {
            [
                d.east - d.radius,
                d.north - d.radius,
                d.east + d.radius,
                d.north + d.radius,
            ]
        })));
    let zoom = spec.zoom.clamp(*ZOOM.start(), *ZOOM.end());
    let mut span = span / 2f64.powi(zoom);
    if zoom > 0
        && let Some((east, north)) = head
    {
        // Zoomed in it follows the newest point, a quarter of the picture at a time.
        let grid = span / 4.0;
        middle = ((east / grid).round() * grid, (north / grid).round() * grid);
    }
    if let Some(view) = spec.view {
        (middle, span) = ((view.east, view.north), view.span);
    }
    geom.view = TrackView {
        east: middle.0,
        north: middle.1,
        span,
    };
    if let Some(map) = spec.map {
        geom.tiles = tiles(map, middle, span, size);
    }
    let scale = size / span;
    let place = |(east, north): (f64, f64)| {
        (
            size / 2.0 + (east - middle.0) * scale,
            size / 2.0 - (north - middle.1) * scale,
        )
    };
    let inside = |(x, y): (f64, f64)| (0.0..=size).contains(&x) && (0.0..=size).contains(&y);

    // The track: a point nearer than half a pixel to the last drawn one changes nothing.
    let mut drawn: Vec<Option<(f64, f64)>> = Vec::new();
    for at in spec.track {
        if !finite(*at) {
            drawn.push(None);
            continue;
        }
        let at = place(*at);
        let near = |before: &(f64, f64)| (before.0 - at.0).hypot(before.1 - at.1) < 0.5;
        if !drawn.last().copied().flatten().as_ref().is_some_and(near) {
            drawn.push(Some(at));
        }
    }
    geom.path = line(&drawn, Gaps::Break);
    geom.head = head.map(place);
    geom.doubt = doubt.map(|d| {
        let (x, y) = place((d.east, d.north));
        (x, y, d.radius * scale)
    });
    geom.origin = place((0.0, 0.0));
    geom.areas = areas
        .iter()
        .map(|(area, _)| AreaGeom {
            d: area_path(&area.shape, scale, place),
            label: area.label.clone(),
            stroke: area.stroke,
            old: area.old,
        })
        .collect();
    // A line of no length with round ends is a dot.
    for dot in &dots {
        let (x, y) = place(*dot);
        geom.dots.push_str(&format!("M{} {}h0", coord(x), coord(y)));
    }

    // The north arrow, the zoom buttons, the scale bar and the symbols are taken before any text is placed.
    let buttons = if spec.map.is_some() { 154.0 } else { 104.0 };
    let mut taken = vec![
        [size - 34.0, 0.0, size, 44.0],
        [size - 54.0, size - buttons, size, size],
        [0.0, size - 30.0, size * 0.42, size],
        [
            geom.origin.0 - 8.0,
            geom.origin.1 - 8.0,
            geom.origin.0 + 8.0,
            geom.origin.1 + 8.0,
        ],
    ];
    // Moving marks first, so that the fixed ones are drawn over them.
    let (moving, fixed): (Vec<&TrackMarker>, Vec<&TrackMarker>) = markers
        .iter()
        .copied()
        .partition(|m| m.kind == MarkerKind::Moving);
    // Which arrow stands for which marker, and on which edge.
    let mut beyond: Vec<(&TrackMarker, Side)> = Vec::new();
    let mut shown: Vec<&TrackMarker> = Vec::new();
    for marker in moving.iter().chain(&fixed).copied() {
        let (x, y) = place((marker.east, marker.north));
        if inside((x, y)) {
            taken.push([x - 8.0, y - 8.0, x + 8.0, y + 8.0]);
            geom.markers.push(MarkerGeom {
                x,
                y,
                kind: marker.kind,
                course: marker.course.filter(|c| c.is_finite()).map(normal),
                old: marker.old,
                label: None,
            });
            shown.push(marker);
        } else if let Some((x, y, side, toward)) = at_edge(x, y, size, buttons) {
            let (x, y) = apart((x, y), side, size, buttons, &geom.edges);
            taken.push([x - 8.0, y - 8.0, x + 8.0, y + 8.0]);
            geom.edges.push(EdgeGeom {
                x,
                y,
                toward,
                kind: Some(marker.kind),
                old: marker.old,
                label: None,
            });
            beyond.push((marker, side));
        }
    }
    // The track's newest point, when a moved or zoomed plot does not show it.
    let mut newest: Option<(usize, Side, f64)> = None;
    if let Some(at) = head.filter(|at| !inside(place(*at))) {
        let (x, y) = place(at);
        if let Some((x, y, side, toward)) = at_edge(x, y, size, buttons) {
            let (x, y) = apart((x, y), side, size, buttons, &geom.edges);
            taken.push([x - 8.0, y - 8.0, x + 8.0, y + 8.0]);
            newest = Some((geom.edges.len(), side, at.0.hypot(at.1)));
            geom.edges.push(EdgeGeom {
                x,
                y,
                toward,
                kind: None,
                old: false,
                label: None,
            });
        }
    }
    // The order the names are given in: the fixed markers as the app listed them, the moving ones
    // the nearest to the origin first, so that the farther one goes without.
    let order = |list: &[&TrackMarker]| {
        let mut order: Vec<usize> = (0..list.len()).collect();
        order.sort_by(|&a, &b| {
            let far = |i: usize| {
                let m = list[i];
                if m.kind == MarkerKind::Moving {
                    m.east.hypot(m.north)
                } else {
                    -1.0
                }
            };
            far(a).total_cmp(&far(b))
        });
        order
    };
    let origin_name = spec.origin.unwrap_or(t.origin);
    let names = order(&shown);
    for &i in names
        .iter()
        .filter(|&&i| shown[i].kind != MarkerKind::Moving)
    {
        let (x, y) = (geom.markers[i].x, geom.markers[i].y);
        geom.markers[i].label = Some(beside(x, y, &shown[i].label, size, &mut taken));
    }
    if inside(geom.origin) {
        let (x, y) = geom.origin;
        geom.origin_label = Some(beside(x, y, origin_name, size, &mut taken));
    }
    for &i in names
        .iter()
        .filter(|&&i| shown[i].kind == MarkerKind::Moving)
    {
        let (x, y) = (geom.markers[i].x, geom.markers[i].y);
        let text = &shown[i].label;
        geom.markers[i].label = free(&around(x, y, text), text, size, &mut taken);
    }
    let edge_markers: Vec<&TrackMarker> = beyond.iter().map(|(m, _)| *m).collect();
    let mut edge_order = order(&edge_markers);
    edge_order.sort_by_key(|&i| edge_markers[i].kind == MarkerKind::Moving);
    for i in edge_order {
        let (marker, side) = beyond[i];
        let (x, y) = (geom.edges[i].x, geom.edges[i].y);
        let far = distance_text(lang, marker.east.hypot(marker.north));
        let named = format!("{} {far}", marker.label);
        geom.edges[i].label = free(&inward(x, y, side, &named, size), &named, size, &mut taken)
            .or_else(|| free(&inward(x, y, side, &far, size), &far, size, &mut taken));
    }
    if let Some((i, side, away)) = newest {
        let (x, y) = (geom.edges[i].x, geom.edges[i].y);
        let far = distance_text(lang, away);
        geom.edges[i].label = free(&inward(x, y, side, &far, size), &far, size, &mut taken);
    }

    // The rings that cross the picture, each named where it is free, first in the north.
    let far = [(0.0, 0.0), (size, 0.0), (0.0, size), (size, size)]
        .into_iter()
        .map(|(x, y): (f64, f64)| (x - geom.origin.0).hypot(y - geom.origin.1))
        .fold(0.0, f64::max)
        / scale;
    let step = round_up(span / 6.0);
    let own: Vec<f64>;
    let radii: &[f64] = match spec.rings {
        Some(radii) => radii,
        None => {
            let near = (geom.origin.0 - size / 2.0).hypot(geom.origin.1 - size / 2.0) / scale;
            let first = ((near - span * 0.75) / step).ceil().max(1.0);
            own = (0..12)
                .map(|k| (first + f64::from(k)) * step)
                .take_while(|r| *r < far)
                .collect();
            &own
        }
    };
    for radius in radii.iter().copied() {
        if !radius.is_finite() || radius <= 0.0 || radius > far {
            continue;
        }
        let r = radius * scale;
        geom.rings.push(r);
        let text = length_text(lang, radius);
        let long = long_px(&text) / 2.0 + 2.0;
        let (ox, oy) = geom.origin;
        let spots = [(ox, oy - r), (ox, oy + r), (ox + r, oy), (ox - r, oy)]
            .map(|(x, y)| (x, y + 4.0, "middle", [x - long, y - 8.0, x + long, y + 8.0]));
        geom.ring_labels
            .extend(free(&spots, &text, size, &mut taken));
    }

    // The longest round length up to a third of the picture.
    let bar = round_down(span / 3.0);
    geom.scale = (bar * scale, length_text(lang, bar));

    // What the picture says.
    let from_origin = |(east, north): (f64, f64)| {
        let far = east.hypot(north);
        if far < 0.5 {
            return fill(t.at_origin, &[("origin", origin_name)]);
        }
        fill(
            t.away,
            &[
                ("distance", &distance_text(lang, far)),
                ("way", compass_word(lang, bearing_of(east, north))),
                ("origin", origin_name),
            ],
        )
    };
    let dated = |label: &str, old: bool| {
        if old {
            format!("{label} {}", t.old_note)
        } else {
            label.to_string()
        }
    };
    let mut parts: Vec<String> = Vec::new();
    if let Some(head) = head {
        parts.push(format!("{}: {}.", t.track_now, from_origin(head)));
    }
    for marker in &fixed {
        let away = from_origin((marker.east, marker.north));
        parts.push(format!("{}: {away}.", dated(&marker.label, marker.old)));
    }
    for (area, [west, south, east, north]) in &areas {
        let middle = ((west + east) / 2.0, (south + north) / 2.0);
        parts.push(fill(
            t.area,
            &[
                ("label", &dated(&area.label, area.old)),
                ("place", &from_origin(middle)),
            ],
        ));
    }
    if !dots.is_empty() {
        parts.push(plural(dots.len() as i64, t.dots_one, t.dots_other));
    }
    if !moving.is_empty() {
        parts.push(plural(moving.len() as i64, t.moving_one, t.moving_other));
        let old = moving.iter().filter(|m| m.old).count();
        if old > 0 {
            parts.push(fill(t.moving_old, &[("n", &old.to_string())]));
        }
    }
    if let Some(doubt) = doubt {
        parts.push(fill(
            t.doubt,
            &[
                ("radius", &distance_text(lang, doubt.radius)),
                ("place", &from_origin((doubt.east, doubt.north))),
            ],
        ));
    }
    if parts.is_empty() {
        parts.push(t.only_origin.to_string());
    }
    geom.summary = parts.join(" ");
    geom
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec<'a>(track: &'a [(f64, f64)], markers: &'a [TrackMarker]) -> TrackSpec<'a> {
        TrackSpec {
            lang: Lang::English,
            track,
            markers,
            doubt: None,
            areas: &[],
            dots: &[],
            rings: None,
            origin: None,
            known: true,
            zoom: 0,
            view: None,
            map: None,
            size: 320.0,
        }
    }

    #[test]
    fn a_moved_view_keeps_the_ground_under_the_finger() {
        let view = TrackView {
            east: 100.0,
            north: 50.0,
            span: 400.0,
        };
        let on = |v: TrackView, (x, y): (f64, f64)| {
            (
                v.east + (x / 200.0 - 0.5) * v.span,
                v.north - (y / 200.0 - 0.5) * v.span,
            )
        };
        let same = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) < 1e-6;
        let moved = view.moved(30.0, -10.0, 200.0);
        assert!(same(on(view, (60.0, 60.0)), on(moved, (90.0, 50.0))));
        let near = view.zoomed(2.0, (150.0, 40.0), 200.0);
        assert_eq!(near.span, 200.0);
        assert!(same(on(view, (150.0, 40.0)), on(near, (150.0, 40.0))));
        let (from, to) = (
            [(80.0, 100.0), (120.0, 100.0)],
            [(40.0, 90.0), (120.0, 90.0)],
        );
        let pinched = view.pinched(from, to, 200.0);
        assert_eq!(pinched.span, 200.0);
        assert!(same(on(view, from[0]), on(pinched, to[0])));
        assert!(same(on(view, from[1]), on(pinched, to[1])));
        // It ends somewhere, and odd fingers break nothing.
        assert_eq!(view.zoomed(1e9, (0.0, 0.0), 200.0).span, *VIEW_SPAN.start());
        assert_eq!(view.zoomed(f64::NAN, (0.0, 0.0), 200.0).span, 400.0);
        let odd = view.pinched([(5.0, 5.0); 2], [(5.0, 5.0); 2], 200.0);
        assert_eq!(odd, view);
    }

    #[test]
    fn a_map_lies_under_the_picture_and_a_moved_view_is_shown_as_it_is() {
        let map = TileLayer::new(
            "/tiles/{z}/{x}/{y}.png",
            crate::tiles::GeoPoint::new(48.0, 11.0),
            "Data: example",
        );
        let path = [(0.0, 0.0), (100.0, 40.0)];
        let mut spec = spec(&path, &[]);
        assert!(track(&spec).tiles.is_empty());
        spec.map = Some(&map);
        let fitted = track(&spec);
        assert!(!fitted.tiles.is_empty());
        spec.view = Some(TrackView {
            east: 100.0,
            north: 40.0,
            span: 80.0,
        });
        let moved = track(&spec);
        assert_eq!(moved.head, Some((160.0, 160.0)));
        assert_ne!(moved.tiles, fitted.tiles);
        spec.known = false;
        assert!(track(&spec).tiles.is_empty());
    }

    #[test]
    fn everything_is_in_the_picture_and_a_metre_is_a_metre_both_ways() {
        for scale in [0.1, 3.0, 47.0, 900.0, 25_000.0] {
            let path: Vec<_> = (0..200)
                .map(|k| f64::from(k) / 20.0)
                .map(|a| (a * a.cos() * scale, (a * a.sin() - 3.0) * scale))
                .collect();
            let markers = [TrackMarker::new(
                MarkerKind::Target,
                6.0 * scale,
                9.0 * scale,
                "Goal",
            )];
            let mut spec = spec(&path, &markers);
            spec.doubt = Some(Doubt {
                east: 0.0,
                north: -4.0 * scale,
                radius: 5.0 * scale,
            });
            let geom = track(&spec);
            let (x, y, r) = geom.doubt.expect("a circle");
            assert!(x - r >= 0.0 && y + r <= 320.0 && x + r <= 320.0, "{scale}");
            assert_eq!(geom.markers.len(), 1);
            let (hx, hy) = geom.head.expect("a newest point");
            assert!((0.0..=320.0).contains(&hx) && (0.0..=320.0).contains(&hy));
            // The circle's radius in px fits the distance between two known places.
            let m = &geom.markers[0];
            let px = (m.x - geom.origin.0).hypot(m.y - geom.origin.1);
            let per_metre = px / (6.0 * scale).hypot(9.0 * scale);
            assert!((r / (5.0 * scale) - per_metre).abs() < 1e-9);
        }
    }

    #[test]
    fn north_is_up_and_east_is_right() {
        let markers = [
            TrackMarker::new(MarkerKind::Place, 0.0, 50.0, "North"),
            TrackMarker::new(MarkerKind::Place, 50.0, 0.0, "East"),
        ];
        let geom = track(&spec(&[], &markers));
        let (ox, oy) = geom.origin;
        assert!(geom.markers[0].y < oy && (geom.markers[0].x - ox).abs() < 1e-9);
        assert!(geom.markers[1].x > ox && (geom.markers[1].y - oy).abs() < 1e-9);
    }

    #[test]
    fn a_track_that_grows_moves_the_picture_seldom() {
        let path: Vec<_> = (0..2000)
            .map(|k| (f64::from(k), f64::from(k) * 0.4))
            .collect();
        let mut views = std::collections::HashSet::new();
        for n in 1..=path.len() {
            let geom = track(&spec(&path[..n], &[]));
            views.insert((coord(geom.origin.0), coord(geom.origin.1), geom.scale.1));
        }
        assert!(views.len() < 45, "{}", views.len());
    }

    #[test]
    fn a_long_track_that_stands_still_is_a_short_path_and_a_hole_is_a_hole() {
        let mut path: Vec<_> = (0..2000).map(|k| (f64::from(k % 2) * 0.01, 0.0)).collect();
        path.push((f64::NAN, 0.0));
        path.push((40.0, 0.0));
        path.push((60.0, 0.0));
        let geom = track(&spec(&path, &[]));
        assert!(geom.path.len() < 80, "{}", geom.path);
        assert_eq!(geom.path.matches('M').count(), 2);
    }

    #[test]
    fn the_origin_alone_has_rings_a_scale_and_words() {
        let geom = track(&spec(&[], &[]));
        assert!(!geom.empty && geom.head.is_none());
        assert_eq!(geom.origin, (160.0, 160.0));
        assert!((2..=4).contains(&geom.rings.len()), "{:?}", geom.rings);
        assert_eq!(geom.ring_labels[0].text, "5 m");
        assert_eq!(geom.scale.1, "5 m");
        assert_eq!(geom.origin_label.map(|l| l.text).as_deref(), Some("Origin"));
        assert_eq!(geom.summary, "Only the origin is known.");
        let unknown = track(&TrackSpec {
            known: false,
            ..spec(&[], &[])
        });
        assert!(unknown.empty && unknown.rings.is_empty());
    }

    #[test]
    fn labels_do_not_cover_each_other() {
        let markers: Vec<_> = (0..3)
            .map(|k| TrackMarker::new(MarkerKind::Place, f64::from(k), 100.0, format!("Place {k}")))
            .collect();
        let geom = track(&spec(&[], &markers));
        let anchors: std::collections::HashSet<_> = geom
            .markers
            .iter()
            .map(|m| m.label.as_ref().map(|l| (l.anchor, coord(l.y))))
            .collect();
        assert_eq!(anchors.len(), 3, "{:?}", geom.markers);
    }

    #[test]
    fn zoomed_in_it_follows_the_newest_point_with_rings_of_that_size() {
        let path = [(0.0, 0.0), (900.0, 900.0)];
        let mut near = spec(&path, &[]);
        near.zoom = 4;
        let geom = track(&near);
        let (x, y) = geom.head.expect("a newest point");
        assert!(
            (60.0..=260.0).contains(&x) && (60.0..=260.0).contains(&y),
            "{x} {y}"
        );
        assert!(
            geom.origin_label.is_none(),
            "the origin is out of the picture"
        );
        assert!((1..=12).contains(&geom.rings.len()), "{}", geom.rings.len());
        near.zoom = 99;
        assert_eq!(
            track(&near).scale,
            track(&TrackSpec { zoom: 6, ..near }).scale
        );
    }

    #[test]
    fn the_summary_says_where_everything_is() {
        let markers = [TrackMarker::new(MarkerKind::Target, 0.0, -300.0, "Goal")];
        let path = [(0.0, 0.0), (100.0, 100.0)];
        let mut spec = spec(&path, &markers);
        spec.origin = Some("Base");
        spec.doubt = Some(Doubt {
            east: 0.0,
            north: 0.0,
            radius: 40.0,
        });
        assert_eq!(
            track(&spec).summary,
            "Newest position: 141 m northeast of Base. Goal: 300 m south of Base. \
             Circle of doubt: 40 m around a place at Base."
        );
    }

    #[test]
    fn round_lengths_are_written_short() {
        let text = |m| length_text(Lang::English, m);
        assert_eq!(
            [text(0.5), text(250.0), text(2000.0), text(2500.0)],
            ["0.5 m", "250 m", "2 km", "2.5 km"]
        );
        assert_eq!(round_up(3.4), 5.0);
        assert_eq!(round_up(100.0), 100.0);
        assert_eq!(round_up(0.6), 1.0);
        assert_eq!(
            [250.0, 6.7, 500.0, 0.3].map(round_down),
            [200.0, 5.0, 500.0, 0.2]
        );
    }

    // ---- areas, dots, moving marks, the edge (0.11.0) -----------------------------------------

    fn ellipse(east: f64, north: f64, half_a: f64, half_b: f64, direction: f64) -> AreaShape {
        AreaShape::Ellipse {
            east,
            north,
            half_a,
            half_b,
            direction,
        }
    }

    /// The numbers of a path, in pairs.
    fn points(d: &str) -> Vec<(f64, f64)> {
        let numbers: Vec<f64> = d
            .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .filter_map(|n| n.parse().ok())
            .collect();
        numbers.chunks(2).map(|c| (c[0], c[1])).collect()
    }

    #[test]
    fn an_ellipse_has_the_bounds_its_direction_gives_it_and_they_count_in_the_fit() {
        // Along the north: as high as `half_a`, as wide as `half_b`.
        assert_eq!(
            area_bounds(&ellipse(10.0, 20.0, 100.0, 30.0, 0.0)),
            Some([-20.0, -80.0, 40.0, 120.0])
        );
        let east = area_bounds(&ellipse(0.0, 0.0, 100.0, 30.0, 90.0)).expect("bounds");
        assert!((east[2] - 100.0).abs() < 1e-9 && (east[3] - 30.0).abs() < 1e-9);
        let slant = area_bounds(&ellipse(0.0, 0.0, 100.0, 30.0, 45.0)).expect("bounds");
        let half = (100.0_f64.powi(2) / 2.0 + 30.0_f64.powi(2) / 2.0).sqrt();
        assert!((slant[2] - half).abs() < 1e-9 && (slant[3] - half).abs() < 1e-9);

        // The drawn curve goes through the ends of the axes, and it is inside the picture.
        let areas = [TrackArea::new(
            ellipse(500.0, 300.0, 400.0, 100.0, 60.0),
            "Likely",
        )];
        let mut spec = spec(&[], &[]);
        spec.areas = &areas;
        let geom = track(&spec);
        let at = points(&geom.areas[0].d);
        assert!(
            at.iter()
                .all(|(x, y)| (0.0..=320.0).contains(x) && (0.0..=320.0).contains(y)),
            "{at:?}"
        );
        // The first point is the end of `half_a`, east-northeast of the middle.
        let scale = 320.0 / geom.view.span;
        let middle = (
            160.0 + (500.0 - geom.view.east) * scale,
            160.0 - (300.0 - geom.view.north) * scale,
        );
        let (sin, cos) = 60.0_f64.to_radians().sin_cos();
        assert!((at[0].0 - middle.0 - 400.0 * scale * sin).abs() < 0.2);
        assert!((at[0].1 - middle.1 + 400.0 * scale * cos).abs() < 0.2);
        // The half-way point of the first curve is on the ellipse, not a chord across it.
        let t: (f64, f64) = [0.125, 0.375, 0.375, 0.125]
            .iter()
            .zip(&at[..4])
            .fold((0.0, 0.0), |s, (w, p)| (s.0 + w * p.0, s.1 + w * p.1));
        let (dx, dy) = (t.0 - middle.0, t.1 - middle.1);
        let (along, across) = (dx * sin - dy * cos, dx * cos + dy * sin);
        let on = (along / (400.0 * scale)).powi(2) + (across / (100.0 * scale)).powi(2);
        assert!((on - 1.0).abs() < 0.02, "{on}");
    }

    #[test]
    fn six_areas_at_most_and_one_that_cannot_be_drawn_is_left_out() {
        let square = AreaShape::Polygon(vec![(0.0, 0.0), (50.0, 0.0), (50.0, 50.0), (0.0, 50.0)]);
        let broken = [
            ellipse(0.0, 0.0, 0.0, 5.0, 0.0),
            ellipse(0.0, 0.0, -1.0, 5.0, 0.0),
            ellipse(f64::NAN, 0.0, 1.0, 5.0, 0.0),
            ellipse(0.0, 0.0, 1.0, f64::INFINITY, 0.0),
            ellipse(0.0, 0.0, 1.0, 5.0, f64::NAN),
            ellipse(1e300, 0.0, 1.0, 5.0, 0.0),
            AreaShape::Polygon(vec![]),
            AreaShape::Polygon(vec![(0.0, 0.0), (5.0, 5.0), (f64::NAN, 1.0)]),
        ];
        let mut areas: Vec<TrackArea> = broken
            .into_iter()
            .map(|s| TrackArea::new(s, "No"))
            .collect();
        areas.extend((0..9).map(|k| TrackArea::new(square.clone(), format!("Area {k}"))));
        let mut spec = spec(&[], &[]);
        spec.areas = &areas;
        let geom = track(&spec);
        let names: Vec<&str> = geom.areas.iter().map(|a| a.label.as_str()).collect();
        assert_eq!(
            names,
            ["Area 0", "Area 1", "Area 2", "Area 3", "Area 4", "Area 5"]
        );
        assert!(geom.areas.iter().all(|a| !a.d.contains("NaN")));
        assert_eq!(geom.areas[0].d.matches('L').count(), 3);
        assert!(!geom.summary.contains("Area 6"), "{}", geom.summary);
    }

    #[test]
    fn a_cloud_is_one_path_of_at_most_300_dots_and_counts_in_the_fit() {
        let dots: Vec<(f64, f64)> = (0..400)
            .map(|k| (f64::from(k), f64::from(k % 7)))
            .chain([(f64::NAN, 0.0)])
            .collect();
        let mut spec = spec(&[], &[]);
        spec.dots = &dots;
        let geom = track(&spec);
        assert_eq!(geom.dots.matches('M').count(), MOST_DOTS);
        assert_eq!(geom.dots.matches("h0").count(), MOST_DOTS);
        let at = points(&geom.dots.replace("h0", " "));
        assert!(at.iter().all(|(x, _)| (0.0..=320.0).contains(x)), "{at:?}");
        assert!(geom.view.span > 299.0, "{}", geom.view.span);
        assert_eq!(geom.summary, "300 dots.");
    }

    fn moving(east: f64, north: f64, label: &str) -> TrackMarker {
        TrackMarker::new(MarkerKind::Moving, east, north, label)
    }

    #[test]
    fn arrows_toward_one_corner_stand_beside_one_another() {
        let points = [(0.0, 0.0), (30.0, 30.0)];
        // Five far to the south east: each would be held to the same place above the buttons.
        let markers: Vec<TrackMarker> = (0..5)
            .map(|i| moving(10_000.0, -6000.0 - 1000.0 * f64::from(i), "A").outside_fit())
            .collect();
        let geom = track(&TrackSpec {
            map: Some(&TileLayer::new(
                "/t/{z}/{x}/{y}.png",
                crate::tiles::GeoPoint::new(50.0, 10.0),
                "made up",
            )),
            ..spec(&points, &markers)
        });
        assert_eq!(geom.edges.len(), 5);
        for (i, a) in geom.edges.iter().enumerate() {
            for b in &geom.edges[i + 1..] {
                assert!(
                    (a.x - b.x).abs() >= 15.0 || (a.y - b.y).abs() >= 15.0,
                    "{:?} on {:?}",
                    (a.x, a.y),
                    (b.x, b.y)
                );
            }
        }
    }

    #[test]
    fn a_newest_point_outside_a_moved_plot_has_an_arrow_with_its_distance() {
        let points = [(0.0, 0.0), (400.0, 0.0)];
        let geom = track(&TrackSpec {
            map: Some(&TileLayer::new(
                "/t/{z}/{x}/{y}.png",
                crate::tiles::GeoPoint::new(50.0, 10.0),
                "made up",
            )),
            view: Some(TrackView {
                east: 0.0,
                north: 0.0,
                span: 100.0,
            }),
            ..spec(&points, &[])
        });
        assert_eq!(geom.edges.len(), 1);
        let edge = &geom.edges[0];
        assert_eq!(edge.class(), "track-edge head");
        assert!((edge.toward - 90.0).abs() < 1.0, "{}", edge.toward);
        assert_eq!(edge.label.as_ref().map(|l| l.text.as_str()), Some("400 m"));
        // In the fitted picture there is none.
        assert!(track(&spec(&points, &[])).edges.is_empty());
    }

    #[test]
    fn a_moving_mark_points_along_its_course_and_has_a_plain_shape_without_one() {
        let markers = [
            moving(50.0, 0.0, "East").course(-90.0),
            moving(0.0, 50.0, "Lost"),
            moving(-50.0, 0.0, "Odd").course(f64::NAN).old(true),
        ];
        let geom = track(&spec(&[], &markers));
        assert_eq!(geom.markers[0].course, Some(270.0));
        assert!(geom.markers[0].transform().ends_with(" rotate(270)"));
        assert_eq!(geom.markers[0].path(), MarkerKind::Moving.path());
        for plain in &geom.markers[1..] {
            assert_eq!(plain.path(), MOVING_PLAIN);
            assert!(!plain.transform().contains("rotate"));
        }
        assert_ne!(MOVING_PLAIN, MarkerKind::Target.path());
        assert_eq!(geom.markers[2].class(), "track-marker moving old");
        assert_eq!(geom.summary, "3 moving marks. 1 of them old.");
        // A fixed marker does not turn.
        let fixed = [TrackMarker::new(MarkerKind::Target, 5.0, 5.0, "Goal").course(40.0)];
        let geom = track(&spec(&[], &fixed));
        assert!(!geom.markers[0].transform().contains("rotate"));
    }

    #[test]
    fn the_farther_of_two_moving_marks_goes_without_a_name_and_fixed_ones_never_do() {
        // Six marks on one spot: four places beside it, so two have no room, the farthest ones.
        let crowd: Vec<TrackMarker> = (0..6)
            .rev()
            .map(|k| moving(100.0 + f64::from(k) * 0.1, 100.0, &format!("Craft {k}")))
            .collect();
        let geom = track(&spec(&[], &crowd));
        let named: Vec<String> = geom
            .markers
            .iter()
            .filter_map(|m| m.label.as_ref().map(|l| l.text.clone()))
            .collect();
        assert!((1..6).contains(&named.len()), "{named:?}");
        for k in 0..named.len() {
            assert!(named.contains(&format!("Craft {k}")), "{named:?}");
        }
        let fixed: Vec<TrackMarker> = (0..6)
            .map(|k| TrackMarker::new(MarkerKind::Place, 100.0, 100.0, format!("Place {k}")))
            .collect();
        let geom = track(&spec(&[], &fixed));
        assert!(geom.markers.iter().all(|m| m.label.is_some()));
    }

    /// The boxes of all the names of the moving marks and the arrows.
    fn name_boxes(geom: &TrackGeom) -> Vec<[f64; 4]> {
        (geom.markers.iter().filter_map(|m| m.label.as_ref()))
            .chain(geom.edges.iter().filter_map(|e| e.label.as_ref()))
            .map(|l| {
                let long = long_px(&l.text);
                let left = match l.anchor {
                    "start" => l.x,
                    "end" => l.x - long,
                    _ => l.x - long / 2.0,
                };
                [left, l.y - 11.0, left + long, l.y + 3.0]
            })
            .collect()
    }

    #[test]
    fn thirty_moving_marks_have_names_that_do_not_cover_each_other() {
        let crowd: Vec<TrackMarker> = (0..30)
            .map(|k| {
                let a = f64::from(k) * 2.4;
                let r = 20.0 + f64::from(k) * 6.0;
                moving(r * a.cos(), r * a.sin(), &format!("N{k:02}"))
            })
            .collect();
        let geom = track(&spec(&[], &crowd));
        let boxes = name_boxes(&geom);
        assert!(boxes.len() >= 10, "{}", boxes.len());
        for (i, a) in boxes.iter().enumerate() {
            assert!(a[0] >= -1.0 && a[2] <= 321.0, "{a:?}");
            for b in &boxes[i + 1..] {
                assert!(!meet(*a, *b), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn a_marker_left_out_of_the_fit_shows_as_an_arrow_at_the_edge_with_its_distance() {
        let near = TrackMarker::new(MarkerKind::Target, 100.0, 0.0, "Goal");
        let alone = track(&spec(&[], std::slice::from_ref(&near)));
        let far = [
            near.clone(),
            moving(0.0, 4200.0, "North").outside_fit(),
            moving(5000.0, 0.0, "East").outside_fit(),
            moving(-3000.0, -3000.0, "Southwest")
                .outside_fit()
                .old(true),
        ];
        let geom = track(&spec(&[], &far));
        assert_eq!(
            geom.view, alone.view,
            "the far ones do not shrink the picture"
        );
        assert_eq!(geom.markers.len(), 1);
        assert_eq!(geom.edges.len(), 3);
        let [north, east, corner] = [&geom.edges[0], &geom.edges[1], &geom.edges[2]];
        assert_eq!(north.y, EDGE_IN);
        assert!(
            north.toward < 20.0 || north.toward > 340.0,
            "{}",
            north.toward
        );
        assert_eq!(east.x, 320.0 - EDGE_IN);
        assert!((east.toward - 90.0).abs() < 20.0, "{}", east.toward);
        assert!((corner.toward - 225.0).abs() < 25.0, "{}", corner.toward);
        assert_eq!(corner.class(), "track-edge moving old");
        let text = |e: &EdgeGeom| e.label.as_ref().map(|l| l.text.clone()).unwrap_or_default();
        assert_eq!(text(north), "North 4.2 km");
        assert_eq!(text(east), "East 5.0 km");
        assert!(
            geom.summary.ends_with("3 moving marks. 1 of them old."),
            "{}",
            geom.summary
        );
        // Without `outside_fit` the picture grows to hold them.
        let inside = [near.clone(), moving(0.0, 4200.0, "North")];
        let geom = track(&spec(&[], &inside));
        assert!(geom.edges.is_empty() && geom.markers.len() == 2);
    }

    #[test]
    fn arrows_stay_clear_of_the_controls_at_the_corners_and_of_each_other_in_name() {
        for size in [100.0, 280.0, 320.0, 560.0] {
            for k in 0..72 {
                let a = f64::from(k) * 5.0_f64.to_radians();
                let markers = [moving(1e6 * a.sin(), 1e6 * a.cos(), "Far").outside_fit()];
                let geom = track(&TrackSpec {
                    size,
                    ..spec(&[], &markers)
                });
                let edge = &geom.edges[0];
                assert!(
                    (0.0..=size).contains(&edge.x) && (0.0..=size).contains(&edge.y),
                    "{size} {k} {edge:?}"
                );
                if size >= 280.0 {
                    let north = edge.x > size - 34.0 && edge.y < 44.0;
                    let buttons = edge.x > size - 54.0 && edge.y > size - 104.0;
                    let bar = edge.x < size * 0.42 && edge.y > size - 30.0;
                    assert!(!north && !buttons && !bar, "{size} {k} {edge:?}");
                }
            }
        }
        // Many in one direction: the arrows stand beside one another, and no name is over another.
        let many: Vec<TrackMarker> = (0..8)
            .map(|k| moving(9000.0 + f64::from(k), 0.0, &format!("Craft {k}")).outside_fit())
            .collect();
        let geom = track(&spec(&[], &many));
        assert_eq!(geom.edges.len(), 8);
        let boxes = name_boxes(&geom);
        assert!(!boxes.is_empty() && boxes.len() <= 8, "{}", boxes.len());
        for (i, a) in geom.edges.iter().enumerate() {
            let apart = |b: &EdgeGeom| (a.x - b.x).abs() >= 15.0 || (a.y - b.y).abs() >= 15.0;
            assert!(geom.edges[i + 1..].iter().all(apart), "{:?}", geom.edges);
        }
        for (i, a) in boxes.iter().enumerate() {
            assert!(boxes[i + 1..].iter().all(|b| !meet(*a, *b)), "{boxes:?}");
        }
    }

    #[test]
    fn a_marker_at_the_end_of_the_numbers_breaks_nothing() {
        let markers = [
            moving(1e308, -1e308, "Edge of all").outside_fit(),
            moving(f64::INFINITY, 0.0, "No place"),
        ];
        let geom = track(&spec(&[(0.0, 0.0)], &markers));
        for edge in &geom.edges {
            assert!(edge.x.is_finite() && edge.y.is_finite(), "{edge:?}");
        }
        assert!(!geom.summary.contains("No place"));
    }

    #[test]
    fn the_summary_names_the_areas_and_counts_the_dots_and_the_moving_marks() {
        let areas = [
            TrackArea::new(ellipse(0.0, 300.0, 50.0, 20.0, 0.0), "Likely"),
            TrackArea::new(ellipse(400.0, 0.0, 50.0, 20.0, 0.0), "Possible").old(true),
        ];
        let markers = [
            TrackMarker::new(MarkerKind::Place, 0.0, 0.0, "Mast").old(true),
            moving(10.0, 10.0, "N1"),
        ];
        let mut spec = spec(&[], &markers);
        spec.areas = &areas;
        spec.dots = &[(1.0, 1.0)];
        assert_eq!(
            track(&spec).summary,
            "Mast (old): at Origin. Area Likely: 300 m north of Origin. \
             Area Possible (old): 400 m east of Origin. 1 dot. 1 moving mark."
        );
        spec.lang = Lang::German;
        assert_eq!(
            track(&spec).summary,
            "Mast (veraltet): bei Ursprung. Fläche Likely: 300 m in Richtung Norden ab Ursprung. \
             Fläche Possible (veraltet): 400 m in Richtung Osten ab Ursprung. 1 Punkt. \
             1 bewegtes Zeichen."
        );
    }
}

//! The geometry of a plan view in metres around an origin (0.10.0): a track, markers, a circle of
//! doubt, range rings, a scale. North is up, a metre is as long in both directions, and the picture
//! stands still while the track grows inside it: its size and its middle move in round steps.

use crate::bearing::{bearing_of, compass_word, distance_text};
use crate::chart::path::{Gaps, coord, line};
use crate::chart::text_px;
use crate::format;
use crate::lang::{Lang, fill};
use crate::texts::texts;
use crate::tiles::{MapTile, TileLayer, tiles};

/// The size of the plot in px where the real one is unknown.
pub const TRACK_SIZE: f64 = 320.0;

/// How far the plot zooms: each step doubles the scale, 0 shows everything.
pub const ZOOM: std::ops::RangeInclusive<i32> = -2..=6;

/// The least extent of a picture, in metres.
const LEAST_SPAN: f64 = 20.0;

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
}

impl MarkerKind {
    /// The class beside `.track-marker`.
    pub const fn class(self) -> &'static str {
        match self {
            MarkerKind::Place => "place",
            MarkerKind::Position => "position",
            MarkerKind::Target => "target",
        }
    }

    /// The drawing, around 0 0.
    pub const fn path(self) -> &'static str {
        match self {
            MarkerKind::Place => "M-5 -5 H5 V5 H-5 Z",
            MarkerKind::Position => {
                "M-7 0 A7 7 0 1 0 7 0 A7 7 0 1 0 -7 0 Z M-3 0 A3 3 0 1 0 3 0 A3 3 0 1 0 -3 0 Z"
            }
            MarkerKind::Target => "M0 -8 L8 0 L0 8 L-8 0 Z",
        }
    }
}

/// A named place, in metres east and north of the origin.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackMarker {
    pub east: f64,
    pub north: f64,
    pub label: String,
    pub kind: MarkerKind,
}

impl TrackMarker {
    pub fn new(kind: MarkerKind, east: f64, north: f64, label: impl Into<String>) -> TrackMarker {
        TrackMarker {
            east,
            north,
            label: label.into(),
            kind,
        }
    }
}

/// The circle something is in, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Doubt {
    pub east: f64,
    pub north: f64,
    pub radius: f64,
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
    pub label: PlotLabel,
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
    pub markers: Vec<MarkerGeom>,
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

/// Puts `text` beside a point where it covers nothing in `taken` and stays inside the plot: right,
/// left, above, below; right (or left at the right edge) when all are taken.
fn beside(x: f64, y: f64, text: &str, size: f64, taken: &mut Vec<[f64; 4]>) -> PlotLabel {
    // `text_px` is for 11 px; the plot writes 12 px.
    let long = text_px(text) * 1.2;
    let places = [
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
    ];
    let inside = |b: &[f64; 4]| b[0] >= 0.0 && b[1] >= 0.0 && b[2] <= size && b[3] <= size;
    let free = places
        .iter()
        .find(|p| inside(&p.3) && !taken.iter().any(|t| meet(*t, p.3)))
        .or_else(|| places.iter().find(|p| inside(&p.3)))
        .unwrap_or(&places[0]);
    taken.push(free.3);
    PlotLabel {
        x: free.0,
        y: free.1,
        anchor: free.2,
        text: text.to_string(),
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
    let doubt = spec
        .doubt
        .filter(|d| finite((d.east, d.north)) && d.radius.is_finite() && d.radius > 0.0);
    let head = spec.track.iter().rev().copied().find(|p| finite(*p));

    let point = |(east, north): (f64, f64)| [east, north, east, north];
    let (mut middle, span) = fit((spec.track.iter().copied().filter(|p| finite(*p)))
        .chain(markers.iter().map(|m| (m.east, m.north)))
        .map(point)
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

    // The north arrow, the zoom buttons, the scale bar and the symbols are taken before any text is placed.
    let mut taken = vec![
        [size - 34.0, 0.0, size, 44.0],
        [
            size - 54.0,
            size - if spec.map.is_some() { 154.0 } else { 104.0 },
            size,
            size,
        ],
        [0.0, size - 30.0, size * 0.42, size],
        [
            geom.origin.0 - 8.0,
            geom.origin.1 - 8.0,
            geom.origin.0 + 8.0,
            geom.origin.1 + 8.0,
        ],
    ];
    for marker in &markers {
        let (x, y) = place((marker.east, marker.north));
        taken.push([x - 8.0, y - 8.0, x + 8.0, y + 8.0]);
    }
    for marker in &markers {
        let at = place((marker.east, marker.north));
        if inside(at) {
            geom.markers.push(MarkerGeom {
                x: at.0,
                y: at.1,
                kind: marker.kind,
                label: beside(at.0, at.1, &marker.label, size, &mut taken),
            });
        }
    }
    let origin_name = spec.origin.unwrap_or(t.origin);
    if inside(geom.origin) {
        let (x, y) = geom.origin;
        geom.origin_label = Some(beside(x, y, origin_name, size, &mut taken));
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
        let long = text_px(&text) * 1.2 / 2.0 + 2.0;
        let (ox, oy) = geom.origin;
        let place = [(ox, oy - r), (ox, oy + r), (ox + r, oy), (ox - r, oy)]
            .into_iter()
            .map(|(x, y)| (x, y, [x - long, y - 8.0, x + long, y + 8.0]))
            .find(|(_, _, b)| {
                b[0] >= 0.0
                    && b[1] >= 0.0
                    && b[2] <= size
                    && b[3] <= size
                    && !taken.iter().any(|t| meet(*t, *b))
            });
        if let Some((x, y, b)) = place {
            taken.push(b);
            geom.ring_labels.push(PlotLabel {
                x,
                y: y + 4.0,
                anchor: "middle",
                text,
            });
        }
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
    let mut parts: Vec<String> = Vec::new();
    if let Some(head) = head {
        parts.push(format!("{}: {}.", t.track_now, from_origin(head)));
    }
    for marker in &markers {
        let away = from_origin((marker.east, marker.north));
        parts.push(format!("{}: {away}.", marker.label));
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
            .map(|m| (m.label.anchor, coord(m.label.y)))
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
}

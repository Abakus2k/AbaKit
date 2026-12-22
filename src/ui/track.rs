//! A plan view in metres around an origin on a server-rendered page (0.10.0): the twin of aba-ui's
//! `GroundTrack`, with the same markup but the zoom buttons (fixtures `live/track*`). It shows
//! what was known when the page was rendered.

use aba_core::chart::{coord, text_px};
pub use aba_core::tiles::{GeoPoint, TileLayer};
pub use aba_core::track::{AreaShape, AreaStroke, Doubt, MarkerKind, TrackArea, TrackMarker};
use aba_core::track::{EdgeGeom, PlotLabel, TRACK_SIZE, TrackSpec, track};
use aba_core::{Lang, texts};
use maud::{Markup, Render, html};

use super::util::{class_list, uid};

/// Where something went and what lies around it, north up and without a map.
///
/// ```
/// use aba_kit::{Lang, ui::{GroundTrack, MarkerKind, TrackMarker}};
/// use maud::Render;
///
/// let html = GroundTrack::new(Lang::English, "Ground track", &[(0.0, 0.0), (30.0, 40.0)])
///     .marker(TrackMarker::new(MarkerKind::Target, 60.0, 50.0, "Goal"))
///     .render()
///     .into_string();
/// assert!(html.contains("Newest position: 50 m northeast of Origin."));
/// ```
#[derive(Debug, Clone)]
pub struct GroundTrack<'a> {
    lang: Lang,
    label: String,
    track: &'a [(f64, f64)],
    markers: Vec<TrackMarker>,
    doubt: Option<Doubt>,
    areas: Vec<TrackArea>,
    dots: Vec<(f64, f64)>,
    rings: Option<Vec<f64>>,
    origin: Option<String>,
    known: bool,
    map: Option<TileLayer>,
    class: Option<String>,
}

impl<'a> GroundTrack<'a> {
    /// `track` are metres east and north of the origin, the oldest first; it may be empty.
    pub fn new(lang: Lang, label: impl Into<String>, track: &'a [(f64, f64)]) -> GroundTrack<'a> {
        GroundTrack {
            lang,
            label: label.into(),
            track,
            markers: Vec::new(),
            doubt: None,
            areas: Vec::new(),
            dots: Vec::new(),
            rings: None,
            origin: None,
            known: true,
            map: None,
            class: None,
        }
    }

    /// One more named place.
    pub fn marker(mut self, marker: TrackMarker) -> GroundTrack<'a> {
        self.markers.push(marker);
        self
    }

    /// The circle something is in.
    pub fn doubt(mut self, doubt: Doubt) -> GroundTrack<'a> {
        self.doubt = Some(doubt);
        self
    }

    /// One more named area (the first six that can be drawn are), with a key under the plot.
    pub fn area(mut self, area: TrackArea) -> GroundTrack<'a> {
        self.areas.push(area);
        self
    }

    /// A cloud of places without names (the first 300), drawn as one path.
    pub fn dots(mut self, dots: impl Into<Vec<(f64, f64)>>) -> GroundTrack<'a> {
        self.dots = dots.into();
        self
    }

    /// The radii of the range rings in metres; round ones that fit the picture without this.
    pub fn rings(mut self, radii: impl Into<Vec<f64>>) -> GroundTrack<'a> {
        self.rings = Some(radii.into());
        self
    }

    /// The origin's name; "Origin" without this.
    pub fn origin(mut self, name: impl Into<String>) -> GroundTrack<'a> {
        self.origin = Some(name.into());
        self
    }

    /// Where the origin is, is known (it is by default); while it is not there is no picture,
    /// only a sentence.
    pub fn known(mut self, known: bool) -> GroundTrack<'a> {
        self.known = known;
        self
    }

    /// Map tiles of the app's own server under the plot, with their credit. A tile that is missing
    /// leaves the plain ground.
    pub fn map(mut self, map: TileLayer) -> GroundTrack<'a> {
        self.map = Some(map);
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> GroundTrack<'a> {
        self.class = Some(class.into());
        self
    }
}

impl Render for GroundTrack<'_> {
    fn render(&self) -> Markup {
        let t = texts(self.lang).live;
        let g = track(&TrackSpec {
            lang: self.lang,
            track: self.track,
            markers: &self.markers,
            doubt: self.doubt,
            areas: &self.areas,
            dots: &self.dots,
            rings: self.rings.as_deref(),
            origin: self.origin.as_deref(),
            known: self.known,
            zoom: 0,
            view: None,
            map: self.map.as_ref(),
            size: TRACK_SIZE,
        });
        let id = uid("track");
        let (title_id, sum_id) = (format!("{id}-title"), format!("{id}-sum"));
        let label = |l: &PlotLabel, class: &str| {
            html! {
                text class=(class) x=(coord(l.x)) y=(coord(l.y)) text-anchor=(l.anchor) { (l.text) }
            }
        };
        let name_of = |old: bool| if old { "track-name old" } else { "track-name" };
        let (ox, oy) = (coord(g.origin.0), coord(g.origin.1));
        let (size, bar) = (g.size, g.scale.0);
        let over = (10.0 + bar / 2.0).max(10.0 + text_px(&g.scale.1) * 0.6);
        html! {
            figure class=(class_list("track", &[self.class.as_deref()])) aria-labelledby=(title_id) {
                figcaption class="track-title" id=(title_id) { (self.label) }
                p class="sr-only" id=(sum_id) { (g.summary) }
                div class=(if self.map.is_some() { "track-plot map" } else { "track-plot" }) {
                    @if g.empty {
                        p class="track-none" aria-hidden="true" { (t.no_origin) }
                    } @else {
                        svg viewBox=(g.view_box()) role="img" aria-labelledby=(format!("{title_id} {sum_id}")) {
                            @if self.map.is_some() {
                                g class="track-map" {
                                    @for tile in &g.tiles {
                                        image class="track-tile" href=(tile.url) x=(coord(tile.left)) y=(coord(tile.top))
                                            width=(coord(tile.width)) height=(coord(tile.height))
                                            preserveAspectRatio="none" {}
                                    }
                                }
                            }
                            @for r in &g.rings {
                                circle class="track-ring" cx=(ox) cy=(oy) r=(coord(*r)) {}
                            }
                            @if let Some((x, y, r)) = g.doubt {
                                circle class="track-doubt" cx=(coord(x)) cy=(coord(y)) r=(coord(r)) {}
                            }
                            @if !g.dots.is_empty() {
                                path class="track-dots" d=(g.dots) {}
                            }
                            @for a in &g.areas {
                                path class=(a.class()) d=(a.d) {}
                            }
                            @if !g.path.is_empty() {
                                path class="track-path" d=(g.path) {}
                            }
                            path class="track-origin" d=(format!("M{ox} {oy} m-6 0 h12 m-6 -6 v12")) {}
                            @for m in &g.markers {
                                path class=(m.class()) transform=(m.transform()) d=(m.path()) {}
                            }
                            @for e in &g.edges {
                                path class=(e.class()) transform=(e.transform()) d=(EdgeGeom::PATH) {}
                            }
                            @if let Some((x, y)) = g.head {
                                circle class="track-head" cx=(coord(x)) cy=(coord(y)) r="4" {}
                            }
                            @for l in &g.ring_labels {
                                (label(l, "track-range"))
                            }
                            @for m in &g.markers {
                                @if let Some(l) = &m.label {
                                    (label(l, name_of(m.old)))
                                }
                            }
                            @if let Some(l) = &g.origin_label {
                                (label(l, "track-name"))
                            }
                            @for e in &g.edges {
                                @if let Some(l) = &e.label {
                                    (label(l, name_of(e.old)))
                                }
                            }
                            path class="track-north" d=(format!("M{0} 6 l7 18 l-7 -5 l-7 5 Z", coord(size - 18.0))) {}
                            text class="track-name" x=(coord(size - 18.0)) y="38" text-anchor="middle" { (t.n) }
                            path class="track-scale"
                                d=(format!("M10 {0} v5 h{1} v-5", coord(size - 15.0), coord(bar))) {}
                            text class="track-name" x=(coord(over)) y=(coord(size - 16.0)) text-anchor="middle" {
                                (g.scale.1)
                            }
                        }
                    }
                }
                @if !g.areas.is_empty() {
                    ul class="track-key" {
                        @for a in &g.areas {
                            li class=(if a.old { "track-key-item old" } else { "track-key-item" }) {
                                svg class="track-key-sample" viewBox="0 0 28 12" aria-hidden="true" {
                                    path class=(format!("track-area {}", a.stroke.class())) d="M2 6 H26" {}
                                }
                                span class="track-key-name" { (a.label) }
                                @if a.old {
                                    span class="track-key-old" { (t.old_note) }
                                }
                            }
                        }
                    }
                }
                @if let Some(map) = &self.map {
                    p class="track-credit" {
                        @if let Some(href) = &map.credit_href {
                            a href=(href) { (map.credit) }
                        } @else {
                            (map.credit)
                        }
                    }
                }
            }
        }
    }
}

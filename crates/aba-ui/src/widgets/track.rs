//! A plan view in metres around an origin, without a map (0.10.0).
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `live/track*`, which the maud twin
//! (`aba_kit::ui::GroundTrack`) matches, without the zoom buttons.
//!
//! [`GroundTrack`] draws a track, markers, a circle of doubt and range rings with
//! [`aba_core::track`]: north is up, a metre is as long both ways. It is drawn at the size it has,
//! so its texts keep their size, and it fits what it shows in round steps, so it stands still while
//! the track grows inside it.

use aba_core::chart::{coord, text_px};
use aba_core::track::{TRACK_SIZE, TrackSpec, ZOOM, track};
use leptos::html;
use leptos::prelude::*;

pub use aba_core::track::{Doubt, MarkerKind, TrackMarker};

use super::common::join_class;
use crate::icon::{Icon, icon as draw};
use crate::lang::{lang, texts};
use crate::util::{on_size, uid};

/// One of the two zoom buttons. At its end it is `aria-disabled` and keeps the focus.
fn zoom_button(zoom: RwSignal<i32>, step: i32) -> impl IntoView {
    let name = move || {
        let t = texts().live;
        if step > 0 { t.zoom_in } else { t.zoom_out }
    };
    let next = move || zoom.get() + step;
    view! {
        <button
            class="icon-btn"
            type="button"
            aria-label=name
            title=name
            aria-disabled=move || (!ZOOM.contains(&next())).then_some("true")
            on:click=move |_| zoom.update(|z| *z = (*z + step).clamp(*ZOOM.start(), *ZOOM.end()))
        >
            {draw(if step > 0 { Icon::Plus } else { Icon::Minus })}
        </button>
    }
}

/// A plan view around an origin: where something went, and what lies around it.
///
/// ```ignore
/// view! {
///     <GroundTrack
///         label="Ground track"
///         track=track // Signal<Vec<(f64, f64)>>: metres east and north of the origin
///         markers=vec![TrackMarker::new(MarkerKind::Target, 120.0, 80.0, "Landing point")]
///         doubt=Doubt { east: 110.0, north: 70.0, radius: 25.0 }
///         known=has_origin
///     />
/// }
/// ```
#[component]
pub fn GroundTrack(
    /// What it shows; it names the figure.
    #[prop(into)]
    label: Signal<String>,
    /// Metres east and north of the origin, the oldest first (up to about 2,000). A point that is
    /// not finite is a hole.
    #[prop(optional, into)]
    track: Signal<Vec<(f64, f64)>>,
    /// Named places; each [`MarkerKind`] has its own shape.
    #[prop(optional, into)]
    markers: Signal<Vec<TrackMarker>>,
    /// The circle something is in.
    #[prop(optional, into)]
    doubt: MaybeProp<Doubt>,
    /// The radii of the range rings in metres; round ones that fit the picture without it.
    #[prop(optional, into)]
    rings: MaybeProp<Vec<f64>>,
    /// The origin's name; "Origin" without it.
    #[prop(optional, into)]
    origin: MaybeProp<String>,
    /// Where the origin is, is known. While it is not there is no picture, only a sentence.
    #[prop(default = Signal::stored(true), into)]
    known: Signal<bool>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = uid("track");
    let (title_id, sum_id) = (format!("{id}-title"), format!("{id}-sum"));
    let size = RwSignal::new(TRACK_SIZE);
    let zoom = RwSignal::new(0);
    let plot = NodeRef::<html::Div>::new();
    on_size(plot, move |width, _| {
        if width > 0.0 && (width - size.get_untracked()).abs() >= 1.0 {
            size.set(width.round());
        }
    });
    let points = track;
    let geom = Memo::new(move |_| {
        points.with(|points| {
            markers.with(|markers| {
                let rings = rings.get();
                let origin = origin.get();
                self::track(&TrackSpec {
                    lang: lang(),
                    track: points,
                    markers,
                    doubt: doubt.get(),
                    rings: rings.as_deref(),
                    origin: origin.as_deref(),
                    known: known.get(),
                    zoom: zoom.get(),
                    size: size.get(),
                })
            })
        })
    });
    let empty = Memo::new(move |_| geom.with(|g| g.empty));
    let labelled = format!("{title_id} {sum_id}");

    let picture = move || {
        let g = geom.get();
        let label = |l: aba_core::track::PlotLabel, class: &'static str| {
            view! {
                <text class=class x=coord(l.x) y=coord(l.y) text-anchor=l.anchor>
                    {l.text}
                </text>
            }
        };
        let (ox, oy) = (coord(g.origin.0), coord(g.origin.1));
        let rings = g
            .rings
            .iter()
            .map(|r| {
                view! { <circle class="track-ring" cx=ox.clone() cy=oy.clone() r=coord(*r)></circle> }
            })
            .collect_view();
        let doubt = g.doubt.map(|(x, y, r)| {
            view! { <circle class="track-doubt" cx=coord(x) cy=coord(y) r=coord(r)></circle> }
        });
        let path = (!g.path.is_empty())
            .then(|| view! { <path class="track-path" d=g.path.clone()></path> });
        let cross = format!("M{ox} {oy} m-6 0 h12 m-6 -6 v12");
        let head = g.head.map(|(x, y)| {
            view! { <circle class="track-head" cx=coord(x) cy=coord(y) r="4"></circle> }
        });
        let markers = g
            .markers
            .iter()
            .map(|m| {
                view! {
                    <path
                        class=format!("track-marker {}", m.kind.class())
                        transform=format!("translate({} {})", coord(m.x), coord(m.y))
                        d=m.kind.path()
                    ></path>
                }
            })
            .collect_view();
        let ring_labels: Vec<_> = g
            .ring_labels
            .into_iter()
            .map(|l| label(l, "track-range"))
            .collect();
        let names: Vec<_> = (g.markers.into_iter().map(|m| m.label))
            .chain(g.origin_label)
            .map(|l| label(l, "track-name"))
            .collect();
        let size = g.size;
        let bar = g.scale.0;
        let north = format!("M{0} 6 l7 18 l-7 -5 l-7 5 Z", coord(size - 18.0),);
        // The bar's ends are upright strokes; its text stands over it.
        let scale = format!("M10 {0} v5 h{1} v-5", coord(size - 15.0), coord(bar),);
        let over = (10.0 + bar / 2.0).max(10.0 + text_px(&g.scale.1) * 0.6);
        view! {
            {rings}
            {doubt}
            {path}
            <path class="track-origin" d=cross></path>
            {markers}
            {head}
            {ring_labels}
            {names}
            <path class="track-north" d=north></path>
            <text class="track-name" x=coord(size - 18.0) y="38" text-anchor="middle">
                {texts().live.n}
            </text>
            <path class="track-scale" d=scale></path>
            <text class="track-name" x=coord(over) y=coord(size - 16.0) text-anchor="middle">
                {g.scale.1}
            </text>
        }
    };

    view! {
        <figure
            class=move || join_class("track", class.get())
            aria-labelledby=title_id.clone()
        >
            <figcaption class="track-title" id=title_id.clone()>
                {move || label.get()}
            </figcaption>
            <p class="sr-only" id=sum_id.clone()>
                {move || geom.with(|g| g.summary.clone())}
            </p>
            <div class="track-plot" node_ref=plot>
                {move || {
                    if empty.get() {
                        view! {
                            <p class="track-none" aria-hidden="true">
                                {texts().live.no_origin}
                            </p>
                        }
                            .into_any()
                    } else {
                        view! {
                            <svg
                                viewBox=move || geom.with(|g| g.view_box())
                                role="img"
                                aria-labelledby=labelled.clone()
                            >
                                {picture}
                            </svg>
                            <div class="track-zoom">
                                {zoom_button(zoom, 1)} {zoom_button(zoom, -1)}
                            </div>
                        }
                            .into_any()
                    }
                }}
            </div>
        </figure>
    }
}

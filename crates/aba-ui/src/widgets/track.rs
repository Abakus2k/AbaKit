//! A plan view in metres around an origin, with or without a map under it (0.10.0).
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `live/track*`, which the maud twin
//! (`aba_kit::ui::GroundTrack`) matches, without the zoom buttons.
//!
//! [`GroundTrack`] draws a track, markers, a circle of doubt and range rings with
//! [`aba_core::track`]: north is up, a metre is as long both ways. It is drawn at the size it has,
//! so its texts keep their size, and it fits what it shows in round steps, so it stands still while
//! the track grows inside it.
//!
//! With `map` the tiles of the app's own server lie under it ([`aba_core::tiles`]), and the plot is
//! moved: a finger or the mouse drags it, two fingers and Ctrl with the wheel zoom, as do the
//! buttons and the keys. A moved plot stands still until "Show everything" is pressed. A tile that
//! did not load is asked for again after a wait that doubles (at most a minute), and at once when
//! the browser is online again.
//!
//! Since 0.11.0 it also draws named areas (with a key under the plot), a cloud of dots, moving
//! marks and an arrow at the edge toward a marker outside the picture.

use aba_core::chart::{coord, text_px};
pub use aba_core::tiles::{GeoPoint, TileLayer};
use aba_core::track::{EdgeGeom, TRACK_SIZE, TrackSpec, TrackView, VIEW_SPAN, ZOOM, track};
use leptos::html;
use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

pub use aba_core::track::{AreaShape, AreaStroke, Doubt, MarkerKind, TrackArea, TrackMarker};

use super::common::{join_class, tool_button};
use crate::fingers::{Fingers, Point, Went};
use crate::icon::Icon;
use crate::lang::{lang, texts};
use crate::util::{after_cancellable, in_browser, on_size, throttled, uid};

/// The least time between two drawings for new points of the track.
const DRAW_MS: f64 = 200.0;

/// Asks for a tile's picture again: the same address, set anew.
fn ask_again(tile: &web_sys::Element) {
    if let Some(url) = tile.get_attribute("href") {
        let _ = tile.remove_attribute("href");
        let _ = tile.set_attribute("href", &url);
    }
}

/// How long a tile that had failed `tries` times before waits for its next one, in ms.
fn retry_wait(tries: u32) -> f64 {
    f64::from(1_u32 << tries.min(6)).min(60.0) * 1000.0
}

/// One of the two zoom buttons.
fn zoom_button(place: Place, step: i32) -> impl IntoView {
    let name = move || {
        let t = texts().live;
        if step > 0 { t.zoom_in } else { t.zoom_out }
    };
    let icon = if step > 0 { Icon::Plus } else { Icon::Minus };
    tool_button(
        icon,
        name,
        move || place.at_end(step),
        move || place.step(step),
    )
}

/// Which part of the ground is shown: the fitted picture and its zoom, or where a person moved
/// it to.
#[derive(Clone, Copy)]
struct Place {
    zoom: RwSignal<i32>,
    view: RwSignal<Option<TrackView>>,
}

impl Place {
    fn at_end(self, step: i32) -> bool {
        match self.view.get() {
            None => !ZOOM.contains(&(self.zoom.get() + step)),
            Some(view) if step > 0 => view.span <= *VIEW_SPAN.start(),
            Some(view) => view.span >= *VIEW_SPAN.end(),
        }
    }

    fn step(self, step: i32) {
        if self.view.with_untracked(Option::is_some) {
            self.view.update(|view| {
                *view = view.map(|v| v.zoomed(2f64.powi(step), (0.5, 0.5), 1.0));
            });
        } else {
            self.zoom
                .update(|z| *z = (*z + step).clamp(*ZOOM.start(), *ZOOM.end()));
        }
    }

    fn show_all(self) {
        self.view.set(None);
        self.zoom.set(0);
    }

    fn is_moved(self) -> bool {
        self.view.with(Option::is_some) || self.zoom.get() != 0
    }
}

/// How far an arrow key moves the plot, as a part of its side.
const KEY_MOVE: f64 = 0.2;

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
///         map=TileLayer::new("/tiles/{z}/{x}/{y}.png", GeoPoint::new(48.0, 11.0), "Data: ...")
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
    /// Named areas (the first six that can be drawn), with a key under the plot. They count for
    /// the fitted picture.
    #[prop(optional, into)]
    areas: Signal<Vec<TrackArea>>,
    /// A cloud of places without names (the first 300), drawn as one path. They count for the
    /// fitted picture.
    #[prop(optional, into)]
    dots: Signal<Vec<(f64, f64)>>,
    /// The radii of the range rings in metres; round ones that fit the picture without it.
    #[prop(optional, into)]
    rings: MaybeProp<Vec<f64>>,
    /// The origin's name; "Origin" without it.
    #[prop(optional, into)]
    origin: MaybeProp<String>,
    /// Where the origin is, is known. While it is not there is no picture, only a sentence.
    #[prop(default = Signal::stored(true), into)]
    known: Signal<bool>,
    /// Map tiles of the app's own server under the plot, with the credit of their data. With them
    /// the plot can be moved. A tile that is missing leaves the plain ground.
    #[prop(optional, into)]
    map: MaybeProp<TileLayer>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = uid("track");
    let (title_id, sum_id) = (format!("{id}-title"), format!("{id}-sum"));
    let size = RwSignal::new(TRACK_SIZE);
    let place = Place {
        zoom: RwSignal::new(0),
        view: RwSignal::new(None),
    };
    let plot = NodeRef::<html::Div>::new();
    on_size(plot, move |_, _| {
        // The plot's own px, which a page that is shown larger (CSS `zoom`) does not change.
        let width = plot
            .get_untracked()
            .map_or(0.0, |el| f64::from(el.client_width()));
        if width > 0.0 && (width - size.get_untracked()).abs() >= 1.0 {
            size.set(width);
        }
    });
    let points = track;
    // A feed faster than anyone can look does not draw the whole plot anew for each point.
    let redraw = throttled(DRAW_MS, move || points.with(|_| ()));
    let geom = Memo::new(move |_| {
        redraw.track();
        points.with_untracked(|points| {
            markers.with(|markers| {
                areas.with(|areas| {
                    dots.with(|dots| {
                        let rings = rings.get();
                        let origin = origin.get();
                        let map = map.get();
                        self::track(&TrackSpec {
                            lang: lang(),
                            track: points,
                            markers,
                            doubt: doubt.get(),
                            areas,
                            dots,
                            rings: rings.as_deref(),
                            origin: origin.as_deref(),
                            known: known.get(),
                            zoom: place.zoom.get(),
                            view: place.view.get().filter(|_| map.is_some()),
                            map: map.as_ref(),
                            size: size.get(),
                        })
                    })
                })
            })
        })
    });
    // The areas as the key names them; it is not built again for every new point.
    let named = Memo::new(move |_| {
        geom.with(|g| {
            g.areas
                .iter()
                .map(|a| (a.label.clone(), a.stroke, a.old))
                .collect::<Vec<_>>()
        })
    });
    let empty = Memo::new(move |_| geom.with(|g| g.empty));
    let labelled = format!("{title_id} {sum_id}");
    let has_map = Memo::new(move |_| map.with(Option::is_some));
    let keys_id = format!("{id}-keys");

    // ---- moving it (with a map only) ----
    let fingers = StoredValue::new(Fingers::default());
    let held = RwSignal::new(false);
    // The plot can go away under a finger that is down (the origin got lost), and no `pointerup`
    // comes then: the fingers are forgotten with it.
    Effect::new(move |_| {
        if empty.get() {
            fingers.set_value(Fingers::default());
            held.set(false);
        }
    });
    // Back online: the tiles that did not load are asked for at once.
    if in_browser() {
        let online = window_event_listener_untyped("online", move |_| {
            let Some(Ok(failed)) = plot
                .get_untracked()
                .map(|el| el.query_selector_all("image[data-failed]"))
            else {
                return;
            };
            for k in 0..failed.length() {
                if let Some(tile) = failed
                    .get(k)
                    .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
                {
                    ask_again(&tile);
                }
            }
        });
        on_cleanup(move || online.remove());
    }
    let change = move |f: &dyn Fn(TrackView, f64) -> TrackView| {
        let now = geom.with_untracked(|g| g.view);
        let size = size.get_untracked();
        place.view.set(Some(f(now, size)));
    };
    // A point of the window in the plot's own px.
    let point = move |ev: &web_sys::MouseEvent| -> Point {
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        plot.get_untracked().map_or((x, y), |el| {
            let area = el.get_bounding_client_rect();
            let scale = size.get_untracked() / area.width().max(1.0);
            ((x - area.left()) * scale, (y - area.top()) * scale)
        })
    };
    let down = move |ev: web_sys::PointerEvent| {
        if !has_map.get_untracked() || ev.button() != 0 {
            return;
        }
        if let Some(svg) = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        {
            let _ = svg.set_pointer_capture(ev.pointer_id());
        }
        fingers.update_value(|f| f.down(ev.pointer_id(), point(&ev)));
        held.set(true);
    };
    let moved = move |ev: web_sys::PointerEvent| {
        let went = fingers.try_update_value(|f| f.moved(ev.pointer_id(), point(&ev)));
        match went.flatten() {
            Some(Went::One(from, to)) => {
                change(&|v, size| v.moved(to.0 - from.0, to.1 - from.1, size));
            }
            Some(Went::Two(from, to)) => change(&|v, size| v.pinched(from, to, size)),
            None => {}
        }
    };
    let up = move |ev: web_sys::PointerEvent| {
        fingers.update_value(|f| f.up(ev.pointer_id()));
        held.set(fingers.with_value(|f| !f.is_empty()));
    };
    let wheel = move |ev: web_sys::WheelEvent| {
        // Without Ctrl the wheel scrolls the page; a pinch on a touch pad comes with it.
        if has_map.get_untracked() && ev.ctrl_key() {
            ev.prevent_default();
            let at = point(&ev);
            let factor = (-ev.delta_y() * 0.004).clamp(-0.7, 0.7).exp();
            change(&|v, size| v.zoomed(factor, at, size));
        }
    };
    let key = move |ev: web_sys::KeyboardEvent| {
        if !has_map.get_untracked() || ev.ctrl_key() || ev.alt_key() || ev.meta_key() {
            return;
        }
        let pan = |x: f64, y: f64| {
            change(&|v, size| v.moved(x * KEY_MOVE * size, y * KEY_MOVE * size, size));
        };
        match ev.key().as_str() {
            "ArrowLeft" => pan(1.0, 0.0),
            "ArrowRight" => pan(-1.0, 0.0),
            "ArrowUp" => pan(0.0, 1.0),
            "ArrowDown" => pan(0.0, -1.0),
            "+" | "=" => place.step(1),
            "-" => place.step(-1),
            "0" => place.show_all(),
            _ => return,
        }
        ev.prevent_default();
    };

    // A tile keeps its element while the plot moves: only a new one is loaded.
    let tiles = move || {
        view! {
            <g class="track-map">
                <For
                    each=move || geom.with(|g| g.tiles.clone())
                    key=|tile| (tile.z, tile.x, tile.y, tile.url.clone())
                    children=move |tile| {
                        let key = (tile.z, tile.x, tile.y);
                        let now = Memo::new(move |_| {
                            geom.with(|g| {
                                g.tiles
                                    .iter()
                                    .find(|t| (t.z, t.x, t.y) == key)
                                    .map_or((0.0, 0.0, 0.0, 0.0), |t| (t.left, t.top, t.width, t.height))
                            })
                        });
                        // A tile that did not load is asked for again, each time after a longer wait.
                        let tries = StoredValue::new(0_u32);
                        let waiting = StoredValue::new(None::<TimeoutHandle>);
                        let stop = move || {
                            if let Some(timer) = waiting.try_update_value(Option::take).flatten() {
                                timer.clear();
                            }
                        };
                        on_cleanup(stop);
                        let failed = move |target: Option<web_sys::EventTarget>| {
                            let Some(tile) = target.and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                            else {
                                return;
                            };
                            stop();
                            let _ = tile.set_attribute("data-failed", "");
                            let wait = retry_wait(tries.get_value());
                            tries.update_value(|n| *n = n.saturating_add(1));
                            waiting.set_value(after_cancellable(wait, move || ask_again(&tile)));
                        };
                        let loaded = move |target: Option<web_sys::EventTarget>| {
                            stop();
                            tries.set_value(0);
                            if let Some(tile) = target.and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                            {
                                let _ = tile.remove_attribute("data-failed");
                            }
                        };
                        view! {
                            <image
                                class="track-tile"
                                href=tile.url
                                x=move || coord(now.get().0)
                                y=move || coord(now.get().1)
                                width=move || coord(now.get().2)
                                height=move || coord(now.get().3)
                                preserveAspectRatio="none"
                                on:error=move |ev| failed(ev.target())
                                on:load=move |ev| loaded(ev.target())
                            ></image>
                        }
                    }
                />
            </g>
        }
    };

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
        let areas = g
            .areas
            .iter()
            .map(|a| view! { <path class=a.class() d=a.d.clone()></path> })
            .collect_view();
        let dots = (!g.dots.is_empty())
            .then(|| view! { <path class="track-dots" d=g.dots.clone()></path> });
        let cross = format!("M{ox} {oy} m-6 0 h12 m-6 -6 v12");
        let head = g.head.map(|(x, y)| {
            view! { <circle class="track-head" cx=coord(x) cy=coord(y) r="4"></circle> }
        });
        let markers = g
            .markers
            .iter()
            .map(|m| {
                view! { <path class=m.class() transform=m.transform() d=m.path()></path> }
            })
            .collect_view();
        let edges = g
            .edges
            .iter()
            .map(|e| {
                view! { <path class=e.class() transform=e.transform() d=EdgeGeom::PATH></path> }
            })
            .collect_view();
        let ring_labels: Vec<_> = g
            .ring_labels
            .into_iter()
            .map(|l| label(l, "track-range"))
            .collect();
        let name_of = |old: bool| if old { "track-name old" } else { "track-name" };
        let names: Vec<_> = (g.markers.into_iter())
            .filter_map(|m| m.label.map(|l| label(l, name_of(m.old))))
            .chain(g.origin_label.map(|l| label(l, "track-name")))
            .chain((g.edges.into_iter()).filter_map(|e| e.label.map(|l| label(l, name_of(e.old)))))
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
            {dots}
            {areas}
            {path}
            <path class="track-origin" d=cross></path>
            {markers}
            {edges}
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

    let area_key = move || {
        let areas = named.get();
        (!areas.is_empty()).then(|| {
            let items = areas
                .into_iter()
                .map(|(name, stroke, old)| {
                    view! {
                        <li class=if old { "track-key-item old" } else { "track-key-item" }>
                            <svg class="track-key-sample" viewBox="0 0 28 12" aria-hidden="true">
                                <path
                                    class=format!("track-area {}", stroke.class())
                                    d="M2 6 H26"
                                ></path>
                            </svg>
                            <span class="track-key-name">{name}</span>
                            {old
                                .then(|| {
                                    view! {
                                        <span class="track-key-old">{texts().live.old_note}</span>
                                    }
                                })}
                        </li>
                    }
                })
                .collect_view();
            view! { <ul class="track-key">{items}</ul> }
        })
    };

    let credit_keys_id = keys_id.clone();
    let figure_title = title_id.clone();
    view! {
        <figure
            class=move || join_class("track", class.get())
            aria-labelledby=figure_title.clone()
        >
            <figcaption class="track-title" id=figure_title.clone()>
                {move || label.get()}
            </figcaption>
            <p class="sr-only" id=sum_id.clone()>
                {move || geom.with(|g| g.summary.clone())}
            </p>
            <div
                class=move || {
                    match (has_map.get(), held.get()) {
                        (false, _) => "track-plot",
                        (true, false) => "track-plot map",
                        (true, true) => "track-plot map held",
                    }
                }
                node_ref=plot
                role=move || has_map.get().then_some("group")
                tabindex=move || has_map.get().then_some("0")
                aria-labelledby=move || has_map.get().then(|| title_id.clone())
                aria-describedby=move || has_map.get().then(|| keys_id.clone())
                on:keydown=key
            >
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
                                on:pointerdown=down
                                on:pointermove=moved
                                on:pointerup=up
                                on:pointercancel=up
                                on:wheel=wheel
                                on:dragstart=move |ev| ev.prevent_default()
                            >
                                {move || has_map.get().then(tiles)}
                                {picture}
                            </svg>
                            <div class="track-zoom">
                                {move || {
                                    has_map
                                        .get()
                                        .then(|| {
                                            tool_button(
                                                Icon::Maximize,
                                                || texts().live.show_all,
                                                move || !place.is_moved(),
                                                move || place.show_all(),
                                            )
                                        })
                                }}
                                {zoom_button(place, 1)} {zoom_button(place, -1)}
                            </div>
                        }
                            .into_any()
                    }
                }}
            </div>
            {area_key}
            {move || {
                map.get()
                    .map(|map| {
                        let credit = match map.credit_href {
                            Some(href) => view! { <a href=href>{map.credit}</a> }.into_any(),
                            None => map.credit.into_any(),
                        };
                        view! {
                            <p class="track-credit">{credit}</p>
                            <p class="sr-only" id=credit_keys_id.clone()>
                                {texts().live.map_keys}
                            </p>
                        }
                    })
            }}
        </figure>
    }
}

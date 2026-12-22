//! The gallery pages of what 0.11.0 adds to the ground track: named areas, a cloud of dots, moving
//! marks, arrows at the edge and tiles that are asked for again. All places are invented.
//! `pages(area)` returns the pages this file adds to `area`; `mod.rs` appends them.

use std::time::Duration;

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    let page = |slug, title, about, view| PageDef {
        slug,
        title,
        about,
        frame: Frame::Gallery,
        view,
    };
    match area {
        Area::Data => vec![
            page(
                "ground-track-areas",
                "Ground track: areas, dots and moving marks",
                "0.11.0: named areas with a key, a cloud of dots, moving marks with and without a course, arrows toward what is outside.",
                areas_and_marks as fn() -> AnyView,
            ),
            page(
                "ground-track-map-marks",
                "Ground track: areas and marks on a map",
                "0.11.0: the same on map tiles, moved by hand, and a plot that loses its origin.",
                on_a_map,
            ),
            page(
                "ground-track-retry",
                "Ground track: a tile that failed",
                "0.11.0: tiles that did not load are asked for again.",
                retry,
            ),
        ],
        _ => Vec::new(),
    }
}

/// An invented cloud of `n` places around (`east`, `north`).
fn cloud(n: u32, east: f64, north: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            let k = f64::from(k);
            let (r, a) = (k.sqrt() * 8.0, k * 2.399_96);
            (east + r * a.cos(), north + r * a.sin() * 0.6)
        })
        .collect()
}

fn ellipse(east: f64, north: f64, half_a: f64, half_b: f64) -> AreaShape {
    AreaShape::Ellipse {
        east,
        north,
        half_a,
        half_b,
        direction: 60.0,
    }
}

fn four_areas() -> Vec<TrackArea> {
    vec![
        TrackArea::new(ellipse(320.0, 210.0, 90.0, 55.0), "Likely"),
        TrackArea::new(ellipse(320.0, 210.0, 190.0, 110.0), "Possible").stroke(AreaStroke::Thin),
        TrackArea::new(
            AreaShape::Polygon(vec![
                (-220.0, 60.0),
                (-80.0, 90.0),
                (-90.0, 240.0),
                (-240.0, 210.0),
            ]),
            "North field",
        )
        .stroke(AreaStroke::Dashed),
        TrackArea::new(ellipse(120.0, -130.0, 120.0, 60.0), "Early estimate")
            .stroke(AreaStroke::Dashed)
            .old(true),
    ]
}

/// Invented craft around the place: two near each other, one without a course, one with old
/// news and three far outside.
fn traffic() -> Vec<TrackMarker> {
    let moving =
        |east, north, label: &str| TrackMarker::new(MarkerKind::Moving, east, north, label);
    vec![
        moving(-150.0, -150.0, "AB-1").course(70.0),
        moving(-142.0, -146.0, "AB-2").course(75.0),
        moving(200.0, -60.0, "Glider"),
        moving(-260.0, -20.0, "AB-3").course(200.0).old(true),
        moving(150.0, 4200.0, "CD 420").course(180.0).outside_fit(),
        moving(6200.0, -900.0, "Balloon").outside_fit(),
        moving(-9000.0, -9000.0, "AB-4")
            .course(45.0)
            .old(true)
            .outside_fit(),
    ]
}

fn areas_and_marks() -> AnyView {
    let dots = RwSignal::new(cloud(40, 320.0, 210.0));
    let areas = RwSignal::new(four_areas()[..1].to_vec());
    let button = |id: &'static str, label: &'static str, act: Callback<()>| {
        view! { <Button id=id label=label on_click=act /> }
    };
    view! {
        {state("track-fed", fed())}
        {state(
            "track-areas",
            view! {
                <GroundTrack
                    label="Search areas"
                    areas=four_areas()
                    dots=cloud(320, 320.0, 210.0)
                    markers=vec![TrackMarker::new(MarkerKind::Target, 320.0, 210.0, "Middle")]
                    track=vec![(0.0, 0.0), (60.0, 90.0), (170.0, 170.0)]
                    origin="Base"
                />
            },
        )}
        {state(
            "track-moving",
            view! {
                <GroundTrack
                    label="Traffic"
                    markers=traffic()
                    doubt=Doubt { east: 0.0, north: 0.0, radius: 100.0 }
                    origin="Base"
                />
            },
        )}
        {state(
            "track-areas-narrow",
            view! {
                <div style:width="280px">
                    <GroundTrack
                        label="280 px wide, with a long name of an area"
                        areas=vec![
                            TrackArea::new(
                                ellipse(100.0, 100.0, 80.0, 40.0),
                                "An area with a name that is longer than a line of the key",
                            ),
                        ]
                        markers=traffic()
                    />
                </div>
            },
        )}
        {state(
            "track-areas-live",
            view! {
                <GroundTrack label="It changes" areas=areas dots=dots />
                <div class="btn-row">
                    {button(
                        "more-dots",
                        "More dots",
                        Callback::new(move |()| dots.set(cloud(500, 320.0, 210.0))),
                    )}
                    {button(
                        "all-areas",
                        "All areas",
                        Callback::new(move |()| {
                            let mut seven = four_areas();
                            seven.extend(four_areas());
                            areas.set(seven);
                        }),
                    )}
                    {button("no-areas", "No areas", Callback::new(move |()| areas.set(Vec::new())))}
                </div>
            },
        )}
    }
    .into_any()
}

fn on_a_map() -> AnyView {
    let place = GeoPoint::new(48.0, 11.0);
    let known = RwSignal::new(true);
    let toggle = Callback::new(move |()| known.update(|k| *k = !*k));
    view! {
        {state(
            "track-map-marks",
            view! {
                <GroundTrack
                    label="On a map"
                    areas=four_areas()
                    dots=cloud(60, 320.0, 210.0)
                    markers=traffic()
                    origin="Base"
                    known=known
                    map=TileLayer::new("/tiles/{z}/{x}/{y}", place, "Map: drawn by the test server")
                />
                <Button id="known" label="Lose or find the origin" on_click=toggle />
            },
        )}
    }
    .into_any()
}

/// A track that gets forty points within half a second when asked.
fn fed() -> impl IntoView {
    let points = RwSignal::new(vec![(0.0, 0.0)]);
    let feed = move |_| {
        for k in 1..=40_u32 {
            set_timeout(
                move || points.update(|p| p.push((f64::from(k) * 5.0, f64::from(k) * 3.0))),
                Duration::from_millis(u64::from(k) * 12),
            );
        }
    };
    view! {
        <Button id="feed-track" label="Feed the track" on_click=Callback::new(feed) />
        <p id="fed-points" data-points=move || points.with(Vec::len)>"A track that grows fast."</p>
        <GroundTrack label="A fast feed" track=points />
    }
}

fn retry() -> AnyView {
    // The test server answers the first three requests for each of these tiles with nothing.
    view! {
        {state(
            "track-retry",
            view! {
                <GroundTrack
                    label="Tiles that fail three times"
                    track=vec![(0.0, 0.0), (50.0, 40.0)]
                    map=TileLayer::new(
                        "/tiles/flaky/3/{z}/{x}/{y}",
                        GeoPoint::new(48.0, 11.0),
                        "Map: drawn by the test server",
                    )
                />
            },
        )}
    }
    .into_any()
}

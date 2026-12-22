//! The maud gallery's page of what 0.11.0 adds to the ground track, served at `/maud/<slug>`. The
//! states have the names of the Leptos page (`/data/ground-track-areas`), so a test can open both
//! and compare what they draw. All places are invented.
//!
//! | Page | Twins (0.11.0) |
//! |---|---|
//! | `/maud/v0110-track` | `GroundTrack` with areas, dots, moving marks and arrows at the edge |

use aba_kit::ui::{AreaShape, AreaStroke, GroundTrack, MarkerKind, TrackArea, TrackMarker};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0110-track",
    title: "Ground track: areas, dots, moving marks",
    about: "0.11.0: the maud twin of the ground track's areas with their key, the cloud of dots and the moving marks.",
    body: track_page,
}];

fn ellipse(east: f64, north: f64, half_a: f64, half_b: f64) -> AreaShape {
    AreaShape::Ellipse {
        east,
        north,
        half_a,
        half_b,
        direction: 60.0,
    }
}

fn four_areas() -> [TrackArea; 4] {
    [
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

fn track_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let moving =
        |east, north, label: &str| TrackMarker::new(MarkerKind::Moving, east, north, label);
    let cloud: Vec<(f64, f64)> = (0..320)
        .map(|k| {
            let k = f64::from(k);
            let (r, a) = (k.sqrt() * 8.0, k * 2.399_96);
            (320.0 + r * a.cos(), 210.0 + r * a.sin() * 0.6)
        })
        .collect();
    let path = [(0.0, 0.0), (60.0, 90.0), (170.0, 170.0)];
    let mut areas = GroundTrack::new(lang, "Search areas", &path)
        .marker(TrackMarker::new(MarkerKind::Target, 320.0, 210.0, "Middle"))
        .dots(cloud)
        .origin("Base");
    for area in four_areas() {
        areas = areas.area(area);
    }
    let mut traffic = GroundTrack::new(lang, "Traffic", &[]).origin("Base");
    for marker in [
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
    ] {
        traffic = traffic.marker(marker);
    }
    html! {
        (state("track-areas", areas.render()))
        (state("track-moving", traffic.render()))
    }
}

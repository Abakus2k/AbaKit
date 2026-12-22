//! The maud gallery's page of the live drawings of 0.10.0, served at `/maud/live-charts`. The
//! states have the names of the Leptos pages, so a test can open both and compare what they draw.

use aba_kit::ui::chart_spec::{Dash, LiveLimit, LiveLine, LiveMark, LiveSpec, Slot};
use aba_kit::ui::{BearingPointer, Doubt, GroundTrack, LiveChart, MarkerKind, TrackMarker};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "live-charts",
    title: "Live drawings",
    about: "0.10.0: the maud twins of LiveChart, GroundTrack and BearingPointer, as they were when the page was rendered.",
    body: page,
}];

fn page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let feed = |f: fn(f64) -> f64| -> Vec<(f64, f64)> {
        (0..900)
            .map(|k| f64::from(k) / 10.0)
            .filter(|x| !(30.0..42.0).contains(x))
            .map(|x| (x, f(x)))
            .collect()
    };
    let (tank, model) = (feed(|x| 90.0 - x), feed(|x| 88.0 - x * 0.98));
    let lines = [
        LiveLine {
            label: "Tank",
            slot: Slot(1),
            dash: Dash::Solid,
            points: &tank,
        },
        LiveLine {
            label: "Model",
            slot: Slot(2),
            dash: Dash::Dashed,
            points: &model,
        },
    ];
    let spec = LiveSpec {
        unit: "kPa".into(),
        marks: vec![
            LiveMark::new(12.0, "Start"),
            LiveMark::new(14.0, "Full flow"),
        ],
        limits: vec![LiveLimit::new(95.0, "Highest allowed")],
        ..LiveSpec::new(lang)
    };
    let empty = LiveSpec::new(lang);
    html! {
        (state("live-chart-gaps", LiveChart::new("Pressure", &spec, &lines).render()))
        (state("live-chart-empty", LiveChart::new("Nothing yet", &empty, &[]).render()))
        (state("ground-track", GroundTrack::new(lang, "Ground track", &[(0.0, 0.0), (30.0, 80.0), (120.0, 90.0)])
            .marker(TrackMarker::new(MarkerKind::Target, 160.0, 60.0, "Landing point"))
            .marker(TrackMarker::new(MarkerKind::Place, -60.0, 20.0, "Tower"))
            .doubt(Doubt { east: 150.0, north: 60.0, radius: 30.0 }).render()))
        (state("ground-track-none", GroundTrack::new(lang, "No position", &[]).known(false).render()))
        (state("bearing", BearingPointer::new(lang, "Landing point", Some(42.0))
            .from("from this phone").distance(380.0).render()))
        (state("bearing-states", html! {
            (BearingPointer::new(lang, "Arrived", Some(42.0)).distance(3.0).arrive_within(5.0))
            (BearingPointer::new(lang, "Without a target", None))
            (BearingPointer::new(lang, "Without a position", Some(42.0)).position_known(false))
        }))
    }
}

//! The gallery pages of the live drawings of 0.10.0: the live chart, the ground track and the
//! bearing pointer. The feeds are invented: sines and a spiral over the time since the page opened.
//! `pages(area)` returns the pages this file adds to `area`; `mod.rs` appends them.

use std::time::Duration;

use aba_ui::geometry::Dash;
use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![
            PageDef {
                slug: "live-chart",
                title: "Live chart",
                about: "0.10.0: up to three series over seconds that grow while they are shown, with marks, limits, gaps and a pause.",
                frame: Frame::Gallery,
                view: live_chart,
            },
            PageDef {
                slug: "live-chart-long",
                title: "Live chart after a quarter of an hour",
                about: "0.10.0: three series of 9,000 points each that grow by ten points a second; the page the speed is measured on.",
                frame: Frame::Gallery,
                view: live_chart_long,
            },
            PageDef {
                slug: "ground-track",
                title: "Ground track",
                about: "0.10.0: a plan view in metres around an origin: a track, markers, a circle of doubt, range rings, a scale and zoom.",
                frame: Frame::Gallery,
                view: ground_track,
            },
            PageDef {
                slug: "bearing",
                title: "Bearing pointer",
                about: "0.10.0: an arrow along a bearing with a compass word and the distance; it turns the short way round.",
                frame: Frame::Gallery,
                view: bearing,
            },
        ],
        _ => Vec::new(),
    }
}

/// Runs `step` with 1, 2, 3, ... every `ms` while the page is open.
fn every(ms: u64, step: impl Fn(u32) + 'static) {
    let count = StoredValue::new(0_u32);
    if let Ok(timer) = set_interval_with_handle(
        move || {
            if let Some(n) = count.try_update_value(|n| {
                *n += 1;
                *n
            }) {
                step(n);
            }
        },
        Duration::from_millis(ms),
    ) {
        on_cleanup(move || timer.clear());
    }
}

// ---- live chart -------------------------------------------------------------------------------

/// An invented height at a second, and the estimate of it.
fn height(x: f64) -> (f64, f64) {
    let y = (x * 0.13).sin().mul_add(40.0, 60.0) + (x * 1.9).sin() * 4.0;
    (y, (x * 0.13 - 0.12).sin().mul_add(42.0, 60.0))
}

/// The points of one series from 0 to `n` tenths of a second.
fn feed(n: u32, value: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| f64::from(k) / 10.0)
        .map(|x| (x, value(x)))
        .collect()
}

fn live_chart() -> AnyView {
    let start = 450;
    let measured = RwSignal::new(feed(start, |x| height(x).0));
    let estimate = RwSignal::new(feed(start, |x| height(x).1));
    every(100, move |n| {
        let x = f64::from(start + n - 1) / 10.0;
        let (y, e) = height(x);
        measured.update(|p| p.push((x, y)));
        estimate.update(|p| p.push((x, e)));
    });
    let still = |f: fn(f64) -> f64| {
        let mut points = feed(900, f);
        points.retain(|(x, _)| !(30.0..42.0).contains(x));
        points
    };
    let empty: Vec<(f64, f64)> = Vec::new();
    view! {
        {state(
            "live-chart",
            view! {
                <p data-points=move || measured.with(Vec::len).to_string()>"Ten points a second."</p>
                <LiveChart
                    title="Height"
                    unit="m"
                    window=60.0
                    series=vec![
                        LiveSeries::new("Measured", measured),
                        LiveSeries::new("Estimate", estimate).dash(Dash::Dashed),
                    ]
                    marks=vec![LiveMark::new(12.0, "Start"), LiveMark::new(48.0, "Valve open")]
                    limits=vec![LiveLimit::new(110.0, "Limit")]
                />
                <p id="under-chart">"Text under the chart, which stays where it is."</p>
            },
        )}
        {state(
            "live-chart-gaps",
            view! {
                <LiveChart
                    title="Three series with a hole and marks close to each other"
                    unit="kPa"
                    digits=0
                    height=260.0
                    pause_button=false
                    series=vec![
                        LiveSeries::new("Tank", still(|x| 90.0 - x)),
                        LiveSeries::new("Line", still(|x| 20.0 + x * 0.5)),
                        LiveSeries::new("Model", still(|x| 88.0 - x * 0.98)).dash(Dash::Dashed),
                    ]
                    marks=vec![
                        LiveMark::new(10.0, "Armed"),
                        LiveMark::new(12.0, "Start"),
                        LiveMark::new(14.0, "Full flow"),
                        LiveMark::new(89.0, "Cut-off"),
                    ]
                    limits=vec![LiveLimit::new(0.0, "Empty"), LiveLimit::new(95.0, "Highest allowed")]
                />
            },
        )}
        {state(
            "live-chart-paused",
            view! {
                <LiveChart
                    title="Paused"
                    unit="m"
                    window=30.0
                    paused=RwSignal::new(true)
                    series=vec![LiveSeries::new("Measured", measured)]
                />
            },
        )}
        {state(
            "live-chart-empty",
            view! { <LiveChart title="Nothing yet" series=vec![LiveSeries::new("Measured", empty)] /> },
        )}
    }
    .into_any()
}

fn live_chart_long() -> AnyView {
    let start = 9000;
    let line = |shift: f64| {
        let value = move |x: f64| {
            (x * 0.05 + shift).sin().mul_add(40.0, 60.0 + shift * 10.0) + (x * 7.3).sin() * 6.0
        };
        let points = RwSignal::new(feed(start, value));
        (points, value)
    };
    let lines = [line(0.0), line(1.0), line(2.0)];
    every(100, move |n| {
        let x = f64::from(start + n - 1) / 10.0;
        for (points, value) in lines {
            points.update(|p| p.push((x, value(x))));
        }
    });
    let series: Vec<_> = lines
        .iter()
        .zip(["First", "Second", "Third"])
        .map(|((points, _), name)| LiveSeries::new(name, *points))
        .collect();
    view! {
        {state(
            "live-chart-long",
            view! {
                <p data-points=move || lines[0].0.with(Vec::len).to_string()>"Ten points a second."</p>
                <LiveChart
                    title="Since the start"
                    unit="m"
                    series=series
                />
            },
        )}
    }
    .into_any()
}

// ---- ground track -----------------------------------------------------------------------------

/// A place on an invented spiral after `n` steps, in metres east and north.
fn spiral(n: u32) -> (f64, f64) {
    let a = f64::from(n) / 40.0;
    (a * 9.0 * a.sin(), a * 7.0 * a.cos() + a * 4.0)
}

fn ground_track() -> AnyView {
    let growing = RwSignal::new((0..60).map(spiral).collect::<Vec<_>>());
    every(1000, move |n| growing.update(|p| p.push(spiral(59 + n))));
    let long: Vec<_> = (0..2000).map(spiral).collect();
    let end = spiral(1999);
    let places = vec![
        TrackMarker::new(MarkerKind::Target, 420.0, 260.0, "Landing point"),
        TrackMarker::new(MarkerKind::Position, end.0, end.1, "Now"),
        TrackMarker::new(MarkerKind::Place, -260.0, -40.0, "Tower"),
    ];
    view! {
        {state(
            "ground-track",
            view! {
                <GroundTrack
                    label="Ground track"
                    track=long
                    markers=places
                    doubt=Doubt { east: 400.0, north: 230.0, radius: 90.0 }
                    origin="Base"
                />
            },
        )}
        {state(
            "ground-track-live",
            view! {
                <p data-points=move || growing.with(Vec::len).to_string()>"One point a second."</p>
                <GroundTrack label="It grows" track=growing />
            },
        )}
        {state(
            "ground-track-narrow",
            view! {
                <div style:width="280px">
                    <GroundTrack
                        label="280 px wide"
                        track=vec![(0.0, 0.0), (12.0, 30.0), (40.0, 35.0)]
                        markers=vec![
                            TrackMarker::new(MarkerKind::Target, 60.0, 20.0, "Goal"),
                            TrackMarker::new(MarkerKind::Place, 58.0, 24.0, "Gate"),
                        ]
                        rings=vec![25.0, 50.0]
                    />
                </div>
            },
        )}
        {state("ground-track-origin", view! { <GroundTrack label="Only the origin" /> })}
        {state("ground-track-none", view! { <GroundTrack label="No position" known=false /> })}
    }
    .into_any()
}

// ---- bearing pointer --------------------------------------------------------------------------

fn bearing() -> AnyView {
    let to = RwSignal::new(Some(350.0));
    let looks = RwSignal::new(None::<f64>);
    let far = RwSignal::new(380.0);
    let known = RwSignal::new(true);
    let button = |id: &'static str, label: &'static str, act: Callback<()>| {
        view! { <Button id=id label=label on_click=act /> }
    };
    view! {
        {state(
            "bearing",
            view! {
                <BearingPointer
                    label="Landing point"
                    from="from this phone"
                    bearing=42.0
                    distance=380.0
                />
            },
        )}
        {state(
            "bearing-heading",
            view! {
                <BearingPointer label="Landing point" bearing=42.0 heading=100.0 distance=1234.0 />
                <div style:width="280px">
                    <BearingPointer
                        label="280 px wide, with a long name of the target"
                        from="from the tower"
                        bearing=225.0
                        distance=12.5
                        unit="nmi"
                        digits=1
                    />
                </div>
            },
        )}
        {state(
            "bearing-states",
            view! {
                <BearingPointer label="Arrived" bearing=42.0 distance=3.0 arrive_within=5.0 />
                <BearingPointer label="Without a target" />
                <BearingPointer label="Without a position" bearing=42.0 position_known=false />
            },
        )}
        {state(
            "bearing-live",
            view! {
                <BearingPointer
                    label="Target"
                    bearing=to
                    heading=looks
                    distance=far
                    arrive_within=5.0
                    position_known=known
                    announce=true
                />
                <div class="btn-row">
                    {button("to-10", "Bearing 10°", Callback::new(move |()| to.set(Some(10.0))))}
                    {button("to-350", "Bearing 350°", Callback::new(move |()| to.set(Some(350.0))))}
                    {button("look-90", "Look east", Callback::new(move |()| looks.set(Some(90.0))))}
                    {button("arrive", "Arrive", Callback::new(move |()| far.set(2.0)))}
                    {button("lose", "Lose the position", Callback::new(move |()| known.set(false)))}
                </div>
            },
        )}
    }
    .into_any()
}

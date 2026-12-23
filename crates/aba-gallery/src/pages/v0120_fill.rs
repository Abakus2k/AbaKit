//! The gallery page of what 0.12.0 added to the live chart: a chart that fills its box, one without
//! its title and legend, and plots as low as 40 px. The values are invented; the buttons feed
//! them. `pages(area)` returns the pages this file adds to `area`; `mod.rs` appends them.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![PageDef {
            slug: "live-chart-fill",
            title: "Live chart: in a box of its own",
            about: "0.12.0: a chart that fills its box, one without title and legend, a low plot, a cursor on a filled chart.",
            frame: Frame::Gallery,
            view: fill,
        }],
        _ => Vec::new(),
    }
}

/// The points of the three series: the buttons above set them.
#[derive(Clone, Copy)]
struct Feed {
    series: [RwSignal<Vec<(f64, f64)>>; 3],
    paused: RwSignal<bool>,
}

impl Feed {
    fn new() -> Feed {
        Feed {
            series: [
                RwSignal::new(Vec::new()),
                RwSignal::new(Vec::new()),
                RwSignal::new(Vec::new()),
            ],
            paused: RwSignal::new(false),
        }
    }

    /// `count` points a series, a second apart.
    fn set(self, count: u32) {
        for (k, series) in (0_u32..).zip(self.series) {
            let value = |x: f64| (x * 0.15).sin().mul_add(40.0, 60.0) + f64::from(k) * 12.0;
            series.set((0..count).map(f64::from).map(|x| (x, value(x))).collect());
        }
    }

    fn lines(self, three: bool) -> Vec<LiveSeries> {
        let mut lines = vec![LiveSeries::new(
            "Height measured by the barometer at the pad",
            self.series[0],
        )];
        if three {
            lines.push(
                LiveSeries::new("Height estimated from the acceleration", self.series[1])
                    .dash(Dash::Dashed),
            );
            lines.push(LiveSeries::new(
                "Height wanted by the flight plan of the day",
                self.series[2],
            ));
        }
        lines
    }
}

/// A chart in a box with a button below it.
fn boxed(name: &'static str, feed: Feed, three: bool, head: bool) -> impl IntoView {
    state(
        name,
        view! {
            <div class="v0120-box">
                <LiveChart
                    title="Height over the pad"
                    unit="m"
                    fill=true
                    head=head
                    paused=feed.paused
                    series=feed.lines(three)
                />
            </div>
            <button type="button" class="btn v0120-below">"Below"</button>
        },
    )
}

fn fill() -> AnyView {
    let feed = Feed::new();
    let cursor = ChartCursor::new();
    let ramp: Vec<(f64, f64)> = (0..=100).map(f64::from).map(|x| (x, x)).collect();
    let line = |shift: f64| {
        (0..60)
            .map(f64::from)
            .map(|x| (x, (x * 0.2).sin() * 500.0 + shift))
            .collect::<Vec<_>>()
    };
    view! {
        <p>
            <button type="button" class="btn" id="fill-none" on:click=move |_| feed.set(0)>"No point"</button>
            <button type="button" class="btn" id="fill-one" on:click=move |_| feed.set(1)>"One point"</button>
            <button type="button" class="btn" id="fill-fifty" on:click=move |_| feed.set(50)>"Fifty points"</button>
            <button type="button" class="btn" id="fill-pause" on:click=move |_| feed.paused.update(|p| *p = !*p)>
                "Stop or go on"
            </button>
        </p>
        {boxed("head-one", feed, false, true)}
        {boxed("head-three", feed, true, true)}
        {boxed("bare-one", feed, false, false)}
        {boxed("bare-three", feed, true, false)}
        {state(
            "natural",
            view! {
                <div>
                    <LiveChart
                        title="A box without a height"
                        fill=true
                        height=120.0
                        pause_button=false
                        series=vec![LiveSeries::new("Sensor", line(600.0))]
                    />
                </div>
                <button type="button" class="btn v0120-below">"Below"</button>
            },
        )}
        {state(
            "cursor",
            view! {
                <div class="v0120-tall">
                    <LiveChart
                        title="A ramp with a cursor"
                        unit="m"
                        fill=true
                        cursor=cursor
                        series=vec![LiveSeries::new("Sensor", ramp)]
                    />
                </div>
            },
        )}
        {state(
            "low",
            view! {
                <LiveChart
                    title="A plot of 40 px"
                    height=40.0
                    pause_button=false
                    series=vec![LiveSeries::new("Sensor", line(0.0))]
                />
                <LiveChart
                    title="A plot of 60 px, without its head"
                    height=60.0
                    head=false
                    paused=RwSignal::new(true)
                    series=vec![LiveSeries::new("Sensor", line(0.0))]
                />
            },
        )}
    }
    .into_any()
}

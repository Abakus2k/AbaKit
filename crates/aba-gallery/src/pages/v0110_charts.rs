//! The gallery page of what 0.11.0 added to the live chart: a series that ended, the value axis
//! and its floor, charts with unlike ends or windows on one cursor, a pause over a buffer that
//! drops old points, a zoom that follows, and several series in high contrast. The values are
//! invented. `pages(area)` returns the pages this file adds to `area`; `mod.rs` appends them.

use std::time::Duration;

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![PageDef {
            slug: "live-chart-more",
            title: "Live chart: ends, floor, zoom",
            about: "0.11.0: series that ended, a floor for the value axis, charts that end at different seconds, windows under one zoom, a pause, a zoom that follows.",
            frame: Frame::Gallery,
            view: more,
        }],
        _ => Vec::new(),
    }
}

/// Ten points a second from the second `from` to the second `to`.
fn feed(from: u32, to: u32, value: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
    (from * 10..to * 10)
        .map(|k| f64::from(k) / 10.0)
        .map(|x| (x, value(x)))
        .collect()
}

fn wave(x: f64) -> f64 {
    (x * 0.1).sin().mul_add(40.0, 60.0)
}

fn ended() -> impl IntoView {
    state(
        "ended",
        view! {
            <LiveChart
                title="Height, with an estimate that covered a gap"
                unit="m"
                pause_button=false
                series=vec![
                    LiveSeries::new("Measured", feed(0, 100, wave)),
                    LiveSeries::new("Estimate", feed(20, 40, |x| wave(x) + 15.0)).dash(Dash::Dashed),
                    LiveSeries::new("Wanted", feed(0, 100, |_| 25.0)).end_label(false),
                ]
            />
        },
    )
}

fn scale() -> impl IntoView {
    state(
        "scale",
        view! {
            <LiveChart
                title="A noise of one below zero"
                unit="m"
                digits=0
                pause_button=false
                series=vec![LiveSeries::new("Height", vec![(0.0, -1.0), (1.0, 500.0), (2.0, 990.0)])]
            />
            <LiveChart
                title="Never below zero"
                unit="V"
                floor=0.0
                cursor=ChartCursor::new()
                pause_button=false
                series=vec![LiveSeries::new("Sensor", vec![(0.0, -30.0), (1.0, 40.0), (2.0, 100.0)])]
            />
        },
    )
}

fn unlike() -> impl IntoView {
    let cursor = ChartCursor::new();
    state(
        "unlike",
        view! {
            <ChartZoomBar cursor />
            <LiveChart
                title="Lost after 100 seconds"
                cursor
                height=140.0
                pause_button=false
                series=vec![LiveSeries::new("First", feed(0, 100, wave))]
            />
            <LiveChart
                title="Goes on"
                cursor
                height=140.0
                pause_button=false
                series=vec![LiveSeries::new("Second", feed(0, 300, wave))]
            />
            <p data-cursor=move || {
                cursor.at.get().map(|at| format!("{at:.1}")).unwrap_or_default()
            }>"Text under the charts."</p>
            <button type="button" class="btn" id="read-fifty" on:click=move |_| cursor.at.set(Some(50.0))>
                "Read second 50"
            </button>
        },
    )
}

fn windowed() -> impl IntoView {
    let cursor = ChartCursor::new();
    state(
        "windowed",
        view! {
            <ChartZoomBar cursor />
            <LiveChart
                title="The last minute of ten"
                cursor
                window=60.0
                pause_button=false
                series=vec![LiveSeries::new("Sensor", feed(0, 600, wave))]
            />
        },
    )
}

fn paused() -> impl IntoView {
    let points = RwSignal::new(feed(0, 60, wave));
    state(
        "paused",
        view! {
            <button
                type="button"
                class="btn"
                id="drop"
                on:click=move |_| points.set(feed(200, 230, wave))
            >
                "Drop the old points"
            </button>
            <div id="narrow">
                <LiveChart title="A buffer that turns over" series=vec![LiveSeries::new("Sensor", points)] />
            </div>
        },
    )
}

fn follow() -> impl IntoView {
    let cursor = ChartCursor::new();
    let points = RwSignal::new(feed(0, 60, wave));
    let count = StoredValue::new(0_u32);
    if let Ok(timer) = set_interval_with_handle(
        move || {
            count.update_value(|n| *n += 1);
            let x = f64::from(599 + count.get_value()) / 10.0;
            points.update(|p| p.push((x, wave(x))));
        },
        Duration::from_millis(100),
    ) {
        on_cleanup(move || timer.clear());
    }
    state(
        "follow",
        view! {
            <ChartZoomBar cursor follow=true />
            <LiveChart title="It grows" cursor series=vec![LiveSeries::new("Sensor", points)] />
        },
    )
}

fn dashes() -> impl IntoView {
    let line = |shift: f64| feed(0, 30, move |x| wave(x) + shift);
    state(
        "dashes",
        view! {
            <LiveChart
                title="Four series"
                cursor=ChartCursor::new()
                pause_button=false
                series=vec![
                    LiveSeries::new("One", line(0.0)),
                    LiveSeries::new("Two", line(10.0)),
                    LiveSeries::new("Three", line(20.0)),
                    LiveSeries::new("Its own dash", line(30.0)).dash(Dash::Dotted),
                ]
            />
        },
    )
}

fn more() -> AnyView {
    view! { {ended()} {scale()} {unlike()} {windowed()} {paused()} {follow()} {dashes()} }
        .into_any()
}

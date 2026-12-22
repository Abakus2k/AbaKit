//! The gallery pages of the live displays of 0.10.0: values that change ten times a second and
//! their states. The feeds are invented: a sine over the time since the page opened.
//! `pages(area)` returns the pages this file adds to `area`; `mod.rs` appends them.

use std::time::Duration;

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![PageDef {
            slug: "readout",
            title: "Readout",
            about: "0.10.0: one big live number with its unit, trend, extremes and state; ten values a second move nothing beside it.",
            frame: Frame::Gallery,
            view: readout,
        }],
        _ => Vec::new(),
    }
}

/// Counts up ten times a second while the page is open.
fn ticks() -> RwSignal<u32> {
    let count = RwSignal::new(0_u32);
    if let Ok(timer) = set_interval_with_handle(
        move || {
            count.try_update(|n| *n += 1);
        },
        Duration::from_millis(100),
    ) {
        on_cleanup(move || timer.clear());
    }
    count
}

// ---- readout ----------------------------------------------------------------------------------

fn readout() -> AnyView {
    let count = ticks();
    // Between -1200 and 1200: the digits, the sign and the grouping all come and go.
    let height = Signal::derive(move || f64::from(count.get()).mul_add(0.21, 0.0).sin() * 1200.0);
    let trend = Signal::derive(move || {
        if (f64::from(count.get()) * 0.21).cos() >= 0.0 {
            Direction::Up
        } else {
            Direction::Down
        }
    });
    let level = RwSignal::new(LiveState::Normal);
    let set = move |state: LiveState| Callback::new(move |()| level.set(state));
    view! {
        {state(
            "readout-states",
            view! {
                <Readouts>
                    <Readout label="Altitude" value=1234.5 unit="m" trend=Direction::Up />
                    <Readout label="Temperature" value=71.25 unit="°C" state=LiveState::Caution />
                    <Readout label="Battery" value=3.12 unit="V" digits=2 state=LiveState::Warning trend=Direction::Down />
                    <Readout label="Speed" value=12.0 unit="m/s" state=LiveState::Stale state_text="Stale, 12 s" />
                    <Readout label="Pressure" unit="hPa" />
                    <Readout label="Mode" text="Standby" />
                </Readouts>
            },
        )}
        {state(
            "readout-big",
            view! {
                <Readout
                    label="Altitude above the start"
                    value=-1234.5
                    unit="m"
                    trend=Direction::Flat
                    lowest=-1300.0
                    highest=12.25
                    size=ReadoutSize::Big
                />
            },
        )}
        {state(
            "readout-live",
            view! {
                <p data-ticks=move || count.get().to_string()>"Ten values a second."</p>
                <Readouts>
                    <Readout label="Altitude" value=height unit="m" widest=-1200.0 trend=trend state=level announce=true />
                    <Readout label="Beside it" value=height unit="m" digits=0 />
                </Readouts>
                <div class="btn-row">
                    <Button id="to-normal" label="Normal" on_click=set(LiveState::Normal) />
                    <Button id="to-caution" label="Caution" on_click=set(LiveState::Caution) />
                    <Button id="to-warning" label="Warning" on_click=set(LiveState::Warning) />
                </div>
            },
        )}
    }
    .into_any()
}

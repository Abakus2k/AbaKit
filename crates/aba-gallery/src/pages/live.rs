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
        Area::Data => vec![
            PageDef {
                slug: "readout",
                title: "Readout",
                about: "0.10.0: one big live number with its unit, trend, extremes and state; ten values a second move nothing beside it.",
                frame: Frame::Gallery,
                view: readout,
            },
            PageDef {
                slug: "gauge",
                title: "Gauge",
                about: "0.10.0: where a live value stands in its range: a bar or an arc with zones and a marker.",
                frame: Frame::Gallery,
                view: gauge,
            },
            PageDef {
                slug: "status-lights",
                title: "Status lights",
                about: "0.10.0: named lamps with their state and the time since it changed, alone and in a panel with one voice.",
                frame: Frame::Gallery,
                view: status_lights,
            },
            PageDef {
                slug: "timeline",
                title: "Timeline",
                about: "0.10.0: expected steps with their states and their times around a zero time; upright in a narrow place, along the line in a wide one.",
                frame: Frame::Gallery,
                view: timeline,
            },
            PageDef {
                slug: "press",
                title: "Held buttons",
                about: "0.10.0: a button that acts only after it was held, with and without a second step, and a long press that opens a menu or a sheet.",
                frame: Frame::Gallery,
                view: press,
            },
            PageDef {
                slug: "pictures",
                title: "Picture viewer",
                about: "0.10.0: pictures one at a time with arrows, keys and a swipe, and a full screen with zoom.",
                frame: Frame::Gallery,
                view: pictures,
            },
        ],
        Area::Flows => vec![
            PageDef {
                slug: "app-frame-strip",
                title: "App frame with a status strip",
                about: "0.10.0: a row of live values that stays at the top of the window on every page, with a control at its end.",
                frame: Frame::Bare,
                view: frame_strip,
            },
            PageDef {
                slug: "app-frame-strip-full",
                title: "Status strip over a full-screen view",
                about: "0.10.0: the strip over a view that fills the screen; only the view scrolls.",
                frame: Frame::Bare,
                view: frame_strip_full,
            },
        ],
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
            "readout-notes",
            view! {
                <Readouts>
                    <Readout label="Speed" note="derived" value=12.0 unit="m/s" />
                    <Readout label="Altitude" note="est." value=1234.5 unit="m" state=LiveState::Caution />
                </Readouts>
                <div data-narrow="" style:width="150px">
                    <Readout label="150 px wide" value=-12345.6 unit="m" state=LiveState::Stale />
                </div>
            },
        )}
        {state(
            "readout-fill",
            view! {
                <div style:height="260px">
                    <Readout
                        label="Altitude"
                        note="est."
                        value=height
                        digits=0
                        widest=-1200.0
                        unit="m"
                        trend=trend
                        size=ReadoutSize::Fill
                    />
                </div>
                <div style:display="grid" style:grid-template-columns="1fr 1fr" style:gap="8px" style:margin-top="8px">
                    <Readout
                        label="Speed"
                        value=42.0
                        unit="km/h"
                        lowest=0.0
                        highest=130.5
                        state=LiveState::Warning
                        size=ReadoutSize::Fill
                    />
                    <Readout label="Mode" text="Standby" size=ReadoutSize::Fill />
                </div>
            },
        )}
        {state(
            "readout-compact",
            view! {
                <StatusStrip label="Four values">
                    {strip_values(height, 4)}
                </StatusStrip>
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

// ---- the strip --------------------------------------------------------------------------------

/// `n` compact values of the feed (a wave of 1200 up and down), some of them in a state.
fn strip_values(height: Signal<f64>, n: usize) -> AnyView {
    // The label, the unit, the widest value, the decimals.
    let all: [(&str, &str, f64, u8, LiveState); 8] = [
        ("Level", "m", -1200.0, 0, LiveState::Normal),
        ("Speed over ground", "m/s", -24.0, 1, LiveState::Normal),
        ("Battery", "V", -12.0, 1, LiveState::Caution),
        ("Signal", "dBm", -120.0, 0, LiveState::Stale),
        ("Pressure", "hPa", -1200.0, 0, LiveState::Normal),
        ("Current", "A", -9.0, 2, LiveState::Warning),
        ("Heading", "°", -180.0, 0, LiveState::Normal),
        ("Distance", "km", -12.0, 1, LiveState::Normal),
    ];
    all.into_iter()
        .take(n)
        .map(|(label, unit, widest, digits, state)| {
            let value = Signal::derive(move || height.get() / 1200.0 * widest);
            view! {
                <Readout
                    label=label
                    unit=unit
                    value=value
                    widest=widest
                    digits=digits
                    state=state
                    size=ReadoutSize::Compact
                />
            }
        })
        .collect_view()
        .into_any()
}

/// A frame with the strip; its `path` moves with the buttons, as a router's does.
fn frame_with_strip(full: bool) -> AnyView {
    let count = ticks();
    let height = Signal::derive(move || (f64::from(count.get()) * 0.21).sin() * 1200.0);
    let path = RwSignal::new("/".to_string());
    let stopped = RwSignal::new(0_u32);
    let nav = vec![
        NavLink::new("/", "Overview").with_icon(Icon::Star),
        NavLink::new("/log", "Log").with_icon(Icon::Book),
    ];
    let strip = move || {
        view! {
            <StatusStrip
                label="Plant status"
                end=move || {
                    view! {
                        <Button
                            id="strip-stop"
                            label="Stop"
                            kind=ButtonKind::Danger
                            on_click=Callback::new(move |()| stopped.update(|n| *n += 1))
                        />
                    }
                }
            >
                {strip_values(height, 8)}
            </StatusStrip>
        }
    };
    view! {
        <AppFrame app="Plant" lang=use_lang() nav=nav path=path strip=strip full_screen=full toast_place=ToastPlace::Top>
            <Page>
                <h1>{move || if path.get() == "/" { "Overview" } else { "Log" }}</h1>
                <p>"Stopped: " <span id="stopped">{move || stopped.get()}</span></p>
                <div class="btn-row">
                    <Button id="to-log" label="To the log" on_click=Callback::new(move |()| path.set("/log".into())) />
                </div>
                {(0..40)
                    .map(|n| view! { <p><a href="#main" id=format!("line-{n}")>{format!("Line {n}")}</a></p> })
                    .collect_view()}
            </Page>
        </AppFrame>
    }
    .into_any()
}

fn frame_strip() -> AnyView {
    frame_with_strip(false)
}

fn frame_strip_full() -> AnyView {
    frame_with_strip(true)
}

// ---- gauge ------------------------------------------------------------------------------------

/// The zones of the pressure gauges.
fn pressure_zones() -> Vec<GaugeZone> {
    vec![
        GaugeZone::warning(0.0, 10.0),
        GaugeZone::caution(10.0, 20.0),
        GaugeZone::normal(20.0, 55.0),
        GaugeZone::caution(55.0, 65.0),
        GaugeZone::warning(65.0, 80.0),
    ]
}

fn gauge() -> AnyView {
    let count = ticks();
    let pressure =
        Signal::derive(move || (f64::from(count.get()) * 0.05).sin().mul_add(45.0, 40.0));
    let bar = |label: &'static str, value: Option<f64>, state: Option<LiveState>| {
        view! {
            <Gauge label=label value=value unit="bar" min=0.0 max=80.0 zones=pressure_zones() state=state />
        }
    };
    let arc = |label: &'static str, value: Option<f64>, state: Option<LiveState>| {
        view! {
            <Gauge
                label=label
                value=value
                unit="bar"
                min=0.0
                max=80.0
                zones=pressure_zones()
                shape=GaugeShape::Arc
                state=state
            />
        }
    };
    view! {
        {state(
            "gauge-bars",
            view! {
                <Readouts>
                    {bar("In the normal zone", Some(40.0), None)}
                    {bar("In a caution zone", Some(58.0), None)}
                    {bar("Beyond the range", Some(92.5), None)}
                    {bar("Stale", Some(40.0), Some(LiveState::Stale))}
                    {bar("Without a value", None, None)}
                </Readouts>
            },
        )}
        {state(
            "gauge-arcs",
            view! {
                <Readouts>
                    {arc("In the normal zone", Some(40.0), None)}
                    {arc("In a caution zone", Some(58.0), None)}
                    {arc("At the start", Some(0.0), None)}
                    {arc("Stale", Some(40.0), Some(LiveState::Stale))}
                    {arc("Without a value", None, None)}
                </Readouts>
            },
        )}
        {state(
            "gauge-live",
            view! {
                <p data-ticks=move || count.get().to_string()>"Ten values a second."</p>
                <Readouts>
                    <Gauge label="Pressure" value=pressure unit="bar" min=0.0 max=80.0 zones=pressure_zones() />
                    <Gauge
                        label="Pressure as an arc"
                        value=pressure
                        unit="bar"
                        min=0.0
                        max=80.0
                        zones=pressure_zones()
                        shape=GaugeShape::Arc
                    />
                </Readouts>
            },
        )}
    }
    .into_any()
}

// ---- status lights ----------------------------------------------------------------------------

fn status_lights() -> AnyView {
    let pump = RwSignal::new(LampState::Ok);
    let heater = RwSignal::new(LampState::Off);
    let hour_ago = leptos::web_sys::js_sys::Date::now() - 3_900_000.0;
    let set =
        move |lamp: RwSignal<LampState>, state: LampState| Callback::new(move |()| lamp.set(state));
    view! {
        {state(
            "lamps",
            view! {
                <Annunciator label="Systems">
                    <StatusLight label="Heater" state=LampState::Off />
                    <StatusLight label="Radio link" state=LampState::Ok state_text="Connected" changed_at=hour_ago />
                    <StatusLight label="Battery" state=LampState::Caution changed_at=hour_ago />
                    <StatusLight label="Pump" state=LampState::Warning changed_at=hour_ago />
                    <StatusLight label="Camera" state=LampState::Unknown />
                    <StatusLight
                        label="A lamp with a name that takes more than one line"
                        state=LampState::Ok
                        changed_at=hour_ago
                    />
                </Annunciator>
            },
        )}
        {state("lamp-alone", view! { <StatusLight label="Radio link" state=LampState::Ok /> })}
        {state(
            "lamps-live",
            view! {
                <Annunciator label="Changing systems">
                    <StatusLight label="Pump" state=pump />
                    <StatusLight label="Heater" state=heater />
                </Annunciator>
                <div class="btn-row">
                    <Button id="pump-ok" label="Pump OK" on_click=set(pump, LampState::Ok) />
                    <Button id="pump-warning" label="Pump warning" on_click=set(pump, LampState::Warning) />
                    <Button id="heater-caution" label="Heater caution" on_click=set(heater, LampState::Caution) />
                </div>
            },
        )}
    }
    .into_any()
}

// ---- timeline ---------------------------------------------------------------------------------

/// An invented run: five steps, the second one left out and the third one late.
fn run() -> Vec<TimelineStep> {
    vec![
        TimelineStep::new("Valves open").at(-10.0).done(-10.0),
        TimelineStep::new("Preheat").at(-5.0),
        TimelineStep::new("Start").at(0.0).done(2.2),
        TimelineStep::new("Full power").at(12.0),
        TimelineStep::new("Cut-off").at(65.0),
    ]
}

fn timeline() -> AnyView {
    // The clock of the live one: it stands at 3 s until a button moves it, then runs ten times a
    // second from there.
    let started = RwSignal::new(None::<u32>);
    let tick = ticks();
    let now = Signal::derive(move || {
        let tick = tick.get();
        started
            .get()
            .map_or(3.0, |at| 11.0 + f64::from(tick - at) / 10.0)
    });
    let full = RwSignal::new(None::<f64>);
    let steps = Signal::derive(move || {
        let mut steps = run();
        if let Some(at) = full.get() {
            steps[3] = TimelineStep::new("Full power").at(12.0).done(at);
        }
        steps
    });
    let many: Vec<_> = (0..9)
        .map(|n| {
            TimelineStep::new(format!("Step {n} with a name of some length"))
                .at(f64::from(n) * 90.0)
        })
        .collect();
    view! {
        {state("timeline", view! { <EventTimeline label="Test run" steps=run() now=20.0 /> })}
        {state(
            "timeline-long",
            view! { <EventTimeline label="Many steps" steps=many now=100.0 digits=1 /> },
        )}
        {state(
            "timeline-narrow",
            view! {
                <div style:max-width="340px">
                    <EventTimeline label="In a narrow place" steps=run() now=5.0 />
                </div>
            },
        )}
        {state(
            "timeline-live",
            view! {
                <EventTimeline label="Running" steps=steps now=now grace=0.5 announce=true />
                <div class="btn-row">
                    <Button
                        id="run-clock"
                        label="Run the clock"
                        on_click=Callback::new(move |()| started.set(Some(tick.get_untracked())))
                    />
                    <Button
                        id="full-power"
                        label="Full power reached"
                        on_click=Callback::new(move |()| full.set(Some(now.get_untracked())))
                    />
                </div>
            },
        )}
    }
    .into_any()
}

// ---- held buttons -----------------------------------------------------------------------------

/// A count the tests read: how often something ran.
fn count(id: &'static str, label: &'static str, n: RwSignal<u32>) -> impl IntoView {
    view! { <p class="hint">{label} ": " <span id=id>{move || n.get()}</span></p> }
}

fn press() -> AnyView {
    let held = RwSignal::new(0_u32);
    let confirmed = RwSignal::new(0_u32);
    let played = RwSignal::new(0_u32);
    let chosen = RwSignal::new(0_u32);
    let sheet = RwSignal::new(false);
    let menu = use_menu();
    let more = move |n: RwSignal<u32>| Callback::new(move |()| n.update(|n| *n += 1));
    view! {
        {state(
            "hold",
            view! {
                <HoldButton id="hold" label="Open the valve" on_hold=more(held) />
                {count("held", "Opened", held)}
            },
        )}
        {state(
            "hold-confirm",
            view! {
                <HoldButton
                    id="hold-confirm"
                    label="Start the pump"
                    kind=ButtonKind::Danger
                    icon=Icon::Play
                    hold_ms=1500
                    confirm="The pump starts at once and fills the tank."
                    on_hold=more(confirmed)
                />
                {count("confirmed", "Started", confirmed)}
            },
        )}
        {state(
            "hold-kinds",
            view! {
                <div class="btn-row">
                    <HoldButton label="Primary" kind=ButtonKind::Primary on_hold=|()| {} />
                    <HoldButton label="Quiet" kind=ButtonKind::Ghost on_hold=|()| {} />
                    <HoldButton label="Off" disabled=true on_hold=|()| {} />
                    <HoldButton label="Running" busy=true on_hold=|()| {} />
                </div>
                <HoldButton label="As wide as its place" size=ButtonSize::Big on_hold=|()| {} />
            },
        )}
        {state(
            "long-press",
            view! {
                <MenuAnchor menu>
                    <Button
                        id=menu.trigger_id()
                        label="Play"
                        icon=Icon::Play
                        haspopup=Haspopup::Menu
                        expanded=menu.is_open()
                        on_click=more(played)
                        on_long_press=move |()| menu.open()
                    />
                    <MenuList
                        menu
                        items=vec![
                            MenuItem::new("Play from the start", more(chosen)),
                            MenuItem::new("Add to the queue", more(chosen)),
                        ]
                    />
                </MenuAnchor>
                {count("played", "Played", played)}
                {count("chosen", "Chosen", chosen)}
            },
        )}
        {state(
            "long-press-sheet",
            view! {
                <IconButton
                    id="with-sheet"
                    icon=Icon::Star
                    label="Favourite"
                    haspopup=Haspopup::Dialog
                    on_click=more(played)
                    on_long_press=move |()| sheet.set(true)
                />
                <Button
                    id="long-off"
                    label="Off"
                    disabled=true
                    on_long_press=move |()| sheet.set(true)
                />
                <Button
                    id="long-busy"
                    label="Saving"
                    busy=true
                    on_long_press=move |()| sheet.set(true)
                />
                <Sheet open=sheet title="More about favourites">
                    <p>"Opened by a long press."</p>
                </Sheet>
            },
        )}
    }
    .into_any()
}

// ---- pictures ---------------------------------------------------------------------------------

/// A wide landscape and a tall tower as inline SVG (the CSP allows `data:` images).
const WIDE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='1600' height='900' viewBox='0 0 1600 900'%3E%3Crect width='1600' height='900' fill='%23c9d8c5'/%3E%3Cpath d='M0 900L500 300L900 700L1200 400L1600 900z' fill='%235d7f5a'/%3E%3Ccircle cx='1300' cy='180' r='90' fill='%23d98f2b'/%3E%3C/svg%3E";
const TALL: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='600' height='900' viewBox='0 0 600 900'%3E%3Crect width='600' height='900' fill='%23b7c7e0'/%3E%3Crect x='200' y='200' width='200' height='700' fill='%235a6f99'/%3E%3Ccircle cx='300' cy='200' r='100' fill='%23e0a878'/%3E%3C/svg%3E";

fn pictures() -> AnyView {
    let all = vec![
        Picture::new(WIDE, "Mountains under an orange sun").caption("Wide: 16 to 9"),
        Picture::new(TALL, "A tower with a round roof").caption(
            "Tall, with a caption that is long enough to take more than one line on a phone",
        ),
        Picture::new("data:image/png;base64,AAAA", "A picture that does not load"),
    ];
    view! {
        {state(
            "pictures",
            view! {
                <PictureViewer label="Three pictures" pictures=all />
                <p>"Text under the pictures, which stays where it is."</p>
            },
        )}
        {state(
            "picture-one",
            view! {
                <PictureViewer
                    label="One picture"
                    pictures=vec![Picture::new(TALL, "A tower with a round roof")]
                />
            },
        )}
        {state(
            "picture-none",
            view! { <PictureViewer label="No picture yet" pictures=Vec::new() /> },
        )}
    }
    .into_any()
}

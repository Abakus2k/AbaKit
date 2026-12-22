//! The gallery pages of the tools around live values of 0.10.0: the map under a ground track, charts
//! with one cursor, the scrubber, the device's sensors, sounds, the screen, the log, the check list,
//! the QR code and the high legibility mode. The data are invented; the map tiles are drawn by the
//! test server. `pages(area)` returns the pages this file adds to `area`; `mod.rs` appends them.

use std::time::Duration;

use aba_ui::geometry::Dash;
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
                "track-map",
                "Ground track on a map",
                "0.10.0: map tiles of the app's own server under the plan view, moved by a finger, a pinch, buttons and keys.",
                track_map,
            ),
            page(
                "chart-cursor",
                "Charts with one cursor",
                "0.10.0: several live charts that share a cursor and a zoom.",
                chart_cursor,
            ),
            page(
                "chart-cursor-long",
                "Charts with one cursor after a quarter of an hour",
                "0.10.0: three series of 9,000 points in two charts, growing by ten points a second; the page the cursor's speed is measured on.",
                chart_cursor_long,
            ),
            page(
                "scrubber",
                "Scrubber",
                "0.10.0: a slider over a time with the events along it and a selected part.",
                scrubber,
            ),
            page(
                "log-tail",
                "Log tail",
                "0.10.0: the last lines of a log with follow, pause and a filter.",
                log_tail,
            ),
            page(
                "check-list",
                "Check list",
                "0.10.0: items ticked off by hand in their order, each with its time.",
                check_list,
            ),
            page(
                "qr-code",
                "QR code",
                "0.10.0: a text as a QR code with the text beside it.",
                qr_code,
            ),
            page(
                "device",
                "Position and heading",
                "0.10.0: where the device is and where it looks, after a press.",
                device,
            ),
            page(
                "sound",
                "Sound cues",
                "0.10.0: tones and spoken phrases, one after the other.",
                sound,
            ),
            page(
                "screen",
                "Screen stays on, full screen",
                "0.10.0: both say what the browser made of them.",
                screen,
            ),
            page(
                "legible",
                "High legibility",
                "0.10.0: thicker lines and no small type for reading in bright sun.",
                legible,
            ),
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

fn feed(n: u32, value: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| f64::from(k) / 10.0)
        .map(|x| (x, value(x)))
        .collect()
}

fn track_map() -> AnyView {
    let place = GeoPoint::new(48.0, 11.0);
    let track: Vec<_> = (0..200)
        .map(|k| f64::from(k) / 20.0)
        .map(|a| (a * 40.0 * a.sin(), a * 30.0))
        .collect();
    let markers = vec![TrackMarker::new(MarkerKind::Target, 210.0, 160.0, "Gate")];
    let growing = RwSignal::new(vec![(0.0, 0.0)]);
    every(500, move |n| {
        growing.update(|p| p.push((f64::from(n) * 2.0, f64::from(n))));
    });
    view! {
        {state(
            "track-map",
            view! {
                <GroundTrack
                    label="On a map"
                    track=track.clone()
                    markers=markers
                    origin="Base"
                    map=TileLayer::new("/tiles/{z}/{x}/{y}", place, "Map: drawn by the test server")
                        .credit_href("/data/track-map")
                />
            },
        )}
        {state(
            "track-map-holes",
            view! {
                <GroundTrack
                    label="Every second tile is missing"
                    track=track
                    map=TileLayer::new("/tiles/holes/{z}/{x}/{y}", place, "Map: with holes")
                        .levels(3, 15)
                />
            },
        )}
        {state(
            "track-map-live",
            view! {
                <p data-points=move || growing.with(Vec::len).to_string()>"Two points a second."</p>
                <GroundTrack
                    label="It grows"
                    track=growing
                    map=TileLayer::new("/tiles/{z}/{x}/{y}", place, "Map: drawn by the test server")
                />
            },
        )}
        {state(
            "track-map-none",
            view! {
                <GroundTrack
                    label="No position"
                    known=false
                    map=TileLayer::new("/tiles/{z}/{x}/{y}", place, "Map: drawn by the test server")
                />
            },
        )}
    }
    .into_any()
}

fn chart_cursor() -> AnyView {
    let cursor = ChartCursor::new();
    let live = ChartCursor::new();
    let height = feed(3000, |x| (x * 0.05).sin().mul_add(80.0, 100.0));
    let estimate = feed(3000, |x| (x * 0.05 - 0.1).sin().mul_add(82.0, 100.0));
    let speed: Vec<_> = feed(3000, |x| (x * 0.05).cos() * 4.0)
        .into_iter()
        .filter(|(x, _)| !(100.0..130.0).contains(x))
        .collect();
    let marks = vec![
        LiveMark::new(12.0, "Start"),
        LiveMark::new(220.0, "Valve open"),
    ];
    let growing = RwSignal::new(feed(600, |x| (x * 0.3).sin() * 5.0));
    every(100, move |n| {
        let x = f64::from(600 + n) / 10.0;
        growing.update(|p| p.push((x, (x * 0.3).sin() * 5.0)));
    });
    view! {
        {state(
            "chart-cursor",
            view! {
                <ChartZoomBar cursor />
                <LiveChart
                    title="Height"
                    unit="m"
                    cursor
                    pause_button=false
                    marks=marks
                    series=vec![
                        LiveSeries::new("Measured", height),
                        LiveSeries::new("Estimate", estimate).dash(Dash::Dashed),
                    ]
                />
                <LiveChart
                    title="Speed, with a hole"
                    unit="m/s"
                    cursor
                    height=140.0
                    pause_button=false
                    series=vec![LiveSeries::new("Speed", speed)]
                />
                <p data-cursor=move || {
                    cursor.at.get().map(|at| format!("{at:.1}")).unwrap_or_default()
                }>"Text under the charts, which stays where it is."</p>
            },
        )}
        {state(
            "chart-cursor-live",
            view! {
                <LiveChart
                    title="It grows"
                    unit="V"
                    window=30.0
                    cursor=live
                    series=vec![LiveSeries::new("Sensor", growing)]
                />
            },
        )}
    }
    .into_any()
}

fn chart_cursor_long() -> AnyView {
    let cursor = ChartCursor::new();
    let wave = |k: f64| move |x: f64| (x * 0.02 * k).sin().mul_add(80.0, 100.0);
    let lines = [1.0, 1.1, 2.0].map(|k| (RwSignal::new(feed(9000, wave(k))), wave(k)));
    every(100, move |n| {
        let x = f64::from(8999 + n) / 10.0;
        for (points, value) in lines {
            points.update(|p| p.push((x, value(x))));
        }
    });
    let one = |k: usize, name: &'static str| LiveSeries::new(name, lines[k].0);
    view! {
        {state(
            "chart-cursor-long",
            view! {
                <ChartZoomBar cursor />
                <LiveChart
                    title="Height"
                    unit="m"
                    cursor
                    series=vec![one(0, "Measured"), one(1, "Estimate")]
                />
                <LiveChart title="Speed" unit="m/s" cursor series=vec![one(2, "Speed")] />
                <p data-points=move || {
                    lines[0].0.with(Vec::len).to_string()
                }>"Ten points a second."</p>
            },
        )}
    }
    .into_any()
}

fn scrubber() -> AnyView {
    let (at, plain, fine) = (RwSignal::new(45.0), RwSignal::new(20.0), RwSignal::new(0.0));
    let part = RwSignal::new(Some((30.0, 220.0)));
    let marks = vec![
        LiveMark::new(12.0, "Start"),
        LiveMark::new(20.0, "Full flow"),
        LiveMark::new(220.0, "Valve open"),
        LiveMark::new(300.0, "End"),
    ];
    view! {
        {state(
            "scrubber",
            view! {
                <Scrubber label="Position" bind=at to=300.0 marks=marks range=part />
                <p data-part=move || format!("{:?}", part.get())>"The selected part of the run."</p>
            },
        )}
        {state("scrubber-plain", view! { <Scrubber label="Without events" bind=plain to=60.0 /> })}
        {state(
            "scrubber-fine",
            view! {
                <Scrubber
                    label="Tenths, before and after a zero time"
                    bind=fine
                    from=-10.0
                    to=10.0
                    step=0.1
                    marks=vec![LiveMark::new(0.0, "Zero")]
                />
                <Scrubber label="Switched off" bind=plain to=60.0 disabled=true />
            },
        )}
    }
    .into_any()
}

fn log_tail() -> AnyView {
    let log = LogBuffer::new(500);
    let line = |n: u32| {
        let (part, word) = (
            ["pump", "valve", "heater"][n as usize % 3],
            ["on", "off"][n as usize % 2],
        );
        format!("12:{:02}:{:02} {part} {word} {n}", n / 60 % 60, n % 60)
    };
    log.extend((0..60).map(line));
    every(250, move |n| log.push(line(59 + n)));
    let still = LogBuffer::new(3);
    still.extend([
        "dropped: the buffer keeps three lines",
        "a line",
        "a_very_long_word_without_a_break_that_has_to_wrap_because_the_page_must_not_get_wider_than_the_window",
        "    indented, and Umlauts: Größe",
    ]);
    view! {
        {state("log", view! { <LogTail label="Station" log /> })}
        {state(
            "log-still",
            view! {
                <LogTail label="Three lines" log=still filter=false />
                <LogTail label="Nothing yet" log=LogBuffer::new(5) />
            },
        )}
    }
    .into_any()
}

fn check_list() -> AnyView {
    let ticked = RwSignal::new(Vec::<Option<f64>>::new());
    let free = RwSignal::new(vec![None, Some(1_700_000_000_000.0), None]);
    let items = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    view! {
        {state(
            "check-list",
            view! {
                <CheckList
                    label="Before the start"
                    items=items(
                        &[
                            "Valve closed",
                            "Area clear, and everybody who is not needed is behind the fence",
                            "Recording on",
                            "Countdown",
                        ],
                    )
                    bind=ticked
                />
            },
        )}
        {state(
            "check-list-free",
            view! {
                <CheckList
                    label="In any order"
                    items=items(&["Keys", "Radio", "Water"])
                    bind=free
                    in_order=false
                    reset=false
                />
            },
        )}
    }
    .into_any()
}

fn qr_code() -> AnyView {
    let text = RwSignal::new("https://example.org/station".to_string());
    view! {
        {state(
            "qr-code",
            view! {
                <QrCode label="This station" text=text caption="Open it on another phone" />
                <TextField label="Text" bind=text />
            },
        )}
        {state(
            "qr-code-long",
            view! {
                <QrCode label="A long text" text="long ".repeat(80) />
                <QrCode label="Without its text" text="hidden" show_text=false least=120.0 />
                <QrCode label="Too long" text="x".repeat(4000) show_text=false />
            },
        )}
    }
    .into_any()
}

fn device() -> AnyView {
    let place = use_device_position();
    let compass = use_device_heading();
    let within = Signal::derive(move || {
        place.fix.get().map(|fix| {
            let metres = format!("{:.0} m", fix.accuracy);
            fill(texts().tools.accurate_to, &[("accuracy", &metres)])
        })
    });
    view! {
        {state(
            "position",
            view! {
                <AccessButton label="Use my position" access=place.access detail=within />
                <p id="fix">
                    {move || {
                        place
                            .fix
                            .get()
                            .map(|fix| format!("{:.4}, {:.4}", fix.lat, fix.lon))
                    }}
                </p>
            },
        )}
        {state(
            "heading",
            view! {
                <AccessButton label="Use the compass" access=compass.access />
                <BearingPointer label="Gate" bearing=42.0 heading=compass.heading />
                <p id="heading">
                    {move || compass.heading.get().map(|h| format!("{h:.0}"))}
                </p>
            },
        )}
    }
    .into_any()
}

fn sound() -> AnyView {
    let cues = SoundCues::new();
    let button = |id: &'static str, label: &'static str, act: Callback<()>| {
        view! { <Button id=id label=label on_click=act /> }
    };
    view! {
        {state(
            "sound",
            view! {
                <SoundControls cues />
                <div class="btn-row">
                    {button(
                        "two-tones",
                        "Two cues at once",
                        Callback::new(move |()| {
                            cues.play(Tone::new(880.0, 200.0).times(2));
                            cues.play(Tone::new(440.0, 300.0));
                        }),
                    )}
                    {button("say", "Say a phrase", Callback::new(move |()| cues.say("Valve open")))}
                    {button("hush", "Stop", Callback::new(move |()| cues.stop()))}
                </div>
                <p data-playing=move || cues.playing().get().to_string()>
                    "Two cues never sound at the same time."
                </p>
            },
        )}
    }
    .into_any()
}

fn screen() -> AnyView {
    let awake = RwSignal::new(false);
    let shown = RwSignal::new(false);
    view! {
        {state("keep-awake", view! { <KeepAwake bind=awake /> })}
        {state(
            "keep-awake-view",
            view! {
                <Button
                    id="open-view"
                    label="Open a view that stays on"
                    pressed=Signal::derive(move || Some(shown.get()))
                    on_click=Callback::new(move |()| shown.update(|on| *on = !*on))
                />
                {move || shown.get().then(|| view! { <KeepAwake /> })}
            },
        )}
        {state(
            "full-screen",
            view! {
                <FullScreenButton />
                <div id="part">
                    <p>"This part alone can fill the screen. It has no ground of its own."</p>
                    <FullScreenButton target="part" label="Only this part" />
                </div>
            },
        )}
    }
    .into_any()
}

fn legible() -> AnyView {
    let on = RwSignal::new(false);
    let track = vec![(0.0, 0.0), (12.0, 30.0), (40.0, 35.0)];
    let markers = vec![TrackMarker::new(MarkerKind::Target, 60.0, 20.0, "Goal")];
    let zones = || {
        vec![
            GaugeZone::normal(0.0, 60.0),
            GaugeZone::caution(60.0, 80.0),
            GaugeZone::warning(80.0, 100.0),
        ]
    };
    view! {
        {state(
            "legible",
            view! {
                <LegibilitySwitch bind=on />
                <div class=move || if on.get() { "legible" } else { "" } data-around="">
                    <Readouts>
                        <Readout label="Altitude" value=123.4 unit="m" lowest=0.0 highest=140.0 />
                        <Readout label="Battery" value=3.4 unit="V" state=LiveState::Caution />
                        <Readout label="Pressure" value=98.0 unit="bar" state=LiveState::Warning />
                        <Gauge label="Tank" value=72.0 min=0.0 max=100.0 zones=zones() unit="%" />
                    </Readouts>
                    <Annunciator label="Systems" announce=false>
                        <StatusLight label="Pump" state=LampState::Ok />
                        <StatusLight label="Heater" state=LampState::Warning />
                    </Annunciator>
                    <LiveChart
                        title="Height"
                        unit="m"
                        pause_button=false
                        series=vec![
                            LiveSeries::new("Measured", feed(600, |x| (x * 0.2).sin() * 40.0)),
                            LiveSeries::new("Estimate", feed(600, |x| (x * 0.2).cos() * 40.0))
                                .dash(Dash::Dashed),
                        ]
                        marks=vec![LiveMark::new(12.0, "Start")]
                        limits=vec![LiveLimit::new(50.0, "Limit")]
                    />
                    <GroundTrack label="Ground track" track=track markers=markers />
                    <BearingPointer label="Goal" from="from this phone" bearing=42.0 distance=380.0 />
                </div>
            },
        )}
        {state("legible-page", view! { <LegibilitySwitch /> })}
    }
    .into_any()
}

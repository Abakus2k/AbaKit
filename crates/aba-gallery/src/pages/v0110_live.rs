//! The gallery pages of 0.11.0 for the live displays: a timeline step that is a problem, the large
//! bearing pointer, the big notice and the sun and moon icons. `pages(area)` returns the pages this
//! file adds to `area`; `mod.rs` appends them to the area's own pages.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![
            PageDef {
                slug: "timeline-problem",
                title: "Timeline with a problem",
                about: "0.11.0: a step that happened and is bad, with its own sign, word and colour.",
                frame: Frame::Gallery,
                view: timeline_problem,
            },
            PageDef {
                slug: "pointer-sizes",
                title: "Bearing pointer, large",
                about: "0.11.0: BearingPointer in Big and Fill: the direction and the distance at arm's length.",
                frame: Frame::Gallery,
                view: pointer_sizes,
            },
        ],
        Area::Widgets => vec![
            PageDef {
                slug: "notice-big",
                title: "Big notice",
                about: "0.11.0: one urgent prompt read at arm's length, and larger in the legible look.",
                frame: Frame::Gallery,
                view: notice_big,
            },
            PageDef {
                slug: "look-icons",
                title: "Sun, bright sun and moon",
                about: "0.11.0: the icons for a switch of the look, in icon buttons.",
                frame: Frame::Gallery,
                view: look_icons,
            },
        ],
        _ => Vec::new(),
    }
}

/// A run with a jammed pump between two reached steps.
fn run() -> Vec<TimelineStep> {
    vec![
        TimelineStep::new("Valves open").at(-10.0).done(-10.0),
        TimelineStep::new("Start").at(0.0).done(0.0),
        TimelineStep::new("Pump jammed").done(21.0).problem(),
        TimelineStep::new("Pump freed").done(34.0),
        TimelineStep::new("Cut-off").at(65.0),
    ]
}

fn timeline_problem() -> AnyView {
    let (jams, cut) = (RwSignal::new(0_u32), RwSignal::new(false));
    let live = Signal::derive(move || {
        let mut steps = vec![TimelineStep::new("Start").at(0.0).done(0.0)];
        steps.extend((0..jams.get()).map(|i| {
            TimelineStep::new("Pump jammed")
                .done(21.0 + 13.0 * f64::from(i))
                .problem()
        }));
        let end = TimelineStep::new("Cut-off").at(65.0);
        steps.push(if cut.get() { end.done(65.0) } else { end });
        steps
    });
    view! {
        {state(
            "timeline-problem",
            view! { <EventTimeline label="Run with a jammed pump" steps=run() now=40.0 /> },
        )}
        {state(
            "timeline-problem-narrow",
            view! {
                <div style:max-width="340px">
                    <EventTimeline label="In a narrow place" steps=run() now=40.0 />
                </div>
            },
        )}
        {state(
            "timeline-problem-live",
            view! {
                <EventTimeline label="Running" steps=live now=40.0 announce=true />
                <div class="btn-row">
                    <Button
                        id="jam-pump"
                        label="Jam the pump"
                        on_click=Callback::new(move |()| jams.update(|n| *n += 1))
                    />
                    <Button
                        id="cut-off"
                        label="Cut off"
                        on_click=Callback::new(move |()| cut.set(true))
                    />
                </div>
            },
        )}
    }
    .into_any()
}

fn pointer_sizes() -> AnyView {
    let far = RwSignal::new(Some(380.0));
    view! {
        {state(
            "pointer-default",
            view! { <BearingPointer label="Landing point" bearing=318.0 distance=far /> },
        )}
        {state(
            "pointer-big",
            view! {
                <BearingPointer
                    label="Landing point"
                    from="from this phone"
                    bearing=318.0
                    distance=far
                    size=ReadoutSize::Big
                />
                <div class="btn-row">
                    <Button
                        id="farther"
                        label="Farther"
                        on_click=Callback::new(move |()| far.set(Some(1_234_000.0)))
                    />
                </div>
            },
        )}
        {state(
            "pointer-big-states",
            view! {
                <BearingPointer label="Landing point" bearing=42.0 position_known=false size=ReadoutSize::Big />
                <BearingPointer label="Landing point" size=ReadoutSize::Big />
                <BearingPointer
                    label="Landing point"
                    bearing=288.0
                    distance=12_345_678.0
                    unit="yd"
                    size=ReadoutSize::Big
                />
            },
        )}
        {state(
            "pointer-fill-wide",
            view! {
                <div style:height="300px">
                    <BearingPointer
                        label="Landing point"
                        bearing=318.0
                        distance=380.0
                        size=ReadoutSize::Fill
                    />
                </div>
            },
        )}
        {state(
            "pointer-fill-tall",
            view! {
                <div style:height="480px" style:max-width="300px">
                    <BearingPointer
                        label="Landing point"
                        from="from this phone"
                        bearing=318.0
                        heading=100.0
                        distance=2400.0
                        size=ReadoutSize::Fill
                    />
                </div>
            },
        )}
        {state(
            "pointer-fill-small",
            view! {
                <div style:height="260px" style:max-width="220px" style:margin-bottom="160px">
                    <BearingPointer
                        label="The landing point behind the old stone bridge"
                        from="from the phone in the second car"
                        bearing=318.0
                        heading=100.0
                        distance=2400.0
                        size=ReadoutSize::Fill
                    />
                </div>
            },
        )}
        {state(
            "pointer-fill-auto",
            view! {
                <BearingPointer
                    label="The landing point behind the old stone bridge"
                    from="from the phone in the second car"
                    bearing=42.0
                    distance=3.0
                    arrive_within=5.0
                    size=ReadoutSize::Fill
                />
            },
        )}
    }
    .into_any()
}

fn notices(size: NoticeSize) -> impl IntoView {
    view! {
        <Notice kind=NoticeKind::Info size=size title="Note" text="A long name of a field: Flugbahnvorhersagegenauigkeit." />
        <Notice kind=NoticeKind::Ok size=size text="Link restored." />
        <Notice
            kind=NoticeKind::Warn
            size=size
            title="Close the window"
            text="The room is getting cold."
            actions=|| view! { <Button label="Done" /> }
        />
        <Notice kind=NoticeKind::Error size=size text="The tank is nearly full. Close the valve?" />
    }
}

fn notice_big() -> AnyView {
    view! {
        {state("notice-big-kinds", notices(NoticeSize::Big))}
        {state("notice-normal-kinds", notices(NoticeSize::Normal))}
        {state("notice-big-legible", view! { <div class="legible">{notices(NoticeSize::Big)}</div> })}
    }
    .into_any()
}

fn look_icons() -> AnyView {
    view! {
        {state(
            "look-switch",
            view! {
                <div class="btn-row">
                    <IconButton icon=Icon::Sun label="Day" />
                    <IconButton icon=Icon::SunBright label="Bright sunlight" />
                    <IconButton icon=Icon::Moon label="Night" />
                </div>
            },
        )}
    }
    .into_any()
}

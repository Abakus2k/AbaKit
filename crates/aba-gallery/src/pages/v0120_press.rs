//! The gallery pages of 0.12.0 for the readout: one that is pressed as a whole, and one that keeps
//! the room of words and units. `pages(area)` returns the pages this file adds to `area`; `mod.rs`
//! appends them to the area's own pages.

use std::time::Duration;

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![
            PageDef {
                slug: "readout-press",
                title: "Readout that is pressed",
                about: "0.12.0: the whole readout is one button or one link, in every size and state.",
                frame: Frame::Gallery,
                view: press,
            },
            PageDef {
                slug: "readout-words",
                title: "Readout with room for words and units",
                about: "0.12.0: words, numbers, a missing value and a missing unit in one room.",
                frame: Frame::Gallery,
                view: words,
            },
        ],
        _ => Vec::new(),
    }
}

/// Counts up ten times a second.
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

const SIZES: [(ReadoutSize, &str); 4] = [
    (ReadoutSize::Normal, "normal"),
    (ReadoutSize::Big, "big"),
    (ReadoutSize::Fill, "fill"),
    (ReadoutSize::Compact, "compact"),
];

const STATES: [(LiveState, &str); 4] = [
    (LiveState::Normal, "Normal"),
    (LiveState::Caution, "Caution"),
    (LiveState::Warning, "Warning"),
    (LiveState::Stale, "Stale"),
];

fn press() -> AnyView {
    let count = ticks();
    let height = Signal::derive(move || (f64::from(count.get()) * 0.21).sin() * 1200.0);
    let (pressed, level) = (RwSignal::new(0_u32), RwSignal::new(LiveState::Normal));
    let label = RwSignal::new("Altitude".to_string());
    let add = Callback::new(move |()| pressed.update(|n| *n += 1));
    let set = move |state: LiveState| Callback::new(move |()| level.set(state));
    let (open, address) = (
        RwSignal::new(false),
        RwSignal::new(Some("#one".to_string())),
    );
    view! {
        {state(
            "press-live",
            view! {
                <p>
                    "Ten values a second. Pressed: "
                    <span id="pressed" data-ticks=move || count.get().to_string()>
                        {move || pressed.get()}
                    </span>
                </p>
                <Readouts>
                    <Readout
                        label=label
                        value=height
                        unit="m"
                        widest=-1200.0
                        state=level
                        announce=true
                        on_click=add
                    />
                    <Readout label="Beside it" value=height unit="m" widest=-1200.0 digits=0 />
                </Readouts>
                <div class="btn-row">
                    <Button id="to-normal" label="Normal" on_click=set(LiveState::Normal) />
                    <Button id="to-caution" label="Caution" on_click=set(LiveState::Caution) />
                    <Button id="to-warning" label="Warning" on_click=set(LiveState::Warning) />
                    <Button
                        id="rename"
                        label="Another label"
                        on_click=Callback::new(move |()| label.set("Height".into()))
                    />
                </div>
            },
        )}
        {state(
            "press-dialog",
            view! {
                <StatusStrip label="Values that open their details">
                    {STATES
                        .into_iter()
                        .map(|(state, label)| {
                            view! {
                                <Readout
                                    label=label
                                    value=12.5
                                    unit="m/s"
                                    state=state
                                    size=ReadoutSize::Compact
                                    on_click=Callback::new(move |()| open.set(true))
                                    haspopup=Haspopup::Dialog
                                />
                            }
                        })
                        .collect_view()}
                </StatusStrip>
                <Sheet
                    title="Details"
                    open=open
                >
                    <p>"What the value is made of."</p>
                </Sheet>
            },
        )}
        {state(
            "press-link",
            view! {
                <Readouts>
                    <Readout label="Altitude" value=height unit="m" widest=-1200.0 href=address />
                    <Readout label="Mode" text="Standby" href="#mode" on_click=add />
                </Readouts>
                <div class="btn-row">
                    <Button
                        id="address"
                        label="Another address"
                        on_click=Callback::new(move |()| address.set(Some("#two".into())))
                    />
                    <Button
                        id="no-address"
                        label="No address"
                        on_click=Callback::new(move |()| address.set(None))
                    />
                </div>
            },
        )}
        {SIZES
            .into_iter()
            .map(|(size, name)| {
                view! {
                    <section class="gallery-state" data-state=format!("press-pairs-{name}")>
                        <h2>{format!("press-pairs-{name}")}</h2>
                        {STATES.into_iter().map(|(state, _)| pair(size, state)).collect_view()}
                    </section>
                }
            })
            .collect_view()}
    }
    .into_any()
}

/// A plain readout and a pressable one of the same content, beside each other.
fn pair(size: ReadoutSize, state: LiveState) -> impl IntoView {
    let one = move |pressed: Option<Callback<()>>| {
        let shared = view! {
            <Readout
                label="Altitude"
                note="est."
                value=1234.5
                unit="m"
                trend=Direction::Up
                state=state
                size=size
                lowest=(size != ReadoutSize::Compact).then_some(-5.0)
            />
        };
        match pressed {
            None => shared.into_any(),
            Some(press) => view! {
                <Readout
                    label="Altitude"
                    note="est."
                    value=1234.5
                    unit="m"
                    trend=Direction::Up
                    state=state
                    size=size
                    lowest=(size != ReadoutSize::Compact).then_some(-5.0)
                    on_click=press
                />
            }
            .into_any(),
        }
    };
    view! {
        <div
            data-pair=""
            style:display="grid"
            style:grid-template-columns="minmax(0, 1fr) minmax(0, 1fr)"
            // Not stretched to one height: a pressable one that is higher shows.
            style:align-items="start"
            style:gap="12px"
            style:margin-bottom="12px"
        >
            {one(None)}
            {one(Some(Callback::new(|()| ())))}
        </div>
    }
}

/// What comes into the place of the number, one after the other, and the unit with it.
const STEPS: [(Option<f64>, Option<&str>, Option<&str>); 8] = [
    (None, Some("OPEN"), None),
    (None, Some("connected"), None),
    (Some(-1000.0), None, Some("km/h")),
    (None, None, None),
    (Some(3.5), None, Some("m")),
    (None, None, Some("km/h")),
    (
        None,
        Some("a text that is wider than all of the words"),
        None,
    ),
    (None, Some("NOT KNOWN"), Some("m")),
];

const WORDS: [&str; 4] = ["OPEN", "connected", "NOT KNOWN", ""];

fn listed(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

/// Lines that are too long for their place, and a value that comes and goes beside a long label.
fn tight(count: RwSignal<u32>) -> impl IntoView {
    let comes = Signal::derive(move || count.get().is_multiple_of(2).then_some(12.5));
    view! {
        <div style:display="grid" style:grid-template-columns="repeat(4, 76px)" style:gap="4px">
            {[ReadoutSize::Compact, ReadoutSize::Fill]
                .into_iter()
                .map(|size| {
                    view! {
                        <Readout label="Speed" value=12345.0 unit="km/h" trend=Direction::Up size=size />
                    }
                })
                .collect_view()}
            <Readout
                label="A very long label of a value"
                value=comes
                unit="m"
                size=ReadoutSize::Compact
            />
        </div>
    }
}

/// A readout of `STEPS`; without `kept` as an app wrote it before, which moves.
fn stepping(count: RwSignal<u32>, size: ReadoutSize, kept: bool, pressed: bool) -> AnyView {
    let step = move || STEPS[count.get() as usize % STEPS.len()];
    let value = Signal::derive(move || step().0);
    let text = Signal::derive(move || step().1.map(str::to_string));
    let unit = Signal::derive(move || step().2.map(str::to_string));
    if !kept {
        return view! { <Readout label="Height" value=value text=text unit=unit size=size /> }
            .into_any();
    }
    let words = listed(&WORDS);
    if pressed {
        return view! {
            <Readout
                label="Height"
                value=value
                text=text
                unit=unit
                size=size
                widest=-1000.0
                widest_of=words
                widest_unit="km/h"
                on_click=Callback::new(|()| ())
            />
        }
        .into_any();
    }
    view! {
        <Readout
            label="Height"
            value=value
            text=text
            unit=unit
            size=size
            widest=-1000.0
            widest_of=words
            widest_unit="km/h"
        />
    }
    .into_any()
}

/// The readout in a row with a button, and a paragraph under them.
fn with_neighbours(readout: AnyView) -> impl IntoView {
    view! {
        <div style:display="flex" style:gap="8px" style:align-items="flex-start">
            {readout}
            <Button label="Next" />
        </div>
        <p data-below="">"What stands under it."</p>
    }
}

fn words() -> AnyView {
    let count = ticks();
    view! {
        <p data-ticks=move || count.get().to_string()>"Another content ten times a second."</p>
        {SIZES
            .into_iter()
            .map(|(size, name)| {
                view! {
                    <section class="gallery-state" data-state=format!("words-{name}")>
                        <h2>{format!("words-{name}")}</h2>
                        <Readouts>
                            {stepping(count, size, true, false)} {stepping(count, size, true, true)}
                        </Readouts>
                        {with_neighbours(stepping(count, size, true, false))}
                    </section>
                }
            })
            .collect_view()}
        {state(
            "words-not-kept",
            view! {
                <Readouts>
                    {stepping(count, ReadoutSize::Normal, false, false)}
                    {stepping(count, ReadoutSize::Fill, false, false)}
                </Readouts>
                {with_neighbours(stepping(count, ReadoutSize::Compact, false, false))}
            },
        )}
        {state(
            "words-whole",
            view! {
                <Readouts>
                    {SIZES
                        .into_iter()
                        .flat_map(|(size, _)| {
                            ["OPEN", "connected", "NOT KNOWN", "WWW", "jumping"].map(|word| (size, word))
                        })
                        .map(|(size, word)| {
                            view! {
                                <Readout label="Word" text=word widest_of=listed(&[word]) size=size />
                            }
                        })
                        .collect_view()}
                </Readouts>
            },
        )}
        {state("words-tight", tight(count))}
        {state(
            "words-odd",
            view! {
                <Readouts>
                    {SIZES
                        .into_iter()
                        .map(|(size, _)| {
                            let long = "Donaudampfschifffahrtsgesellschaftskapitaensmuetzenabzeichen";
                            view! {
                                <Readout label="60 letters" text=long widest_of=listed(&[long]) size=size />
                                <Readout label="60 letters, a number" value=3.5 unit="m" widest_of=listed(&[long]) size=size />
                            }
                        })
                        .collect_view()}
                    <Readout label="Only blank words" value=5.0 widest_of=listed(&["", " "]) widest=f64::NAN />
                    <Readout label="A longer unit" value=5.0 unit="m/s per second" widest_unit="m/s" />
                    <Readout label="A longer number" value=-1234567.0 widest_of=listed(&["on"]) widest=10.0 />
                </Readouts>
            },
        )}
    }
    .into_any()
}

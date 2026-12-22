//! The gallery page of 0.11.0's rows, disclosures, tiles and two small helpers: a block in a row,
//! a disclosure's line, a card without a cover, a Stat that is a link or a button, the colour key
//! and two fields side by side. `pages(area)` returns the page this file adds to `area`;
//! `mod.rs` appends it.

use aba_ui::geometry::Slot;
use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The page this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![PageDef {
            slug: "rows-tiles",
            title: "Rows with a body, disclosure lines, cards, keys and pairs",
            about: "0.11.0: a block inside a row's target, a line under a disclosure's title, a card without a cover, a Stat that is a link or a button, a colour key, two fields side by side.",
            frame: Frame::Gallery,
            view,
        }],
        _ => Vec::new(),
    }
}

const PICTURE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='80' height='80' viewBox='0 0 80 80'%3E%3Crect width='80' height='80' fill='%23c9d8c5'/%3E%3C/svg%3E";

fn view() -> AnyView {
    view! {
        {rows()}
        {disclosures()}
        {stats()}
        {cards()}
        {keys()}
        {pairs()}
    }
    .into_any()
}

fn two_bars() -> impl IntoView {
    view! {
        <ProgressBar label="Pages" value=120.0 max=300.0 value_text="120 of 300" />
        <ProgressBar label="Time" value=40.0 max=100.0 value_text="40 %" />
    }
}

fn rows() -> impl IntoView {
    let opened = RwSignal::new(0_u32);
    view! {
        {state(
            "row-body",
            view! {
                <RowList label="Goals">
                    <Row
                        title="Read more in the evenings before the lights go out"
                        meta="Ends in June"
                        value="40 %"
                        link="#goal-1"
                        lead=|| view! { <img src=PICTURE alt="" width="40" height="40" /> }
                        body=two_bars
                    />
                    <Row title="Sleep early" meta="Ends in May" link="#goal-2" body=two_bars />
                    <Row
                        title="Log button"
                        value="3"
                        on_click=Callback::new(move |()| opened.update(|n| *n += 1))
                        body=|| view! { <ProgressBar label="Steps" value=2.0 max=3.0 /> }
                    />
                    <Row title="No target" value="1" body=two_bars />
                </RowList>
                <p>"Opened "<span id="row-opened">{move || opened.get()}</span></p>
            },
        )}
        {state(
            "row-described",
            view! {
                <RowList label="Exercises">
                    <Row title="Bench press" meta="3 sets" value="60 kg" link="#bench" />
                    <Row title="Tomato" link="#tomato" end_icon=Icon::Heart end_label="Liked" />
                    <Row title="Plank" value="2:00" />
                </RowList>
            },
        )}
    }
}

fn disclosures() -> impl IntoView {
    let line = RwSignal::new("2 too little, 1 too much".to_string());
    let editing = RwSignal::new(false);
    view! {
        {state(
            "disclosure-line",
            view! {
                <Disclosure title="Nutrients" heading=3 count=3_u32 summary_line=line>
                    <p>"Iron, zinc and iodine."</p>
                </Disclosure>
                <Disclosure
                    title="How this was worked out and why the numbers differ between sources"
                    summary_line="A long line that says what stands inside, long enough to wrap onto a second and a third line on a narrow phone."
                    open=true
                >
                    <p>"Per serving."</p>
                </Disclosure>
                <button class="btn" type="button" id="new-line" on:click=move |_| line.set("All fine".into())>
                    "New numbers"
                </button>
                <button class="btn" type="button" id="no-line" on:click=move |_| line.set(String::new())>
                    "No numbers"
                </button>
            },
        )}
        {state(
            "disclosure-bind",
            view! {
                <Disclosure title="Rename" bind=editing summary_line="Old name">
                    <TextField label="Name" bind=RwSignal::new("Basil".to_string()) />
                    <button class="btn" type="button" id="save" on:click=move |_| editing.set(false)>
                        "Save"
                    </button>
                </Disclosure>
                <button class="btn" type="button" id="toggle-outside" on:click=move |_| editing.update(|e| *e = !*e)>
                    "Toggle from outside"
                </button>
            },
        )}
    }
}

fn stats() -> impl IntoView {
    let clicked = RwSignal::new(0_u32);
    let filter = RwSignal::new(1_u32);
    view! {
        {state(
            "stat-targets",
            view! {
                <Stats>
                    <Stat label="Waiting for you" value="3" note="since Monday" href="#waiting" />
                    <Stat
                        label="Best streak"
                        value="12"
                        on_click=Callback::new(move |()| clicked.update(|n| *n += 1))
                    />
                    <Stat
                        label="Open"
                        value="5"
                        href=Signal::derive(move || format!("#open-{}", filter.get()))
                    />
                    <Stat label="Balance" value="1,204.50" />
                </Stats>
                <p>"Clicked "<span id="stat-clicked">{move || clicked.get()}</span></p>
                <button class="btn" type="button" id="next-filter" on:click=move |_| filter.update(|n| *n += 1)>
                    "Next filter"
                </button>
            },
        )}
    }
}

fn cards() -> impl IntoView {
    view! {
        {state(
            "tile-cards",
            view! {
                <Tiles label="Packs">
                    <Tile
                        name="Water, H2O"
                        about="12 cards"
                        href="#water"
                        heading=3
                        label_view=|| view! { "Water, H" <sub>"2"</sub> "O" }
                        badges=|| view! { <Badge kind=BadgeKind::Ok>"Learned"</Badge> <Badge>"New"</Badge> }
                    >
                        <p>"Boils at 100 degrees."</p>
                        <p>"Freezes at 0 degrees."</p>
                    </Tile>
                    <Tile name="Antidisestablishmentarianism in a very long name" href="#long" heading=3>
                        <p>"A summary."</p>
                    </Tile>
                    <Tile name="Gases" about="Planned" planned=true heading=3 />
                </Tiles>
            },
        )}
    }
}

fn keys() -> impl IntoView {
    view! {
        {state(
            "color-key",
            view! {
                <ColorKey
                    label="Key"
                    entries=vec![
                        KeyEntry::new("Done", KeyColor::Series(Slot::nth(0))),
                        KeyEntry::new("Planned", KeyColor::Series(Slot::nth(1))).dashed(),
                        KeyEntry::new("Missed", KeyColor::Danger).outline(),
                        KeyEntry::new("Fine", KeyColor::Ok),
                        KeyEntry::new("Take care", KeyColor::Warn).dashed(),
                        KeyEntry::new("Something to know", KeyColor::Info).outline(),
                    ]
                />
            },
        )}
    }
}

fn pairs() -> impl IntoView {
    let from = RwSignal::new("1".to_string());
    let to = RwSignal::new("9".to_string());
    view! {
        {state(
            "field-pair",
            view! {
                <div class="fields">
                    <TextField label="Name" bind=RwSignal::new(String::new()) />
                    <FieldPair>
                        <TextField label="From" bind=from />
                        <TextField label="To" bind=to help="The last one counts too." />
                    </FieldPair>
                    <TextField label="Note" bind=RwSignal::new(String::new()) />
                </div>
            },
        )}
    }
}

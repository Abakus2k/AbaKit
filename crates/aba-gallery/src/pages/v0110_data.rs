//! The gallery pages of 0.11.0 for data: a table and a day list whose rows keep their identity,
//! Markdown tables with row headers and two footnoted blocks, and meters without a value text or
//! with a label of markup. The data are invented. `pages(area)` returns the pages this file adds
//! to `area`; `mod.rs` appends them.

use std::cmp::Ordering;
use std::time::Duration;

use aba_core::chart::Day;
use aba_ui::flows::markdown::Markdown;
use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![
            PageDef {
                slug: "kept-rows",
                title: "Rows that keep their record",
                about: "0.11.0: DataTable with a key: focus, a typed text and an open fold stay with their record through a sort, an insert and a live feed.",
                frame: Frame::Gallery,
                view: kept_rows,
            },
            PageDef {
                slug: "kept-days",
                title: "Days that keep their rows",
                about: "0.11.0: DayGroupList with a key, keyed by day and row.",
                frame: Frame::Gallery,
                view: kept_days,
            },
            PageDef {
                slug: "markdown-tables",
                title: "Markdown tables",
                about: "0.11.0: tables that stay in their frame, row headers and two footnoted blocks on one page.",
                frame: Frame::Gallery,
                view: markdown_tables,
            },
            PageDef {
                slug: "meter-texts",
                title: "Meters without a value text",
                about: "0.11.0: the number or percentage a meter and a bar write by themselves, and a label of markup.",
                frame: Frame::Gallery,
                view: meter_texts,
            },
        ],
        _ => Vec::new(),
    }
}

/// One record of the invented stock.
#[derive(Clone)]
struct Item {
    id: u32,
    name: &'static str,
    count: u32,
}

fn stock() -> Vec<Item> {
    vec![
        Item {
            id: 1,
            name: "Rope",
            count: 20,
        },
        Item {
            id: 2,
            name: "Buoy",
            count: 30,
        },
        Item {
            id: 3,
            name: "Shackle",
            count: 10,
        },
    ]
}

fn item_columns(used: RwSignal<String>) -> Vec<Column<Item>> {
    vec![
        Column::text("Item", |item: &Item| item.name.to_string()).row_header(),
        Column::text("Count", |item: &Item| item.count.to_string())
            .numeric()
            .sortable(|a: &Item, b: &Item| a.count.cmp(&b.count)),
        Column::new("Use", move |item: &Item| {
            let name = item.name;
            let label = format!("Use {name}");
            view! {
                <Button label=label on_click=Callback::new(move |_| used.set(name.to_string())) />
            }
            .into_any()
        }),
        Column::new("Note", |item: &Item| {
            let name = format!("Note for {}", item.name);
            view! {
                <input type="text" aria-label=name size="8" />
                <Disclosure title="More">
                    <p>"Kept in the dry store."</p>
                </Disclosure>
            }
            .into_any()
        }),
    ]
}

fn kept_rows() -> AnyView {
    let rows = RwSignal::new(stock());
    let used = RwSignal::new(String::new());
    let next = StoredValue::new(3_u32);
    let add = move |_| {
        next.update_value(|n| *n += 1);
        let id = next.get_value();
        rows.update(|rows| {
            rows.insert(
                0,
                Item {
                    id,
                    name: "Anchor",
                    count: 5,
                },
            );
        });
    };
    let tick = move || {
        rows.update(|rows| {
            for row in rows.iter_mut() {
                row.count += 1;
            }
        });
    };
    // Ten times a second, as a live feed does, once it is started.
    let feeding = RwSignal::new(false);
    if let Ok(timer) = set_interval_with_handle(
        move || {
            if feeding.try_get_untracked() == Some(true) {
                tick();
            }
        },
        Duration::from_millis(100),
    ) {
        on_cleanup(move || timer.clear());
    }
    let key = Callback::new(|item: Item| item.id.to_string());
    view! {
        <p>"Used: " <span data-used="">{move || used.get()}</span></p>
        {state(
            "kept-controls",
            view! {
                <div class="row-actions">
                    <Button label="Add above" class="add" on_click=Callback::new(add) />
                    <Button label="Count up" class="tick" on_click=Callback::new(move |_| tick()) />
                    <Button
                        label="Turn round"
                        class="turn"
                        on_click=Callback::new(move |_| rows.update(|rows| rows.reverse()))
                    />
                    <Button
                        label="Remove the first"
                        class="drop"
                        on_click=Callback::new(move |_| {
                            rows.update(|rows| {
                                if !rows.is_empty() {
                                    rows.remove(0);
                                }
                            })
                        })
                    />
                    <Button
                        label="Empty"
                        class="clear"
                        on_click=Callback::new(move |_| rows.set(Vec::new()))
                    />
                    <Button
                        label="Feed"
                        class="feed"
                        pressed=feeding
                        on_click=Callback::new(move |_| feeding.update(|on| *on = !*on))
                    />
                </div>
            },
        )}
        {state(
            "kept-versioned",
            view! {
                <Button
                    label="Count the first up"
                    class="tick-first"
                    on_click=Callback::new(move |_| {
                        rows.update(|rows| {
                            if let Some(first) = rows.first_mut() {
                                first.count += 1;
                            }
                        })
                    })
                />
                <DataTable
                    caption="Stock, by version"
                    columns=vec![
                        Column::text("Item", |item: &Item| item.name.to_string()).row_header(),
                        Column::text("Count", |item: &Item| item.count.to_string()).numeric(),
                        Column::new("Mine", |item: &Item| mine(item.name)),
                    ]
                    rows=rows
                    key=key
                    version=Callback::new(|item: Item| item.count.to_string())
                />
            },
        )}
        {state(
            "kept-table",
            view! {
                <DataTable
                    caption="Stock"
                    columns=item_columns(used)
                    rows=rows
                    key=key
                    id="kept-stock"
                    row_class=Callback::new(|item: Item| {
                        if item.count > 25 { "plenty".to_string() } else { String::new() }
                    })
                />
            },
        )}
    }
    .into_any()
}

/// A button that counts its own presses: state that lives in the cell that made it.
fn mine(name: &'static str) -> AnyView {
    let presses = RwSignal::new(0_u32);
    view! {
        <button
            type="button"
            class="btn mine"
            aria-label=format!("Mine for {name}")
            on:click=move |_| presses.update(|n| *n += 1)
        >
            {move || presses.get()}
        </button>
    }
    .into_any()
}

/// The entries of the invented log: a day, then its rows.
type Log = Vec<(Day, Vec<(u32, &'static str)>)>;

fn kept_days() -> AnyView {
    let day = |d| Day::from_ymd(2026, 12, d).unwrap_or(Day(0));
    let groups = RwSignal::new(Log::from([
        (
            day(16),
            vec![(1, "Checked the lines"), (2, "Filled the tank")],
        ),
        (day(15), vec![(3, "Washed the deck")]),
    ]));
    let used = RwSignal::new(String::new());
    let row = Callback::new(move |(_, text): (u32, &'static str)| {
        view! {
            <Button label=text on_click=Callback::new(move |_| used.set(text.to_string())) />
        }
        .into_any()
    });
    view! {
        <p>"Used: " <span data-used="">{move || used.get()}</span></p>
        {state(
            "days-controls",
            view! {
                <div class="row-actions">
                    <Button
                        label="Add a row above"
                        class="add-row"
                        on_click=Callback::new(move |_| {
                            groups.update(|g| g[0].1.insert(0, (9, "Coiled the hose")));
                        })
                    />
                    <Button
                        label="Add a day above"
                        class="add-day"
                        on_click=Callback::new(move |_| {
                            groups.update(|g| g.insert(0, (day(17), vec![(8, "Took stock")])));
                        })
                    />
                    <Button
                        label="Turn the days round"
                        class="turn"
                        on_click=Callback::new(move |_| groups.update(|g| g.reverse()))
                    />
                    <Button
                        label="Remove the first row"
                        class="drop-row"
                        on_click=Callback::new(move |_| {
                            groups.update(|g| {
                                if let Some((_, rows)) = g.first_mut()
                                    && !rows.is_empty()
                                {
                                    rows.remove(0);
                                }
                            })
                        })
                    />
                    <Button
                        label="Remove the first day"
                        class="drop-day"
                        on_click=Callback::new(move |_| {
                            groups.update(|g| {
                                if !g.is_empty() {
                                    g.remove(0);
                                }
                            })
                        })
                    />
                </div>
            },
        )}
        {state(
            "days-list",
            view! { <DayGroupList groups row key=Callback::new(|(id, _): (u32, &str)| id.to_string()) /> },
        )}
        {state(
            "days-versioned",
            view! {
                <DayGroupList
                    groups
                    row=Callback::new(|(_, text): (u32, &'static str)| mine(text))
                    key=Callback::new(|(id, _): (u32, &str)| id.to_string())
                    version=Callback::new(|(_, text): (u32, &str)| text.to_string())
                />
            },
        )}
    }
    .into_any()
}

/// A wide table with a link to another site in its last column: the hint for a screen reader
/// after it is placed past the frame's edge.
const WIDE: &str = "| Situation | Wind | Sea | Visibility | Who decides | Where to read |
|---|---|---|---|---|---|
| Crossing under sail | force 6 | two metres | five miles | the skipper | [Handbook](https://example.org/a) |
| Anchoring overnight | force 4 | half a metre | one mile | the watch | [Harbour notes](https://example.org/b) |";

const RULES: &str = "| Condition | R1 | R2 | R3 | R4 | R5 | R6 | R7 | R8 |
|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|
| Engine warm | yes | yes | yes | yes | no | no | no | no |
| Fuel above half | yes | yes | no | no | yes | yes | no | no |
| Crew aboard | yes | no | yes | no | yes | no | yes | no |";

fn markdown_tables() -> AnyView {
    let note = |n: u32| {
        format!(
            "## Note {n}\n\nStowed as planned.[^a] See [the start](#note-{n}).\n\n[^a]: Checked on day {n}."
        )
    };
    view! {
        {state("md-links", view! { <Markdown text=WIDE external_links=true /> })}
        {state("md-rules", view! { <Markdown text=RULES row_headers=true /> })}
        {state("md-plain", view! { <Markdown text=RULES /> })}
        {state(
            "md-two-notes",
            view! {
                <Markdown text=note(1) heading_ids=true footnotes=true id_prefix="one" class="note-one" />
                <Markdown text=note(2) heading_ids=true footnotes=true id_prefix="two" class="note-two" />
            },
        )}
    }
    .into_any()
}

fn meter_texts() -> AnyView {
    let value = RwSignal::new(0.1 + 0.2);
    let sorted = |a: &f64, b: &f64| a.partial_cmp(b).unwrap_or(Ordering::Equal);
    let mut steps = [62.0, 1500.0, 0.3];
    steps.sort_by(sorted);
    view! {
        {state(
            "texts-meter",
            view! {
                <Meter label="Share" value=value max=1.0 />
                <Button label="To a third" on_click=Callback::new(move |_| value.set(1.0 / 3.0)) />
            },
        )}
        {state("texts-progress", view! { <ProgressBar label="Upload" value=30.0 /> })}
        {state(
            "texts-markup",
            view! {
                <Meter
                    label="Mass flow"
                    label_view=|| view! { "m" <sub>"flow"</sub> }
                    value=2.0
                    max=5.0
                />
                <ProgressBar
                    label="Mass filled"
                    label_view=|| view! { "m" <sub>"filled"</sub> }
                    value=40.0
                />
            },
        )}
        {state(
            "texts-odd",
            view! {
                <Meter label="Nothing measured" value=f64::NAN max=f64::INFINITY />
                <ProgressBar label="Nothing done" value=f64::NAN />
            },
        )}
    }
    .into_any()
}

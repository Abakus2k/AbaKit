//! The gallery pages of 0.12.0 for columns that stand still and lights for an answer: tables
//! with widths under a live feed (and the same table without them), their edge cases, and
//! `AnswerLight`s that go through yes, no and not known in both sizes. The data are invented.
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
                slug: "fixed-columns",
                title: "Columns that stand still",
                about: "0.12.0: DataTable with widths in digits and cells on one line, under a live feed.",
                frame: Frame::Gallery,
                view: fixed_columns,
            },
            PageDef {
                slug: "answer-lights",
                title: "Lights for an answer",
                about: "0.12.0: AnswerLight through yes, no and not known, in both sizes.",
                frame: Frame::Gallery,
                view: answer_lights,
            },
        ],
        _ => Vec::new(),
    }
}

/// One invented measuring point.
#[derive(Clone)]
struct Point {
    id: u32,
    name: String,
    value: String,
    state: &'static str,
    age: String,
}

/// The thirty rows at step `step`: every second step brings a digit more, a long name and "not
/// received".
fn points(step: u32) -> Vec<Point> {
    (1..=30)
        .map(|id| {
            let long = step % 2 == 1 && id % 3 == 0;
            let more = step % 2 == 1 && id % 2 == 0;
            Point {
                id,
                name: if long {
                    format!("Sensor {id} at the far end of the north side of the old shed")
                } else {
                    format!("Sensor {id}")
                },
                value: if more {
                    format!("{}.{id:02}", 100_000 + step)
                } else {
                    format!("{id}.{step}")
                },
                state: if step % 2 == 1 && id % 4 == 0 {
                    "not received"
                } else {
                    "ok"
                },
                age: format!("{} s", if more { 100 + step } else { step }),
            }
        })
        .collect()
}

fn columns(fixed: bool) -> Vec<Column<Point>> {
    let name = Column::text("Name", |p: &Point| p.name.clone())
        .row_header()
        .sortable(|a, b| a.id.cmp(&b.id));
    let value = Column::text("Value", |p: &Point| p.value.clone())
        .numeric()
        .sortable(|a, b| a.value.cmp(&b.value));
    let state = Column::text("State", |p: &Point| p.state.to_string());
    let age = Column::text("Age", |p: &Point| p.age.clone()).numeric();
    if fixed {
        vec![
            name.one_line(),
            value.width_chars(9).one_line(),
            state.width_chars(8).one_line(),
            age.width_chars(5).one_line(),
        ]
    } else {
        vec![name, value, state, age]
    }
}

/// The thirty rows, fed twice a second once the feed is started.
#[component]
fn Fed(fixed: bool) -> impl IntoView {
    let step = RwSignal::new(0_u32);
    let feeding = RwSignal::new(false);
    if let Ok(timer) = set_interval_with_handle(
        move || {
            if feeding.try_get_untracked() == Some(true) {
                step.try_update(|n| *n += 1);
            }
        },
        Duration::from_millis(500),
    ) {
        on_cleanup(move || timer.clear());
    }
    let rows = Signal::derive(move || points(step.get()));
    view! {
        <p class="btn-row">
            <button type="button" class="btn run" on:click=move |_| feeding.set(true)>
                "Run the feed"
            </button>
            <button type="button" class="btn step" on:click=move |_| step.update(|n| *n += 1)>
                "One step"
            </button>
        </p>
        <DataTable
            caption="Readings"
            columns=columns(fixed)
            rows=rows
            key=Callback::new(|p: Point| p.id.to_string())
        />
        <button type="button" class="btn below" data-step=move || step.get().to_string()>
            "Below the table"
        </button>
    }
}

/// A total of nine digits.
#[derive(Clone)]
struct Sum {
    name: &'static str,
    amount: &'static str,
    note: &'static str,
}

fn sum_columns() -> Vec<Column<Sum>> {
    vec![
        Column::text("Item", |s: &Sum| s.name.to_string())
            .row_header()
            .width_chars(9)
            .one_line(),
        Column::text("Amount", |s: &Sum| s.amount.to_string())
            .numeric()
            .width_chars(9)
            .one_line(),
        Column::text("Note", |s: &Sum| s.note.to_string()).one_line(),
    ]
}

fn nine() -> AnyView {
    let rows = vec![
        Sum {
            name: "888888888",
            amount: "888888888",
            note: "A note that is much longer than the column has room for on any screen, on a phone as on a desk, and so it is cut at the end with an ellipsis while the title keeps every word of it.",
        },
        Sum {
            name: "Spare",
            amount: "1",
            note: "",
        },
    ];
    let total = vec![Sum {
        name: "Total",
        amount: "888888888",
        note: "all",
    }];
    view! { <DataTable caption="Nine digits" columns=sum_columns() rows=rows footer=total /> }
        .into_any()
}

/// Nine bold digits in a row header and in the foot of columns whose cells may wrap.
fn bold() -> AnyView {
    let columns = vec![
        Column::text("Item", |s: &Sum| s.name.to_string())
            .row_header()
            .width_chars(9),
        Column::text("Amount", |s: &Sum| s.amount.to_string())
            .numeric()
            .width_chars(9),
        // A free column takes what is left, so the two others are as wide as they asked for.
        Column::text("Note", |s: &Sum| s.note.to_string()).one_line(),
    ];
    let sum = |name, amount| Sum {
        name,
        amount,
        note: "",
    };
    let rows = vec![sum("888888888", "888888888")];
    let total = vec![sum("Total", "888888888")];
    view! { <DataTable caption="Bold digits" columns=columns rows=rows footer=total /> }.into_any()
}

/// A reference row whose note spans two columns, a long header title in a narrow column, and an
/// empty table.
fn edges() -> AnyView {
    let spanning = || {
        vec![
            Column::text("Name", |r: &(&'static str, &'static str, &'static str)| {
                r.0.to_string()
            })
            .row_header()
            .one_line(),
            Column::text(
                "Temperature of the inner wall",
                |r: &(&'static str, &'static str, &'static str)| r.1.to_string(),
            )
            .numeric()
            .sortable(|a, b| a.1.cmp(b.1))
            .width_chars(7)
            .one_line()
            .span_when(2, |r| r.2.is_empty()),
            Column::text("Note", |r: &(&'static str, &'static str, &'static str)| {
                r.2.to_string()
            })
            .width_chars(8)
            .one_line(),
        ]
    };
    let rows = vec![
        ("Wall", "21.4", "steady"),
        ("Reference", "not measured", ""),
    ];
    let none: Vec<(&'static str, &'static str, &'static str)> = Vec::new();
    view! {
        <DataTable caption="Spanning" columns=spanning() rows=rows />
        <DataTable caption="Empty" columns=spanning() rows=none />
    }
    .into_any()
}

fn stacked() -> AnyView {
    view! { <DataTable caption="Stacked" columns=columns(true) rows=points(1) stacked=true /> }
        .into_any()
}

fn fixed_columns() -> AnyView {
    view! {
        {state("fixed-live", view! { <Fed fixed=true /> })}
        {state("free-live", view! { <Fed fixed=false /> })}
        {state("fixed-nine", nine())}
        {state("fixed-bold", bold())}
        {state("fixed-edges", edges())}
        {state("fixed-stacked", stacked())}
    }
    .into_any()
}

/// The next answer: yes, no, not known.
fn next(answer: Option<bool>) -> Option<bool> {
    match answer {
        Some(true) => Some(false),
        Some(false) => None,
        None => Some(true),
    }
}

/// A panel of lights whose answers a button moves on.
#[component]
fn Panel(size: LampSize, announce: bool) -> impl IntoView {
    let answer = RwSignal::new(Some(true));
    view! {
        <Annunciator label="Channels" announce=announce>
            <AnswerLight
                label="Gate sensor"
                answer=answer
                size=size
                yes_word="connected"
                no_word="OPEN"
                unknown_word="not known"
            />
            <AnswerLight
                label="Spare channel with a very long name that has to wrap on a phone"
                answer=answer
                size=size
                yes_word="ready"
                no_word="no connection to the box"
                unknown_word="?"
            />
            <StatusLight label="Radio" state=LampState::Ok size=size />
        </Annunciator>
        <button type="button" class="btn next" on:click=move |_| answer.update(|a| *a = next(*a))>
            "Next answer"
        </button>
        <p class="below">"Below the lights."</p>
    }
}

/// Lights beside big readouts, in a row of the app's own.
#[component]
fn Beside() -> impl IntoView {
    let answer = RwSignal::new(Some(true));
    view! {
        <div style:display="flex" style:flex-wrap="wrap" style:gap="8px">
            <Readout label="Altitude" value=1234.0 unit="m" size=ReadoutSize::Big />
            <AnswerLight
                label="Gate sensor"
                answer=answer
                size=LampSize::Big
                yes_word="connected"
                no_word="OPEN"
                unknown_word="not known"
            />
            <AnswerLight label="Fault" answer=answer />
        </div>
        <button type="button" class="btn next" on:click=move |_| answer.update(|a| *a = next(*a))>
            "Next answer"
        </button>
        <p class="below">"Below the row."</p>
    }
}

/// A big light for states with long words, whose time comes with the first change.
#[component]
fn Radio() -> impl IntoView {
    let up = RwSignal::new(true);
    let state = Signal::derive(move || {
        if up.get() {
            LampState::Ok
        } else {
            LampState::Warning
        }
    });
    let word = Signal::derive(move || {
        Some(
            if up.get() {
                "Link is steady"
            } else {
                "Not connected"
            }
            .to_string(),
        )
    });
    view! {
        <Annunciator label="Radio" announce=false>
            <StatusLight label="Radio link" state=state state_text=word size=LampSize::Big />
        </Annunciator>
        <button type="button" class="btn next" on:click=move |_| up.update(|u| *u = !*u)>
            "Another state"
        </button>
        <p class="below">"Below the radio."</p>
    }
}

/// The three answers as they stand, for the signs.
#[component]
fn Signs(size: LampSize) -> impl IntoView {
    view! {
        <Annunciator label="Signs" announce=false>
            <AnswerLight label="Yes" answer=Some(true) size=size />
            <AnswerLight label="No" answer=Some(false) size=size />
            <AnswerLight label="Neither" answer=None size=size />
        </Annunciator>
    }
}

fn answer_lights() -> AnyView {
    view! {
        {state("answers", view! { <Panel size=LampSize::Normal announce=true /> })}
        {state("answers-big", view! { <Panel size=LampSize::Big announce=false /> })}
        {state("answers-beside", view! { <Beside /> })}
        {state("status-big", view! { <Radio /> })}
        {state("signs", view! { <Signs size=LampSize::Normal /> })}
        {state("signs-big", view! { <Signs size=LampSize::Big /> })}
    }
    .into_any()
}

//! The gallery page of 0.13.0 for the rows of a status list: lamps that are links, lamps without
//! their box as the line of a fold, and texts of a fixed number of lines, each with a button that
//! changes what a feed would change. The data are invented.
//! `pages(area)` returns the pages this file adds to `area`; `mod.rs` appends them.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![PageDef {
            slug: "status-rows",
            title: "Rows of a status list",
            about: "0.13.0: lamps as links and as the line of a fold, texts of fixed lines.",
            frame: Frame::Gallery,
            view: status_rows,
        }],
        _ => Vec::new(),
    }
}

/// The states a press walks through, with a word of the page's own for some.
const STATES: [(LampState, Option<&str>); 5] = [
    (LampState::Ok, None),
    (LampState::Caution, None),
    (
        LampState::Warning,
        Some("No connection to the box in the shed"),
    ),
    (LampState::Unknown, None),
    (LampState::Off, None),
];

/// A state that a button moves on, and the word the lamp shows for it.
#[derive(Clone, Copy)]
struct Feed {
    step: RwSignal<usize>,
}

impl Feed {
    fn new() -> Feed {
        Feed {
            step: RwSignal::new(0),
        }
    }

    fn state(self) -> Signal<LampState> {
        Signal::derive(move || STATES[self.step.get() % STATES.len()].0)
    }

    fn word(self) -> Signal<Option<String>> {
        Signal::derive(move || STATES[self.step.get() % STATES.len()].1.map(str::to_string))
    }

    fn button(self) -> impl IntoView {
        view! {
            <button type="button" class="btn next" on:click=move |_| self.step.update(|n| *n += 1)>
                "Next state"
            </button>
        }
    }
}

/// Lamps that lead somewhere, in a panel that says nothing and on their own with a voice.
#[component]
fn Links() -> impl IntoView {
    let feed = Feed::new();
    let shut = Signal::derive(move || match feed.step.get() % 3 {
        0 => Some(true),
        1 => Some(false),
        _ => None,
    });
    view! {
        <Annunciator label="Areas" announce=false>
            <StatusLight
                label="Backup"
                state=feed.state()
                state_text=feed.word()
                href="#led-to-backup"
            />
            <AnswerLight
                label="Gate"
                answer=shut
                yes_word="shut"
                no_word="open"
                unknown_word="no signal"
                href="#led-to-gate"
            />
        </Annunciator>
        {feed.button()}
        <p class="below">"Below the links."</p>
    }
}

/// A lamp that leads somewhere (to another address with every state) and says its changes itself.
#[component]
fn Announced() -> impl IntoView {
    let feed = Feed::new();
    let to = Signal::derive(move || format!("#led-to-pump-{}", feed.step.get()));
    view! {
        <StatusLight label="Pump" state=feed.state() href=to announce=true />
        {feed.button()}
        <p class="below">"Below the pump."</p>
    }
}

/// Lamps without their box beside a text.
#[component]
fn Beside() -> impl IntoView {
    let feed = Feed::new();
    let answer = Signal::derive(move || Some(feed.step.get() % 2 == 1));
    view! {
        <div>
            "The pump: "
            <StatusLight label="Pump" state=feed.state() state_text=feed.word() bare=true />
            " and the gate: "
            <AnswerLight
                label="Gate"
                answer=answer
                yes_word="connected to the far end of the north side of the old shed"
                no_word="open"
                bare=true
            />
        </div>
        {feed.button()}
        <p class="below">"Below the text."</p>
    }
}

/// Folds whose line is a lamp.
#[component]
fn Folds() -> impl IntoView {
    let feed = Feed::new();
    let answer = Signal::derive(move || match feed.step.get() % 3 {
        0 => Some(true),
        1 => Some(false),
        _ => None,
    });
    view! {
        <Disclosure
            title="Backup"
            id="fold-backup"
            title_view=move || {
                view! {
                    <StatusLight
                        label="Backup"
                        state=feed.state()
                        state_text=feed.word()
                        bare=true
                    />
                }
            }
        >
            <p>"Two checks."</p>
        </Disclosure>
        <Disclosure
            title="Gate"
            id="fold-gate"
            heading=3
            count=2_u32
            title_view=move || {
                view! {
                    <AnswerLight
                        label="Gate sensor at the far end of the north side of the old shed"
                        answer=answer
                        yes_word="connected"
                        no_word="OPEN"
                        unknown_word="not known"
                        bare=true
                    />
                }
            }
        >
            <p>"One check."</p>
        </Disclosure>
        {feed.button()}
        <p class="below">"Below the folds."</p>
    }
}

const SHORT: &str = "Fine.";
const LONG: &str = "The last copy is thirty hours old, the one before it failed because the disk \
    was full, and nothing has tried again since then; the job runs every night at three and keeps \
    seven copies on the other machine.";
const WORD: &str = "certificate_of_the_second_machine_behind_the_shed_expires_in_three_days_and_\
    nobody_renewed_it";

/// The texts a press walks through: none, short, very long, one long word.
fn text(step: usize) -> Option<String> {
    [None, Some(SHORT), Some(LONG), Some(WORD)][step % 4].map(str::to_string)
}

/// Rows whose second line has two lines, each a step further in the texts than the one above.
#[component]
fn Rows() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let meta = move |at: usize| Signal::derive(move || text(step.get() + at));
    view! {
        <RowList>
            <Row title="db-1" meta=meta(0) meta_lines=2 />
            <Row title="db-2" meta=meta(1) meta_lines=2 value="3 h" />
            <Row title="db-3" meta=meta(2) meta_lines=2 link="#led-to-db-3" />
            <Row title="db-4" meta=meta(3) meta_lines=2 />
        </RowList>
        <RowList class="fours">
            <Row title="One line" meta=meta(2) meta_lines=1 />
            <Row title="Three lines" meta=meta(2) meta_lines=3 />
            <Row title="Four lines" meta=meta(2) meta_lines=4 />
        </RowList>
        <button type="button" class="btn next" on:click=move |_| step.update(|n| *n += 1)>
            "Other texts"
        </button>
        <p class="below">"Below the rows."</p>
    }
}

/// One invented check.
#[derive(Clone)]
struct Check {
    name: &'static str,
    detail: String,
}

/// A table whose details have two lines, plain or stacked.
#[component]
fn Checks(stacked: bool) -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let rows = Signal::derive(move || {
        ["db-1", "db-2", "db-3", "db-4"]
            .into_iter()
            .enumerate()
            .map(|(at, name)| Check {
                name,
                detail: text(step.get() + at).unwrap_or_default(),
            })
            .collect::<Vec<_>>()
    });
    let columns = vec![
        Column::text("Name", |c: &Check| c.name.to_string())
            .row_header()
            .width_chars(6),
        Column::text("Detail", |c: &Check| c.detail.clone()).lines(2),
        Column::text("Short", |c: &Check| c.detail.clone())
            .width_chars(8)
            .lines(1),
    ];
    view! {
        <DataTable caption="Checks" columns=columns rows=rows stacked=stacked />
        <button type="button" class="btn next" on:click=move |_| step.update(|n| *n += 1)>
            "Other texts"
        </button>
        <p class="below">"Below the table."</p>
    }
}

fn status_rows() -> AnyView {
    view! {
        {state("lamp-links", view! { <Links /> })}
        {state("lamp-announce", view! { <Announced /> })}
        {state("lamp-beside", view! { <Beside /> })}
        {state("lamp-folds", view! { <Folds /> })}
        {state("row-lines", view! { <Rows /> })}
        {state("table-lines", view! { <Checks stacked=false /> })}
        {state("table-lines-stacked", view! { <Checks stacked=true /> })}
    }
    .into_any()
}

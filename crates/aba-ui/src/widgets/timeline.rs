//! An ordered list of expected steps and where it stands (0.10.0): done, current, overdue,
//! skipped or waiting, with times before and after a zero time.
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `live/timeline*`, which the maud
//! twin (`aba_kit::ui::EventTimeline`) matches. The rules (what is overdue, what was skipped) are
//! [`aba_core::timeline`].
//!
//! It stands upright where it has less than 700 px and lies along the line where it has more (the
//! room of its own place counts, not the window's). The app gives `now` as often as it likes: the
//! list is written anew only when a step changes its state or its time.

use aba_core::fill;
use aba_core::timeline::{TimelineSpec, rows};
use leptos::prelude::*;

pub use aba_core::format::relative_time;
pub use aba_core::timeline::{StepState, TimelineStep};

use super::common::class_attr;
use super::live::{SETTLE_MS, settled};
use crate::icon::icon as draw;
use crate::lang::{lang, texts};

/// Expected steps in their order, each with its state (a drawing and a word) and its time.
///
/// ```ignore
/// <EventTimeline label="Run" now=seconds_since_start grace=2.0 steps=vec![
///     TimelineStep::new("Valves open").at(-5.0).done(-4.8),
///     TimelineStep::new("Start").at(0.0),
///     TimelineStep::new("Cut-off").at(12.0),
/// ] />
/// ```
#[component]
pub fn EventTimeline(
    /// What the steps are of; it names the list.
    #[prop(into)]
    label: Signal<String>,
    /// The steps, in their expected order.
    #[prop(into)]
    steps: Signal<Vec<TimelineStep>>,
    /// The seconds since the zero time (negative before it). Without it no step is overdue.
    #[prop(optional, into)]
    now: MaybeProp<f64>,
    /// How many seconds late a step may be before it is overdue.
    #[prop(optional)]
    grace: f64,
    /// The decimals of the seconds in a time.
    #[prop(optional)]
    digits: u8,
    /// The name of the zero time, written in front of every time ("T").
    #[prop(default = "T".to_string(), into)]
    zero: String,
    /// Tells a screen reader which step is current or overdue when that changes.
    #[prop(optional)]
    announce: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let spec = TimelineSpec {
        zero,
        grace,
        digits,
    };
    let shown = Memo::new(move |_| {
        let now = now.get().filter(|now| now.is_finite());
        steps.with(|steps| rows(lang(), steps, now, &spec))
    });
    let said = announce.then(|| {
        let change = Signal::derive(move || {
            shown.with(|rows| {
                rows.iter()
                    .find(|row| row.now)
                    .map(|row| {
                        let word = row.state.word(lang());
                        fill(
                            texts().live.changed,
                            &[("name", &row.label), ("state", word)],
                        )
                    })
                    .unwrap_or_default()
            })
        });
        let said = settled(change, SETTLE_MS);
        view! { <span class="sr-only" role="status">{move || said.get()}</span> }
    });
    let items = move || {
        shown
            .get()
            .into_iter()
            .map(|row| {
                view! {
                    <li
                        class=format!("timeline-step {}", row.state.class())
                        aria-current=row.now.then_some("step")
                    >
                        <span class="timeline-mark" aria-hidden="true">
                            {draw(row.state.icon())}
                        </span>
                        <span class="timeline-name">{row.label}</span>
                        {row.time.map(|time| view! { <span class="timeline-time">{time}</span> })}
                        {row.plan.map(|plan| view! { <span class="timeline-plan">{plan}</span> })}
                        <span class="timeline-state">{row.state.word(lang())}</span>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <div class=class_attr("timeline", class)>
            <ol class="timeline-steps" aria-label=move || label.get()>
                {items}
            </ol>
            {said}
        </div>
    }
}

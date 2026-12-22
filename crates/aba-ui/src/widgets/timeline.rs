//! An ordered list of expected steps and where it stands (0.10.0): done, current, overdue,
//! skipped or waiting, and since 0.11.0 a problem (it happened and is bad), with times before and
//! after a zero time.
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `live/timeline*`, which the maud
//! twin (`aba_kit::ui::EventTimeline`) matches. The rules (what is overdue, what was skipped) are
//! [`aba_core::timeline`].
//!
//! It stands upright where it has less than 700 px and lies along the line where it has more (the
//! room of its own place counts, not the window's). The app gives `now` as often as it likes: the
//! list is written anew only when a step changes its state or its time.

use aba_core::timeline::{TimelineRow, TimelineSpec, rows};
use aba_core::{Lang, fill};
use leptos::prelude::*;

pub use aba_core::format::relative_time;
pub use aba_core::timeline::{StepState, TimelineStep};

use super::common::class_attr;
use super::live::{SETTLE_MS, settled};
use crate::icon::icon as draw;
use crate::lang::lang;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_voice_says_the_current_step_and_the_latest_problem() {
        let said = |steps: &[TimelineStep]| {
            let spec = TimelineSpec::default();
            said_of(Lang::English, &rows(Lang::English, steps, Some(5.0), &spec))
        };
        let open = TimelineStep::new("Cut-off").at(12.0);
        assert_eq!(said(std::slice::from_ref(&open)), "Cut-off: Current");
        let first = TimelineStep::new("Pump jammed").done(2.0).problem();
        let second = TimelineStep::new("Valve stuck").done(3.0).problem();
        assert_eq!(
            said(&[first.clone(), second, open]),
            "Cut-off: Current. Valve stuck: Problem"
        );
        assert_eq!(said(&[first]), "Pump jammed: Problem");
        assert_eq!(said(&[]), "");
    }
}

/// What the live region says: the current (or overdue) step, and behind it the latest step that
/// is a problem. Without a problem it is the current step alone.
fn said_of(lang: Lang, rows: &[TimelineRow]) -> String {
    let sentence = |row: &TimelineRow| {
        fill(
            aba_core::texts::texts(lang).live.changed,
            &[("name", &row.label), ("state", row.state.word(lang))],
        )
    };
    let now = rows.iter().find(|row| row.now);
    let problem = rows.iter().rfind(|row| row.state == StepState::Problem);
    now.into_iter()
        .chain(problem)
        .map(sentence)
        .collect::<Vec<_>>()
        .join(". ")
}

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
    /// Tells a screen reader which step is current or overdue when that changes, and the latest
    /// step that is a problem.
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
        let change = Signal::derive(move || shown.with(|rows| said_of(lang(), rows)));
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

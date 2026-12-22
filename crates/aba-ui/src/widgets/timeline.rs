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
use super::live::SETTLE_MS;
use crate::icon::icon as draw;
use crate::lang::lang;
use crate::util::{after, in_browser};

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(steps: &[TimelineStep]) -> Vec<TimelineRow> {
        rows(Lang::English, steps, Some(5.0), &TimelineSpec::default())
    }

    fn told(before: &[TimelineStep], after: &[TimelineStep]) -> (Option<String>, Option<String>) {
        news(Lang::English, &drawn(before), &drawn(after))
    }

    fn some(text: &str) -> Option<String> {
        Some(text.to_string())
    }

    #[test]
    fn the_voice_says_a_problem_once_with_its_time() {
        let open = TimelineStep::new("Cut-off").at(12.0);
        let jam = |at: f64| TimelineStep::new("Pump jammed").done(at).problem();
        let one = [jam(2.0), open.clone()];
        let two = [jam(2.0), jam(3.0), open.clone()];
        assert_eq!(
            told(std::slice::from_ref(&open), &one),
            (None, some("Pump jammed: Problem, T+0:02"))
        );
        // A second one of the same name is another sentence.
        assert_eq!(
            told(&one, &two),
            (None, some("Pump jammed: Problem, T+0:03"))
        );
        // A step that moves on says nothing about the old problems.
        let done = [jam(2.0), jam(3.0), open.done(5.0)];
        assert_eq!(told(&two, &done), (some("Cut-off: Done"), None));
        // A problem that is gone is taken out of the region, so it is said when it comes back.
        assert_eq!(told(&two, &one), (None, some("")));
        assert_eq!(told(&two, &two), (None, None));
    }

    #[test]
    fn the_voice_says_the_step_that_changed_and_the_end() {
        let step = |name: &str, at: f64| TimelineStep::new(name).at(at);
        // A second step becomes overdue behind the first.
        assert_eq!(
            told(
                &[step("Start", 1.0), step("Climb", 10.0)],
                &[step("Start", 1.0), step("Climb", 2.0)]
            ),
            (some("Climb: Overdue"), None)
        );
        assert_eq!(
            told(
                &[step("Start", 6.0).done(1.0), step("Climb", 10.0)],
                &[step("Start", 6.0).done(1.0), step("Climb", 10.0).done(4.0)]
            ),
            (some("Climb: Done"), None)
        );
    }

    #[test]
    fn steps_that_arrive_late_are_said_as_the_current_one_and_the_latest_problem() {
        let jam = |name: &str| TimelineStep::new(name).done(2.0).problem();
        let steps = [
            jam("Pump jammed"),
            jam("Valve stuck"),
            TimelineStep::new("Climb").at(1.0),
            TimelineStep::new("Cut-off").at(2.0),
        ];
        assert_eq!(
            told(&[], &steps),
            (some("Climb: Overdue"), some("Valve stuck: Problem, T+0:02"))
        );
        assert_eq!(again("a", "a".to_string()), "a\u{a0}");
        assert_eq!(again("a\u{a0}", "a".to_string()), "a");
        assert_eq!(again("", String::new()), "");
    }
}

/// What the two live regions say after the list changed from `before` to `after`: first the steps
/// that became current or overdue (or the last one done, when nothing is open any more), second the
/// steps that became a problem, each with its time. `None` leaves a region as it is.
fn news(
    lang: Lang,
    before: &[TimelineRow],
    after: &[TimelineRow],
) -> (Option<String>, Option<String>) {
    let sentence = |row: &TimelineRow| {
        fill(
            aba_core::texts::texts(lang).live.changed,
            &[("name", &row.label), ("state", row.state.word(lang))],
        )
    };
    let under_way =
        |row: &TimelineRow| matches!(row.state, StepState::Current | StepState::Overdue);
    let open = |row: &TimelineRow| under_way(row) || row.state == StepState::Waiting;
    let problem = |row: &TimelineRow| row.state == StepState::Problem;

    let became: Vec<&TimelineRow> = if before.is_empty() {
        // The steps have just arrived: the one that is under way.
        after.iter().filter(|row| row.now).collect()
    } else {
        fresh(before, after, under_way)
    };
    let current = if !became.is_empty() {
        Some(
            became
                .into_iter()
                .map(sentence)
                .collect::<Vec<_>>()
                .join(". "),
        )
    } else if before.iter().any(open) && !after.iter().any(open) {
        (after.iter().rfind(|row| row.state == StepState::Done)).map(sentence)
    } else {
        None
    };

    let mut new = fresh(before, after, problem);
    if before.is_empty() {
        new.drain(..new.len().saturating_sub(1));
    }
    let gone = !fresh(after, before, problem).is_empty();
    let problems = if new.is_empty() {
        gone.then(String::new)
    } else {
        let with_time = |row: &TimelineRow| match &row.time {
            Some(time) => format!("{}, {time}", sentence(row)),
            None => sentence(row),
        };
        Some(
            new.into_iter()
                .map(with_time)
                .collect::<Vec<_>>()
                .join(". "),
        )
    };
    (current, problems)
}

/// The rows of `after` that `of` picks and that `before` does not have: the same name, state and
/// time as often as there.
fn fresh<'a>(
    before: &[TimelineRow],
    after: &'a [TimelineRow],
    of: impl Fn(&TimelineRow) -> bool,
) -> Vec<&'a TimelineRow> {
    let same = |a: &TimelineRow, b: &TimelineRow| {
        a.label == b.label && a.state == b.state && a.time == b.time
    };
    after
        .iter()
        .enumerate()
        .filter(|(i, row)| {
            of(row)
                && after[..=*i].iter().filter(|other| same(other, row)).count()
                    > before.iter().filter(|other| same(other, row)).count()
        })
        .map(|(_, row)| row)
        .collect()
}

/// `next` as a region that says `said` hears it: the same words once more are only said when the
/// text changes, so they get or lose a space at the end.
fn again(said: &str, next: String) -> String {
    if !next.is_empty() && said == next {
        next + "\u{a0}"
    } else {
        next
    }
}

/// What the two live regions hold: the list is compared with what was last heard once it stayed
/// the same for a moment, so a state that flickers is not said.
fn voice(shown: Memo<Vec<TimelineRow>>) -> (RwSignal<String>, RwSignal<String>) {
    let current = RwSignal::new(String::new());
    let problems = RwSignal::new(String::new());
    if in_browser() {
        let newest = StoredValue::new(0_u64);
        let heard = StoredValue::new(None::<Vec<TimelineRow>>);
        Effect::new(move |_| {
            let rows = shown.get();
            let lang = lang();
            let mine = newest.try_update_value(|n| {
                *n += 1;
                *n
            });
            // What is there when the page opens is not said.
            if heard.with_value(Option::is_none) {
                heard.set_value(Some(rows));
                return;
            }
            after(SETTLE_MS, move || {
                if newest.try_get_value() != mine {
                    return;
                }
                let Some(Some(before)) = heard.try_get_value() else {
                    return;
                };
                let (now, problem) = news(lang, &before, &rows);
                heard.try_set_value(Some(rows));
                for (region, next) in [(current, now), (problems, problem)] {
                    if let Some(next) = next {
                        region.try_update(|said| *said = again(said, next));
                    }
                }
            });
        });
    }
    (current, problems)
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
    /// Tells a screen reader which step became current or overdue and when the last one is done,
    /// and, in a second region, each step that became a problem with its time. What is in the list
    /// when it is first drawn is not said.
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
        let (current, problems) = voice(shown);
        view! {
            <span class="sr-only" role="status">{move || current.get()}</span>
            <span class="sr-only" role="status">{move || problems.get()}</span>
        }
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

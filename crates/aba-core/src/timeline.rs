//! The steps of an expected sequence and where it stands (0.10.0): what both twins of the event
//! timeline show. Times are seconds before (negative) or after a zero time that the app names.

use crate::format::relative_time;
use crate::icon::Icon;
use crate::lang::{Lang, fill};
use crate::texts::texts;

/// Where one step stands.
///
/// [`StepState::Problem`] is new in 0.11.0, so a `match` over every state needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StepState {
    /// Its turn comes later.
    #[default]
    Waiting,
    /// The one that is under way or comes next.
    Current,
    Done,
    /// It should have happened by now.
    Overdue,
    /// It was left out.
    Skipped,
    /// It happened, and it is bad (a lost connection, a jammed pump).
    Problem,
}

impl StepState {
    pub const ALL: [StepState; 6] = [
        StepState::Waiting,
        StepState::Current,
        StepState::Done,
        StepState::Overdue,
        StepState::Skipped,
        StepState::Problem,
    ];

    /// The class beside `.timeline-step`.
    pub const fn class(self) -> &'static str {
        match self {
            StepState::Waiting => "waiting",
            StepState::Current => "current",
            StepState::Done => "done",
            StepState::Overdue => "overdue",
            StepState::Skipped => "skipped",
            StepState::Problem => "problem",
        }
    }

    /// The drawing in the step's mark: another one per state.
    pub const fn icon(self) -> Icon {
        match self {
            StepState::Waiting => Icon::Clock,
            StepState::Current => Icon::Play,
            StepState::Done => Icon::Check,
            StepState::Overdue => Icon::Warning,
            StepState::Skipped => Icon::SkipForward,
            StepState::Problem => Icon::WarningOctagon,
        }
    }

    pub fn word(self, lang: Lang) -> &'static str {
        let t = texts(lang).live;
        match self {
            StepState::Waiting => t.waiting,
            StepState::Current => t.current,
            StepState::Done => t.done,
            StepState::Overdue => t.overdue,
            StepState::Skipped => t.skipped,
            StepState::Problem => t.problem,
        }
    }
}

/// One expected step of a timeline.
///
/// ```
/// use aba_core::timeline::TimelineStep;
///
/// let burn = TimelineStep::new("Main burn").at(2.0).done(2.4);
/// assert_eq!(burn.label(), "Main burn");
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimelineStep {
    label: String,
    at: Option<f64>,
    done: Option<f64>,
    state: Option<StepState>,
}

impl TimelineStep {
    pub fn new(label: impl Into<String>) -> TimelineStep {
        TimelineStep {
            label: label.into(),
            ..TimelineStep::default()
        }
    }

    /// When it is expected, in seconds from the zero time.
    pub fn at(mut self, seconds: f64) -> TimelineStep {
        self.at = Some(seconds).filter(|s| s.is_finite());
        self
    }

    /// When it happened, in seconds from the zero time.
    pub fn done(mut self, seconds: f64) -> TimelineStep {
        self.done = Some(seconds).filter(|s| s.is_finite());
        self
    }

    /// It was left out.
    pub fn skipped(self) -> TimelineStep {
        self.state(StepState::Skipped)
    }

    /// It happened, and it is bad: the step shows its own sign and word in the danger colour.
    /// When it happened is [`TimelineStep::done`]. It does not count as done for the rule that an
    /// open step before a done one was skipped: a lost connection says nothing about the steps
    /// before it, so a step that the sequence did pass is marked [`TimelineStep::skipped`] by the
    /// app.
    ///
    /// ```
    /// use aba_core::timeline::{StepState, TimelineStep, states};
    ///
    /// let lost = TimelineStep::new("Pump jammed").done(21.0).problem();
    /// assert_eq!(states(&[lost], Some(30.0), 0.0), [StepState::Problem]);
    /// ```
    pub fn problem(self) -> TimelineStep {
        self.state(StepState::Problem)
    }

    /// The app's own state in the place of the one [`rows`] works out (a step that is done at an
    /// unknown time).
    pub fn state(mut self, state: StepState) -> TimelineStep {
        self.state = Some(state);
        self
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

/// How a timeline is written and judged.
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineSpec {
    /// The name of the zero time in front of a time (`T`).
    pub zero: String,
    /// How many seconds late a step may be before it is overdue.
    pub grace: f64,
    /// The decimals of the seconds.
    pub digits: u8,
}

impl Default for TimelineSpec {
    fn default() -> Self {
        TimelineSpec {
            zero: "T".to_string(),
            grace: 0.0,
            digits: 0,
        }
    }
}

/// A step as it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineRow {
    pub label: String,
    pub state: StepState,
    /// When it happened, else when it is expected.
    pub time: Option<String>,
    /// "planned T+0:12", when it happened at another time than expected.
    pub plan: Option<String>,
    /// The first step that is still open (`aria-current="step"`).
    pub now: bool,
}

/// The state of every step at `now` (seconds from the zero time, `None` when it is not known).
///
/// The app's own state wins. A step with a time it happened is done; one before a later step that
/// is done was skipped; one whose expected time is more than `grace` past is overdue; of the
/// others the first open one is current and the rest wait.
pub fn states(steps: &[TimelineStep], now: Option<f64>, grace: f64) -> Vec<StepState> {
    let is_done = |step: &TimelineStep| match step.state {
        Some(state) => state == StepState::Done,
        None => step.done.is_some(),
    };
    let last_done = steps.iter().rposition(is_done);
    let mut open_before = false;
    steps
        .iter()
        .enumerate()
        .map(|(i, step)| {
            let late = step
                .at
                .zip(now)
                .is_some_and(|(at, now)| now - at > grace.max(0.0));
            let state = step.state.unwrap_or(if step.done.is_some() {
                StepState::Done
            } else if last_done.is_some_and(|last| i < last) {
                StepState::Skipped
            } else if late {
                StepState::Overdue
            } else if open_before {
                StepState::Waiting
            } else {
                StepState::Current
            });
            open_before |= matches!(
                state,
                StepState::Current | StepState::Overdue | StepState::Waiting
            );
            state
        })
        .collect()
}

/// The steps as both twins write them.
pub fn rows(
    lang: Lang,
    steps: &[TimelineStep],
    now: Option<f64>,
    spec: &TimelineSpec,
) -> Vec<TimelineRow> {
    let time = |seconds: f64| relative_time(lang, &spec.zero, seconds, spec.digits);
    let states = states(steps, now, spec.grace);
    let open = states
        .iter()
        .position(|state| matches!(state, StepState::Current | StepState::Overdue));
    steps
        .iter()
        .zip(states)
        .enumerate()
        .map(|(i, (step, state))| {
            let expected = step.at.map(time);
            let happened = step.done.map(time);
            let plan = expected
                .as_ref()
                .filter(|plan| happened.as_ref().is_some_and(|time| time != *plan))
                .map(|plan| fill(texts(lang).live.planned, &[("time", plan)]));
            TimelineRow {
                label: step.label.clone(),
                state,
                time: happened.or(expected),
                plan,
                now: open == Some(i),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use StepState::*;

    fn step(at: f64) -> TimelineStep {
        TimelineStep::new("step").at(at)
    }

    #[test]
    fn the_first_open_step_is_current_until_it_is_late() {
        let steps = [step(0.0).done(0.0), step(10.0), step(20.0)];
        assert_eq!(states(&steps, Some(5.0), 0.0), [Done, Current, Waiting]);
        assert_eq!(states(&steps, Some(10.0), 0.0), [Done, Current, Waiting]);
        assert_eq!(states(&steps, Some(10.5), 0.0), [Done, Overdue, Waiting]);
        assert_eq!(states(&steps, Some(10.5), 2.0), [Done, Current, Waiting]);
        assert_eq!(states(&steps, Some(30.0), 0.0), [Done, Overdue, Overdue]);
        // Without a clock nothing is late.
        assert_eq!(states(&steps, None, 0.0), [Done, Current, Waiting]);
        assert!(states(&[], Some(1.0), 0.0).is_empty());
    }

    #[test]
    fn an_open_step_before_a_done_one_was_skipped() {
        let steps = [step(0.0), step(10.0).done(9.0), step(20.0)];
        assert_eq!(states(&steps, Some(12.0), 0.0), [Skipped, Done, Current]);
        let all = [step(0.0).done(0.0), step(10.0).skipped()];
        assert_eq!(states(&all, Some(50.0), 0.0), [Done, Skipped]);
    }

    #[test]
    fn the_apps_state_wins() {
        let steps = [step(0.0).state(Done), step(10.0).state(Waiting), step(20.0)];
        assert_eq!(states(&steps, Some(50.0), 0.0), [Done, Waiting, Overdue]);
    }

    #[test]
    fn a_row_has_the_time_it_happened_and_the_plan_where_they_differ() {
        let steps = [
            step(-10.0).done(-10.0),
            step(2.0).done(3.4),
            step(65.0),
            TimelineStep::new("open end"),
        ];
        let rows = rows(Lang::English, &steps, Some(4.0), &TimelineSpec::default());
        let times: Vec<_> = rows.iter().map(|r| r.time.as_deref()).collect();
        assert_eq!(
            times,
            [Some("T\u{2212}0:10"), Some("T+0:03"), Some("T+1:05"), None]
        );
        assert_eq!(rows[0].plan, None);
        assert_eq!(rows[1].plan.as_deref(), Some("planned T+0:02"));
        let now: Vec<_> = rows.iter().map(|r| r.now).collect();
        assert_eq!(now, [false, false, true, false]);
    }

    #[test]
    fn every_state_has_a_drawing_and_a_word_of_its_own() {
        let icons: std::collections::HashSet<_> = StepState::ALL.iter().map(|s| s.icon()).collect();
        assert_eq!(icons.len(), StepState::ALL.len());
        for lang in [Lang::English, Lang::German] {
            let words: std::collections::HashSet<_> =
                StepState::ALL.iter().map(|s| s.word(lang)).collect();
            assert_eq!(words.len(), StepState::ALL.len());
        }
    }

    #[test]
    fn a_problem_step_happened_is_never_open_and_skips_nothing() {
        // Between two reached steps: it keeps its time and is not the current one.
        let steps = [
            step(0.0).done(0.0),
            TimelineStep::new("Pump jammed").done(4.0).problem(),
            step(10.0).done(10.0),
            step(20.0),
        ];
        assert_eq!(
            states(&steps, Some(12.0), 0.0),
            [Done, Problem, Done, Current]
        );
        let shown = rows(Lang::English, &steps, Some(12.0), &TimelineSpec::default());
        assert_eq!(shown[1].time.as_deref(), Some("T+0:04"));
        let now: Vec<_> = shown.iter().map(|r| r.now).collect();
        assert_eq!(now, [false, false, false, true]);
        // A problem after an open step does not say that the open one was left out, and one that
        // is late is not overdue: it happened.
        let steps = [step(0.0), step(10.0).done(30.0).problem()];
        assert_eq!(states(&steps, Some(35.0), 0.0), [Overdue, Problem]);
        let planned = rows(Lang::German, &steps, Some(35.0), &TimelineSpec::default());
        assert_eq!(planned[1].plan.as_deref(), Some("geplant T+0:10"));
        assert_eq!(planned[1].state.word(Lang::German), "Störung");
        // Builder order does not matter.
        let other = TimelineStep::new("x").problem().done(1.0);
        assert_eq!(other, TimelineStep::new("x").done(1.0).problem());
    }
}

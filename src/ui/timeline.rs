//! Expected steps on a server-rendered page (0.10.0): the twin of aba-ui's `EventTimeline`, with
//! the same markup (fixtures `live/timeline*`) and the same rules (`aba_core::timeline`).

use aba_core::Lang;
pub use aba_core::format::relative_time;
pub use aba_core::timeline::{StepState, TimelineStep};
use aba_core::timeline::{TimelineSpec, rows};
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::class_list;

/// Expected steps in their order, each with its state (done, current, overdue, skipped, waiting,
/// and since 0.11.0 problem, [`TimelineStep::problem`]: a drawing and a word) and its time before
/// or after a zero time. Upright on a phone, along the
/// line where there is room.
///
/// ```
/// use aba_kit::{Lang, ui::{EventTimeline, TimelineStep}};
///
/// let run = EventTimeline::new(Lang::English, "Run", [
///     TimelineStep::new("Start").at(0.0).done(0.0),
///     TimelineStep::new("Cut-off").at(12.0),
/// ])
/// .now(15.0);
/// let html = maud::Render::render(&run).into_string();
/// assert!(html.contains("T+0:12") && html.contains("Overdue"));
/// ```
#[derive(Debug, Clone)]
pub struct EventTimeline {
    lang: Lang,
    label: String,
    steps: Vec<TimelineStep>,
    now: Option<f64>,
    spec: TimelineSpec,
    class: Option<String>,
}

impl EventTimeline {
    pub fn new(
        lang: Lang,
        label: impl Into<String>,
        steps: impl IntoIterator<Item = TimelineStep>,
    ) -> EventTimeline {
        EventTimeline {
            lang,
            label: label.into(),
            steps: steps.into_iter().collect(),
            now: None,
            spec: TimelineSpec::default(),
            class: None,
        }
    }

    /// The seconds since the zero time (negative before it). Without it no step is overdue.
    pub fn now(mut self, seconds: f64) -> EventTimeline {
        self.now = Some(seconds).filter(|s| s.is_finite());
        self
    }

    /// How many seconds late a step may be before it is overdue.
    pub fn grace(mut self, seconds: f64) -> EventTimeline {
        self.spec.grace = seconds;
        self
    }

    /// The decimals of the seconds in a time.
    pub fn digits(mut self, digits: u8) -> EventTimeline {
        self.spec.digits = digits;
        self
    }

    /// The name of the zero time, written in front of every time ("T").
    pub fn zero(mut self, name: impl Into<String>) -> EventTimeline {
        self.spec.zero = name.into();
        self
    }

    /// An extra class of the app (layout only).
    pub fn class(mut self, class: impl Into<String>) -> EventTimeline {
        self.class = Some(class.into());
        self
    }
}

impl Render for EventTimeline {
    fn render(&self) -> Markup {
        let rows = rows(self.lang, &self.steps, self.now, &self.spec);
        html! {
            div class=(class_list("timeline", &[self.class.as_deref()])) {
                ol class="timeline-steps" aria-label=(self.label) {
                    @for row in &rows {
                        li class=(format!("timeline-step {}", row.state.class()))
                            aria-current=[row.now.then_some("step")] {
                            span class="timeline-mark" aria-hidden="true" {
                                (icon(row.state.icon()))
                            }
                            span class="timeline-name" { (row.label) }
                            @if let Some(time) = &row.time {
                                span class="timeline-time" { (time) }
                            }
                            @if let Some(plan) = &row.plan {
                                span class="timeline-plan" { (plan) }
                            }
                            span class="timeline-state" { (row.state.word(self.lang)) }
                        }
                    }
                }
            }
        }
    }
}

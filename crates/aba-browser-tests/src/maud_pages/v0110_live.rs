//! The maud gallery's page of the 0.11.0 additions to the live displays, served at
//! `/maud/v0110-live`. The states have the names of the Leptos pages (`/data/timeline-problem`,
//! `/data/pointer-sizes`, `/widgets/notice-big`), so a test can open both and compare what they
//! draw.

use aba_kit::ui::{
    BearingPointer, EventTimeline, Notice, NoticeKind, NoticeSize, ReadoutSize, TimelineStep,
};
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0110-live",
    title: "Timeline problem, large pointer, big notice",
    about: "0.11.0: the maud twins of the problem step, BearingPointer in Big and Fill and the big Notice.",
    body: live_page,
}];

fn live_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let steps = [
        TimelineStep::new("Valves open").at(-10.0).done(-10.0),
        TimelineStep::new("Start").at(0.0).done(0.0),
        TimelineStep::new("Pump jammed").done(21.0).problem(),
        TimelineStep::new("Pump freed").done(34.0),
        TimelineStep::new("Cut-off").at(65.0),
    ];
    let pointer = |from: Option<&str>, far: f64, size: ReadoutSize| {
        let pointer = BearingPointer::new(lang, "Landing point", Some(318.0))
            .distance(far)
            .size(size);
        match from {
            Some(from) => pointer.from(from),
            None => pointer,
        }
    };
    html! {
        (state("timeline-problem", html! {
            (EventTimeline::new(lang, "Run with a jammed pump", steps).now(40.0))
        }))
        (state("pointer-big", html! {
            (pointer(Some("from this phone"), 380.0, ReadoutSize::Big))
        }))
        (state("pointer-fill-wide", html! {
            div class="gallery-box-wide" { (pointer(None, 380.0, ReadoutSize::Fill)) }
        }))
        (state("notice-big-kinds", html! {
            (Notice::new(NoticeKind::Warn, "The room is getting cold.")
                .title("Close the window")
                .size(NoticeSize::Big))
            (Notice::new(NoticeKind::Error, "The tank is nearly full. Close the valve?").size(NoticeSize::Big))
        }))
    }
}

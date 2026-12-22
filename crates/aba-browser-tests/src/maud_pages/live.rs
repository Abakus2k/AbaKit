//! The maud gallery's page of the 0.10.0 live displays, served at `/maud/live`. The states have
//! the names of the Leptos pages (`/data/readout` and the others), so a test can open both and
//! compare what they draw.

use aba_kit::ui::{Direction, LiveState, Readout, ReadoutSize, readouts};
use maud::{Markup, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "live",
    title: "Live displays",
    about: "0.10.0: the maud twins of Readout and the other live displays, as they were when the page was rendered.",
    body: live_page,
}];

fn live_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    html! {
        (state("readout-states", readouts([
            Readout::new(lang, "Altitude", Some(1234.5)).unit("m").trend(Direction::Up),
            Readout::new(lang, "Temperature", Some(71.25)).unit("°C").state(LiveState::Caution),
            Readout::new(lang, "Battery", Some(3.12)).unit("V").digits(2)
                .state(LiveState::Warning).trend(Direction::Down),
            Readout::new(lang, "Speed", Some(12.0)).unit("m/s")
                .state(LiveState::Stale).state_text("Stale, 12 s"),
            Readout::new(lang, "Pressure", None).unit("hPa"),
            Readout::new(lang, "Mode", None).text("Standby"),
        ])))
        (state("readout-big", html! {
            (Readout::new(lang, "Altitude above the start", Some(-1234.5)).unit("m")
                .trend(Direction::Flat).lowest(-1300.0).highest(12.25).size(ReadoutSize::Big))
        }))
    }
}

//! The maud gallery's page of the 0.12.0 readouts, served at `/maud/v0120-press`: a readout that is
//! a link as a whole beside a plain one, in every size and state, and one that keeps the room of
//! words and units. The states have names like those of `/data/readout-press` and
//! `/data/readout-words`.

use aba_kit::ui::{Direction, LiveState, Readout, ReadoutSize, StatusStrip, readouts};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "v0120-press",
    title: "Readouts that are links, room for words",
    about: "0.12.0: the maud twins of the pressable Readout (a link) and of its room for words and units.",
    body: press_page,
}];

const SIZES: [(ReadoutSize, &str); 4] = [
    (ReadoutSize::Normal, "press-pairs-normal"),
    (ReadoutSize::Big, "press-pairs-big"),
    (ReadoutSize::Fill, "press-pairs-fill"),
    (ReadoutSize::Compact, "press-pairs-compact"),
];

fn press_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let states = [
        LiveState::Normal,
        LiveState::Caution,
        LiveState::Warning,
        LiveState::Stale,
    ];
    let one = |size, state| {
        Readout::new(lang, "Altitude", Some(1234.5))
            .note("est.")
            .unit("m")
            .trend(Direction::Up)
            .state(state)
            .size(size)
    };
    // The same room, whatever is in it.
    let kept = |readout: Readout| {
        readout
            .widest(-1000.0)
            .widest_of(["OPEN", "connected", "NOT KNOWN"])
            .widest_unit("km/h")
    };
    html! {
        @for (size, name) in SIZES {
            (state(name, readouts(states.into_iter().flat_map(|state| {
                [one(size, state), one(size, state).href("#details")]
            }))))
        }
        (state("press-strip", StatusStrip::new("Values that are links", states.map(|state| {
            one(ReadoutSize::Compact, state).href("#details")
        })).render()))
        (state("words-normal", readouts([
            kept(Readout::new(lang, "Height", None).text("OPEN")),
            kept(Readout::new(lang, "Height", None).text("connected").unit("m")),
            kept(Readout::new(lang, "Height", Some(3.5)).unit("km/h")),
            kept(Readout::new(lang, "Height", None)),
            kept(Readout::new(lang, "Height", None).text("a text wider than all of the words")),
        ])))
    }
}

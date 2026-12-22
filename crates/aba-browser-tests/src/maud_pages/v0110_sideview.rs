//! The maud gallery's page of the side view (0.11.0), served at `/maud/side-view`. The drawing
//! is invented; the states have the names of the Leptos page.

use aba_kit::ui::{AxisMark, AxisMarkKind, Outline, SideView};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "side-view",
    title: "Side view",
    about: "0.11.0: the maud twin of SideView: a long thing drawn to scale, without a script.",
    body: page,
}];

fn page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    let plate = |label: &str| {
        SideView::new(lang, label)
            .outline(Outline::outside([
                (0.0, 0.1),
                (2.0, 0.1),
                (2.0, -0.1),
                (0.0, -0.1),
            ]))
            .mark(AxisMark::new(0.0, "Front edge", AxisMarkKind::Triangle))
            .mark(AxisMark::new(0.9, "Lifting eye", AxisMarkKind::Diamond))
            .mark(AxisMark::new(
                0.95,
                "Centre of mass",
                AxisMarkKind::Quartered,
            ))
            .mark(AxisMark::new(2.0, "Rear edge", AxisMarkKind::Circle))
    };
    html! {
        (state("side-follows", plate("Plate").render()))
        (state("side-lying", plate("Plate, lying").standing(false).render()))
        (state("side-standing", plate("Plate, standing").standing(true).render()))
        (state("side-empty", SideView::new(lang, "Nothing yet").render()))
    }
}

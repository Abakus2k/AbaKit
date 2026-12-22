//! `aba_kit::ui::SideView` against its fixtures (tests/contract/sideview/, docs/markup-contract.md
//! section 5j), which aba-ui's widget matches too (crates/aba-ui/tests/contract_sideview.rs), so
//! the two cannot drift.

use aba_kit::ui::{AxisMark, AxisMarkKind, Outline, SideView};
use maud::Render;

use super::{EN, check};

/// Every fixture of tests/contract/sideview/ this file compares.
pub(super) const TESTED: &[&str] = &[
    "sideview/sideview",
    "sideview/sideview-lying",
    "sideview/sideview-standing",
    "sideview/sideview-empty",
];

/// An invented tube of 2 m with a nose, a part inside, a highlighted one and a line.
fn tube() -> Vec<Outline> {
    vec![
        Outline::highlighted([(1.5, 0.04), (1.8, 0.04), (1.8, -0.04), (1.5, -0.04)]),
        Outline::outside([
            (0.0, 0.0),
            (0.2, 0.05),
            (2.0, 0.05),
            (2.0, -0.05),
            (0.2, -0.05),
        ]),
        Outline::inside([(0.5, 0.03), (1.0, 0.03), (1.0, -0.03), (0.5, -0.03)]),
        Outline::outside([(1.8, 0.05), (2.0, 0.12)]).open(),
    ]
}

fn full() -> SideView {
    SideView::new(EN, "Tube")
        .outlines(tube())
        .mark(AxisMark::new(1.2, "Balance point", AxisMarkKind::Quartered))
        .mark(AxisMark::new(1.55, "Pressure point", AxisMarkKind::Circle))
        .description("The pressure point is behind the balance point.")
}

#[test]
fn every_sideview_fixture_is_compared() {
    aba_contract::assert_every_fixture_tested("sideview", TESTED);
}

#[test]
fn a_drawing_that_follows_its_box_holds_both_directions() {
    check("sideview/sideview", full().render());
}

#[test]
fn a_drawing_set_to_lie_or_to_stand_holds_one() {
    let two = |view: SideView| {
        view.outline(Outline::outside([(0.0, 0.0), (1.0, 0.1), (1.0, -0.1)]))
            .mark(AxisMark::new(0.5, "Eye", AxisMarkKind::Diamond))
            .mark(AxisMark::new(0.9, "Foot", AxisMarkKind::Triangle))
    };
    check(
        "sideview/sideview-lying",
        two(SideView::new(EN, "Wedge")).standing(false).render(),
    );
    check(
        "sideview/sideview-standing",
        two(SideView::new(EN, "Wedge"))
            .standing(true)
            .class("wide")
            .render(),
    );
}

#[test]
fn nothing_to_draw_is_said() {
    check(
        "sideview/sideview-empty",
        SideView::new(EN, "Tube").render(),
    );
}

//! `SideView` against its fixtures (tests/contract/sideview/, docs/markup-contract.md section
//! 5j), which the maud twin matches too (tests/contract_sideview.rs of aba-kit): the same things
//! drawn, rendered on the host (Leptos' `ssr`).

use aba_ui::*;
use leptos::prelude::*;

#[track_caller]
fn check<V: IntoView + 'static>(name: &str, build: impl FnOnce() -> V) {
    let html = in_lang(Lang::English, || build().to_html());
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[]);
    aba_contract::assert_fixture(name, &html);
}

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

fn wedge() -> Vec<Outline> {
    vec![Outline::outside([(0.0, 0.0), (1.0, 0.1), (1.0, -0.1)])]
}

fn two() -> Vec<AxisMark> {
    vec![
        AxisMark::new(0.5, "Eye", AxisMarkKind::Diamond),
        AxisMark::new(0.9, "Foot", AxisMarkKind::Triangle),
    ]
}

#[test]
fn a_drawing_that_follows_its_box_holds_both_directions() {
    check("sideview/sideview", || {
        let marks = vec![
            AxisMark::new(1.2, "Balance point", AxisMarkKind::Quartered),
            AxisMark::new(1.55, "Pressure point", AxisMarkKind::Circle),
        ];
        view! {
            <SideView
                label="Tube"
                outlines=tube()
                marks=marks
                description="The pressure point is behind the balance point."
            />
        }
    });
}

#[test]
fn a_drawing_set_to_lie_or_to_stand_holds_one() {
    check("sideview/sideview-lying", || {
        view! { <SideView label="Wedge" outlines=wedge() marks=two() standing=false /> }
    });
    check("sideview/sideview-standing", || {
        view! { <SideView label="Wedge" outlines=wedge() marks=two() standing=true class="wide" /> }
    });
}

#[test]
fn nothing_to_draw_is_said() {
    check(
        "sideview/sideview-empty",
        || view! { <SideView label="Tube" /> },
    );
}

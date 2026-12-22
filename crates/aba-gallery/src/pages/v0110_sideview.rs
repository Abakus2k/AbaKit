//! The gallery page of `SideView` (0.11.0). The drawings are invented: a small submersible and a
//! few plain shapes. `pages(area)` returns the page this file adds to `area`; `mod.rs` appends it.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The page this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Data => vec![PageDef {
            slug: "side-view",
            title: "Side view",
            about: "0.11.0: a long thing drawn to scale from the side, with named marks on its axis and a ruler; lying, or standing in a narrow place.",
            frame: Frame::Gallery,
            view,
        }],
        _ => Vec::new(),
    }
}

/// A submersible 2.4 m long: hull, pressure sphere, battery, mast and rudder.
fn submersible() -> Vec<Outline> {
    vec![
        Outline::outside([
            (0.0, 0.0),
            (0.1, 0.1),
            (0.35, 0.17),
            (1.7, 0.17),
            (2.4, 0.05),
            (2.4, -0.05),
            (1.7, -0.17),
            (0.35, -0.17),
            (0.1, -0.1),
        ]),
        Outline::inside([
            (0.4, 0.1),
            (0.75, 0.12),
            (0.95, 0.0),
            (0.75, -0.12),
            (0.4, -0.1),
        ]),
        Outline::highlighted([(1.15, -0.04), (1.65, -0.04), (1.65, -0.14), (1.15, -0.14)]),
        Outline::outside([(1.0, 0.17), (1.0, 0.32), (1.2, 0.32)]).open(),
        Outline::outside([(2.1, 0.1), (2.4, 0.25), (2.4, 0.05)]),
    ]
}

/// Two marks close together.
fn balance(second: f64) -> Vec<AxisMark> {
    vec![
        AxisMark::new(1.2, "Centre of mass", AxisMarkKind::Quartered),
        AxisMark::new(second, "Centre of buoyancy", AxisMarkKind::Circle),
    ]
}

/// A plate of 2 m by 20 cm, so a test can measure the scale.
fn plate() -> Vec<Outline> {
    vec![Outline::outside([
        (0.0, 0.1),
        (2.0, 0.1),
        (2.0, -0.1),
        (0.0, -0.1),
    ])]
}

fn four() -> Vec<AxisMark> {
    vec![
        AxisMark::new(0.0, "Front edge", AxisMarkKind::Triangle),
        AxisMark::new(0.9, "Lifting eye", AxisMarkKind::Diamond),
        AxisMark::new(0.95, "Centre of mass", AxisMarkKind::Quartered),
        AxisMark::new(2.0, "Rear edge", AxisMarkKind::Circle),
    ]
}

fn view() -> AnyView {
    let second = RwSignal::new(1.25);
    let marks = Signal::derive(move || balance(second.get()));
    view! {
        {state(
            "side-follows",
            view! {
                <SideView
                    label="Submersible"
                    outlines=submersible()
                    marks=marks
                    description="The centre of buoyancy is behind the centre of mass."
                />
                <Button label="Move the second mark" on_click=Callback::new(move |_| second.set(1.6)) />
            },
        )}
        {state(
            "side-lying",
            view! { <SideView label="Plate, lying" outlines=plate() marks=four() standing=false /> },
        )}
        {state(
            "side-standing",
            view! {
                <div data-box="" style:height="640px">
                    <SideView label="Plate, standing" outlines=plate() marks=four() standing=true />
                </div>
            },
        )}
        {state(
            "side-narrow",
            view! {
                <div data-box="" style:width="300px" style:max-width="100%">
                    <SideView label="Submersible in a narrow place" outlines=submersible() marks=balance(1.25) />
                </div>
            },
        )}
        {state(
            "side-boxed",
            view! {
                <div data-box="" style:width="300px" style:max-width="100%" style:height="300px">
                    <SideView label="Plate in a low box" outlines=plate() marks=four() />
                </div>
            },
        )}
        {state(
            "side-tiny",
            view! {
                <div data-box="" style:width="240px">
                    <SideView label="Plate, lying, tiny" outlines=plate() marks=four() standing=false />
                    <SideView
                        label="A thick block, tiny"
                        outlines=vec![
                            Outline::outside([(0.0, 0.3), (1.0, 0.3), (1.0, -0.3), (0.0, -0.3)]),
                        ]
                        marks=vec![
                            AxisMark::new(0.0, "Front edge", AxisMarkKind::Triangle),
                            AxisMark::new(0.5, "Centre of mass", AxisMarkKind::Quartered),
                            AxisMark::new(1.0, "Rear edge", AxisMarkKind::Circle),
                        ]
                    />
                </div>
            },
        )}
        {state(
            "side-legible",
            view! {
                <div class="legible">
                    <SideView label="Submersible, high legibility" outlines=submersible() marks=balance(1.25) />
                </div>
            },
        )}
        {state(
            "side-odd",
            view! {
                <SideView
                    label="A ball, with marks before and behind it"
                    outlines=vec![
                        Outline::outside([(0.0, 0.0), (0.5, 0.5), (1.0, 0.0), (0.5, -0.5)]),
                        Outline::inside([(f64::NAN, 0.0)]),
                    ]
                    marks=vec![
                        AxisMark::new(-0.4, "Before the tip", AxisMarkKind::Diamond),
                        AxisMark::new(1.3, "Behind the end", AxisMarkKind::Triangle),
                        AxisMark::new(f64::INFINITY, "Nowhere", AxisMarkKind::Circle),
                    ]
                />
                <SideView label="Nothing yet" />
            },
        )}
    }
    .into_any()
}

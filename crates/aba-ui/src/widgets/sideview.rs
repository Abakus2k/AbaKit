//! A long thing drawn to scale from the side (0.11.0).
//!
//! Markup: docs/markup-contract.md, section 5j, and the fixtures `sideview/*`, which the maud
//! twin (`aba_kit::ui::SideView`) matches. The geometry, the places of the labels and the
//! sentence for a screen reader are [`aba_core::sideview`].
//!
//! The drawing is SVG with attributes only: no script measures anything. A drawing that follows
//! its box holds both directions, and the stylesheet shows the one that fits.

use aba_core::sideview::{
    Band, Lying, MarkDraw, ROOM_FOLLOWING, ROOM_LYING, Ruler, ShapeDraw, SideFlag, Standing,
    has_drawing, lying, said, standing as draw_standing,
};
use leptos::prelude::*;

pub use aba_core::sideview::{AxisMark, AxisMarkKind, Outline, OutlineKind};

use super::common::join_class;
use crate::lang::{lang, texts};
use crate::util::uid;

fn shapes(view_box: String, shapes: Vec<ShapeDraw>) -> impl IntoView {
    view! {
        <svg class="sideview-shape" viewBox=view_box focusable="false">
            {shapes
                .into_iter()
                .map(|shape| view! { <path class=shape.class d=shape.d></path> })
                .collect_view()}
        </svg>
    }
}

fn marks(marks: Vec<MarkDraw>) -> impl IntoView {
    marks
        .into_iter()
        .map(|mark| {
            view! {
                <svg class="sideview-mark" x=mark.x y=mark.y>
                    <path class="sideview-ring" d=mark.shape></path>
                    {(!mark.ink.is_empty()).then(|| view! { <path class="sideview-ink" d=mark.ink></path> })}
                </svg>
            }
        })
        .collect_view()
}

/// The labels above or below the lying drawing.
fn band(band: Band) -> impl IntoView {
    (band.height > 0).then(|| {
        view! {
            <svg class="sideview-flags" width="100%" height=band.height.to_string() focusable="false">
                {band
                    .flags
                    .into_iter()
                    .map(|flag| {
                        view! {
                            <line class="sideview-leader" x1=flag.x.clone() y1=flag.line.0.to_string() x2=flag.x.clone() y2=flag.line.1.to_string()></line>
                            <text x=flag.x y=flag.y.to_string() dx=flag.dx text-anchor=flag.anchor>{flag.text}</text>
                        }
                    })
                    .collect_view()}
            </svg>
        }
    })
}

fn lying_view(drawing: Lying) -> impl IntoView {
    let Lying {
        view_box,
        shapes: paths,
        marks: places,
        axis,
        above,
        below,
        ruler,
    } = drawing;
    // The part of each leader line that crosses the drawing, to the axis.
    let leaders: Vec<(String, String, String)> = above
        .flags
        .iter()
        .map(|flag| (flag.x.clone(), "0".to_string(), axis.clone()))
        .chain(
            below
                .flags
                .iter()
                .map(|flag| (flag.x.clone(), axis.clone(), "100%".to_string())),
        )
        .collect();
    let Ruler { from, to, ticks } = ruler;
    view! {
        <div class="sideview-draw lying" aria-hidden="true">
            {band(above)}
            <div class="sideview-plot">
                {shapes(view_box, paths)}
                <svg class="sideview-over" width="100%" height="100%" focusable="false">
                    {leaders
                        .into_iter()
                        .map(|(x, from, to)| {
                            view! { <line class="sideview-leader" x1=x.clone() y1=from x2=x y2=to></line> }
                        })
                        .collect_view()}
                    {marks(places)}
                </svg>
            </div>
            {self::band(below)}
            <svg class="sideview-ruler" width="100%" height="24" focusable="false">
                <line class="sideview-leader" x1=from y1="5" x2=to y2="5"></line>
                {ticks
                    .into_iter()
                    .map(|tick| {
                        view! {
                            <line class="sideview-leader" x1=tick.at.clone() y1="2" x2=tick.at.clone() y2="8"></line>
                            <text x=tick.at y="21" text-anchor=tick.anchor>{tick.text}</text>
                        }
                    })
                    .collect_view()}
            </svg>
        </div>
    }
}

fn standing_view(drawing: Standing) -> impl IntoView {
    let Standing {
        view_box,
        shapes: paths,
        marks: places,
        flags,
        ruler,
    } = drawing;
    let Ruler { from, to, ticks } = ruler;
    view! {
        <div class="sideview-draw standing" aria-hidden="true">
            <div class="sideview-stand">
                <svg class="sideview-ruler" width="56" height="100%" focusable="false">
                    <line class="sideview-leader" x1="51" y1=from x2="51" y2=to></line>
                    {ticks
                        .into_iter()
                        .map(|tick| {
                            view! {
                                <line class="sideview-leader" x1="48" y1=tick.at.clone() x2="54" y2=tick.at.clone()></line>
                                <text x="45" y=tick.at dy="0.35em" text-anchor="end">{tick.text}</text>
                            }
                        })
                        .collect_view()}
                </svg>
                <div class="sideview-plot">
                    {shapes(view_box, paths)}
                    <svg class="sideview-over" width="100%" height="100%" focusable="false">
                        {flags
                            .iter()
                            .map(|flag| {
                                view! {
                                    <line class="sideview-leader" x1=flag.axis.clone() y1=flag.from.clone() x2="100%" y2=flag.from.clone()></line>
                                }
                            })
                            .collect_view()}
                        {marks(places)}
                    </svg>
                </div>
                <svg class="sideview-flags" width="100%" height="100%" focusable="false">
                    {flags
                        .into_iter()
                        .map(|flag| {
                            let SideFlag { from, to, text, second, .. } = flag;
                            let label = match second {
                                None => view! { <text x="18" y=to.clone() dy="0.35em">{text}</text> }
                                    .into_any(),
                                Some(second) => view! {
                                    <text x="18" y=to.clone()>
                                        <tspan x="18" dy="-0.25em">{text}</tspan>
                                        <tspan x="18" dy="1.2em">{second}</tspan>
                                    </text>
                                }
                                    .into_any(),
                            };
                            view! {
                                <line class="sideview-leader" x1="0" y1=from x2="14" y2=to></line>
                                {label}
                            }
                        })
                        .collect_view()}
                </svg>
            </div>
        </div>
    }
}

/// A long thing seen from the side, drawn to one scale in both directions: outlines and lines in
/// metres, named marks at places along its axis and a ruler. A screen reader is told the marks'
/// places and the distances between them.
///
/// Zero is the tip: left when the thing lies, at the top when it stands. Without `standing` the
/// drawing follows its box: it stands where the box is narrower than 500 px. A lying drawing is
/// as wide as its box; a standing one, set or followed, is as high as its box, 480 px where the
/// box has no height of its own. Standing, more than about a dozen marks with names crowd the
/// side (the screen reader still has every name).
///
/// ```ignore
/// view! {
///     <SideView
///         label="Submersible"
///         outlines=vec![
///             Outline::outside([(0.0, 0.0), (0.3, 0.2), (1.8, 0.2), (1.8, -0.2), (0.3, -0.2)]),
///             Outline::inside([(0.6, 0.1), (1.2, 0.1), (1.2, -0.1), (0.6, -0.1)]),
///         ]
///         marks=marks // Signal<Vec<AxisMark>>: AxisMark::new(1.1, "Centre of mass", AxisMarkKind::Quartered)
///         description="Stable: the centre of buoyancy is above the centre of mass."
///     />
/// }
/// ```
#[component]
pub fn SideView(
    /// What it shows; it names the figure.
    #[prop(into)]
    label: Signal<String>,
    /// Shapes and lines: points `(along, across)` in metres, `along` from the tip, `across` from
    /// the axis (up when lying, right when standing).
    #[prop(optional, into)]
    outlines: Signal<Vec<Outline>>,
    /// Named places along the axis; each [`AxisMarkKind`] has its own shape.
    #[prop(optional, into)]
    marks: Signal<Vec<AxisMark>>,
    /// `true` stands the drawing up, `false` lays it down; without it the box decides.
    #[prop(optional, into)]
    standing: MaybeProp<bool>,
    /// The app's own sentence, told after the marks to a screen reader.
    #[prop(optional, into)]
    description: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let stands = Memo::new(move |_| standing.get());
    let root = move || {
        let own = match stands.get() {
            None => "sideview auto",
            Some(true) => "sideview standing",
            Some(false) => "sideview lying",
        };
        join_class(own, class.get())
    };
    let drawings = move || {
        let stands = stands.get();
        let lang = lang();
        outlines.with(|outlines| {
            marks.with(|marks| {
                if !has_drawing(outlines, marks) {
                    return view! { <p class="sideview-empty muted">{move || texts().live.side_empty}</p> }
                        .into_any();
                }
                let room = if stands == Some(false) {
                    ROOM_LYING
                } else {
                    ROOM_FOLLOWING
                };
                let lies = (stands != Some(true))
                    .then(|| lying_view(lying(lang, outlines, marks, room)));
                let upright = (stands != Some(false))
                    .then(|| standing_view(draw_standing(lang, outlines, marks)));
                view! {
                    {lies}
                    {upright}
                }
                .into_any()
            })
        })
    };
    let told = move || {
        let lang = lang();
        let title = label.get();
        let more = description.get();
        outlines.with(|outlines| {
            marks.with(|marks| said(lang, &title, outlines, marks, more.as_deref()))
        })
    };
    let title_id = uid("sideview");
    view! {
        <figure class=root aria-labelledby=title_id.clone()>
            <figcaption class="live-label" id=title_id.clone()>{move || label.get()}</figcaption>
            {drawings}
            <p class="sr-only">{told}</p>
        </figure>
    }
}

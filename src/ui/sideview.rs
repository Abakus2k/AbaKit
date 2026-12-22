//! A long thing drawn to scale from the side on a server-rendered page (0.11.0): the twin of
//! aba-ui's `SideView`, with the same markup (fixtures `sideview/*`) and the same geometry
//! (`aba_core::sideview`). The drawing is SVG with attributes only, so it needs no style and no
//! script.

pub use aba_core::sideview::{AxisMark, AxisMarkKind, Outline, OutlineKind};
use aba_core::sideview::{
    Band, Lying, MarkDraw, ROOM_FOLLOWING, ROOM_LYING, ShapeDraw, Standing, has_drawing, lying,
    said, standing,
};
use aba_core::{Lang, texts};
use maud::{Markup, Render, html};

use super::util::{class_list, uid};

/// Outlines and lines in metres drawn to one scale in both directions, named marks at places
/// along the axis and a ruler; a screen reader is told the places and the distances between
/// neighbouring marks. Zero is the tip: left when lying, at the top when standing.
///
/// ```
/// use aba_kit::{Lang, ui::{AxisMark, AxisMarkKind, Outline, SideView}};
/// use maud::Render;
///
/// let html = SideView::new(Lang::English, "Mast")
///     .outline(Outline::outside([(0.0, 0.1), (6.0, 0.1), (6.0, -0.1), (0.0, -0.1)]))
///     .mark(AxisMark::new(1.0, "Lamp", AxisMarkKind::Circle))
///     .mark(AxisMark::new(4.5, "Clamp", AxisMarkKind::Diamond))
///     .standing(true)
///     .render()
///     .into_string();
/// assert!(html.contains("Lamp to Clamp: 3.5 m."));
/// ```
#[derive(Debug, Clone)]
pub struct SideView {
    lang: Lang,
    label: String,
    outlines: Vec<Outline>,
    marks: Vec<AxisMark>,
    standing: Option<bool>,
    description: Option<String>,
    class: Option<String>,
}

impl SideView {
    pub fn new(lang: Lang, label: impl Into<String>) -> SideView {
        SideView {
            lang,
            label: label.into(),
            outlines: Vec::new(),
            marks: Vec::new(),
            standing: None,
            description: None,
            class: None,
        }
    }

    /// One more shape or line.
    pub fn outline(mut self, outline: Outline) -> SideView {
        self.outlines.push(outline);
        self
    }

    /// More shapes and lines.
    pub fn outlines(mut self, outlines: impl IntoIterator<Item = Outline>) -> SideView {
        self.outlines.extend(outlines);
        self
    }

    /// One more named place.
    pub fn mark(mut self, mark: AxisMark) -> SideView {
        self.marks.push(mark);
        self
    }

    /// `true` stands the drawing up, `false` lays it down; without this the box decides (it
    /// stands where the box is narrower than 500 px).
    pub fn standing(mut self, standing: bool) -> SideView {
        self.standing = Some(standing);
        self
    }

    /// The page's own sentence, told after the marks to a screen reader.
    pub fn description(mut self, text: impl Into<String>) -> SideView {
        self.description = Some(text.into());
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> SideView {
        self.class = Some(class.into());
        self
    }
}

fn shapes(view_box: &str, shapes: &[ShapeDraw]) -> Markup {
    html! {
        svg class="sideview-shape" viewBox=(view_box) focusable="false" {
            @for shape in shapes {
                path class=(shape.class) d=(shape.d) {}
            }
        }
    }
}

fn marks(marks: &[MarkDraw]) -> Markup {
    html! {
        @for mark in marks {
            svg class="sideview-mark" x=(mark.x) y=(mark.y) {
                path class="sideview-ring" d=(mark.shape) {}
                @if !mark.ink.is_empty() {
                    path class="sideview-ink" d=(mark.ink) {}
                }
            }
        }
    }
}

/// The labels above or below the lying drawing.
fn band(band: &Band) -> Markup {
    html! {
        @if band.height > 0 {
            svg class="sideview-flags" width="100%" height=(band.height) focusable="false" {
                @for flag in &band.flags {
                    line class="sideview-leader" x1=(flag.x) y1=(flag.line.0) x2=(flag.x) y2=(flag.line.1) {}
                    text x=(flag.x) y=(flag.y) dx=(flag.dx) text-anchor=(flag.anchor) { (flag.text) }
                }
            }
        }
    }
}

fn lying_markup(drawing: &Lying) -> Markup {
    let axis = drawing.axis.as_str();
    html! {
        div class="sideview-draw lying" aria-hidden="true" {
            (band(&drawing.above))
            div class="sideview-plot" {
                (shapes(&drawing.view_box, &drawing.shapes))
                svg class="sideview-over" width="100%" height="100%" focusable="false" {
                    // The part of each leader line that crosses the drawing, to the axis.
                    @for flag in &drawing.above.flags {
                        line class="sideview-leader" x1=(flag.x) y1="0" x2=(flag.x) y2=(axis) {}
                    }
                    @for flag in &drawing.below.flags {
                        line class="sideview-leader" x1=(flag.x) y1=(axis) x2=(flag.x) y2="100%" {}
                    }
                    (marks(&drawing.marks))
                }
            }
            (band(&drawing.below))
            svg class="sideview-ruler" width="100%" height="24" focusable="false" {
                line class="sideview-leader" x1=(drawing.ruler.from) y1="5" x2=(drawing.ruler.to) y2="5" {}
                @for tick in &drawing.ruler.ticks {
                    line class="sideview-leader" x1=(tick.at) y1="2" x2=(tick.at) y2="8" {}
                    text x=(tick.at) y="21" text-anchor=(tick.anchor) { (tick.text) }
                }
            }
        }
    }
}

fn standing_markup(drawing: &Standing) -> Markup {
    html! {
        div class="sideview-draw standing" aria-hidden="true" {
            div class="sideview-stand" {
                svg class="sideview-ruler" width="56" height="100%" focusable="false" {
                    line class="sideview-leader" x1="51" y1=(drawing.ruler.from) x2="51" y2=(drawing.ruler.to) {}
                    @for tick in &drawing.ruler.ticks {
                        line class="sideview-leader" x1="48" y1=(tick.at) x2="54" y2=(tick.at) {}
                        text x="45" y=(tick.at) dy="0.35em" text-anchor="end" { (tick.text) }
                    }
                }
                div class="sideview-plot" {
                    (shapes(&drawing.view_box, &drawing.shapes))
                    svg class="sideview-over" width="100%" height="100%" focusable="false" {
                        @for flag in &drawing.flags {
                            line class="sideview-leader" x1=(flag.axis) y1=(flag.from) x2="100%" y2=(flag.from) {}
                        }
                        (marks(&drawing.marks))
                    }
                }
                svg class="sideview-flags" width="100%" height="100%" focusable="false" {
                    @for flag in &drawing.flags {
                        line class="sideview-leader" x1="0" y1=(flag.from) x2="14" y2=(flag.to) {}
                        @if let Some(second) = &flag.second {
                            text x="18" y=(flag.to) {
                                tspan x="18" dy="-0.25em" { (flag.text) }
                                tspan x="18" dy="1.2em" { (second) }
                            }
                        } @else {
                            text x="18" y=(flag.to) dy="0.35em" { (flag.text) }
                        }
                    }
                }
            }
        }
    }
}

impl Render for SideView {
    fn render(&self) -> Markup {
        let (outlines, places) = (&self.outlines[..], &self.marks[..]);
        let own = match self.standing {
            None => "sideview auto",
            Some(true) => "sideview standing",
            Some(false) => "sideview lying",
        };
        let room = if self.standing == Some(false) {
            ROOM_LYING
        } else {
            ROOM_FOLLOWING
        };
        let told = said(
            self.lang,
            &self.label,
            outlines,
            places,
            self.description.as_deref(),
        );
        let id = uid("sideview");
        html! {
            figure class=(class_list(own, &[self.class.as_deref()])) aria-labelledby=(id) {
                figcaption class="live-label" id=(id) { (self.label) }
                @if has_drawing(outlines, places) {
                    @if self.standing != Some(true) {
                        (lying_markup(&lying(self.lang, outlines, places, room)))
                    }
                    @if self.standing != Some(false) {
                        (standing_markup(&standing(self.lang, outlines, places)))
                    }
                } @else {
                    p class="sideview-empty muted" { (texts(self.lang).live.side_empty) }
                }
                p class="sr-only" { (told) }
            }
        }
    }
}

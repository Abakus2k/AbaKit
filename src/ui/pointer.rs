//! An arrow that points along a bearing on a server-rendered page (0.10.0): the twin of aba-ui's
//! `BearingPointer`, with the same markup (fixtures `live/pointer*`). It points where it did when
//! the page was rendered.

pub use aba_core::bearing::PointerState;
use aba_core::bearing::{
    DIAL_ARROW, DIAL_NORTH, DIAL_VIEW, compass, compass_word, degrees_text, dial_turn,
    distance_text, normal, pointer_room, turn_text,
};
use aba_core::{Icon, Lang};
use maud::{Markup, Render, html};

use super::icon::icon;
use super::live::ReadoutSize;
use super::util::{class_list, uid};

/// Where to go: an arrow along a bearing, with a compass word, the degrees and the distance.
///
/// ```
/// use aba_kit::{Lang, ui::BearingPointer};
/// use maud::Render;
///
/// let html = BearingPointer::new(Lang::English, "Landing point", Some(42.0))
///     .distance(380.0)
///     .render()
///     .into_string();
/// assert!(html.contains("NE 42°") && html.contains("380 m"));
/// ```
#[derive(Debug, Clone)]
pub struct BearingPointer {
    lang: Lang,
    label: String,
    from: Option<String>,
    bearing: Option<f64>,
    heading: Option<f64>,
    distance: Option<f64>,
    unit: Option<(String, u8)>,
    arrive_within: Option<f64>,
    position_known: bool,
    size: ReadoutSize,
    class: Option<String>,
}

impl BearingPointer {
    /// `bearing` is in degrees clockwise from north; without it there is no target.
    pub fn new(lang: Lang, label: impl Into<String>, bearing: Option<f64>) -> BearingPointer {
        BearingPointer {
            lang,
            label: label.into(),
            from: None,
            bearing,
            heading: None,
            distance: None,
            unit: None,
            arrive_within: None,
            position_known: true,
            size: ReadoutSize::Normal,
            class: None,
        }
    }

    /// Where it points from, under the label.
    pub fn from(mut self, from: impl Into<String>) -> BearingPointer {
        self.from = Some(from.into());
        self
    }

    /// Where the viewer looks, in degrees from north; north is up without it.
    pub fn heading(mut self, heading: f64) -> BearingPointer {
        self.heading = Some(heading);
        self
    }

    /// How far it is: in metres, or in the unit [`BearingPointer::unit`] names.
    pub fn distance(mut self, distance: f64) -> BearingPointer {
        self.distance = Some(distance);
        self
    }

    /// A unit of the distance's own, and its decimals.
    pub fn unit(mut self, unit: impl Into<String>, digits: u8) -> BearingPointer {
        self.unit = Some((unit.into(), digits));
        self
    }

    /// As near as this it says "Arrived" and points nowhere.
    pub fn arrive_within(mut self, distance: f64) -> BearingPointer {
        self.arrive_within = Some(distance);
        self
    }

    /// The viewer's own position is known (it is by default).
    pub fn position_known(mut self, known: bool) -> BearingPointer {
        self.position_known = known;
        self
    }

    /// How large the dial and the words are (0.11.0): [`ReadoutSize::Big`] is as large as its
    /// width allows, [`ReadoutSize::Fill`] takes the height and the width of its box: give the box a
    /// height (without one it is 16 rem high and its sizes follow the width). `Normal` and
    /// `Compact` are the size as before.
    ///
    /// ```
    /// use aba_kit::{Lang, ui::{BearingPointer, ReadoutSize}};
    /// use maud::Render;
    ///
    /// let html = BearingPointer::new(Lang::English, "Landing point", Some(42.0))
    ///     .size(ReadoutSize::Fill)
    ///     .render()
    ///     .into_string();
    /// assert!(html.contains(r#"class="pointer fill""#));
    /// ```
    pub fn size(mut self, size: ReadoutSize) -> BearingPointer {
        self.size = size;
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> BearingPointer {
        self.class = Some(class.into());
        self
    }
}

impl Render for BearingPointer {
    fn render(&self) -> Markup {
        let lang = self.lang;
        let known = |value: Option<f64>| value.filter(|v| v.is_finite());
        let (bearing, heading) = (known(self.bearing), known(self.heading));
        let distance = known(self.distance);
        let state = PointerState::of(bearing, distance, self.arrive_within, self.position_known);
        let points = state == PointerState::Pointing;
        let to = bearing.unwrap_or(0.0);
        let far = distance
            .filter(|_| points || state == PointerState::Arrived)
            .map(|far| match &self.unit {
                Some((unit, digits)) => {
                    format!("{} {unit}", aba_core::format::number(lang, far, *digits))
                }
                None => distance_text(lang, far),
            });
        let part = |class: &str, d: &str, angle: f64| {
            html! { g class=(class) transform=(dial_turn(normal(angle))) { path d=(d) {} } }
        };
        let id = uid("pointer");
        let size_class = match self.size {
            ReadoutSize::Big => Some("big"),
            ReadoutSize::Fill => Some("fill"),
            ReadoutSize::Normal | ReadoutSize::Compact => None,
        };
        // The large sizes make their words small enough for their place.
        let main_class = match size_class {
            None => "pointer-main".to_string(),
            Some(_) => {
                let way = points.then(|| format!("{} {}", compass(lang, to), degrees_text(to)));
                let room = pointer_room(way.as_deref(), far.as_deref(), state.word(lang));
                format!("pointer-main {room}")
            }
        };
        html! {
            div class=(class_list("pointer", &[size_class, state.class(), self.class.as_deref()]))
                role="group"
                aria-labelledby=(id) {
                div class="pointer-dial" aria-hidden="true" {
                    svg viewBox=(DIAL_VIEW) focusable="false" {
                        circle class="pointer-rim" cx="50" cy="50" r="47" {}
                        @if points {
                            (part("pointer-north", DIAL_NORTH, -heading.unwrap_or(0.0)))
                            (part("pointer-arrow", DIAL_ARROW, to - heading.unwrap_or(0.0)))
                        }
                    }
                    @match state {
                        PointerState::Pointing => {}
                        PointerState::Arrived => { (icon(Icon::Check)) }
                        PointerState::NoTarget => { (icon(Icon::Minus)) }
                        PointerState::NoPosition => { (icon(Icon::MapPin)) }
                    }
                }
                div class="pointer-words" {
                    p class="pointer-label" id=(id) { (self.label) }
                    @if let Some(from) = &self.from {
                        p class="pointer-from" { (from) }
                    }
                    p class=(main_class) {
                        @if let Some(word) = state.word(lang) {
                            span class="pointer-state" { (word) }
                        }
                        @if points {
                            span class="pointer-way" {
                                span aria-hidden="true" { (compass(lang, to)) " " (degrees_text(to)) }
                                span class="sr-only" { (compass_word(lang, to)) ", " (degrees_text(to)) }
                            }
                        }
                        @if let Some(far) = far {
                            span class="pointer-far" { (far) }
                        }
                    }
                    p class="pointer-turn" {
                        @if points { (turn_text(lang, to, heading)) }
                    }
                }
            }
        }
    }
}

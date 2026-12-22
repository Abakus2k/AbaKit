//! A gauge on a server-rendered page (0.10.0): the twin of aba-ui's `Gauge`, with the same markup
//! (fixtures `live/gauge*`) and the same geometry (`aba_core::gauge`). The drawing is SVG with
//! attributes only, so it needs no style and no script.

use aba_core::format;
use aba_core::gauge::{
    ARC_MARK, ARC_VIEW, BAR_HEIGHT, BAR_MARK, arc_track, end_digits, fraction, percent, turn,
    widest_end, zone_state, zones as draw_zones,
};
pub use aba_core::gauge::{GaugeShape, GaugeZone, ZoneLevel};
use aba_core::live::{LiveState, known, size_text, value_text};
use maud::{Markup, Render, html};

use aba_core::Lang;

use super::live::{state_line, value_line};
use super::util::{class_list, uid};

/// A value in its range: a bar (the default) or an arc with zones and a marker, the number and
/// the state (the zone's, as a word and an icon). A value that is `None` or not finite is a dash
/// and "no data", without a marker.
///
/// ```
/// use aba_kit::{Lang, ui::{Gauge, GaugeZone}};
///
/// let gauge = Gauge::new(Lang::English, "Tank pressure", Some(58.0), 0.0, 80.0)
///     .unit("bar")
///     .zones([GaugeZone::normal(20.0, 55.0), GaugeZone::caution(55.0, 80.0)]);
/// let html = maud::Render::render(&gauge).into_string();
/// assert!(html.contains(r#"aria-valuetext="58.0 bar, Caution""#));
/// ```
#[derive(Debug, Clone)]
pub struct Gauge {
    lang: Lang,
    label: String,
    value: Option<f64>,
    min: f64,
    max: f64,
    zones: Vec<GaugeZone>,
    unit: Option<String>,
    digits: u8,
    shape: GaugeShape,
    state: Option<LiveState>,
    state_text: Option<String>,
    class: Option<String>,
}

impl Gauge {
    /// `value` in the range from `min` to `max`.
    pub fn new(
        lang: Lang,
        label: impl Into<String>,
        value: Option<f64>,
        min: f64,
        max: f64,
    ) -> Gauge {
        Gauge {
            lang,
            label: label.into(),
            value,
            min,
            max,
            zones: Vec::new(),
            unit: None,
            digits: 1,
            shape: GaugeShape::Bar,
            state: None,
            state_text: None,
            class: None,
        }
    }

    /// The parts of the range that mean something; where they overlap the stronger one counts.
    pub fn zones(mut self, zones: impl IntoIterator<Item = GaugeZone>) -> Gauge {
        self.zones = zones.into_iter().collect();
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Gauge {
        self.unit = Some(unit.into());
        self
    }

    /// The decimals of the number (1 by default).
    pub fn digits(mut self, digits: u8) -> Gauge {
        self.digits = digits;
        self
    }

    /// The bar or the arc.
    pub fn shape(mut self, shape: GaugeShape) -> Gauge {
        self.shape = shape;
        self
    }

    /// The page's state in the place of the one the zones give (a value that is stale).
    pub fn state(mut self, state: LiveState) -> Gauge {
        self.state = Some(state);
        self
    }

    /// The page's own word for the state.
    pub fn state_text(mut self, text: impl Into<String>) -> Gauge {
        self.state_text = Some(text.into());
        self
    }

    /// An extra class of the app (layout only).
    pub fn class(mut self, class: impl Into<String>) -> Gauge {
        self.class = Some(class.into());
        self
    }

    fn drawing(&self, at: Option<f64>) -> Markup {
        let zones = draw_zones(self.min, self.max, &self.zones);
        match self.shape {
            GaugeShape::Bar => html! {
                svg width="100%" height=(BAR_HEIGHT) aria-hidden="true" focusable="false" {
                    rect class="gauge-track" x="0" y="19" width="100%" height="4" {}
                    @for zone in &zones {
                        rect class=(zone.class) x=(zone.x) y=(zone.y) width=(zone.width)
                            height=(zone.height) {}
                    }
                    @if let Some(at) = at {
                        svg class="gauge-mark" x=(percent(at)) {
                            path class="gauge-needle" d=(BAR_MARK) {}
                        }
                    }
                }
            },
            GaugeShape::Arc => html! {
                svg viewBox=(ARC_VIEW) aria-hidden="true" focusable="false" {
                    path class="gauge-track" d=(arc_track()) {}
                    @for zone in &zones {
                        path class=(zone.class) d=(zone.d) {}
                    }
                    @if let Some(at) = at {
                        path class="gauge-needle" d=(ARC_MARK) transform=(turn(at)) {}
                    }
                }
            },
        }
    }
}

impl Render for Gauge {
    fn render(&self) -> Markup {
        let (min, max) = (self.min, self.max);
        let value = known(self.value);
        let state = match value {
            None => LiveState::NoData,
            Some(value) => self
                .state
                .unwrap_or_else(|| zone_state(min, max, &self.zones, value)),
        };
        let shown = value_text(self.lang, value, self.digits);
        let widest = widest_end(self.lang, min, max, self.digits);
        let size = size_text(self.lang, Some(widest), self.digits, &shown);
        let own = self.state_text.as_deref().filter(|s| !s.trim().is_empty());
        let word = own.unwrap_or(state.word(self.lang));
        let said = value.map(|_| {
            let unit = self.unit.as_deref().map(|unit| format!(" {unit}"));
            let state = (state != LiveState::Normal).then(|| format!(", {word}"));
            format!(
                "{shown}{}{}",
                unit.unwrap_or_default(),
                state.unwrap_or_default()
            )
        });
        let at = value.map(|value| fraction(min, max, value));
        let now = value.map(|v| v.clamp(min.min(max), max.max(min)));
        let end = |end: f64| format::number(self.lang, end, end_digits(end, self.digits));
        let shape = Some(self.shape.class());
        let id = uid("gauge");
        html! {
            div class=(class_list("gauge", &[shape, state.class(), self.class.as_deref()]))
                role="group" aria-labelledby=(id) {
                p class="live-label" id=(id) { (self.label) }
                (value_line(self.lang, &shown, &size, self.unit.as_deref(), None, 0.0))
                // Without a value there is nothing to measure: a picture named by the label.
                div class="gauge-dial" role=(if at.is_some() { "meter" } else { "img" })
                    aria-labelledby=(id) aria-valuemin=[at.map(|_| min)]
                    aria-valuemax=[at.map(|_| max)] aria-valuenow=[now] aria-valuetext=[said] {
                    (self.drawing(at))
                }
                p class="gauge-ends" aria-hidden="true" {
                    span { (end(min)) }
                    span { (end(max)) }
                }
                (state_line(self.lang, state, own))
            }
        }
    }
}

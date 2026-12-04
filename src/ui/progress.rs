//! Progress and meter (markup contract, section 2: ProgressBar, Meter). The native elements
//! `<progress>` and `<meter>` carry their value as attributes, so a server-rendered page needs no
//! script and no inline style for them; the stylesheet draws both (`.progress`, `.meter`).
//!
//! `div.progress-row > span.progress-label[id] + progress|meter[aria-labelledby][aria-valuetext] +
//! span.progress-value[aria-hidden]`: the label is the accessible name; the value text beside the
//! bar is for the eye, and the element says the same text as its `aria-valuetext`, so the unit
//! and the app's words ("62 g", "2 of 5") reach a screen reader too.

use maud::{Markup, Render, html};

use super::util::{class_list, number, rendered, uid};

/// A progress bar: `value` of `max`, or running without an end ([`ProgressBar::indeterminate`])
/// while it is not known.
///
/// ```
/// use aba_kit::ui::ProgressBar;
/// use maud::Render;
///
/// let html = ProgressBar::new("Upload").value(30.0, 100.0).text("30 %").render().into_string();
/// assert!(html.contains(r#"<progress class="progress" max="100" value="30""#));
/// assert!(html.contains(r#"<span class="progress-value" aria-hidden="true">30 %</span>"#));
/// ```
#[derive(Debug, Clone)]
pub struct ProgressBar {
    label: Markup,
    value: Option<(f64, f64)>,
    text: Option<String>,
    id: Option<String>,
    class: Option<String>,
}

impl ProgressBar {
    /// A bar named `label`, with no value yet (it runs, the end is unknown).
    pub fn new(label: impl Render) -> ProgressBar {
        ProgressBar {
            label: rendered(label),
            value: None,
            text: None,
            id: None,
            class: None,
        }
    }

    /// `value` of `max` (`max` above zero; `value` is held between 0 and `max`).
    pub fn value(mut self, value: f64, max: f64) -> ProgressBar {
        let max = if max.is_finite() && max > 0.0 {
            max
        } else {
            1.0
        };
        let value = if value.is_finite() {
            value.clamp(0.0, max)
        } else {
            0.0
        };
        self.value = Some((value, max));
        self
    }

    /// No value: the bar runs without an end. This is also what [`ProgressBar::new`] starts as.
    pub fn indeterminate(mut self) -> ProgressBar {
        self.value = None;
        self
    }

    /// The value as text beside the bar (`30 %`), and the bar's `aria-valuetext`.
    pub fn text(mut self, text: impl Into<String>) -> ProgressBar {
        self.text = Some(text.into());
        self
    }

    /// The id of the label, when the app needs it (otherwise one is made).
    pub fn id(mut self, id: impl Into<String>) -> ProgressBar {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> ProgressBar {
        self.class = Some(class.into());
        self
    }
}

impl Render for ProgressBar {
    fn render(&self) -> Markup {
        let id = self.id.clone().unwrap_or_else(|| uid("p"));
        let (max, value) = match self.value {
            Some((value, max)) => (Some(number(max)), Some(number(value))),
            None => (None, None),
        };
        html! {
            div class=(class_list("progress-row", &[self.class.as_deref()])) {
                span id=(id) class="progress-label" { (self.label) }
                progress class="progress" max=[max] value=[value] aria-labelledby=(id)
                    aria-valuetext=[self.value.and(self.text.as_deref())] {}
                @if let (Some(text), Some(_)) = (&self.text, self.value) {
                    span class="progress-value" aria-hidden="true" { (text) }
                }
            }
        }
    }
}

/// A meter: a measure in a known range, with the thresholds that colour it (`low`, `high`,
/// `optimum`, as the native `<meter>` has them).
///
/// ```
/// use aba_kit::ui::Meter;
/// use maud::Render;
///
/// let html = Meter::new("Protein", 62.0, 0.0, 120.0).low(40.0).high(100.0).optimum(80.0)
///     .text("62 g").render().into_string();
/// assert!(html.contains(r#"low="40" high="100" optimum="80" value="62""#));
/// ```
#[derive(Debug, Clone)]
pub struct Meter {
    label: Markup,
    value: f64,
    min: f64,
    max: f64,
    low: Option<f64>,
    high: Option<f64>,
    optimum: Option<f64>,
    text: Option<String>,
    id: Option<String>,
    class: Option<String>,
}

impl Meter {
    /// A meter named `label` showing `value` between `min` and `max`.
    pub fn new(label: impl Render, value: f64, min: f64, max: f64) -> Meter {
        Meter {
            label: rendered(label),
            value,
            min,
            max,
            low: None,
            high: None,
            optimum: None,
            text: None,
            id: None,
            class: None,
        }
    }

    /// Up to here is "low".
    pub fn low(mut self, low: f64) -> Meter {
        self.low = Some(low);
        self
    }

    /// From here is "high".
    pub fn high(mut self, high: f64) -> Meter {
        self.high = Some(high);
        self
    }

    /// The best value.
    pub fn optimum(mut self, optimum: f64) -> Meter {
        self.optimum = Some(optimum);
        self
    }

    /// The value as text beside the meter (`62 g`), and the meter's `aria-valuetext`.
    pub fn text(mut self, text: impl Into<String>) -> Meter {
        self.text = Some(text.into());
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Meter {
        self.id = Some(id.into());
        self
    }

    /// Extra classes of the app, for layout only.
    pub fn class(mut self, class: impl Into<String>) -> Meter {
        self.class = Some(class.into());
        self
    }
}

impl Render for Meter {
    fn render(&self) -> Markup {
        let id = self.id.clone().unwrap_or_else(|| uid("m"));
        let min = if self.min.is_finite() { self.min } else { 0.0 };
        let max = if self.max.is_finite() && self.max > min {
            self.max
        } else {
            min + 1.0
        };
        let held = |x: f64| number(x.clamp(min, max));
        html! {
            div class=(class_list("progress-row", &[self.class.as_deref()])) {
                span id=(id) class="progress-label" { (self.label) }
                meter class="meter" min=(number(min)) max=(number(max))
                    low=[self.low.map(held)] high=[self.high.map(held)]
                    optimum=[self.optimum.map(held)] value=(held(self.value))
                    aria-labelledby=(id) aria-valuetext=[self.text.as_deref()] {}
                @if let Some(text) = &self.text {
                    span class="progress-value" aria-hidden="true" { (text) }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_value_has_no_attribute_and_no_text() {
        let html = ProgressBar::new("Upload")
            .text("ignored")
            .render()
            .into_string();
        assert!(!html.contains("value=") && !html.contains("max="), "{html}");
        assert!(!html.contains("progress-value"), "{html}");
    }

    #[test]
    fn the_value_stays_inside_its_range() {
        let html = ProgressBar::new("x")
            .value(250.0, 100.0)
            .render()
            .into_string();
        assert!(html.contains(r#"max="100" value="100""#), "{html}");
        let html = ProgressBar::new("x")
            .value(-3.0, 100.0)
            .render()
            .into_string();
        assert!(html.contains(r#"value="0""#), "{html}");
        let html = ProgressBar::new("x")
            .value(f64::NAN, f64::NAN)
            .render()
            .into_string();
        assert!(html.contains(r#"max="1" value="0""#), "{html}");
    }

    #[test]
    fn the_label_names_the_bar() {
        let html = ProgressBar::new("Upload")
            .id("up")
            .value(1.0, 2.0)
            .render()
            .into_string();
        assert!(
            html.contains(r#"<span id="up" class="progress-label">Upload</span>"#),
            "{html}"
        );
        assert!(html.contains(r#"aria-labelledby="up""#), "{html}");
    }

    #[test]
    fn two_bars_get_two_ids() {
        let (a, b) = (
            ProgressBar::new("a").render().into_string(),
            ProgressBar::new("b").render().into_string(),
        );
        let id = |html: &str| {
            html.split(r#"id=""#)
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap()
                .to_string()
        };
        assert_ne!(id(&a), id(&b));
    }

    #[test]
    fn a_meter_holds_its_thresholds_in_its_range() {
        let html = Meter::new("x", 500.0, 0.0, 120.0)
            .low(-5.0)
            .high(100.0)
            .render()
            .into_string();
        assert!(
            html.contains(r#"min="0" max="120" low="0" high="100" value="120""#),
            "{html}"
        );
        assert!(!html.contains("optimum"), "{html}");
    }
}

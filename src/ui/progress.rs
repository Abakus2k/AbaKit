//! Progress and meter (markup contract, section 2: ProgressBar, Meter). The native elements
//! `<progress>` and `<meter>` carry their value as attributes, so a server-rendered page needs no
//! script and no inline style for them; the stylesheet draws both (`.progress`, `.meter`).
//!
//! `div.progress-row > span.progress-label[id] + progress|meter[aria-labelledby][aria-valuetext] +
//! span.progress-value[aria-hidden]`: the label is the accessible name; the value text beside the
//! bar is for the eye, and the element says the same text as its `aria-valuetext`, so the unit
//! and the app's words ("62 g", "2 of 5") reach a screen reader too.
//!
//! From 0.5.0, as on aba-ui's twins: `hide_label` (the label in `.sr-only`), `decorative`
//! (`aria-hidden` on the row and no `aria-labelledby` on the bar, for a bar inside a link that
//! says the numbers itself), `announce`
//! (`aria-live="polite"` on the label), and on the progress bar a [`ProgressTone`] (`neutral`,
//! `warn`) and `thin`, second classes of `progress.progress`.
//!
//! From 0.11.0: a label with markup ([`ProgressBar::label_markup`], the plain label stays the
//! name), and a bar or meter without a `text` shows and says what aba-ui's does (the percentage,
//! the number in the language; `aba_core::meter`), unless `hide_value` is set.

use aba_core::meter::{held, meter_range, meter_text, progress_range, progress_text};
use maud::{Markup, Render, html};

use super::util::{class_list, number, rendered, uid};
use crate::Lang;

/// The colour of a progress bar's fill (0.5.0), as aba-ui's `ProgressTone`. The text beside the
/// bar says what the colour shows; the colour never says it alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProgressTone {
    /// The accent colour (the bar of 0.4).
    #[default]
    Primary,
    /// A quiet grey: a measure beside the one that matters.
    Neutral,
    /// The warning colour: late, over, behind.
    Warn,
}

impl ProgressTone {
    /// The class that follows `progress` (none for the accent colour).
    pub const fn class(self) -> Option<&'static str> {
        match self {
            ProgressTone::Primary => None,
            ProgressTone::Neutral => Some("neutral"),
            ProgressTone::Warn => Some("warn"),
        }
    }
}

/// How the row of a bar or a meter reads (0.5.0): its label hidden, the whole row hidden, the
/// label a live region.
#[derive(Debug, Clone, Copy, Default)]
struct Reading {
    hide_label: bool,
    decorative: bool,
    announce: bool,
}

impl Reading {
    fn label_class(self) -> &'static str {
        if self.hide_label {
            "progress-label sr-only"
        } else {
            "progress-label"
        }
    }

    fn row_hidden(self) -> Option<&'static str> {
        self.decorative.then_some("true")
    }

    /// The bar's `aria-labelledby`: none on a decorative row, whose label would otherwise still
    /// reach the name of a link around it (Chrome counts a hidden label that is referenced).
    fn labelled_by(self, id: &str) -> Option<&str> {
        (!self.decorative).then_some(id)
    }

    fn live(self) -> Option<&'static str> {
        self.announce.then_some("polite")
    }
}

/// What stands in the label: the label itself, or the app's markup for the eye with the label
/// for a screen reader, so the plain label stays the name of the bar.
fn label_content(label: &Markup, shown: Option<&Markup>) -> Markup {
    html! {
        @match shown {
            Some(shown) => {
                span aria-hidden="true" { (shown) }
                span class="sr-only" { (label) }
            }
            None => (label),
        }
    }
}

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
    label_markup: Option<Markup>,
    hide_value: bool,
    lang: Lang,
    value: Option<(f64, f64)>,
    text: Option<String>,
    id: Option<String>,
    class: Option<String>,
    reading: Reading,
    tone: ProgressTone,
    thin: bool,
}

impl ProgressBar {
    /// A bar named `label`, with no value yet (it runs, the end is unknown).
    pub fn new(label: impl Render) -> ProgressBar {
        ProgressBar {
            label: rendered(label),
            label_markup: None,
            hide_value: false,
            lang: Lang::default(),
            value: None,
            text: None,
            id: None,
            class: None,
            reading: Reading::default(),
            tone: ProgressTone::Primary,
            thin: false,
        }
    }

    /// The label as it is shown, when it needs markup (an index, a unit, 0.11.0). The label of
    /// [`ProgressBar::new`] stays the bar's name, and a screen reader reads it in place of the
    /// markup.
    pub fn label_markup(mut self, markup: Markup) -> ProgressBar {
        self.label_markup = Some(markup);
        self
    }

    /// No value text beside the bar; the bar still says it (`aria-valuetext`).
    pub fn hide_value(mut self) -> ProgressBar {
        self.hide_value = true;
        self
    }

    /// The page's language, for the value text the bar writes without [`ProgressBar::text`]
    /// (German by default).
    pub fn lang(mut self, lang: Lang) -> ProgressBar {
        self.lang = lang;
        self
    }

    /// The label is for a screen reader only (0.5.0): a bar in a table cell whose column header
    /// names it. The bar keeps its name.
    pub fn hide_label(mut self) -> ProgressBar {
        self.reading.hide_label = true;
        self
    }

    /// The whole row is hidden from a screen reader (0.5.0): for a bar inside a link (or
    /// another name) whose text already says the numbers. The bar names no label then.
    pub fn decorative(mut self) -> ProgressBar {
        self.reading.decorative = true;
        self
    }

    /// A change of the label is read out (0.5.0, `aria-live="polite"`); on a server-rendered
    /// page that matters only where a script of the app changes the label.
    pub fn announce(mut self) -> ProgressBar {
        self.reading.announce = true;
        self
    }

    /// The fill's colour (0.5.0).
    ///
    /// ```
    /// use aba_kit::ui::{ProgressBar, ProgressTone};
    /// use maud::Render;
    ///
    /// let late = ProgressBar::new("Time").value(100.0, 100.0).tone(ProgressTone::Warn).thin();
    /// assert!(late.render().into_string().contains(r#"<progress class="progress warn thin""#));
    /// ```
    pub fn tone(mut self, tone: ProgressTone) -> ProgressBar {
        self.tone = tone;
        self
    }

    /// The quiet grey fill (`tone(ProgressTone::Neutral)`).
    pub fn neutral(self) -> ProgressBar {
        self.tone(ProgressTone::Neutral)
    }

    /// The warning colour (`tone(ProgressTone::Warn)`).
    pub fn warn(self) -> ProgressBar {
        self.tone(ProgressTone::Warn)
    }

    /// A thin line instead of the 10 px bar (0.5.0).
    pub fn thin(mut self) -> ProgressBar {
        self.thin = true;
        self
    }

    /// `value` of `max` (`max` above zero; `value` is held between 0 and `max`).
    pub fn value(mut self, value: f64, max: f64) -> ProgressBar {
        self.value = Some(progress_range(value, max));
        self
    }

    /// No value: the bar runs without an end. This is also what [`ProgressBar::new`] starts as.
    pub fn indeterminate(mut self) -> ProgressBar {
        self.value = None;
        self
    }

    /// The value as text beside the bar ("2 of 5"), and the bar's `aria-valuetext`; without it
    /// the percentage (`30 %`).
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
        let reading = self.reading;
        let bar = class_list(
            "progress",
            &[self.tone.class(), self.thin.then_some("thin")],
        );
        let text = self.value.map(|(value, max)| {
            self.text
                .clone()
                .unwrap_or_else(|| progress_text(self.lang, value, max))
        });
        html! {
            div class=(class_list("progress-row", &[self.class.as_deref()]))
                aria-hidden=[reading.row_hidden()] {
                span id=(id) class=(reading.label_class()) aria-live=[reading.live()] {
                    (label_content(&self.label, self.label_markup.as_ref()))
                }
                progress class=(bar) max=[max] value=[value] aria-labelledby=[reading.labelled_by(&id)]
                    aria-valuetext=[text.as_deref()] {}
                @if let Some(text) = text.as_deref().filter(|_| !self.hide_value) {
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
    label_markup: Option<Markup>,
    hide_value: bool,
    lang: Lang,
    value: f64,
    min: f64,
    max: f64,
    low: Option<f64>,
    high: Option<f64>,
    optimum: Option<f64>,
    text: Option<String>,
    id: Option<String>,
    class: Option<String>,
    reading: Reading,
}

impl Meter {
    /// A meter named `label` showing `value` between `min` and `max`.
    pub fn new(label: impl Render, value: f64, min: f64, max: f64) -> Meter {
        Meter {
            label: rendered(label),
            label_markup: None,
            hide_value: false,
            lang: Lang::default(),
            value,
            min,
            max,
            low: None,
            high: None,
            optimum: None,
            text: None,
            id: None,
            class: None,
            reading: Reading::default(),
        }
    }

    /// The label as it is shown, when it needs markup (0.11.0), as
    /// [`ProgressBar::label_markup`].
    ///
    /// ```
    /// use aba_kit::ui::Meter;
    /// use maud::{Render, html};
    ///
    /// let mass = Meter::new("m m", 2.0, 0.0, 5.0)
    ///     .label_markup(html! { "m" sub { "m" } })
    ///     .render()
    ///     .into_string();
    /// assert!(mass.contains(r#"<span aria-hidden="true">m<sub>m</sub></span>"#));
    /// assert!(mass.contains(r#"<span class="sr-only">m m</span>"#));
    /// ```
    pub fn label_markup(mut self, markup: Markup) -> Meter {
        self.label_markup = Some(markup);
        self
    }

    /// No value text beside the meter; the meter still says it (`aria-valuetext`).
    pub fn hide_value(mut self) -> Meter {
        self.hide_value = true;
        self
    }

    /// The page's language: how the meter writes its number without [`Meter::text`] (German by
    /// default).
    pub fn lang(mut self, lang: Lang) -> Meter {
        self.lang = lang;
        self
    }

    /// The label is for a screen reader only (0.5.0): a meter in a table cell whose column
    /// header names it.
    ///
    /// ```
    /// use aba_kit::ui::Meter;
    /// use maud::Render;
    ///
    /// let cell = Meter::new("Protein", 62.0, 0.0, 120.0).hide_label().render().into_string();
    /// assert!(cell.contains(r#"class="progress-label sr-only""#));
    /// ```
    pub fn hide_label(mut self) -> Meter {
        self.reading.hide_label = true;
        self
    }

    /// The whole row is hidden from a screen reader (0.5.0), as [`ProgressBar::decorative`].
    pub fn decorative(mut self) -> Meter {
        self.reading.decorative = true;
        self
    }

    /// A change of the label is read out (0.5.0), as [`ProgressBar::announce`].
    pub fn announce(mut self) -> Meter {
        self.reading.announce = true;
        self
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

    /// The value as text beside the meter (`62 g`), and the meter's `aria-valuetext`; without
    /// it the number as the language writes it, with at most two decimals.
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
        let range = meter_range(self.min, self.max);
        let (min, max) = range;
        let limit = |x: Option<f64>| x.filter(|x| x.is_finite()).map(|x| number(held(x, range)));
        let value = held(self.value, range);
        let text = self
            .text
            .clone()
            .unwrap_or_else(|| meter_text(self.lang, value));
        let reading = self.reading;
        html! {
            div class=(class_list("progress-row", &[self.class.as_deref()]))
                aria-hidden=[reading.row_hidden()] {
                span id=(id) class=(reading.label_class()) aria-live=[reading.live()] {
                    (label_content(&self.label, self.label_markup.as_ref()))
                }
                meter class="meter" min=(number(min)) max=(number(max))
                    low=[limit(self.low)] high=[limit(self.high)]
                    optimum=[limit(self.optimum)] value=(number(value))
                    aria-labelledby=[reading.labelled_by(&id)] aria-valuetext=(text) {}
                @if !self.hide_value {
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
    fn a_tone_and_thin_are_classes_of_the_bar_only() {
        let html = ProgressBar::new("x")
            .value(1.0, 2.0)
            .neutral()
            .thin()
            .render()
            .into_string();
        assert!(
            html.contains(r#"<progress class="progress neutral thin""#),
            "{html}"
        );
        assert!(html.contains(r#"<div class="progress-row">"#), "{html}");
        let warn = ProgressBar::new("x").warn().render().into_string();
        assert!(
            warn.contains(r#"<progress class="progress warn""#),
            "{warn}"
        );
        let plain = ProgressBar::new("x").render().into_string();
        assert!(plain.contains(r#"<progress class="progress""#), "{plain}");
    }

    #[test]
    fn a_row_reads_as_asked() {
        let hidden = ProgressBar::new("x").decorative().render().into_string();
        assert!(
            hidden.starts_with(r#"<div class="progress-row" aria-hidden="true">"#),
            "{hidden}"
        );
        let live = Meter::new("x", 1.0, 0.0, 2.0)
            .announce()
            .render()
            .into_string();
        assert!(
            live.contains(r#"class="progress-label" aria-live="polite""#),
            "{live}"
        );
        let plain = Meter::new("x", 1.0, 0.0, 2.0).render().into_string();
        assert!(
            !plain.contains("aria-live")
                && plain.starts_with(r#"<div class="progress-row">"#)
                && !plain.contains("sr-only"),
            "{plain}"
        );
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

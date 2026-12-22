//! A progress bar (`<progress>`) and a meter (`<meter>`), each with its label and value.
//!
//! Markup: docs/markup-contract.md, section 2 (ProgressBar, Meter): a row `div.progress-row`
//! with the label (`span.progress-label`, which names the element through `aria-labelledby`),
//! the native element and the value as text (`span.progress-value`, hidden from a screen reader:
//! the element says the same text itself as its `aria-valuetext`, so the unit and the app's
//! words, "62 g" or "12 of 40", reach a screen reader too). The native elements give the role,
//! the keyboard-free semantics and the maud twin needs no script.
//!
//! - [`ProgressBar`]: how far a task is. Without a value it is indeterminate (it runs, the end is
//!   unknown) and shows no value text. A `tone` (0.5.0: `neutral`, `warn`) and `thin` are second
//!   classes on the `progress` element.
//! - [`Meter`]: a measure in a known range (a goal, a share), with `low`, `high` and `optimum`
//!   which colour the bar.
//!
//! Both take (0.5.0) `hide_label` (the label in `.sr-only`: a table cell whose column header
//! names it), `decorative` (`aria-hidden` on the whole row and no `aria-labelledby` on the bar:
//! inside a link whose text already says the numbers; Chrome would still put a referenced hidden
//! label into the link's name) and `announce` (`aria-live="polite"` on the label: a label that
//! changes, "3 of 11 done", is read out).
//!
//! 0.11.0: a `label_view` for a label with markup (the plain `label` stays the name); a bar and a
//! meter without a `value_text` say the same as their maud twins (the percentage, the number in
//! the language), and a value or a range that is no number does no harm ([`aba_core::meter`]).
//!
//! 0.7.0: `max` is a signal (`max=500.0` still works): a bar whose range changes, the points to
//! the next level, follows it and is not drawn again. The maud twins take their numbers once, as
//! a server-rendered page has no change to follow.

use aba_core::meter::{held, meter_range, meter_text, progress_range, progress_text};
use leptos::prelude::*;

use super::common::class_attr;
use crate::lang::use_lang;
use crate::util::uid;

pub use aba_core::meter::percent_of;

/// The colour of a progress bar's fill (0.5.0): a second class of `progress.progress`. The word
/// beside the bar says what the colour shows; the colour never says it alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressTone {
    /// The accent colour (the bar of 0.4).
    #[default]
    Primary,
    /// A quiet grey: a measure beside the one that matters (time passed next to work done).
    Neutral,
    /// The warning colour: late, over, behind.
    Warn,
}

impl ProgressTone {
    /// The class that goes with `.progress`; empty for the accent colour.
    pub const fn class(self) -> &'static str {
        match self {
            ProgressTone::Primary => "",
            ProgressTone::Neutral => "neutral",
            ProgressTone::Warn => "warn",
        }
    }
}

/// `progress` and the tone and `thin` classes, in the order the markup contract writes them.
pub(crate) fn progress_classes(tone: ProgressTone, thin: bool) -> String {
    ["progress", tone.class(), if thin { "thin" } else { "" }]
        .into_iter()
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The label's classes: shown, or for a screen reader only.
fn label_class(hide_label: bool) -> &'static str {
    if hide_label {
        "progress-label sr-only"
    } else {
        "progress-label"
    }
}

/// What stands in the label: the text, or the app's markup for the eye with the text for a
/// screen reader, so the plain label stays the name of the bar.
fn label_content(label: Signal<String>, view: Option<ViewFn>) -> AnyView {
    match view {
        Some(view) => view! {
            <span aria-hidden="true">{view.run()}</span>
            <span class="sr-only">{move || label.get()}</span>
        }
        .into_any(),
        None => view! { {move || label.get()} }.into_any(),
    }
}

/// A progress bar with a label and its value as text.
///
/// ```ignore
/// <ProgressBar label="Upload" value=progress />            // 30 -> "30 %"
/// <ProgressBar label="Words" value=done max=500.0 value_text="120 of 500" />
/// <ProgressBar label="Upload" />                           // indeterminate
/// <ProgressBar label="Time" value=elapsed tone=ProgressTone::Warn thin=true />
/// <ProgressBar label="m m" label_view=move || view! { "m" <sub>"m"</sub> } value=done />
/// ```
#[component]
pub fn ProgressBar(
    /// What is in progress; names the bar.
    #[prop(into)]
    label: Signal<String>,
    /// The label as it is shown, when it needs markup (an index, a unit, 0.11.0); `label` stays
    /// the bar's name, and a screen reader reads it in place of the markup.
    #[prop(optional, into)]
    label_view: Option<ViewFn>,
    /// How far it is, between 0 and `max`; without a value the bar is indeterminate.
    #[prop(optional, into)]
    value: MaybeProp<f64>,
    /// The top of the range (default 100). A signal since 0.7.0: a bar whose maximum changes
    /// (the points to the next level) follows it and is not drawn again.
    #[prop(into, default = Signal::stored(100.0))]
    max: Signal<f64>,
    /// The value as text, instead of the percentage ("12 of 40").
    #[prop(optional, into)]
    value_text: MaybeProp<String>,
    /// Shows no value text, only the bar.
    #[prop(optional)]
    hide_value: bool,
    /// The label is for a screen reader only (0.5.0): the bar still has its name.
    #[prop(optional)]
    hide_label: bool,
    /// The whole row is hidden from a screen reader (0.5.0): for a bar inside a link (or another
    /// name) whose text already says the numbers.
    #[prop(optional)]
    decorative: bool,
    /// A change of the label is read out (0.5.0): `aria-live="polite"` on the label.
    #[prop(optional)]
    announce: bool,
    /// The fill's colour (0.5.0).
    #[prop(optional)]
    tone: ProgressTone,
    /// A thin line instead of the 10 px bar (0.5.0).
    #[prop(optional)]
    thin: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = uid("p");
    let lang = use_lang();
    let range = move || value.get().map(|v| progress_range(v, max.get()));
    let shown = move || {
        let (value, max) = range()?;
        Some(
            value_text
                .get()
                .unwrap_or_else(|| progress_text(lang.get(), value, max)),
        )
    };
    view! {
        <div class=class_attr("progress-row", class) aria-hidden=decorative.then_some("true")>
            <span
                id=id.clone()
                class=label_class(hide_label)
                aria-live=announce.then_some("polite")
            >
                {label_content(label, label_view)}
            </span>
            <progress
                class=progress_classes(tone, thin)
                aria-labelledby=(!decorative).then_some(id)
                aria-valuetext=shown
                max=move || range().map(|(_, max)| max.to_string())
                value=move || range().map(|(value, _)| value.to_string())
            ></progress>
            {move || {
                shown()
                    .filter(|_| !hide_value)
                    .map(|text| view! { <span class="progress-value" aria-hidden="true">{text}</span> })
            }}
        </div>
    }
}

/// A measure in a known range: a goal reached, a share, a nutrient against its range. `low`,
/// `high` and `optimum` colour the bar (the optimum says which end is good).
///
/// ```ignore
/// <Meter label="Protein" value=62.0 max=120.0 low=40.0 high=100.0 optimum=80.0 value_text="62 g" />
/// ```
#[component]
pub fn Meter(
    #[prop(into)] label: Signal<String>,
    /// The label as it is shown, when it needs markup (0.11.0), as on [`ProgressBar`].
    #[prop(optional, into)]
    label_view: Option<ViewFn>,
    #[prop(into)] value: Signal<f64>,
    #[prop(optional)] min: f64,
    /// The top of the range (default 100); a signal since 0.7.0, as on [`ProgressBar`].
    #[prop(into, default = Signal::stored(100.0))]
    max: Signal<f64>,
    #[prop(optional)] low: Option<f64>,
    #[prop(optional)] high: Option<f64>,
    #[prop(optional)] optimum: Option<f64>,
    /// The value as text ("62 g"); without it the number as the language writes it, with at
    /// most two decimals.
    #[prop(optional, into)]
    value_text: MaybeProp<String>,
    #[prop(optional)] hide_value: bool,
    /// The label is for a screen reader only (0.5.0): a meter in a table cell whose column
    /// header names it.
    #[prop(optional)]
    hide_label: bool,
    /// The whole row is hidden from a screen reader (0.5.0), as on [`ProgressBar`].
    #[prop(optional)]
    decorative: bool,
    /// A change of the label is read out (0.5.0).
    #[prop(optional)]
    announce: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = uid("p");
    let lang = use_lang();
    let range = move || meter_range(min, max.get());
    // A threshold that is no number is left out, the others are held in the range.
    let limit = move |x: Option<f64>| {
        move || {
            x.filter(|v| v.is_finite())
                .map(|v| held(v, range()).to_string())
        }
    };
    let now = move || held(value.get(), range());
    let shown = move || {
        value_text
            .get()
            .unwrap_or_else(|| meter_text(lang.get(), now()))
    };
    view! {
        <div class=class_attr("progress-row", class) aria-hidden=decorative.then_some("true")>
            <span
                id=id.clone()
                class=label_class(hide_label)
                aria-live=announce.then_some("polite")
            >
                {label_content(label, label_view)}
            </span>
            <meter
                class="meter"
                aria-labelledby=(!decorative).then_some(id)
                min=move || range().0.to_string()
                max=move || range().1.to_string()
                low=limit(low)
                high=limit(high)
                optimum=limit(optimum)
                value=move || now().to_string()
                aria-valuetext=shown
            ></meter>
            {(!hide_value)
                .then(|| {
                    view! {
                        <span class="progress-value" aria-hidden="true">
                            {shown}
                        </span>
                    }
                })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_and_thin_are_second_classes_of_the_bar() {
        assert_eq!(progress_classes(ProgressTone::Primary, false), "progress");
        assert_eq!(progress_classes(ProgressTone::Warn, false), "progress warn");
        assert_eq!(
            progress_classes(ProgressTone::Neutral, true),
            "progress neutral thin"
        );
        assert_eq!(
            progress_classes(ProgressTone::default(), true),
            "progress thin"
        );
    }

    #[test]
    fn a_hidden_label_is_for_a_screen_reader() {
        assert_eq!(label_class(false), "progress-label");
        assert_eq!(label_class(true), "progress-label sr-only");
    }
}

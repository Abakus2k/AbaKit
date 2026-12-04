//! Owner: W2. A progress bar (`<progress>`) and a meter (`<meter>`), each with its label and value.
//!
//! Markup: docs/markup-contract.md, section 2 (ProgressBar, Meter): a row `div.progress-row`
//! with the label (`span.progress-label`, which names the element through `aria-labelledby`),
//! the native element and the value as text (`span.progress-value`, hidden from a screen reader:
//! the element says the same text itself as its `aria-valuetext`, so the unit and the app's
//! words, "62 g" or "12 of 40", reach a screen reader too). The native elements give the role,
//! the keyboard-free semantics and the maud twin needs no script.
//!
//! - [`ProgressBar`]: how far a task is. Without a value it is indeterminate (it runs, the end is
//!   unknown) and shows no value text.
//! - [`Meter`]: a measure in a known range (a goal, a share), with `low`, `high` and `optimum`
//!   which colour the bar.

use aba_core::fill;
use leptos::prelude::*;

use super::common::class_attr;
use crate::lang::text;
use crate::util::uid;

/// `value` as a whole percent of `max`, kept between 0 and 100; 0 when `max` is not positive.
pub fn percent_of(value: f64, max: f64) -> u32 {
    if max.is_nan() || max <= 0.0 || value.is_nan() {
        return 0;
    }
    (value / max * 100.0).round().clamp(0.0, 100.0) as u32
}

/// A progress bar with a label and its value as text.
///
/// ```ignore
/// <ProgressBar label="Upload" value=progress />            // 30 -> "30 %"
/// <ProgressBar label="Words" value=done max=500.0 value_text="120 of 500" />
/// <ProgressBar label="Upload" />                           // indeterminate
/// ```
#[component]
pub fn ProgressBar(
    /// What is in progress; names the bar.
    #[prop(into)]
    label: Signal<String>,
    /// How far it is, between 0 and `max`; without a value the bar is indeterminate.
    #[prop(optional, into)]
    value: MaybeProp<f64>,
    #[prop(default = 100.0)] max: f64,
    /// The value as text, instead of the percentage ("12 of 40").
    #[prop(optional, into)]
    value_text: MaybeProp<String>,
    /// Shows no value text, only the bar.
    #[prop(optional)]
    hide_value: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = uid("p");
    let percent = text(|t| t.widgets.percent);
    let shown = move || {
        let value = value.get()?;
        Some(value_text.get().unwrap_or_else(|| {
            fill(
                &percent.get(),
                &[("n", &percent_of(value, max).to_string())],
            )
        }))
    };
    view! {
        <div class=class_attr("progress-row", class)>
            <span id=id.clone() class="progress-label">
                {move || label.get()}
            </span>
            <progress
                class="progress"
                aria-labelledby=id
                aria-valuetext=shown
                max=move || value.get().map(|_| max.to_string())
                value=move || value.get().map(|v| v.to_string())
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
    #[prop(into)] value: Signal<f64>,
    #[prop(optional)] min: f64,
    #[prop(default = 100.0)] max: f64,
    #[prop(optional)] low: Option<f64>,
    #[prop(optional)] high: Option<f64>,
    #[prop(optional)] optimum: Option<f64>,
    /// The value as text ("62 g"); the number itself without it.
    #[prop(optional, into)]
    value_text: MaybeProp<String>,
    #[prop(optional)] hide_value: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = uid("p");
    view! {
        <div class=class_attr("progress-row", class)>
            <span id=id.clone() class="progress-label">
                {move || label.get()}
            </span>
            <meter
                class="meter"
                aria-labelledby=id
                min=min.to_string()
                max=max.to_string()
                low=low.map(|v| v.to_string())
                high=high.map(|v| v.to_string())
                optimum=optimum.map(|v| v.to_string())
                value=move || value.get().to_string()
                aria-valuetext=move || value_text.get()
            ></meter>
            {(!hide_value)
                .then(|| {
                    view! {
                        <span class="progress-value" aria-hidden="true">
                            {move || value_text.get().unwrap_or_else(|| value.get().to_string())}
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
    fn a_percentage_is_rounded_and_kept_in_range() {
        assert_eq!(percent_of(30.0, 100.0), 30);
        assert_eq!(percent_of(1.0, 3.0), 33);
        assert_eq!(percent_of(2.0, 3.0), 67);
        assert_eq!(percent_of(150.0, 100.0), 100);
        assert_eq!(percent_of(-5.0, 100.0), 0);
        assert_eq!(percent_of(5.0, 0.0), 0);
        assert_eq!(percent_of(f64::NAN, 100.0), 0);
    }
}

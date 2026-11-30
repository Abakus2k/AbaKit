//! A number with − and + buttons.

use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::util::uid;

/// The value one tap leads to: `value + delta`, rounded to hundredths (so 0.1 steps do not
/// drift) and kept within `min..=max`; `None` when that is the value it already has.
pub fn step(value: f64, delta: f64, min: f64, max: f64) -> Option<f64> {
    let next = (((value + delta) * 100.0).round() / 100.0).clamp(min, max);
    ((next - value).abs() > 1e-6).then_some(next)
}

/// `value` with at most `decimals` decimals and no trailing zeros, a point as the separator
/// ("3", "3.5", "-0.25"). An app that writes numbers its own way passes `format` instead.
pub fn number(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return "–".to_string();
    }
    let text = format!("{value:.decimals$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    };
    if text == "-0" { "0".to_string() } else { text }
}

/// − value + with an accessible name. A tap steps from the current value (2.6 + 1 = 3.6); a
/// button is disabled at its end of the range.
#[component]
pub fn Stepper(
    #[prop(into)] value: Signal<f64>,
    min: f64,
    max: f64,
    step: f64,
    on_change: Callback<f64>,
    /// What is counted ("Servings"); the group's name.
    #[prop(into)]
    label: Signal<String>,
    /// After the number ("g", "min"), with a space; none by default.
    #[prop(optional, into)]
    unit: Signal<String>,
    /// Decimals the default format shows at most.
    #[prop(optional)]
    decimals: usize,
    /// The app's own way to write the number (a decimal comma); replaces `decimals`.
    #[prop(optional)]
    format: Option<Callback<f64, String>>,
    #[prop(into, default = "Decrease".into())] less_label: Signal<String>,
    #[prop(into, default = "Increase".into())] more_label: Signal<String>,
) -> impl IntoView {
    let by = step;
    let set = move |delta: f64| {
        if let Some(next) = self::step(value.get_untracked(), delta, min, max) {
            on_change.run(next);
        }
    };
    let id = uid("stepper");
    let shown = move || {
        let v = value.get();
        let text = format.map_or_else(|| number(v, decimals), |f| f.run(v));
        let unit = unit.get();
        if unit.is_empty() {
            text
        } else {
            format!("{text} {unit}")
        }
    };
    view! {
        <div class="stepper" role="group" aria-labelledby=id.clone()>
            <span class="stepper-label" id=id.clone()>
                {move || label.get()}
            </span>
            <div class="stepper-controls">
                <button
                    type="button"
                    class="icon-btn"
                    aria-label=move || less_label.get()
                    disabled=move || { value.get() <= min }
                    on:click=move |_| set(-by)
                >
                    {icon(Icon::Minus)}
                </button>
                <output aria-live="polite">{shown}</output>
                <button
                    type="button"
                    class="icon-btn"
                    aria-label=move || more_label.get()
                    disabled=move || { value.get() >= max }
                    on:click=move |_| set(by)
                >
                    {icon(Icon::Plus)}
                </button>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_rounds_and_stays_in_range() {
        assert_eq!(step(2.6, 1.0, 1.0, 12.0), Some(3.6));
        assert_eq!(step(0.1, 0.2, 0.0, 1.0), Some(0.3));
        assert_eq!(step(11.5, 1.0, 1.0, 12.0), Some(12.0));
        assert_eq!(step(12.0, 1.0, 1.0, 12.0), None, "already at the top");
        assert_eq!(step(1.0, -1.0, 1.0, 12.0), None, "already at the bottom");
        assert_eq!(step(1.4, -1.0, 1.0, 12.0), Some(1.0));
    }

    #[test]
    fn a_number_drops_trailing_zeros() {
        assert_eq!(number(3.0, 1), "3");
        assert_eq!(number(3.6, 1), "3.6");
        assert_eq!(number(3.65, 0), "4");
        assert_eq!(number(0.25, 2), "0.25");
        assert_eq!(number(-0.001, 1), "0");
        assert_eq!(number(-2.5, 1), "-2.5");
        assert_eq!(number(120.0, 0), "120");
        assert_eq!(number(f64::NAN, 1), "–");
    }
}

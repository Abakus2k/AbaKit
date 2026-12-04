//! A number with − and + buttons.

use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::util::uid;

/// The value one tap leads to: `value + delta`, rounded to nine decimals (so 0.1 steps do not
/// drift and a step of 0.001 still moves) and kept within `min..=max`; `None` when that is the
/// value it already has.
pub fn step(value: f64, delta: f64, min: f64, max: f64) -> Option<f64> {
    let next = (((value + delta) * 1e9).round() / 1e9).clamp(min, max);
    ((next - value).abs() > 1e-10).then_some(next)
}

/// How many decimals `step` has (0.5 has one, 0.25 two, 1 none), at most six: what the default
/// format shows when the app does not say.
pub fn decimals_of(step: f64) -> usize {
    (0..=6)
        .find(|places| {
            let scaled = step.abs() * 10f64.powi(*places as i32);
            (scaled - scaled.round()).abs() < 1e-6
        })
        .unwrap_or(6)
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

/// − value + with an accessible name. A tap steps from the current value (2.6 + 1 = 3.6). At
/// its end of the range a button says it is unavailable (`aria-disabled`) but keeps the focus,
/// so a keyboard user who holds Enter on + stays on +.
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
    /// Decimals the default format shows at most; as many as `step` has by default.
    #[prop(optional)]
    decimals: Option<usize>,
    /// The app's own way to write the number (a decimal comma); replaces `decimals`.
    #[prop(optional)]
    format: Option<Callback<f64, String>>,
    /// The − button's name; the built-in `existing.decrease` by default.
    #[prop(optional, into)]
    less_label: MaybeProp<String>,
    /// The + button's name; the built-in `existing.increase` by default.
    #[prop(optional, into)]
    more_label: MaybeProp<String>,
) -> impl IntoView {
    let by = step;
    let decimals = decimals.unwrap_or_else(|| decimals_of(by));
    let less = text_or(less_label, |t| t.existing.decrease);
    let more = text_or(more_label, |t| t.existing.increase);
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
    let at_min = move || (value.get() <= min).then_some("true");
    let at_max = move || (value.get() >= max).then_some("true");
    view! {
        <div class="stepper" role="group" aria-labelledby=id.clone()>
            <span class="stepper-label" id=id.clone()>
                {move || label.get()}
            </span>
            <div class="stepper-controls">
                <button
                    type="button"
                    class="icon-btn"
                    aria-label=move || less.get()
                    title=move || less.get()
                    aria-disabled=at_min
                    on:click=move |_| set(-by)
                >
                    {icon(Icon::Minus)}
                </button>
                <output aria-live="polite">{shown}</output>
                <button
                    type="button"
                    class="icon-btn"
                    aria-label=move || more.get()
                    title=move || more.get()
                    aria-disabled=at_max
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
    fn a_fine_step_still_moves() {
        assert_eq!(step(1.0, 0.001, 0.0, 2.0), Some(1.001));
        assert_eq!(step(0.005, 0.005, 0.0, 1.0), Some(0.01));
        // Ten steps of 0.1 land on 1 exactly.
        let mut v = 0.0;
        for _ in 0..10 {
            v = step(v, 0.1, 0.0, 5.0).unwrap();
        }
        assert_eq!(v, 1.0);
    }

    #[test]
    fn the_default_decimals_follow_the_step() {
        assert_eq!(decimals_of(1.0), 0);
        assert_eq!(decimals_of(0.5), 1);
        assert_eq!(decimals_of(0.25), 2);
        assert_eq!(decimals_of(0.001), 3);
        assert_eq!(decimals_of(10.0), 0);
        assert_eq!(decimals_of(1.0 / 3.0), 6, "at most six");
        assert_eq!(number(2.5, decimals_of(0.5)), "2.5");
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

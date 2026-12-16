//! A number with − and + buttons.

use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::util::uid;

/// The value one tap leads to: `value + delta`, rounded to the decimals the value and the step
/// have (so 0.1 steps do not drift, a step of 0.001 still moves, and an `f32` handed over as
/// `f64` loses its binary noise: 2.6 - 1 is 1.6, not 1.5999999), at most nine, and kept within
/// `min..=max`; `None` when that is the value it already has.
pub fn step(value: f64, delta: f64, min: f64, max: f64) -> Option<f64> {
    let places = written_decimals(value).max(written_decimals(delta));
    let scale = 10f64.powi(places as i32);
    let next = (((value + delta) * scale).round() / scale).clamp(min, max);
    ((next - value).abs() > 1e-10).then_some(next)
}

/// [`step`] with a grid: the result lands on a multiple of `grid` (0.25 for plates of a quarter
/// kilogram), then is kept within `min..=max`. A step smaller than the grid still moves one
/// cell in its direction (a value of 10 with a step of 0.1 on a grid of 1 goes to 11, it does
/// not stay). A value that is off the grid goes to the nearest cell in the step's direction.
/// Without a usable grid (`None`, zero, negative, not finite) it is [`step`].
pub fn step_on_grid(value: f64, delta: f64, min: f64, max: f64, grid: Option<f64>) -> Option<f64> {
    let Some(grid) = grid.filter(|g| g.is_finite() && *g > 0.0) else {
        return step(value, delta, min, max);
    };
    if !value.is_finite() || !delta.is_finite() || delta == 0.0 {
        return step(value, delta, min, max);
    }
    let scale = 10f64.powi(decimals_of(grid) as i32);
    let on = |cells: f64| (cells * grid * scale).round() / scale;
    let cells = value / grid;
    let eps = 1e-9;
    let near = (value + delta) / grid;
    let mut next = on(near.round());
    if delta > 0.0 && next <= value + eps {
        next = on((cells + eps).floor() + 1.0);
    } else if delta < 0.0 && next >= value - eps {
        next = on((cells - eps).ceil() - 1.0);
    }
    let next = next.clamp(min, max);
    ((next - value).abs() > 1e-10).then_some(next)
}

/// How many decimals `x` has as a person wrote it (2.6 has one), at most nine: the fewest that
/// give `x` back, as an `f64` (up to its rounding noise, 0.1 + 0.2) or, for a value that is an
/// `f32` widened to `f64` (2.6_f32 is 2.5999999046…), as that `f32`. Nine for a value with more
/// (1/3), as `step` always rounded.
fn written_decimals(x: f64) -> usize {
    if !x.is_finite() {
        return 9;
    }
    let from_f32 = f64::from(x as f32) == x;
    (0..=9)
        .find(|&places| {
            let scale = 10f64.powi(places);
            let rounded = (x * scale).round() / scale;
            (rounded - x).abs() <= x.abs().max(1.0) * 1e-12
                || (from_f32 && rounded as f32 == x as f32)
        })
        .unwrap_or(9) as usize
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
    /// Every result lands on a multiple of this (0.25 for plates of a quarter kilogram): a tap
    /// from 20.1 with a step of 2.5 gives 22.5, not 22.6. A step smaller than the grid still
    /// moves one cell. None by default.
    #[prop(optional)]
    grid: Option<f64>,
    /// The − button's name; the built-in `existing.decrease` by default.
    #[prop(optional, into)]
    less_label: MaybeProp<String>,
    /// The + button's name; the built-in `existing.increase` by default.
    #[prop(optional, into)]
    more_label: MaybeProp<String>,
) -> impl IntoView {
    let by = step;
    let decimals = decimals.unwrap_or_else(|| decimals_of(by).max(grid.map_or(0, decimals_of)));
    let less = text_or(less_label, |t| t.existing.decrease);
    let more = text_or(more_label, |t| t.existing.increase);
    let set = move |delta: f64| {
        if let Some(next) = step_on_grid(value.get_untracked(), delta, min, max, grid) {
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
    fn an_f32_value_loses_its_binary_noise() {
        // An app that stores f32 hands 2.6_f32 over as 2.5999999046325684.
        let value = f64::from(2.6_f32);
        assert_eq!(step(value, -1.0, 0.0, 12.0), Some(1.6));
        assert_eq!(step(value, 1.0, 0.0, 12.0), Some(3.6));
        assert_eq!(step(f64::from(0.3_f32), 0.1, 0.0, 1.0), Some(0.4));
        assert_eq!(
            step(f64::from(1234.6_f32), 0.5, 0.0, 5000.0),
            Some(1235.1),
            "a larger f32 too"
        );
        // A step that is an f32 as well.
        assert_eq!(step(2.0, f64::from(0.1_f32), 0.0, 5.0), Some(2.1));
        // A value with more decimals than nine keeps the old rounding.
        assert_eq!(step(1.0 / 3.0, 1.0, 0.0, 5.0), Some(1.333333333));
        assert_eq!(written_decimals(0.1 + 0.2), 1);
        assert_eq!(written_decimals(2.5), 1);
        assert_eq!(written_decimals(120.0), 0);
        assert_eq!(written_decimals(0.001), 3);
    }

    #[test]
    fn a_grid_snaps_every_result() {
        // Plates of a quarter kilogram.
        assert_eq!(step_on_grid(20.0, 2.5, 0.0, 300.0, Some(0.25)), Some(22.5));
        assert_eq!(step_on_grid(20.1, 2.5, 0.0, 300.0, Some(0.25)), Some(22.5));
        assert_eq!(step_on_grid(20.1, 2.4, 0.0, 300.0, Some(0.25)), Some(22.5));
        assert_eq!(step_on_grid(20.1, 1.0, 0.0, 300.0, Some(1.0)), Some(21.0));
        assert_eq!(step_on_grid(20.1, -1.0, 0.0, 300.0, Some(1.0)), Some(19.0));
        assert_eq!(step_on_grid(0.1, 0.25, 0.0, 5.0, Some(0.25)), Some(0.25));
        // Ten steps of a quarter land on 2.5 exactly.
        let mut v = 0.0;
        for _ in 0..10 {
            v = step_on_grid(v, 0.25, 0.0, 5.0, Some(0.25)).unwrap();
        }
        assert_eq!(v, 2.5);
        // Kept within the range (the end is not on the grid, the range wins).
        assert_eq!(step_on_grid(299.9, 5.0, 0.0, 300.0, Some(0.5)), Some(300.0));
        assert_eq!(step_on_grid(300.0, 5.0, 0.0, 300.0, Some(0.5)), None);
        assert_eq!(step_on_grid(0.0, -5.0, 0.0, 300.0, Some(0.5)), None);
    }

    #[test]
    fn a_step_below_the_grid_still_moves_one_cell() {
        assert_eq!(step_on_grid(10.0, 0.1, 0.0, 50.0, Some(1.0)), Some(11.0));
        assert_eq!(step_on_grid(10.0, -0.1, 0.0, 50.0, Some(1.0)), Some(9.0));
        assert_eq!(step_on_grid(10.4, 0.1, 0.0, 50.0, Some(1.0)), Some(11.0));
        assert_eq!(step_on_grid(10.4, -0.1, 0.0, 50.0, Some(1.0)), Some(10.0));
    }

    #[test]
    fn no_usable_grid_is_a_plain_step() {
        for grid in [None, Some(0.0), Some(-0.5), Some(f64::NAN)] {
            assert_eq!(
                step_on_grid(2.6, 1.0, 0.0, 12.0, grid),
                Some(3.6),
                "{grid:?}"
            );
        }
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

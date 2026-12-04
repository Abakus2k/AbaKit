//! Owner: W2. A slider (`<input type=range>`) in a field with its value shown.
//!
//! Markup: docs/markup-contract.md, section 2 (Slider). In a `div.field-group` a `label.field[for]` and
//! a `div.slider-row` that holds `input.slider[type=range]` and `output.slider-value[for]`. The
//! native range input gives the keyboard (arrow keys, Home, End, Page Up and Down) and the touch
//! drag; the value is shown beside it and told to a screen reader as `aria-valuetext` ("40 kg"),
//! so a unit is never lost.

use leptos::prelude::*;

use crate::form::Bind;
use crate::util::uid;

/// `value` as text: through `format` when the app has one, else the number and the `unit`.
pub fn value_text(value: f64, unit: Option<&str>, format: Option<Callback<f64, String>>) -> String {
    if let Some(format) = format {
        return format.run(value);
    }
    match unit.filter(|unit| !unit.is_empty()) {
        Some(unit) => format!("{value} {unit}"),
        None => value.to_string(),
    }
}

/// A slider with its label and its value.
///
/// ```ignore
/// <Slider label="Weight" bind=weight min=0.0 max=100.0 step=2.5 unit="kg" />
/// ```
#[component]
pub fn Slider(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] bind: Bind<f64>,
    #[prop(optional)] min: f64,
    #[prop(default = 100.0)] max: f64,
    #[prop(default = 1.0)] step: f64,
    /// The unit after the number ("kg"); the number alone without it.
    #[prop(optional, into)]
    unit: MaybeProp<String>,
    /// The whole text of a value ("3 of 10", "1:30"), instead of the number and the unit.
    #[prop(optional)]
    format: Option<Callback<f64, String>>,
    /// A form field's name, when the slider sits in a posted form.
    #[prop(optional, into)]
    name: MaybeProp<String>,
    #[prop(optional, into)] help: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = uid("f");
    let help_id = format!("{id}-help");
    let shown = move || value_text(bind.value.get(), unit.get().as_deref(), format);
    let described = {
        let help_id = help_id.clone();
        move || help.get().map(|_| help_id.clone())
    };
    view! {
        <div class=super::common::class_attr("field-group", class)>
            <label class="field" for=id.clone()>
                {move || label.get()}
            </label>
            <div class="slider-row">
                <input
                    id=id.clone()
                    name=move || name.get()
                    class="slider"
                    type="range"
                    min=min.to_string()
                    max=max.to_string()
                    step=step.to_string()
                    value=move || bind.value.get().to_string()
                    prop:value=move || bind.value.get().to_string()
                    aria-valuetext=shown
                    aria-describedby=described
                    disabled=move || disabled.get()
                    on:input=move |ev| {
                        if let Ok(next) = event_target_value(&ev).parse::<f64>() {
                            bind.set.run(next);
                        }
                    }
                />
                <output class="slider-value" for=id>
                    {shown}
                </output>
            </div>
            {move || help.get().map(|text| view! { <p id=help_id.clone() class="hint">{text}</p> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_the_number_and_its_unit() {
        assert_eq!(value_text(40.0, Some("kg"), None), "40 kg");
        assert_eq!(value_text(2.5, Some("kg"), None), "2.5 kg");
        assert_eq!(value_text(7.0, None, None), "7");
        assert_eq!(value_text(7.0, Some(""), None), "7");
    }

    #[test]
    fn the_apps_format_wins() {
        let owner = Owner::new();
        owner.with(|| {
            let format = Callback::new(|v: f64| format!("{} of 10", v));
            assert_eq!(value_text(3.0, Some("kg"), Some(format)), "3 of 10");
        });
    }
}

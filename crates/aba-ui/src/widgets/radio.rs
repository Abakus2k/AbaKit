//! Owner: W2. A radio group of large choices (a title and a hint each).
//!
//! Markup: docs/markup-contract.md, section 2 (RadioGroup): `fieldset.radio-group > legend +
//! label.radio-card > input[type=radio][name][value] + span.radio-card-text >
//! span.radio-card-title + span.radio-card-hint?`. The native radio inputs give the keyboard
//! (arrow keys move the choice, Tab leaves the group) and the screen reader its "1 of 3"; each
//! choice is a card the whole of which is the tap target.

use leptos::prelude::*;

use super::common::class_attr;
use crate::form::Bind;
use crate::util::uid;

/// One choice of a [`RadioGroup`]: its value, its title and an optional hint under the title.
#[derive(Debug, Clone, PartialEq)]
pub struct RadioOption<T> {
    pub value: T,
    pub title: String,
    pub hint: Option<String>,
}

impl<T> RadioOption<T> {
    /// A choice without a hint.
    pub fn new(value: T, title: impl Into<String>) -> Self {
        RadioOption {
            value,
            title: title.into(),
            hint: None,
        }
    }

    /// The same choice with a hint under its title.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

/// A few large choices, one tap each: a plan, a mode, a size. For a short word each, use
/// `Segmented` or `RadioChips`; this is for choices that need a line of explanation.
///
/// ```ignore
/// <RadioGroup label="Plan" bind=plan name="plan" options=vec![
///     RadioOption::new("light".to_string(), "Light").hint("Three days a week"),
///     RadioOption::new("full".to_string(), "Full"),
/// ] />
/// ```
#[component]
pub fn RadioGroup<T>(
    /// Names the group: the fieldset's legend.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into)] options: Signal<Vec<RadioOption<T>>>,
    #[prop(into)] bind: Bind<T>,
    /// The radio group's `name`; a generated one without it.
    #[prop(optional, into)]
    name: MaybeProp<String>,
    /// The legend is for screen readers only (the choices explain themselves).
    #[prop(optional)]
    hide_label: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + ToString + Send + Sync + 'static,
{
    let group = name.get_untracked().unwrap_or_else(|| uid("radio"));
    let legend = if hide_label {
        view! { <legend class="sr-only">{move || label.get()}</legend> }.into_any()
    } else {
        view! { <legend>{move || label.get()}</legend> }.into_any()
    };
    view! {
        <fieldset class=class_attr("radio-group", class) disabled=move || disabled.get()>
            {legend}
            <For
                each=move || options.get()
                key=|option| (option.value.to_string(), option.title.clone(), option.hint.clone())
                children=move |option| {
                    let RadioOption { value, title, hint } = option;
                    let mine = value.clone();
                    let on = move || bind.value.with(|current| *current == mine);
                    let shown = on.clone();
                    let group = group.clone();
                    view! {
                        <label class="radio-card">
                            <input
                                type="radio"
                                name=group
                                value=value.to_string()
                                checked=shown
                                prop:checked=on
                                on:change=move |ev| {
                                    if event_target_checked(&ev) {
                                        bind.set.run(value.clone());
                                    }
                                }
                            />
                            <span class="radio-card-text">
                                <span class="radio-card-title">{title}</span>
                                {hint.map(|hint| view! { <span class="radio-card-hint">{hint}</span> })}
                            </span>
                        </label>
                    }
                }
            />
        </fieldset>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_option_gets_its_hint_with_a_builder() {
        let option = RadioOption::new(1, "Light").hint("Three days a week");
        assert_eq!(option.value, 1);
        assert_eq!(option.title, "Light");
        assert_eq!(option.hint.as_deref(), Some("Three days a week"));
        assert_eq!(RadioOption::new(2, "Full").hint, None);
    }
}

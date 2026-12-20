//! A radio group of large choices (a title and a hint each).
//!
//! Markup: docs/markup-contract.md, section 2 (RadioGroup): `fieldset.radio-group > legend +
//! label.radio-card > input[type=radio][name][value] + span.radio-card-text >
//! span.radio-card-title + span.radio-card-hint?`. The native radio inputs give the keyboard
//! (arrow keys move the choice, Tab leaves the group) and the screen reader its "1 of 3"; each
//! choice is a card the whole of which is the tap target.
//!
//! The row form (`row`, 0.5.0; `fieldset.radio-group.inline`) puts up to six short choices side by
//! side with equal widths, a scale of 1 to 5 with "low" and "high" as hints: the row never wraps,
//! each choice is at least 44 px high, its hint sits under its title and the legend shows. Six
//! fit whole at 320 px even inside a card with titles of at most two digits and hints of at most
//! about seven letters ("niedrig"; fewer choices leave room for longer ones). The radio circle
//! is not drawn there; the chosen card is filled with the primary colour, as a chosen chip is.
//!
//! Per option (0.5.2, asked per value as the chips' `option_class` is): a class of the app on its
//! `label.radio-card` (`option_class`), its own words for a screen reader (`option_spoken`: the
//! title is then `aria-hidden` and `span.sr-only` with the words follows it, so a "–" is read as
//! "no entry", not as a sign) and a quiet chosen state (`option_quiet`: `label.radio-card.quiet`,
//! a choice that is no answer is not filled like one when chosen). The maud twin's
//! `RadioOption` has the same three.

use leptos::prelude::*;

use super::common::{class_attr, join_class};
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

/// The fieldset's own classes: the stacked cards, or the row form.
fn group_class(row: bool) -> &'static str {
    if row {
        "radio-group inline"
    } else {
        "radio-group"
    }
}

/// An option card's classes: `radio-card`, `quiet` for a choice that is no answer, then the app's
/// class (none when it is blank).
pub(crate) fn card_class(quiet: bool, app: Option<String>) -> String {
    join_class(
        if quiet {
            "radio-card quiet"
        } else {
            "radio-card"
        },
        app,
    )
}

/// What an option says about itself beyond its title and hint (0.5.2): the app's class, its own
/// words for a screen reader and whether it is quiet. Each is asked per value, inside the view,
/// so a signal the callback reads makes it follow.
struct OptionLook<T: 'static> {
    class: Option<Callback<T, String>>,
    spoken: Option<Callback<T, String>>,
    quiet: Option<Callback<T, bool>>,
}

// By hand: a derive would ask `T: Copy`, and a `Callback` is `Copy` for every `T`.
impl<T: 'static> Clone for OptionLook<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for OptionLook<T> {}

impl<T: Clone + Send + Sync + 'static> OptionLook<T> {
    fn class(self, value: T) -> impl Fn() -> String + Send + Sync + 'static {
        move || {
            let quiet = self.quiet.is_some_and(|f| f.run(value.clone()));
            card_class(quiet, self.class.map(|f| f.run(value.clone())))
        }
    }

    /// The option's own words for a screen reader; `None` when the callback is missing or its
    /// text is blank (the title is read then).
    fn spoken(self, value: T) -> impl Fn() -> Option<String> + Send + Sync + Clone + 'static {
        move || {
            self.spoken
                .map(|f| f.run(value.clone()))
                .filter(|t| !t.trim().is_empty())
        }
    }
}

/// A few large choices, one tap each: a plan, a mode, a size. For a short word each, use
/// `Segmented` or `RadioChips`, or `row` for a labelled scale; the stacked cards are for choices
/// that need a line of explanation.
///
/// ```ignore
/// <RadioGroup label="Mood" bind=mood row=true options=vec![
///     RadioOption::new(1, "1").hint("low"), RadioOption::new(2, "2"), RadioOption::new(3, "3"),
///     RadioOption::new(4, "4"), RadioOption::new(5, "5").hint("high"),
/// ] />
/// ```
///
/// ```ignore
/// <RadioGroup label="Plan" bind=plan name="plan" options=vec![
///     RadioOption::new("light".to_string(), "Light").hint("Three days a week"),
///     RadioOption::new("full".to_string(), "Full"),
/// ] />
/// ```
///
/// A "no entry" option drawn as a dash (0.5.2): read as "no entry", and quiet when chosen.
///
/// ```ignore
/// <RadioGroup label="Sleep" bind=sleep row=true options=vec![
///     RadioOption::new(String::new(), "–"), RadioOption::new("1".to_string(), "1").hint("low"), /* .. */
/// ]
///     option_spoken=Callback::new(|v: String| if v.is_empty() { "no entry".into() } else { String::new() })
///     option_quiet=Callback::new(|v: String| v.is_empty()) />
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
    /// The row form (0.5.0): up to six short choices side by side, equal widths, no wrap (a
    /// scale of 1 to 5 with its ends as hints).
    #[prop(optional)]
    row: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: MaybeProp<String>,
    /// A class of the app on an option's `label.radio-card` (0.5.2), to mark or colour it with a
    /// token of its own; an empty text is none.
    #[prop(optional)]
    option_class: Option<Callback<T, String>>,
    /// An option's own words for a screen reader (0.5.2), read in place of its title: the title
    /// gets `aria-hidden` and `span.sr-only` with the words follows it ("no entry" for a "–").
    /// An empty text is none (the title is read).
    #[prop(optional)]
    option_spoken: Option<Callback<T, String>>,
    /// An option that is no answer (0.5.2): chosen, it is drawn quiet (`label.radio-card.quiet`:
    /// the quieter surface, muted words, a 2 px muted edge), not filled like an answer.
    #[prop(optional)]
    option_quiet: Option<Callback<T, bool>>,
    /// A control beside an option (0.9.0), a play button or an info button: it is drawn after the
    /// option's card, outside its `label`, so a tap on the card does not also press it (and the
    /// control's own tap does not choose the option). Each option is then a
    /// `div.radio-option` holding the card and a `span.radio-option-trailing` with what the
    /// callback returns. The stacked form only; the row form (`row`) ignores it. An app names
    /// the control for a screen reader itself (it says which option it belongs to).
    #[prop(optional)]
    option_trailing: Option<Callback<T, AnyView>>,
) -> impl IntoView
where
    T: Clone + PartialEq + ToString + Send + Sync + 'static,
{
    let look = OptionLook {
        class: option_class,
        spoken: option_spoken,
        quiet: option_quiet,
    };
    let group = name.get_untracked().unwrap_or_else(|| uid("radio"));
    let legend = if hide_label {
        view! { <legend class="sr-only">{move || label.get()}</legend> }.into_any()
    } else {
        view! { <legend>{move || label.get()}</legend> }.into_any()
    };
    view! {
        <fieldset class=class_attr(group_class(row), class) disabled=move || disabled.get()>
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
                    let card = look.class(value.clone());
                    let spoken = look.spoken(value.clone());
                    let hidden = {
                        let spoken = spoken.clone();
                        move || spoken().map(|_| "true")
                    };
                    let beside = option_trailing.filter(|_| !row).map(|f| f.run(value.clone()));
                    let card = view! {
                        <label class=card>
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
                                <span class="radio-card-title" aria-hidden=hidden>
                                    {title}
                                </span>
                                {move || {
                                    spoken().map(|words| view! { <span class="sr-only">{words}</span> })
                                }}
                                {hint.map(|hint| view! { <span class="radio-card-hint">{hint}</span> })}
                            </span>
                        </label>
                    };
                    match beside {
                        Some(control) => {
                            view! {
                                <div class="radio-option">
                                    {card} <span class="radio-option-trailing">{control}</span>
                                </div>
                            }
                                .into_any()
                        }
                        None => card.into_any(),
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

    #[test]
    fn the_row_form_is_a_second_class() {
        assert_eq!(group_class(false), "radio-group");
        assert_eq!(group_class(true), "radio-group inline");
    }

    #[test]
    fn a_card_is_quiet_and_carries_the_apps_class_when_asked() {
        assert_eq!(card_class(false, None), "radio-card");
        assert_eq!(card_class(true, None), "radio-card quiet");
        assert_eq!(
            card_class(true, Some("late".into())),
            "radio-card quiet late"
        );
        assert_eq!(card_class(false, Some("  ".into())), "radio-card");
    }
}

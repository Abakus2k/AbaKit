//! Owner: W2. A star rating (editable or shown) and a favourite heart.
//!
//! Markup: docs/markup-contract.md, section 2 (StarRating, Heart):
//!
//! - [`StarRating`] edits a rating: `fieldset.stars > legend.sr-only + n x label.star(.on) >
//!   input.sr-only[radio] + span.sr-only("3 stars") + ICON`. The radio inputs give the keyboard
//!   (arrow keys move and set the rating) and the screen reader its names; the stars up to the
//!   value carry `.on` and are filled, so a rating is never told by colour alone. With
//!   `clearable` (0.5.0) a click, a tap or Space on the chosen star takes the rating back to 0
//!   (the click through the radio's own click event, Space through a key handler: Chrome sends
//!   no click for Space on a checked radio); the stars are described by a hint that says so
//!   (`span.sr-only[id]` after the legend, each input's `aria-describedby`).
//! - [`Stars`] only shows a rating: `span.stars.readonly[role=img][aria-label="4 of 5 stars"]`.
//! - [`Heart`] is a favourite toggle: `button.icon-btn.heart[aria-pressed]`.

use aba_core::{fill, plural};
use leptos::prelude::*;

use super::common::class_attr;
use crate::form::Bind;
use crate::icon::{Icon, icon};
use crate::lang::{text_or, texts};
use crate::util::uid;

/// "3 stars": the text of one rating value, in the current language.
fn stars_text(n: u8) -> String {
    let t = texts().widgets;
    plural(i64::from(n), t.star_one, t.star_other)
}

/// The rating after a click on star `n` of a clearable rating that holds `current`: the click on
/// the chosen star takes it back to 0; any other click is the radio's own change (`None`).
pub(crate) fn cleared_by_click(clearable: bool, current: u8, n: u8) -> Option<u8> {
    (clearable && current == n && n > 0).then_some(0)
}

/// An editable rating of 1 to `max` stars (0 means no rating yet).
///
/// ```ignore
/// <StarRating bind=rating />
/// <StarRating bind=rating clearable=true />   // a tap on the chosen star takes it back
/// ```
#[component]
pub fn StarRating(
    #[prop(into)] bind: Bind<u8>,
    #[prop(default = 5)] max: u8,
    /// Names the group (a legend for a screen reader); "Rating" by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// The radio group's `name`; a generated one without it.
    #[prop(optional, into)]
    name: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// A click, a tap or Space on the chosen star sets the rating back to 0 (0.5.0); the stars
    /// are described by a hint that says so.
    #[prop(optional)]
    clearable: bool,
    /// The hint of a clearable rating; `widgets.rating_clear_hint` by default.
    #[prop(optional, into)]
    clear_hint: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let group = name.get_untracked().unwrap_or_else(|| uid("rating"));
    let legend = text_or(label, |t| t.widgets.rating);
    let hint_id = clearable.then(|| uid("rating-hint"));
    let hint = text_or(clear_hint, |t| t.widgets.rating_clear_hint);
    let stars = (1..=max)
        .map(|n| {
            let group = group.clone();
            let filled = move || bind.value.get() >= n;
            view! {
                <label class="star" class:on=filled>
                    <input
                        class="sr-only"
                        type="radio"
                        name=group
                        value=n.to_string()
                        aria-describedby=hint_id.clone()
                        checked=move || bind.value.get() == n
                        prop:checked=move || bind.value.get() == n
                        // The click comes before the change: here the rating is still the old
                        // one. A chosen radio fires no change when it is chosen again.
                        on:click=move |_| {
                            if let Some(zero) = cleared_by_click(
                                clearable,
                                bind.value.get_untracked(),
                                n,
                            ) {
                                bind.set.run(zero);
                            }
                        }
                        // Space on a chosen radio is no click in Chrome (it skips the simulated
                        // click of a checked radio), so the key clears it itself.
                        on:keydown=move |ev: web_sys::KeyboardEvent| {
                            if ev.key() == " "
                                && let Some(zero) = cleared_by_click(
                                    clearable,
                                    bind.value.get_untracked(),
                                    n,
                                )
                            {
                                ev.prevent_default();
                                bind.set.run(zero);
                            }
                        }
                        on:change=move |ev| {
                            if event_target_checked(&ev) {
                                bind.set.run(n);
                            }
                        }
                    />
                    <span class="sr-only">{move || stars_text(n)}</span>
                    {icon(Icon::Star)}
                </label>
            }
        })
        .collect_view();
    let described = hint_id.clone().map(|id| {
        view! {
            <span id=id class="sr-only">
                {move || hint.get()}
            </span>
        }
    });
    view! {
        <fieldset class=class_attr("stars", class) disabled=move || disabled.get()>
            <legend class="sr-only">{move || legend.get()}</legend>
            {described}
            {stars}
        </fieldset>
    }
}

/// A rating that is only shown: one image named "4 of 5 stars".
///
/// ```ignore
/// <Stars value=4 />
/// ```
#[component]
pub fn Stars(
    #[prop(into)] value: Signal<u8>,
    #[prop(default = 5)] max: u8,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let name = move || {
        fill(
            texts().widgets.stars_of,
            &[
                ("n", &value.get().min(max).to_string()),
                ("max", &max.to_string()),
            ],
        )
    };
    let stars = (1..=max)
        .map(|n| {
            let filled = move || value.get() >= n;
            view! {
                <span class="star" class:on=filled>
                    {icon(Icon::Star)}
                </span>
            }
        })
        .collect_view();
    view! {
        <span class=class_attr("stars readonly", class) role="img" aria-label=name>
            {stars}
        </span>
    }
}

/// A favourite toggle: a heart that is filled while it is on.
///
/// ```ignore
/// <Heart bind=favourite />
/// ```
#[component]
pub fn Heart(
    #[prop(into)] bind: Bind<bool>,
    /// The name and tooltip ("Favourite" by default).
    #[prop(optional, into)]
    label: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let name = text_or(label, |t| t.widgets.favourite);
    view! {
        <button
            class=class_attr("icon-btn heart", class)
            type="button"
            aria-pressed=move || bind.value.get().to_string()
            aria-label=move || name.get()
            title=move || name.get()
            disabled=move || disabled.get()
            on:click=move |_| bind.set.run(!bind.value.get_untracked())
        >
            {icon(Icon::Heart)}
        </button>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_on_the_chosen_star_clears_a_clearable_rating() {
        assert_eq!(cleared_by_click(true, 3, 3), Some(0));
        assert_eq!(
            cleared_by_click(true, 3, 4),
            None,
            "another star is the radio's change"
        );
        assert_eq!(cleared_by_click(false, 3, 3), None, "only when clearable");
        assert_eq!(cleared_by_click(true, 0, 0), None);
    }
}

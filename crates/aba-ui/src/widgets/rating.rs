//! Owner: W2. A star rating (editable or shown) and a favourite heart.
//!
//! Markup: docs/markup-contract.md, section 2 (StarRating, Heart):
//!
//! - [`StarRating`] edits a rating: `fieldset.stars > legend.sr-only + n x label.star(.on) >
//!   input.sr-only[radio] + span.sr-only("3 stars") + ICON`. The radio inputs give the keyboard
//!   (arrow keys move and set the rating) and the screen reader its names; the stars up to the
//!   value carry `.on` and are filled, so a rating is never told by colour alone.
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

/// An editable rating of 1 to `max` stars (0 means no rating yet).
///
/// ```ignore
/// <StarRating bind=rating />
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
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let group = name.get_untracked().unwrap_or_else(|| uid("rating"));
    let legend = text_or(label, |t| t.widgets.rating);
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
                        checked=move || bind.value.get() == n
                        prop:checked=move || bind.value.get() == n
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
    view! {
        <fieldset class=class_attr("stars", class) disabled=move || disabled.get()>
            <legend class="sr-only">{move || legend.get()}</legend>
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

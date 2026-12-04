//! What a screen shows while it loads and when loading failed. Markup: docs/markup-contract.md
//! section 1 (`existing/spinner`, `existing/error-box`, `existing/error-box-details-retry`);
//! aba-kit's maud twins render the same (their retry is a link, `maud/error-box-link`).

use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::text_or;

/// A spinner with a line of text, as a status the screen reader announces. The text is the
/// built-in "Loading …" in the app's language unless the app passes its own.
#[component]
pub fn Spinner(
    /// What is loading; the built-in `existing.loading` by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let label = text_or(label, |t| t.existing.loading);
    view! {
        <div class="loading" role="status">
            <span class="spinner" aria-hidden="true"></span>
            <span>{move || label.get()}</span>
        </div>
    }
}

/// An error in the page (never a browser dialog), announced as an alert: the message with a
/// warning sign, the details as a list, a "Try again" button when there is something to retry,
/// and whatever else the app offers as children (a link to a page that exists).
#[component]
pub fn ErrorBox(
    #[prop(into)] message: Signal<String>,
    /// Lines under the message, often none.
    #[prop(optional)]
    details: Vec<String>,
    /// Shows the retry button.
    #[prop(optional)]
    retry: Option<Callback<()>>,
    /// The retry button's text; the built-in `existing.retry` by default.
    #[prop(optional, into)]
    retry_label: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let retry_label = text_or(retry_label, |t| t.existing.retry);
    let details = (!details.is_empty()).then(|| {
        view! {
            <ul class="error-details">
                {details.into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}
            </ul>
        }
    });
    let retry = retry.map(|callback| {
        view! {
            <button class="btn" type="button" on:click=move |_| callback.run(())>
                {icon(Icon::Refresh)}
                <span>{move || retry_label.get()}</span>
            </button>
        }
    });
    view! {
        <div class="error-box" role="alert">
            <p class="error-title">
                {icon(Icon::Warning)}
                <span>{move || message.get()}</span>
            </p>
            {details}
            {retry}
            {children.map(|c| c())}
        </div>
    }
}

//! What a screen shows while it loads and when loading failed. Markup: docs/markup-contract.md
//! section 1 (`existing/spinner`, `existing/error-box`, `existing/error-box-details-retry`);
//! aba-kit's maud twins render the same (their retry is a link, `maud/error-box-link`).

use aba_core::uilog::Note;
use leptos::prelude::*;

use crate::icon::{Icon, icon};
use crate::lang::text_or;
use crate::uilog::told;

/// A spinner with a line of text, as a status the screen reader announces. The text is the
/// built-in "Loading …" in the app's language unless the app passes its own. As long as it stands
/// in the page it is a wait of the page in the usage log (0.13.0): the fallback of a `<Suspense>`
/// that is never shown is none, the wait ends when the data takes its place, and a fallback that is
/// shown again is a wait of its own.
#[component]
pub fn Spinner(
    /// What is loading; the built-in `existing.loading` by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let label = text_or(label, |t| t.existing.loading);
    let at = told::At::new();
    told::page_waits(at);
    view! {
        <div class="loading" role="status" node_ref=at>
            <span class="spinner" aria-hidden="true"></span>
            <span>{move || label.get()}</span>
        </div>
    }
}

/// An error in the page (never a browser dialog), announced as an alert: the message with a
/// warning sign, the details as a list, a "Try again" button when there is something to retry,
/// and whatever else the app offers as children (a link to a page that exists). When it is shown,
/// the usage log notes an error (0.13.0), never its words.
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
    let at = told::At::new();
    if at.listens() {
        told::shown(Note::Error, move || at.get());
    }
    view! {
        <div class="error-box" role="alert" node_ref=at>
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

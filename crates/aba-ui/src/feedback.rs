//! What a screen shows while it loads and when loading failed.

use leptos::prelude::*;

use crate::icon::{Icon, icon};

/// A spinner with a line of text, as a status the screen reader announces.
#[component]
pub fn Spinner(
    #[prop(into, default = "Loading …".into())] label: Signal<String>
) -> impl IntoView {
    view! {
        <div class="loading" role="status">
            <span class="spinner" aria-hidden="true"></span>
            <span>{move || label.get()}</span>
        </div>
    }
}

/// An error in the page (never a browser dialog): the message with a warning sign, the details
/// as a list, a "Try again" button when there is something to retry, and whatever else the app
/// offers as children (a link to a page that exists).
#[component]
pub fn ErrorBox(
    #[prop(into)] message: Signal<String>,
    /// Lines under the message, often none.
    #[prop(optional)]
    details: Vec<String>,
    /// Shows the retry button.
    #[prop(optional)]
    retry: Option<Callback<()>>,
    #[prop(into, default = "Try again".into())] retry_label: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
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

//! Owner: W1 (existing widgets). The gallery pages of the widgets of 0.3: one page per group
//! (feedback, toasts, sheets, choice, stepper, search, fields, shell, icons), every state in a
//! `state` section. The foundation put in the feedback page to prove the pipeline.

use aba_ui::{ErrorBox, Spinner};
use leptos::prelude::*;

use super::{Frame, PageDef, state};

pub fn pages() -> Vec<PageDef> {
    vec![PageDef {
        slug: "feedback",
        title: "Spinner and error box",
        about: "What a screen shows while it loads and when loading failed.",
        frame: Frame::Gallery,
        view: || {
            view! {
                {state("spinner", view! { <Spinner /> })}
                {state(
                    "error-box",
                    view! {
                        <ErrorBox
                            message="The list could not be loaded."
                            details=vec!["The server did not answer.".to_string()]
                            retry=Callback::new(|_| {})
                        />
                    },
                )}
            }
            .into_any()
        },
    }]
}

//! Owner: W3. The load view: what a screen shows while its data loads, when loading failed,
//! when the thing is not there, and the content once it is ready.
//!
//! Markup: docs/markup-contract.md, section 3 (LoadView; fixtures `flows/load-not-found`, and
//! `existing/spinner` and `existing/error-box-details-retry` for the other two states).

use leptos::prelude::*;

use crate::feedback::{ErrorBox, Spinner};
use crate::icon::{Icon, icon};
use crate::lang::{text, text_or};
use crate::util::Load;

/// What a [`LoadView`] needs to know about an app's error: its message, its detail lines, and
/// whether it means "not there" (a 404), which no retry fixes.
pub trait Failure {
    /// The line the error box shows.
    fn message(&self) -> String;
    /// Lines under it (a server's details); none by default.
    fn details(&self) -> Vec<String> {
        Vec::new()
    }
    /// The thing is not there: the not-found block instead of an error box with a retry.
    fn is_not_found(&self) -> bool {
        false
    }
}

impl Failure for String {
    fn message(&self) -> String {
        self.clone()
    }
}

impl Failure for &'static str {
    fn message(&self) -> String {
        (*self).to_string()
    }
}

/// Which of the four things a load state shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Loading,
    Content,
    NotFound,
    Error,
}

/// The rule of [`LoadView`]: a failure that means "not there" is the not-found block, every
/// other failure an error box.
pub fn shown<T, E: Failure>(load: &Load<T, E>) -> Shown {
    match load {
        Load::Loading => Shown::Loading,
        Load::Ready(_) => Shown::Content,
        Load::Failed(e) if e.is_not_found() => Shown::NotFound,
        Load::Failed(_) => Shown::Error,
    }
}

/// The not-found block (the markup of `crate::widgets::EmptyState`, written here so this flow
/// needs no widget of the same wave).
#[component]
fn NotFoundBlock(
    #[prop(optional, into)] title: MaybeProp<String>,
    #[prop(optional, into)] text: MaybeProp<String>,
    /// An action under the text (a link back to the list).
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let title = text_or(title, |t| t.flows.not_found_title);
    let line = text_or(text, |t| t.flows.gone_text);
    view! {
        <div class="empty">
            {icon(Icon::Search)}
            <p class="empty-title">{move || title.get()}</p>
            <p class="empty-text">{move || line.get()}</p>
            {children.map(|c| c())}
        </div>
    }
}

/// A screen's data as it loads: a spinner while it loads, an error box with "Try again" when
/// it failed (when the app passes `on_retry`), the not-found block when the failure says the
/// thing is not there ([`Failure::is_not_found`]), and the content (`children` with the value)
/// once it is ready.
///
/// ```ignore
/// <LoadView load=recipe on_retry=reload let:recipe>
///     <RecipeCard recipe />
/// </LoadView>
/// ```
#[component]
pub fn LoadView<T, E, F, V>(
    /// The state, usually an `RwSignal<Load<T, E>>` that `spawn_load` fills.
    #[prop(into)]
    load: Signal<Load<T, E>>,
    /// Shows "Try again" in the error box.
    #[prop(optional)]
    on_retry: Option<Callback<()>>,
    /// The spinner's line: "Loading …" by default.
    #[prop(optional, into)]
    loading_label: MaybeProp<String>,
    /// The not-found block's heading: "Not found" by default.
    #[prop(optional, into)]
    not_found_title: MaybeProp<String>,
    /// The not-found block's line: "It may have been deleted." by default.
    #[prop(optional, into)]
    not_found_text: MaybeProp<String>,
    /// The content for the ready value.
    children: F,
) -> impl IntoView
where
    T: Clone + Send + Sync + 'static,
    E: Failure + Clone + Send + Sync + 'static,
    F: Fn(T) -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let loading = text_or(loading_label, |t| t.existing.loading);
    let retry_label = text(|t| t.existing.retry);
    move || match load.get() {
        Load::Loading => view! { <Spinner label=loading /> }.into_any(),
        Load::Ready(value) => children(value).into_any(),
        Load::Failed(e) if e.is_not_found() => {
            view! { <NotFoundBlock title=not_found_title text=not_found_text /> }.into_any()
        }
        Load::Failed(e) => match on_retry {
            Some(retry) => view! {
                <ErrorBox message=e.message() details=e.details() retry retry_label />
            }
            .into_any(),
            None => view! { <ErrorBox message=e.message() details=e.details() /> }.into_any(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct Api {
        status: u16,
    }

    impl Failure for Api {
        fn message(&self) -> String {
            format!("status {}", self.status)
        }
        fn is_not_found(&self) -> bool {
            self.status == 404
        }
    }

    #[test]
    fn a_missing_thing_is_no_error() {
        assert_eq!(shown::<u8, Api>(&Load::Loading), Shown::Loading);
        assert_eq!(shown::<u8, Api>(&Load::Ready(1)), Shown::Content);
        assert_eq!(
            shown::<u8, Api>(&Load::Failed(Api { status: 404 })),
            Shown::NotFound
        );
        assert_eq!(
            shown::<u8, Api>(&Load::Failed(Api { status: 500 })),
            Shown::Error
        );
        assert_eq!(
            shown::<u8, String>(&Load::Failed("gone".into())),
            Shown::Error
        );
        assert!("x".details().is_empty());
    }
}

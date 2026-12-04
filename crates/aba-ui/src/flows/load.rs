//! Owner: flows (W3 in 0.4.0). The load view: what a screen shows while its data loads, when
//! loading failed, when the thing is not there, and the content once it is ready. Since 0.5.0
//! the retry says what it does (`retry_label`), both the error box and the not-found block take
//! the app's own ways on (`actions`), and an error type without [`Failure`] gets in through
//! [`described`].
//!
//! Markup: docs/markup-contract.md, section 3 (LoadView; fixtures `flows/load-not-found`,
//! `flows/load-failed-actions`, `flows/load-not-found-actions`, and `existing/spinner` and
//! `existing/error-box-details-retry` for the other two states).

use leptos::prelude::*;

use crate::feedback::{ErrorBox, Spinner};
use crate::icon::{Icon, icon};
use crate::lang::text_or;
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

/// An error as a [`LoadView`] shows it: its line, its detail lines and whether it means "not
/// there". For an error type the app cannot implement [`Failure`] for (one from another of its
/// own crates: the orphan rule), [`described`] turns the app's load state into one with this
/// error.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Described {
    /// The line the error box shows.
    pub message: String,
    /// Lines under it.
    pub details: Vec<String>,
    /// The thing is not there: the not-found block instead of an error box.
    pub not_found: bool,
}

impl Described {
    /// An error with its line, no details, not a "not there".
    pub fn new(message: impl Into<String>) -> Self {
        Described {
            message: message.into(),
            details: Vec::new(),
            not_found: false,
        }
    }

    /// Lines under the line (a server's details).
    pub fn with_details<S: Into<String>>(mut self, lines: impl IntoIterator<Item = S>) -> Self {
        self.details = lines.into_iter().map(Into::into).collect();
        self
    }

    /// Whether it means "not there" (a 404): the not-found block, no retry.
    pub fn with_not_found(mut self, not_found: bool) -> Self {
        self.not_found = not_found;
        self
    }
}

impl Failure for Described {
    fn message(&self) -> String {
        self.message.clone()
    }
    fn details(&self) -> Vec<String> {
        self.details.clone()
    }
    fn is_not_found(&self) -> bool {
        self.not_found
    }
}

/// One load state with its error described: what [`described`] does to each value.
pub fn describe_load<T: Clone, E>(
    load: &Load<T, E>,
    describe: impl Fn(&E) -> Described,
) -> Load<T, Described> {
    match load {
        Load::Loading => Load::Loading,
        Load::Ready(value) => Load::Ready(value.clone()),
        Load::Failed(e) => Load::Failed(describe(e)),
    }
}

/// The app's load state with its error described by `describe`, for a [`LoadView`] over an
/// error type without [`Failure`] (the orphan rule keeps an app from writing that impl for an
/// error of another of its crates):
///
/// ```ignore
/// <LoadView load=described(chats, |e: &ApiError| Described::new(error_text(e)).with_not_found(e.status == 404))
///     on_retry=reload let:chats>
///     <ChatList chats />
/// </LoadView>
/// ```
pub fn described<T, E>(
    load: impl Into<Signal<Load<T, E>>>,
    describe: impl Fn(&E) -> Described + Send + Sync + 'static,
) -> Signal<Load<T, Described>>
where
    T: Clone + Send + Sync + 'static,
    E: Send + Sync + 'static,
{
    let load = load.into();
    Signal::derive(move || load.with(|l| describe_load(l, &describe)))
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
    /// The retry button's text: "Try again" by default ("Reload the page" where the app's
    /// retry reloads it).
    #[prop(optional, into)]
    retry_label: MaybeProp<String>,
    /// More ways on (a link back to the list), after the error box's retry and under the
    /// not-found block's line: a closure that builds them.
    #[prop(optional, into)]
    actions: Option<ViewFn>,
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
    let retry_label = text_or(retry_label, |t| t.existing.retry);
    move || match load.get() {
        Load::Loading => view! { <Spinner label=loading /> }.into_any(),
        Load::Ready(value) => children(value).into_any(),
        Load::Failed(e) if e.is_not_found() => match actions.clone() {
            Some(more) => view! {
                <NotFoundBlock title=not_found_title text=not_found_text>
                    {more.run()}
                </NotFoundBlock>
            }
            .into_any(),
            None => {
                view! { <NotFoundBlock title=not_found_title text=not_found_text /> }.into_any()
            }
        },
        Load::Failed(e) => match (on_retry, actions.clone()) {
            (Some(retry), Some(more)) => view! {
                <ErrorBox message=e.message() details=e.details() retry retry_label>
                    {more.run()}
                </ErrorBox>
            }
            .into_any(),
            (Some(retry), None) => view! {
                <ErrorBox message=e.message() details=e.details() retry retry_label />
            }
            .into_any(),
            (None, Some(more)) => view! {
                <ErrorBox message=e.message() details=e.details()>
                    {more.run()}
                </ErrorBox>
            }
            .into_any(),
            (None, None) => {
                view! { <ErrorBox message=e.message() details=e.details() /> }.into_any()
            }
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

    /// An error of another crate: no `Failure` impl, only a way to describe it.
    struct Foreign {
        code: u16,
    }

    #[test]
    fn an_error_without_failure_is_described() {
        let describe = |e: &Foreign| {
            Described::new(format!("code {}", e.code))
                .with_details(["one"])
                .with_not_found(e.code == 404)
        };
        let gone = describe_load::<u8, _>(&Load::Failed(Foreign { code: 404 }), describe);
        assert_eq!(shown(&gone), Shown::NotFound);
        let broken = describe_load::<u8, _>(&Load::Failed(Foreign { code: 500 }), describe);
        assert_eq!(shown(&broken), Shown::Error);
        let Load::Failed(e) = broken else {
            panic!("still failed")
        };
        assert_eq!(
            (e.message(), e.details()),
            ("code 500".into(), vec!["one".into()])
        );
        assert_eq!(describe_load(&Load::Ready(3_u8), describe), Load::Ready(3));
        assert_eq!(
            describe_load::<u8, _>(&Load::Loading, describe),
            Load::Loading
        );
    }
}

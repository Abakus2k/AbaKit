//! The CSS-only toast (markup contract, section 5: `maud/toast-flash`, `maud/toast-flash-error`):
//! what a server says after a form post, with no script. The page is rendered with the toast in
//! it; the stylesheet (`.toast.flash`, assets/theme/80-maud.css) fades it after a few seconds
//! and clips it to nothing, and not while the pointer is over it or the focus is in it.
//!
//! A screen reader does not announce it: the area carries the same live-region roles as the
//! Leptos twin (`role="status"`, an error toast `role="alert"`), but a live region speaks only of
//! what changes after the page loaded, and this toast comes with the page. It is read in page
//! order instead, and it stays in the accessibility tree after it faded, so a reader that gets to
//! it later still finds it. Put the area first in the page's content (before the heading), where
//! it is read first.
//!
//! The toast cannot be dismissed (there is nothing to run), so say in it only what the page does
//! not say again; a message the person must act on belongs in a [`Notice`](super::Notice) or an
//! [`ErrorBox`](super::ErrorBox) in the page.

use maud::{Markup, Render, html};

use super::util::rendered;

/// What a toast says: news or a problem.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ToastKind {
    #[default]
    Info,
    Error,
}

/// One toast. Render it alone (an area with one toast) or put several into [`toasts`].
///
/// ```
/// use aba_kit::ui::Toast;
/// use maud::Render;
///
/// let html = Toast::error("Not saved.").details(["Name is empty."]).render().into_string();
/// assert!(html.contains(r#"<div class="toast error flash" role="alert">"#));
/// assert!(html.contains("<li>Name is empty.</li>"));
/// ```
#[derive(Debug, Clone)]
pub struct Toast {
    kind: ToastKind,
    message: Markup,
    details: Vec<String>,
}

impl Toast {
    /// A toast of `kind`.
    pub fn new(kind: ToastKind, message: impl Render) -> Toast {
        Toast {
            kind,
            message: rendered(message),
            details: Vec::new(),
        }
    }

    /// News: "Saved."
    pub fn info(message: impl Render) -> Toast {
        Toast::new(ToastKind::Info, message)
    }

    /// A problem: "Not saved." An alert for a screen reader.
    pub fn error(message: impl Render) -> Toast {
        Toast::new(ToastKind::Error, message)
    }

    /// Lines under the message (what exactly is wrong).
    pub fn details<S: Into<String>>(mut self, lines: impl IntoIterator<Item = S>) -> Toast {
        self.details = lines.into_iter().map(Into::into).collect();
        self
    }

    fn item(&self) -> Markup {
        let error = self.kind == ToastKind::Error;
        html! {
            div class=(if error { "toast error flash" } else { "toast flash" })
                role=[error.then_some("alert")] {
                div class="toast-text" {
                    p { (self.message) }
                    @if !self.details.is_empty() {
                        ul {
                            @for line in &self.details { li { (line) } }
                        }
                    }
                }
            }
        }
    }
}

impl Render for Toast {
    fn render(&self) -> Markup {
        toasts(std::slice::from_ref(self))
    }
}

/// The area that holds the toasts of a page (`div.toasts`, floating above the navigation; a polite
/// live region as on the Leptos side, though a toast sent with the page is read in page order,
/// not announced: module doc). Nothing when `items` is empty, so a page can always call it.
pub fn toasts(items: &[Toast]) -> Markup {
    area("toasts", items)
}

/// The same area at the top of the screen (`div.toasts.top`, aba-ui's `ToastPlace::Top`), for a
/// page whose bottom holds its controls (`maud/toast-flash-top`). It starts below an app's own
/// sticky header when the app sets that header's height as `--toasts-top` on `:root`.
pub fn toasts_top(items: &[Toast]) -> Markup {
    area("toasts top", items)
}

/// The area with `class`, or nothing without toasts.
fn area(class: &str, items: &[Toast]) -> Markup {
    html! {
        @if !items.is_empty() {
            div class=(class) role="status" aria-live="polite" {
                @for toast in items { (toast.item()) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_toast_is_no_area() {
        assert_eq!(toasts(&[]).into_string(), "");
        assert_eq!(toasts_top(&[]).into_string(), "");
    }

    #[test]
    fn the_top_area_is_the_same_area_with_its_place() {
        let items = [Toast::info("Saved.")];
        let top = toasts_top(&items).into_string();
        assert_eq!(
            top,
            toasts(&items)
                .into_string()
                .replace(r#"class="toasts""#, r#"class="toasts top""#)
        );
    }

    #[test]
    fn several_toasts_share_one_area() {
        let html = toasts(&[Toast::info("Saved."), Toast::error("Not saved.")]).into_string();
        assert_eq!(html.matches(r#"class="toasts""#).count(), 1, "{html}");
        assert_eq!(html.matches("flash").count(), 2, "{html}");
    }

    #[test]
    fn the_message_is_escaped_and_markup_passes() {
        let html = Toast::info("a < b").render().into_string();
        assert!(html.contains("a &lt; b"), "{html}");
        let html = Toast::info(maud::PreEscaped("<b>x</b>"))
            .render()
            .into_string();
        assert!(html.contains("<p><b>x</b></p>"), "{html}");
    }
}

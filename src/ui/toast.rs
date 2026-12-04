//! The CSS-only toast (markup contract, section 5: `maud/toast-flash`, `maud/toast-flash-error`):
//! what a server says after a form post, with no script. The page is rendered with the toast in
//! it; the stylesheet (`.toast.flash`, assets/theme/80-maud.css) hides it again after a few
//! seconds, and not while the pointer is over it or the focus is in it. An error toast is an
//! alert, an info toast is announced politely by the area's `role="status"`.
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

/// The area that holds the toasts of a page (`div.toasts`, a polite live region, floating above
/// the navigation). Nothing when `items` is empty, so a page can always call it.
pub fn toasts(items: &[Toast]) -> Markup {
    html! {
        @if !items.is_empty() {
            div class="toasts" role="status" aria-live="polite" {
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

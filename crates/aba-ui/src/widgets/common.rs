//! Owner: W2. Small helpers the new widgets share: the class attribute of a root element and
//! the focus hand-over after an element goes away.

use leptos::prelude::*;

use crate::util::after;

/// The class attribute of a widget's root: the widget's own classes, then the app's `class`
/// prop (layout only: a margin, a grid place; never a restyle).
pub(crate) fn join_class(own: &str, extra: Option<String>) -> String {
    match extra.as_deref().map(str::trim) {
        Some(extra) if !extra.is_empty() => format!("{own} {extra}"),
        _ => own.to_string(),
    }
}

/// `own` plus the app's class, as a reactive attribute value.
pub(crate) fn class_attr(
    own: impl Into<String>,
    extra: MaybeProp<String>,
) -> impl Fn() -> String + Send + Sync + 'static {
    let own = own.into();
    move || join_class(&own, extra.get())
}

/// Moves the focus to `element` once the current event has finished (the DOM has settled after
/// an item went away). Nothing on the host.
pub(crate) fn focus_soon(element: web_sys::HtmlElement) {
    after(0, move || {
        let _ = element.focus();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_apps_class_is_added_after_the_widgets_own() {
        assert_eq!(join_class("btn primary", None), "btn primary");
        assert_eq!(join_class("btn", Some(String::new())), "btn");
        assert_eq!(join_class("btn", Some("  ".into())), "btn");
        assert_eq!(join_class("btn", Some(" wide ".into())), "btn wide");
    }
}

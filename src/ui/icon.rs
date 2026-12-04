//! The icon twin: the same inline SVG as `aba_ui::icon` (markup contract: `ICON`). Decorative
//! (`aria-hidden`): the button, link or heading around it carries the name.

use aba_core::Icon;
use maud::{Markup, html};

/// An inline SVG icon of the set (`aba_core::Icon`), stroked in `currentColor` and sized by
/// `.icon` in the stylesheet.
pub fn icon(which: Icon) -> Markup {
    html! {
        svg class="icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false" {
            @for d in which.paths() {
                path d=(d) {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_draws_its_paths_and_is_decorative() {
        for which in Icon::ALL {
            let html = icon(which).into_string();
            assert!(
                html.starts_with(r#"<svg class="icon" viewBox="0 0 24 24""#),
                "{html}"
            );
            assert!(
                html.contains(r#"aria-hidden="true" focusable="false""#),
                "{html}"
            );
            assert_eq!(
                html.matches("<path ").count(),
                which.paths().len(),
                "{html}"
            );
        }
    }
}

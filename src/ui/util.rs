//! Small helpers the twins share, and one an app uses next to them: [`uid`].

use std::sync::atomic::{AtomicU64, Ordering};

use maud::{Markup, Render};

/// A page-wide unique id for `for`, `aria-labelledby` and `aria-describedby`: `prefix-N`. The
/// counter belongs to the process, so two twins on one page never get the same id (a page is
/// rendered afresh each time, nothing relies on an id staying the same between requests).
pub fn uid(prefix: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("{prefix}-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// The id of a field's help line.
pub(crate) fn help_id(id: &str) -> String {
    format!("{id}-help")
}

/// The id of a field's error line.
pub(crate) fn error_id(id: &str) -> String {
    format!("{id}-error")
}

/// `base` and the extra classes of the app (layout only), as one `class` value.
pub(crate) fn class_list(base: &str, extra: &[Option<&str>]) -> String {
    let mut out = String::from(base);
    for class in extra.iter().flatten().filter(|c| !c.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(class);
    }
    out
}

/// A number the way HTML attributes want it: `30`, `2.5`; a value that is not finite is `0`.
pub(crate) fn number(value: f64) -> String {
    if value.is_finite() {
        value.to_string()
    } else {
        "0".to_string()
    }
}

/// Anything an app may put into a text slot (a `&str`, a `String`, `Markup`), already escaped.
pub(crate) fn rendered(content: impl Render) -> Markup {
    content.render()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_keep_their_prefix() {
        let (a, b) = (uid("f"), uid("f"));
        assert_ne!(a, b);
        assert!(a.starts_with("f-") && b.starts_with("f-"), "{a} {b}");
    }

    #[test]
    fn classes_join_without_blanks() {
        assert_eq!(class_list("btn", &[None, Some(""), Some("big")]), "btn big");
        assert_eq!(class_list("btn", &[]), "btn");
        assert_eq!(class_list("", &[Some("a")]), "a");
    }

    #[test]
    fn numbers_are_written_plainly() {
        assert_eq!(number(30.0), "30");
        assert_eq!(number(2.5), "2.5");
        assert_eq!(number(f64::NAN), "0");
        assert_eq!(number(f64::INFINITY), "0");
    }

    #[test]
    fn content_is_escaped_once() {
        assert_eq!(rendered("a < b").into_string(), "a &lt; b");
        assert_eq!(
            rendered(maud::PreEscaped("<b>x</b>")).into_string(),
            "<b>x</b>"
        );
    }
}

//! 0.12.0, the maud twin of the notice over everything: over the page only.

use aba_kit::ui::{Button, Notice, NoticeKind, NoticeSize};
use maud::Render;

use super::check;

/// The fixtures this file compares.
pub(super) const TESTED: &[&str] = &["maud/notice-over"];

#[test]
fn a_notice_over_the_page_needs_no_script() {
    let over = Notice::new(NoticeKind::Error, "The gate is falling.")
        .title("Take cover")
        .size(NoticeSize::Big)
        .actions(Button::new("Seen").href("/").render())
        .over();
    check("maud/notice-over", over.render());
}

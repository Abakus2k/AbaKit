//! Owner: W2 (new widgets). The gallery pages of the new widgets: one page per group (buttons,
//! progress, chips, disclosure, empty state and notice, card head and rows and tiles, avatar and
//! image, slider and radio group, rating, badge, table), every state in a `state` section.

use super::{Frame, PageDef, not_built};

pub fn pages() -> Vec<PageDef> {
    vec![PageDef {
        slug: "overview",
        title: "New widgets",
        about: "The widgets of 0.4.0.",
        frame: Frame::Gallery,
        view: || not_built("the new widgets (W2)"),
    }]
}

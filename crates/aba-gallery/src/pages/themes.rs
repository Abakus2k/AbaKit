//! Owner: W5 (themes). The gallery pages of the theme: the theme picker, every palette's tokens
//! as swatches in both schemes, the forced-colors view of the controls.

use super::{Frame, PageDef, not_built};

pub fn pages() -> Vec<PageDef> {
    vec![PageDef {
        slug: "overview",
        title: "Themes",
        about: "Palettes times schemes, the picker, the cookie.",
        frame: Frame::Gallery,
        view: || not_built("the theme picker and the palettes (W5)"),
    }]
}

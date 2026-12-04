//! Owner: choice (the 0.5.0 wave; docs/conventions.md, section 13). The gallery pages of this
//! worker's 0.5.0 states (buttons, chips, badge, star rating, radio group, progress and meter, the new icons): `pages(area)` returns the pages this file adds to
//! `area` (`/<area>/<slug>`, a slug unique in its area), every state in a [`state`](super::state)
//! section, as `widgets.rs` (frozen) does for 0.4. `mod.rs` appends them to the area's own pages.

use super::{Area, PageDef};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    let _ = area;
    Vec::new()
}

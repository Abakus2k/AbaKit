//! Owner: W3 (flows). The gallery pages of the flows: one page per flow (app frame as a bare
//! page, settings, confirm inline, editor and discard bar, load view, message pages, offline
//! note, shortcuts, image picker, Markdown), every state in a `state` section.

use super::{Frame, PageDef, not_built};

pub fn pages() -> Vec<PageDef> {
    vec![PageDef {
        slug: "overview",
        title: "Flows",
        about: "The workflows every app repeats, built once.",
        frame: Frame::Gallery,
        view: || not_built("the flows (W3)"),
    }]
}

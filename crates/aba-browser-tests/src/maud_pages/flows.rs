//! Owner: flows (the 0.5.0 wave; docs/conventions.md, section 13). The maud gallery's pages of
//! this worker's new twins (message pages, load view, offline note, settings sections and their maud twins, app frame, editor frame, image picker), served at `/maud/<slug>` next to the pages of
//! `maud_pages.rs`. A page is a [`Page`](super::Page) whose body builds its states with
//! [`state`](super::state) from the [`Ctx`](super::Ctx) (language, look, posted values); a slug is
//! unique across every file (start it with something of your own, `/maud/<slug>`).

use super::Page;

/// This worker's pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[];

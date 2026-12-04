//! Owner: flows (the 0.5.0 wave; docs/conventions.md, section 13). The maud twins this worker
//! adds or extends in 0.5.0 (message pages, load view, offline note, settings sections and their maud twins, app frame, editor frame, image picker), each against its fixture under
//! tests/contract/ (the one its aba-ui twin matches; a maud-only one in tests/contract/maud/), the
//! CSP and the stylesheet, as the tests in `contract_maud.rs` do. Start with `use super::*;` to get
//! `check`, `EN`, `aba_kit::ui::*` names imported there and `maud::{Markup, Render, html}`.

/// Every fixture this file compares, as `<folder>/<name>`; `contract_maud.rs` joins it with the
/// others (the `maud/` folder must be covered completely).
pub(super) const TESTED: &[&str] = &[];

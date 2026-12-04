//! Owner: choice (the 0.5.0 wave; docs/conventions.md, section 13). The markup contract of what
//! this worker adds to its widgets in 0.5.0 (buttons, chips, badge, rating, radio group, progress
//! and meter): each new state rendered on the host and compared with its fixture in
//! tests/contract/widgets/, as the tests of 0.4 in `contract_widgets.rs` do. Start with
//! `use super::*;` to get `check`, `render`, `text`, `aba_ui::*` and `leptos::prelude::*`.

/// Every fixture of tests/contract/widgets/ this file compares (`widgets/<name>`); the coverage
/// test in `contract_widgets.rs` joins it with the others.
pub(super) const TESTED: &[&str] = &[];

//! The markup contract of the data widgets (Stat, FilterBar, MonthStepper, RangePresets):
//! each state rendered on the host and compared with its fixture in tests/contract/data/, as
//! the tests in `contract_widgets.rs` do. Start with `use super::*;` to get `check`, `render`,
//! `text`, `aba_ui::*` and `leptos::prelude::*`.

/// Every fixture of tests/contract/data/ this file compares (`data/<name>`); the coverage test
/// in `contract_widgets.rs` joins it with `value.rs`.
pub(super) const TESTED: &[&str] = &[];

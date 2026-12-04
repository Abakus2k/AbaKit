//! Owner: blocks (the 0.5.0 wave; docs/conventions.md, section 13). The markup contract of the
//! Markdown flow's 0.5.0 additions (heading ids, external links, task lists, the text hook):
//! each new state rendered on the host and compared with its fixture in tests/contract/flows/
//! (`flows/markdown-*`), which the maud twin `aba_kit::ui::markdown` matches too. Start with
//! `use super::*;` to get `check`, `en`, `aba_ui::*` and `leptos::prelude::*`. The test of 0.4
//! (`markdown_shows_raw_html_as_text`, fixture `flows/markdown`) stays in `contract_flows.rs`.

/// Every fixture of tests/contract/flows/ this file compares (`flows/<name>`); the coverage test
/// in `contract_flows.rs` joins it with the others.
pub(super) const TESTED: &[&str] = &[];

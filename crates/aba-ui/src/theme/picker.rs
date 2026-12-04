//! Owner: W5. The theme picker: the scheme as a segmented control and the palettes as a radio
//! group of swatches, in the same form markup as its maud twin (a form that posts to
//! `/aba/theme`; here the submit is handled in place and writes the `aba_theme` cookie).
//!
//! Markup: docs/markup-contract.md, section theme-picker.

use leptos::prelude::*;

/// Stub of the foundation: W5 builds it (docs/markup-contract.md, docs/conventions.md).
#[component]
pub fn ThemePicker() -> impl IntoView {}

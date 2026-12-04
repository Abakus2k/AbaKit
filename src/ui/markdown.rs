//! Owner: blocks (the 0.5.0 wave; docs/conventions.md, section 13). The maud twin of aba-ui's
//! `Markdown` flow (T52, issue lines 45 and 59): the same `div.md` block with the HTML of
//! `aba_core::markdown`, the renderer both twins share, so it matches the fixtures
//! `flows/markdown*` exactly as the Leptos flow does. A server-rendered page needs no script for
//! it.
//!
//! Empty until the blocks worker fills it; every `pub` item here is re-exported at
//! `aba_kit::ui` by a glob in `mod.rs`.

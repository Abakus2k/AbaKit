//! Owner: flows (the 0.5.0 wave; docs/conventions.md, section 13). The maud twins of aba-ui's
//! settings sections (T54, issue lines 68 and 77): a settings section
//! (`section.settings-section[aria-labelledby] > h2 + ...`) and the theme section around
//! `theme_picker`, matching the fixture `flows/settings-theme` as aba-ui's `ThemeSection` does.
//! Neither needs a script: the picker's buttons post to `/aba/theme`.
//!
//! Empty until the flows worker fills it; every `pub` item here is re-exported at `aba_kit::ui`
//! by a glob in `mod.rs`.

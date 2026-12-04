//! One icon set: stroked line icons on a 24 px grid, drawn in `currentColor`, inline SVG (no
//! file, nothing from another origin). aba-theme.css sizes them with `.icon` (20 px; 24 px in a
//! navigation tab, 14 px in a badge).
//!
//! The drawings live in `aba_core::icon` (aba-kit's maud twins draw the same ones); this module
//! renders them. Owner in the 0.4.0 wave: W1 (existing widgets).

use leptos::prelude::*;

pub use aba_core::icon::Icon;

/// An inline SVG icon. Decorative (`aria-hidden`): the button or link around it carries the
/// label.
pub fn icon(which: Icon) -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
            {which.paths().iter().map(|d| view! { <path d=*d></path> }).collect_view()}
        </svg>
    }
}

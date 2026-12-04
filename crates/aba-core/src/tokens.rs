//! Owner: W5 (themes). The one source of the token values: a Rust table of every palette times
//! every scheme, from which `assets/theme/00-tokens.css` is generated (`cargo xtask css`) and
//! committed; W5's test checks that the committed file equals [`generated_css`].
//!
//! Foundation stub: until W5 fills the table, [`generated_css`] answers `None` and
//! `assets/theme/00-tokens.css` is the 0.3 token blocks, kept by hand.

/// The token CSS (`assets/theme/00-tokens.css`) generated from the table; `None` while the
/// file is still kept by hand. `cargo xtask css` writes it when this is `Some`.
pub fn generated_css() -> Option<String> {
    None
}

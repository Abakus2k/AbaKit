//! aba-core: the plain data that the maud side ([aba-kit]) and the Leptos side ([aba-ui]) share,
//! so a server-rendered page and a client-rendered page say, draw and colour the same thing.
//!
//! | Module | What it holds | Owner in the 0.4.0 wave |
//! |---|---|---|
//! | [`lang`] | [`Lang`], the [`strings!`] macro, [`fill`], [`plural`], [`check_entries`] | foundation |
//! | [`texts`] | the built-in German and English texts of every widget, one table per area | one file per worker |
//! | [`icon`](mod@icon) | [`Icon`]: the drawings of the icon set | existing widgets |
//! | [`theme`] | the palettes, the schemes and the `aba_theme` cookie value | themes |
//! | [`tokens`] | the token table and the token CSS generated from it | themes |
//! | [`contrast`] | the contrast ratio of two colours | themes |
//! | `markdown` | `to_html` and `safe_url`: the Markdown renderer of both twins (feature `markdown`) | blocks (0.5.0 wave) |
//!
//! No dependencies without features: it builds for `wasm32-unknown-unknown` and for the host.
//! The feature `markdown` adds pulldown-cmark (pure Rust); aba-ui and aba-kit turn it on.
//!
//! [aba-kit]: https://github.com/Abakus2k/AbaKit
//! [aba-ui]: https://github.com/Abakus2k/AbaKit/tree/main/crates/aba-ui

pub mod contrast;
pub mod icon;
pub mod lang;
#[cfg(feature = "markdown")]
pub mod markdown;
pub mod texts;
pub mod theme;
pub mod tokens;

pub use icon::Icon;
pub use lang::{Lang, check_entries, fill, placeholders, plural};
pub use texts::{Texts, texts};

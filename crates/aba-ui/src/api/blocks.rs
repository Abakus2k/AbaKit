//! Owner: blocks (the 0.5.0 wave; docs/conventions.md, section 13). The crate-root names this
//! worker's widgets gain in 0.5.0 (rows, disclosure, table, notice, avatar and image, Markdown):
//! one `pub use crate::widgets::<file>::{...};` (or `crate::flows::markdown::...`) line per file.
//! The names of 0.4 stay in `widgets.rs` and `flows.rs`, which this worker does not edit; lib.rs
//! re-exports this file with a glob, so a name that another file exports too is a compile error.
//!
//! The props that 0.5.0 adds to `Row`, `Disclosure`, `DataTable`, `Notice`, `ImageWithFallback`
//! and `Markdown` need no new type; the avatar's crop does. The Markdown options of the renderer
//! (`MarkdownOptions`, `to_html_with`, `heading_id`, `TextHook`) are at
//! `aba_ui::flows::markdown`, next to `to_html` and `safe_url`.

pub use crate::widgets::avatar::AvatarCrop;

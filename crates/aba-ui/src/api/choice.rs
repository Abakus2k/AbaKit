//! Owner: choice (the 0.5.0 wave; docs/conventions.md, section 13). The crate-root names this
//! worker's widgets gain in 0.5.0 (buttons, chips, badge, rating, radio group, progress and
//! meter): one `pub use crate::widgets::<file>::{...};` line per file. The names of 0.4 stay in
//! `widgets.rs`, which no worker edits; lib.rs re-exports this file with a glob, so a name that
//! another file exports too is a compile error.

pub use crate::widgets::progress::ProgressTone;

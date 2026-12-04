//! What each area puts at the crate root, one file each. Every file holds only `pub use`
//! lines of its own modules; lib.rs re-exports them with a glob, so a name two files export is a
//! compile error (`ambiguous_glob_reexports` under `-D warnings`): rename one of them.
//!
//! | File | Owner in the 0.5.0 wave (docs/conventions.md, section 13) |
//! |---|---|
//! | `existing.rs` | fields |
//! | `widgets.rs` | nobody (the names of 0.4; frozen) |
//! | `choice.rs` | choice: the new names of buttons, chips, badge, rating, radio group, progress |
//! | `blocks.rs` | blocks: the new names of rows, disclosure, table, notice, avatar, Markdown |
//! | `flows.rs` | flows |
//! | `themes.rs` | nobody (frozen) |

pub mod blocks;
pub mod choice;
pub mod existing;
pub mod flows;
pub mod themes;
pub mod widgets;

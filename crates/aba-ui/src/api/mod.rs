//! What each area puts at the crate root, one file each. Every file holds only `pub use`
//! lines of its own modules; lib.rs re-exports them with a glob, so a name two files export is a
//! compile error (`ambiguous_glob_reexports` under `-D warnings`): rename one of them.
//!
//! | File | Names of |
//! |---|---|
//! | `existing.rs` | the widgets of 0.3 |
//! | `widgets.rs` | the widgets of 0.4 |
//! | `choice.rs` | the new buttons, chips, badge, rating, radio group, progress |
//! | `blocks.rs` | the new rows, disclosure, table, notice, avatar, Markdown |
//! | `flows.rs` | the flows |
//! | `themes.rs` | the theme |

pub mod blocks;
pub mod choice;
pub mod existing;
pub mod flows;
pub mod themes;
pub mod widgets;

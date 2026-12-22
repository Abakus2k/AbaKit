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
//! | `charts.rs` | the charts (0.6.0) |
//! | `data.rs` | the data widgets (0.6.0) |
//! | `value.rs` | the value widgets (0.6.0) |
//! | `live.rs` | the live displays (0.10.0) |
//! | `tools.rs` | the tools around live values (0.10.0) |

pub mod blocks;
pub mod charts;
pub mod choice;
pub mod data;
pub mod existing;
pub mod flows;
pub mod live;
pub mod themes;
pub mod tools;
pub mod value;
pub mod widgets;

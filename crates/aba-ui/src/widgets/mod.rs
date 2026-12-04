//! Owner: W2 in 0.4.0; frozen in the 0.5.0 wave (docs/conventions.md, section 13: `button`, `chips`,
//! `badge`, `rating`, `radio` and `progress` belong to the choice worker; `card`, `disclosure`,
//! `table`, `notice` and `avatar` to the blocks worker). The new widgets of 0.4.0, one file per
//! group. A new file is declared here.
//!
//! | File | Widgets |
//! |---|---|
//! | `button` | [`Button`](button::Button), [`IconButton`](button::IconButton), [`LinkButton`](button::LinkButton) |
//! | `progress` | [`ProgressBar`](progress::ProgressBar), [`Meter`](progress::Meter) |
//! | `chips` | [`Chips`](chips::Chips), [`CheckChips`](chips::CheckChips), [`RadioChips`](chips::RadioChips), [`LinkChips`](chips::LinkChips), [`RemovableChips`](chips::RemovableChips) |
//! | `disclosure` | [`Disclosure`](disclosure::Disclosure) |
//! | `empty` | [`EmptyState`](empty::EmptyState) |
//! | `notice` | [`Notice`](notice::Notice) |
//! | `card` | [`CardHead`](card::CardHead), [`RowList`](card::RowList) and [`Row`](card::Row), [`Tiles`](card::Tiles) and [`Tile`](card::Tile) |
//! | `avatar` | [`Avatar`](avatar::Avatar), [`ImageWithFallback`](avatar::ImageWithFallback) |
//! | `slider` | [`Slider`](slider::Slider) |
//! | `radio` | [`RadioGroup`](radio::RadioGroup) |
//! | `rating` | [`StarRating`](rating::StarRating), [`Heart`](rating::Heart) |
//! | `badge` | [`Badge`](badge::Badge), [`Badges`](badge::Badges) |
//! | `table` | [`DataTable`](table::DataTable) and [`Column`](table::Column) |
//!
//! Their crate-root names are in `src/api/widgets.rs` (the same owner); the markup is fixed in
//! docs/markup-contract.md and the fixtures `tests/contract/widgets/`; the classes are in
//! `assets/theme/30-blocks.css` and `50-widgets.css`.

pub mod avatar;
pub mod badge;
pub mod button;
pub mod card;
pub mod chips;
mod common;
pub mod disclosure;
pub mod empty;
pub mod notice;
pub mod progress;
pub mod radio;
pub mod rating;
pub mod slider;
pub mod table;

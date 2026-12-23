//! The new widgets of 0.4.0, one file per
//! group. A new file is declared here.
//!
//! | File | Widgets |
//! |---|---|
//! | `button` | [`Button`](button::Button), [`IconButton`](button::IconButton), [`LinkButton`](button::LinkButton) |
//! | `progress` | [`ProgressBar`](progress::ProgressBar), [`Meter`](progress::Meter) |
//! | `chips` | [`Chips`](chips::Chips), [`CheckChips`](chips::CheckChips), [`RadioChips`](chips::RadioChips), [`LinkChips`](chips::LinkChips), [`RemovableChips`](chips::RemovableChips) |
//! | `disclosure` | [`Disclosure`](disclosure::Disclosure) |
//! | `empty` | [`EmptyState`](empty::EmptyState) |
//! | `head` | [`PageHead`](head::PageHead) (0.13.0) |
//! | `notice` | [`Notice`](notice::Notice) |
//! | `card` | [`CardHead`](card::CardHead), [`RowList`](card::RowList) and [`Row`](card::Row), [`Tiles`](card::Tiles) and [`Tile`](card::Tile), [`FieldPair`](card::FieldPair) (0.11.0) |
//! | `cover` | [`CoverTiles`](cover::CoverTiles) and [`CoverTile`](cover::CoverTile) (a card with a cover), [`KeyValueList`](cover::KeyValueList) (0.9.0) |
//! | `avatar` | [`Avatar`](avatar::Avatar), [`ImageWithFallback`](avatar::ImageWithFallback) |
//! | `slider` | [`Slider`](slider::Slider) |
//! | `radio` | [`RadioGroup`](radio::RadioGroup) |
//! | `rating` | [`StarRating`](rating::StarRating), [`Heart`](rating::Heart) |
//! | `badge` | [`Badge`](badge::Badge), [`Badges`](badge::Badges) |
//! | `table` | [`DataTable`](table::DataTable) and [`Column`](table::Column) |
//! | `data` | Stat, Stats, FilterBar, MonthStepper, RangePresets (0.6.0), [`ColorKey`](data::ColorKey) (0.11.0) |
//! | `value` | Delta, MoneyText (0.6.0) |
//! | `filedrop` | [`FileDrop`](filedrop::FileDrop), [`FileButton`](filedrop::FileButton) and `PickedFile` (0.6.0) |
//! | `daygroup` | DayGroupList (0.6.0) |
//! | `dock` | FloatingButton, Dock (0.7.0) |
//! | `gauge` | [`Gauge`](gauge::Gauge) (0.10.0) |
//! | `hold` | [`HoldButton`](hold::HoldButton) (0.10.0) |
//! | `lamp` | [`StatusLight`](lamp::StatusLight), [`Annunciator`](lamp::Annunciator) (0.10.0), [`AnswerLight`](lamp::AnswerLight) (0.12.0) |
//! | `pictures` | [`PictureViewer`](pictures::PictureViewer) (0.10.0), [`FullScreenPictures`](pictures::FullScreenPictures) (0.11.0) |
//! | `timeline` | [`EventTimeline`](timeline::EventTimeline) (0.10.0) |
//! | `live` | [`Readout`](live::Readout), [`Readouts`](live::Readouts) (0.10.0) |
//! | `pointer` | [`BearingPointer`](pointer::BearingPointer) (0.10.0) |
//! | `track` | [`GroundTrack`](track::GroundTrack), its map [`TileLayer`](track::TileLayer) (0.10.0) |
//! | `scrubber` | [`Scrubber`](scrubber::Scrubber) (0.10.0) |
//! | `device` | [`use_device_position`](device::use_device_position), [`use_device_heading`](device::use_device_heading), [`AccessButton`](device::AccessButton) (0.10.0) |
//! | `sound` | [`SoundCues`](sound::SoundCues), [`SoundControls`](sound::SoundControls) (0.10.0) |
//! | `screen` | [`KeepAwake`](screen::KeepAwake), [`FullScreenButton`](screen::FullScreenButton) (0.10.0) |
//! | `logtail` | [`LogTail`](logtail::LogTail), [`LogBuffer`](logtail::LogBuffer) (0.10.0) |
//! | `checklist` | [`CheckList`](checklist::CheckList) (0.10.0) |
//! | `qr` | [`QrCode`](qr::QrCode) (0.10.0) |
//! | `legible` | [`LegibilitySwitch`](legible::LegibilitySwitch), [`provide_legibility`](legible::provide_legibility) (0.10.0) |
//! | `strip` | [`StatusStrip`](strip::StatusStrip) (0.10.0) |
//! | `sideview` | [`SideView`](sideview::SideView), a thing drawn to scale from the side (0.11.0) |
//! | `menu` | [`ActionMenu`](menu::ActionMenu), [`use_menu`](menu::use_menu), [`MenuAnchor`](menu::MenuAnchor), [`MenuList`](menu::MenuList), [`MenuItem`](menu::MenuItem) (0.9.0) |
//! | `more` | [`ScrollMore`](more::ScrollMore) (0.8.0) |
//! | `tooltip` | [`Tooltip`](tooltip::Tooltip), [`FactList`](tooltip::FactList) and [`Fact`](tooltip::Fact) (0.8.0) |
//!
//! Their crate-root names are in `src/api/widgets.rs`; the markup is fixed in
//! docs/markup-contract.md and the fixtures `tests/contract/widgets/`; the classes are in
//! `assets/theme/30-blocks.css` and `50-widgets.css`.

pub mod avatar;
pub mod badge;
pub mod button;
pub mod card;
pub mod checklist;
pub mod chips;
pub(crate) mod common;
pub mod cover;
pub mod data;
pub mod daygroup;
pub mod device;
pub mod disclosure;
pub mod dock;
pub mod empty;
pub mod filedrop;
pub mod gauge;
pub mod head;
pub mod hold;
pub mod lamp;
pub mod legible;
pub mod live;
pub mod logtail;
pub mod menu;
pub mod more;
pub mod notice;
pub mod pictures;
pub mod pointer;
pub mod progress;
pub mod qr;
pub mod radio;
pub mod rating;
pub mod screen;
pub mod scrubber;
pub mod sideview;
pub mod slider;
pub mod sound;
pub mod strip;
pub mod table;
pub mod timeline;
pub mod tooltip;
pub mod track;
pub mod value;

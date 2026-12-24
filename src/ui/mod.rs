//! The maud version of every widget a server-rendered page can use, with
//! the same markup and classes as its aba-ui twin (docs/markup-contract.md): a page of a maud app
//! and a page of a Leptos app look and read the same, and one fix in aba-theme.css fixes both.
//!
//! Each function takes the page's [`Lang`](crate::Lang) where the widget writes a built-in text
//! (`aba_core::texts(lang)`, the same table aba-ui reads) and returns [`maud::Markup`]; a widget
//! with options is a small builder that implements [`maud::Render`], so it goes straight into
//! `html! { (Widget::new(..).option(..)) }`. Nothing here writes an inline style or script (the
//! CSP): a server-rendered page has no script, so every action is a link or a form.
//!
//! tests/contract_maud.rs compares every twin with its fixture under tests/contract/.
//!
//! | Twin | Module | aba-ui twin | Fixtures |
//! |---|---|---|---|
//! | [`icon`] | `icon` | `icon` | (inside the others) |
//! | [`Button`], [`IconButton`], [`button_form`] (any [`FormButton`]) | `button` | `Button`, `LinkButton`, `IconButton` | `widgets/button*`, `widgets/link-button*`, `widgets/icon-button`, `maud/button-form*` |
//! | [`Toast`], [`toasts`], [`toasts_top`] | `toast` | `ToastArea` (CSS only: it hides itself) | `maud/toast-flash`, `maud/toast-flash-error`, `maud/toast-flash-top` |
//! | [`spinner`], [`ErrorBox`], [`EmptyState`], [`MessagePage`] | `feedback` | `Spinner`, `ErrorBox`, `EmptyState`, `MessagePage` | `existing/spinner`, `existing/error-box`, `maud/error-box-link`, `widgets/empty-state`, `flows/message-*` |
//! | [`Notice`], [`over_layer`] | `notice` | `Notice` | `widgets/notice-*` |
//! | [`ProgressBar`], [`Meter`] (and [`ProgressTone`]) | `progress` | `ProgressBar`, `Meter` | `widgets/progress*`, `widgets/meter*` |
//! | [`Badge`], [`badge`] | `badge` | `Badge` | `widgets/badge*` |
//! | [`Avatar`] ([`AvatarSize`]), [`AvatarStack`] | `avatar` | `Avatar`, `AvatarStack` (0.9.0; no fallback to initials, no colour or crop: they need a script or CSSOM) | `widgets/avatar-*` |
//! | [`cover_tiles`] ([`CoverTile`]), [`key_value_list`] | `cover` | `CoverTiles`, `CoverTile`, `KeyValueList` (0.9.0) | `widgets/cover-tile`, `widgets/key-value*` |
//! | [`card_head`], [`rows`] ([`Row`]), [`tiles`], [`chips`], [`Disclosure`], [`disclosure`] | `blocks` | `CardHead`, `RowList`, `Tiles`, `Chips`, `Disclosure` | `widgets/card-head`, `widgets/row-list*`, `widgets/tiles`, `widgets/chips-static`, `widgets/disclosure*` |
//! | [`link_chips`], [`check_chips`], [`radio_chips`] ([`ChipsLegend`]), [`ChoiceChips`] ([`ChoiceChip`], with icons since 0.9.0), [`RadioGroup`] ([`RadioOption`]), [`stars`] | `choice` | `LinkChips`, `CheckChips`, `RadioChips`, `RadioGroup`, `StarRating` (read-only) | `widgets/chips-*`, `widgets/radio-group*`, `widgets/star-rating-readonly` |
//! | [`Table`] | `table` | `DataTable` (without sorting by script) | `widgets/table*` |
//! | [`Field`] | `field` | `TextField`, `NumberField`, `Select`, `TextArea`, `Checkbox` | `existing/field-*`, `maud/field-file` |
//! | [`Markdown`], [`markdown`] | `markdown` | `Markdown` | `flows/markdown*` |
//! | [`settings_section`], [`theme_section`] | `settings` | `SettingsSection`, `ThemeSection` | `flows/settings-section`, `flows/settings-theme`, `maud/settings-theme-german` |
//! | [`ui_log_section`], [`quiet`] | `settings` | `UiLogSection` (without the switch: the page `/aba/log` has it), `Quiet` | `maud/usage-log`, `flows/usage-log-elsewhere` |
//! | [`theme_picker`] | `theme_picker` | `ThemePicker` | `themes/theme-picker` |
//! | [`FloatingButton`], [`Dock`] ([`DockSide`]) | `dock` | `FloatingButton`, `Dock` (0.7.0) | `dock/*` |
//! | [`Tooltip`] ([`TipPlace`]), [`FactList`] ([`Fact`]) | `tooltip` | `Tooltip`, `FactList` (0.8.0) | `widgets/tooltip*`, `widgets/fact-list*` |
//! | [`ActionMenu`] ([`MenuItem`]) | `menu` | `ActionMenu` (0.9.0; a native `details`, no script) | `maud/action-menu*` |
//! | [`ScrollMore`], [`Pager`] | `browse` | `ScrollMore`, the pager of `Sheet` (0.9.0; links, with `/aba/aba-more.js` and `/aba/aba-pager.js` as the progressive script) | `widgets/scroll-more*`, `maud/scroll-more*`, `maud/pager*` |
//! | [`Readout`] ([`ReadoutSize`], [`LiveState`]), [`readouts`] | `live` | `Readout`, `Readouts` (0.10.0; the value it was rendered with) | `live/readout*` |
//! | [`StatusStrip`] | `live` | `StatusStrip` (0.10.0; the Leptos app frame has a slot for it, a page writes it first in its content with `.sticky()`) | `live/strip` |
//! | [`LiveChart`] | `chart` | `LiveChart` (0.10.0; as it was when it was rendered, no pause button) | `live/chart*` |
//! | [`GroundTrack`] ([`TrackMarker`], [`MarkerKind`], [`TrackArea`], [`AreaShape`], [`AreaStroke`], [`Doubt`], [`TileLayer`]) | `track` | `GroundTrack` (0.10.0; no zoom buttons, a map stands still) | `live/track*` |
//! | [`QrCode`] | `tools` | `QrCode` (0.10.0; no copy button) | `tools/qr-code*` |
//! | [`LogTail`] | `tools` | `LogTail` (0.10.0; the lines alone, no filter and no pause) | `maud/log` |
//! | [`CheckList`] ([`CheckItem`]) | `tools` | `CheckList` (0.10.0; a form, each row posts its number) | `maud/check-list*` |
//! | [`BearingPointer`] ([`PointerState`]) | `pointer` | `BearingPointer` (0.10.0; where it pointed when it was rendered) | `live/pointer*` |
//! | [`Gauge`] ([`GaugeZone`], [`GaugeShape`]) | `gauge` | `Gauge` (0.10.0) | `live/gauge*` |
//! | [`StatusLight`] ([`LampState`]), [`Annunciator`] | `lamp` | `StatusLight`, `Annunciator` (0.10.0; the time does not count on) | `live/lamps` |
//! | [`EventTimeline`] ([`TimelineStep`], [`StepState`]) | `timeline` | `EventTimeline` (0.10.0; at the `now` it was rendered with) | `live/timeline*` |
//! | [`SideView`] ([`Outline`], [`AxisMark`]) | `sideview` | `SideView` (0.11.0) | `sideview/*` |
//! | [`LivePage`], [`LivePart`] | `live_part` | none: a Leptos app has signals (0.13.0; `/aba/aba-live.js` puts the changed parts in again) | `maud/live-page`, `maud/live-part` |
//! | [`PageHead`] | `head` | `PageHead` (0.13.0) | `widgets/page-head*` |
//! | [`PictureStrip`] ([`Picture`]) | `pictures` | `PictureViewer` is the one with a script (arrows, zoom, full screen); this is a row to scroll (0.10.0) | `maud/picture-strip` |
//!
//! What a maud page cannot have (it needs a script): sheets (a maud `Sheet` is not built; a page that
//! steps through items uses [`Pager`]) and confirm sheets, tabs, the stepper,
//! sortable table headers, removable chips, the slider's live value, the heart toggle, the image
//! fallback, the scrubber, the shared chart cursor, the device's position and heading, sounds, the
//! screen that stays on, the full screen, the confirm-in-place and the settings flows other than the plain section and the
//! theme section (the data, delete-everything, language and about sections). Nor does it need the
//! offline line of the app frame (0.13.0): a server page that has loaded was online, and the kit has
//! its offline page for one that has not (`aba_kit::pwa`). A page does the same
//! with a link to a page of its own, a native `details` ([`disclosure`]) or a form
//! ([`button_form`]).
//!
//! The icon each twin chooses (the Leptos widget must draw the same): a notice is an i in a
//! circle (info), a check (ok) or a warning sign (warn, error); a message page is a magnifier (not
//! found), a warning sign (fault) or a person (no access), or the icon the app chose; the error
//! box has a warning sign and its retry the refresh icon.
//!
//! ## Which file holds what
//!
//! Every module is re-exported with a glob below, so a module adds a public name in its own file
//! only (`pub` there means public API; a helper is `pub(crate)` or `pub(super)`), and a name two
//! modules export is a compile error (`ambiguous_glob_reexports` under `-D warnings`).
//!
//! | Module | Area |
//! |---|---|
//! | `field`, `toast` | fields |
//! | `button`, `choice`, `progress`, `badge` (moved out of `blocks` in 0.5.0) | choice |
//! | `blocks`, `table`, `notice` (moved out of `feedback` in 0.5.0), `markdown` (new) | blocks |
//! | `chart` (0.6.0) | charts |
//! | `data` (0.6.0) | data widgets |
//! | `value` (0.6.0) | value widgets |
//! | `feedback`, `settings` (new) | flows |
//! | `tooltip` (0.8.0) | choice |
//! | `avatar`, `cover` (0.9.0) | blocks |
//! | `browse` (0.9.0) | choice |
//! | `live`, `gauge`, `lamp`, `timeline`, `pictures`, `pointer`, `track`, `tools` (0.10.0), `sideview` (0.11.0) | live displays |
//! | `head` (0.13.0) | blocks |
//! | `icon`, `theme_picker`, `util`, this file | shared |

mod avatar;
mod badge;
mod blocks;
mod browse;
mod button;
mod chart;
mod choice;
mod cover;
mod data;
mod dock;
mod feedback;
mod field;
mod gauge;
mod head;
mod icon;
mod lamp;
mod live;
mod live_part;
mod markdown;
mod menu;
mod notice;
mod pictures;
mod pointer;
mod progress;
mod settings;
mod sideview;
mod table;
mod theme_picker;
mod timeline;
mod toast;
mod tools;
mod tooltip;
mod track;
mod util;
mod value;

/// The chart specs and geometry (`LineSpec`, `BarSpec`, `Series`, `Slot`, `Unit`, `XAxis`, ...),
/// so a page that builds a chart does not need `aba-core` as a dependency of its own.
pub use aba_core::chart as chart_spec;
pub use aba_core::theme::{Palette, Scheme};
pub use aba_core::uilog::UiName;
// `texts(lang)` is how a page reads the built-in words ("Save", "Cancel") for a button of its own.
pub use aba_core::{Icon, Texts, texts};
pub use avatar::*;
pub use badge::*;
pub use blocks::*;
pub use browse::*;
pub use button::*;
// (allowed while a module is still empty: its widgets come in 0.6.0)
#[allow(unused_imports)]
pub use chart::*;
pub use choice::*;
pub use cover::*;
#[allow(unused_imports)]
pub use data::*;
pub use dock::*;
pub use feedback::*;
pub use field::*;
pub use gauge::*;
pub use head::*;
pub use icon::icon;
pub use lamp::*;
pub use live::*;
pub use live_part::*;
pub use markdown::*;
pub use menu::*;
pub use notice::*;
pub use pictures::*;
pub use pointer::*;
pub use progress::*;
pub use settings::*;
pub use sideview::*;
pub use table::*;
pub(crate) use theme_picker::OWN_SWITCH_ID;
pub use theme_picker::{THEME_PATH, theme_picker, theme_picker_with};
pub use timeline::*;
pub use toast::*;
pub use tools::*;
pub use tooltip::*;
pub use track::*;
pub use util::uid;
#[allow(unused_imports)]
pub use value::*;

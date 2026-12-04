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
//! | [`Button`], [`IconButton`], [`button_form`] | `button` | `Button`, `LinkButton`, `IconButton` | `widgets/button*`, `widgets/link-button`, `widgets/icon-button`, `maud/button-form` |
//! | [`Toast`], [`toasts`] | `toast` | `ToastArea` (CSS only: it hides itself) | `maud/toast-flash`, `maud/toast-flash-error` |
//! | [`spinner`], [`ErrorBox`], [`Notice`], [`EmptyState`], [`MessagePage`] | `feedback` | `Spinner`, `ErrorBox`, `Notice`, `EmptyState`, `MessagePage` | `existing/spinner`, `existing/error-box`, `maud/error-box-link`, `widgets/notice-*`, `widgets/empty-state`, `flows/message-*` |
//! | [`ProgressBar`], [`Meter`] | `progress` | `ProgressBar`, `Meter` | `widgets/progress*`, `widgets/meter` |
//! | [`card_head`], [`rows`], [`tiles`], [`badge`], [`chips`], [`disclosure`] | `blocks` | `CardHead`, `RowList`, `Tiles`, `Badge`, `Chips`, `Disclosure` | `widgets/card-head`, `widgets/row-list`, `widgets/tiles`, `widgets/badge*`, `widgets/chips-static`, `widgets/disclosure*` |
//! | [`link_chips`], [`check_chips`], [`radio_chips`], [`RadioGroup`], [`stars`] | `choice` | `LinkChips`, `CheckChips`, `RadioChips`, `RadioGroup`, `StarRating` (read-only) | `widgets/chips-*`, `widgets/radio-group`, `widgets/star-rating-readonly` |
//! | [`Table`] | `table` | `DataTable` (without sorting by script) | `widgets/table` |
//! | [`Field`] | `field` | `TextField`, `NumberField`, `Select`, `TextArea`, `Checkbox` | `existing/field-*` |
//! | [`theme_picker`] | `theme_picker` | `ThemePicker` | `themes/theme-picker` |
//!
//! What a maud page cannot have (it needs a script): sheets and confirm sheets, tabs, the stepper,
//! sortable table headers, removable chips, the slider's live value, the heart toggle, the image
//! fallback, the confirm-in-place and the settings flows. A page does the same with a link to a
//! page of its own, a native `details` ([`disclosure`]) or a form ([`button_form`]).
//!
//! The icon each twin chooses (the Leptos widget must draw the same): a notice is a speech bubble
//! (info), a check (ok) or a warning sign (warn, error); a message page is a magnifier (not
//! found), a warning sign (fault) or a person (no access); the error box has a warning sign and
//! its retry the refresh icon.
//!
//! ## Who owns which file (the 0.5.0 wave, docs/conventions.md section 13)
//!
//! This file is frozen: every worker module is re-exported with a glob below, so a worker adds a
//! public name in its own file only (`pub` there means public API; a helper is `pub(crate)` or
//! `pub(super)`), and a name two modules export is a compile error (`ambiguous_glob_reexports`
//! under `-D warnings`). The table above is the 0.4 picture; the integrator brings it up to date.
//!
//! | Module | Owner (0.5.0) |
//! |---|---|
//! | `field`, `toast` | fields |
//! | `button`, `choice`, `progress`, `badge` (moved out of `blocks` in 0.5.0) | choice |
//! | `blocks`, `table`, `notice` (moved out of `feedback` in 0.5.0), `markdown` (new) | blocks |
//! | `feedback`, `settings` (new) | flows |
//! | `icon`, `theme_picker`, `util`, this file | nobody (frozen) |

mod badge;
mod blocks;
mod button;
mod choice;
mod feedback;
mod field;
mod icon;
mod markdown;
mod notice;
mod progress;
mod settings;
mod table;
mod theme_picker;
mod toast;
mod util;

pub use aba_core::theme::{Palette, Scheme};
// `texts(lang)` is how a page reads the built-in words ("Save", "Cancel") for a button of its own.
pub use aba_core::{Icon, Texts, texts};
pub use badge::*;
pub use blocks::*;
pub use button::*;
pub use choice::*;
pub use feedback::*;
pub use field::*;
pub use icon::icon;
// `markdown` and `settings` are new and empty until their workers fill them (the integrator then
// drops these two allows).
#[allow(unused_imports)]
pub use markdown::*;
pub use notice::*;
pub use progress::*;
#[allow(unused_imports)]
pub use settings::*;
pub use table::*;
pub use theme_picker::{THEME_PATH, theme_picker};
pub use toast::*;
pub use util::uid;

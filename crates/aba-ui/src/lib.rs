//! aba-ui: the Leptos widgets and flows of the Aba apps, styled by aba-kit's `aba-theme.css`.
//! An app owns no widget of its own: a UI bug fixed here is fixed in every app.
//!
//! | Module | What an app gets |
//! |---|---|
//! | [`lang`] | the app's language ([`provide_lang`]) and the built-in German and English texts ([`texts`]) |
//! | [`toast`] | [`Toasts`] and [`ToastArea`]: short messages over the page, with an action (undo) |
//! | [`sheet`] | [`Sheet`] on a native `<dialog>` with an optional footer, [`ConfirmSheet`] and [`ChoiceSheet`] |
//! | [`layer`] | the back gesture closes a sheet or a menu: [`back_closes`], [`BackGuard`], [`close_then`] |
//! | [`feedback`] | [`Spinner`] and [`ErrorBox`] |
//! | [`icon`](mod@icon) | one icon set: [`Icon`] and [`icon()`](fn@icon) |
//! | [`choice`] | [`Segmented`] and [`Tabs`] |
//! | [`stepper`] | [`Stepper`]: − value + |
//! | [`search`] | [`SearchField`] with its clear button |
//! | [`form`] | [`Field`], [`TextField`], [`NumberField`], [`TextArea`], [`Select`], [`Checkbox`] |
//! | [`shell`] | [`Shell`], [`NavLink`] and [`Page`]: the twin of aba-kit's maud page shell |
//! | [`util`] | [`uid`] and [`Load`] |
//! | [`widgets`] | buttons, progress, chips, disclosure, empty state, notice, card head, rows, tiles, avatar, slider, radio group, rating, badge, table, file drop and file button |
//! | [`chart`] | the charts on `aba_core::chart`: line, bars, sparkline, dot pair, share bar, heat tiles (0.6.0) |
//! | [`flows`] | app frame, settings sections, confirm inline, editor frame, load view, message page, offline note, shortcuts, image picker, Markdown, debounce |
//! | [`theme`] | the theme: scheme and palette, [`ThemeSwitch`] and the theme picker |
//!
//! Every text a person reads has a built-in German and English version (`aba_core::texts`); the
//! app provides its language once ([`provide_lang`]) and passes a text only to say something
//! else. docs/conventions.md is the rule book for every widget; docs/markup-contract.md fixes the
//! markup a widget and its maud twin (aba-kit's `ui` module) render.
//!
//! Everything builds for `wasm32-unknown-unknown` and needs nothing of aba-kit's server crates.
//! The app picks Leptos' mode (`csr`) in its own `Cargo.toml`. On the host the widgets render to
//! HTML (that is how their markup is tested) and leave the document, the history and storage
//! alone.

pub mod lang;

mod fingers;
mod js;
mod over;

// The widgets of 0.3.
pub mod choice;
pub mod feedback;
pub mod form;
pub mod icon;
pub mod layer;
mod press;
pub mod search;
pub mod sheet;
pub mod shell;
pub mod stepper;
pub mod toast;
pub mod uilog;
pub mod util;
mod zoom;

// The new widgets.
pub mod widgets;

// The charts (0.6.0).
pub mod chart;

// The flows.
pub mod flows;

// The theme.
pub mod theme;

// What each area puts at the crate root: one file each (src/api/).
mod api;
pub use api::blocks::*;
// (allowed while a module is still empty: its widgets come in 0.6.0)
#[allow(unused_imports)]
pub use api::charts::*;
pub use api::choice::*;
#[allow(unused_imports)]
pub use api::data::*;
pub use api::existing::*;
pub use api::flows::*;
pub use api::live::*;
pub use api::themes::*;
pub use api::tools::*;
#[allow(unused_imports)]
pub use api::value::*;
pub use api::widgets::*;

pub use aba_core::ui_name;
pub use aba_core::uilog::{UiName, UiRoutes};
pub use aba_core::{check_entries, fill, plural, strings};
pub use lang::{
    Lang, LangContext, Texts, in_lang, lang, provide_lang, text, text_or, texts, use_lang,
};

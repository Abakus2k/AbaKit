//! aba-ui: the Leptos widgets of the Aba apps, styled by aba-kit's `aba-theme.css`, so the
//! next app does not build its toasts, sheets and fields again.
//!
//! | Module | What an app gets |
//! |---|---|
//! | [`toast`] | [`Toasts`] and [`ToastArea`]: short messages over the page, with an action (undo) |
//! | [`sheet`] | [`Sheet`] on a native `<dialog>` and [`ConfirmSheet`] |
//! | [`layer`] | the back gesture closes a sheet or a menu: [`back_closes`], [`BackGuard`], [`close_then`] |
//! | [`feedback`] | [`Spinner`] and [`ErrorBox`] |
//! | [`icon`](mod@icon) | one icon set: [`Icon`] and [`icon()`](fn@icon) |
//! | [`choice`] | [`Segmented`] and [`Tabs`] |
//! | [`stepper`] | [`Stepper`]: − value + |
//! | [`theme`] | [`ThemeSwitch`]: light, dark or the system's, on `<html data-theme>` |
//! | [`search`] | [`SearchField`] with its clear button |
//! | [`form`] | [`Field`], [`TextField`], [`NumberField`], [`TextArea`], [`Select`], [`Checkbox`] |
//! | [`shell`] | [`Shell`], [`NavLink`] and [`Page`]: the twin of aba-kit's maud page shell |
//! | [`util`] | [`uid`] and [`Load`] |
//!
//! Every text a person reads is a prop. The defaults are English; an app in another language
//! passes its own words, as plain text or as a signal that follows its language switch.
//!
//! Everything builds for `wasm32-unknown-unknown` and needs nothing of aba-kit's server crates.
//! The app picks Leptos' mode (`csr`) in its own `Cargo.toml`. On the host the widgets render to
//! HTML (that is how their markup is tested) and leave the document, the history and storage
//! alone.

pub mod choice;
pub mod feedback;
pub mod form;
pub mod icon;
pub mod layer;
pub mod search;
pub mod sheet;
pub mod shell;
pub mod stepper;
pub mod theme;
pub mod toast;
pub mod util;

pub use choice::{Segmented, Tabs};
pub use feedback::{ErrorBox, Spinner};
pub use form::{Bind, Checkbox, Field, NumberField, Select, TextArea, TextField, TextKind, bind};
pub use icon::{Icon, icon};
pub use layer::{BackGuard, back_closes, back_closes_guarded, close_then, is_layer_state};
pub use search::SearchField;
pub use sheet::{ConfirmSheet, Sheet};
pub use shell::{NavLink, Page, Shell, nav_active};
pub use stepper::Stepper;
pub use theme::{Theme, ThemeSwitch, apply_theme, init_theme};
pub use toast::{Toast, ToastArea, ToastConfig, ToastPlace, Toasts, use_toasts};
pub use util::{Load, spawn_load, uid};

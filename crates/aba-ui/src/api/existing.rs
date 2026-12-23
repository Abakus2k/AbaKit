//! The crate-root names of the widgets of 0.3.

pub use crate::choice::{Segmented, Tabs};
pub use crate::feedback::{ErrorBox, Spinner};
pub use crate::form::{
    Bind, Checkbox, ColorField, Field, NumberField, NumberWidth, OptionGroup, Select, TextArea,
    TextField, TextKind, bind,
};
pub use crate::icon::{Icon, icon};
pub use crate::layer::{BackGuard, back_closes, back_closes_guarded, close_then, is_layer_state};
pub use crate::search::SearchField;
pub use crate::sheet::{ChoiceSheet, ConfirmSheet, Sheet};
pub use crate::shell::{NavLink, Page, Shell, five_places, nav_active};
pub use crate::stepper::Stepper;
pub use crate::toast::{
    Toast, ToastAction, ToastArea, ToastConfig, ToastPlace, Toasts, use_toasts,
};
pub use crate::util::{Load, spawn_load, uid};

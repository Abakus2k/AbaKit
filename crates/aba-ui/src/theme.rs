//! Light, dark, or what the system prefers.
//!
//! aba-theme.css follows `prefers-color-scheme` until `<html>` carries `data-theme="light"` or
//! `data-theme="dark"`. [`ThemeSwitch`] sets that attribute and remembers the choice on this
//! device in `localStorage`; [`init_theme`] applies the remembered one when the app starts. To
//! apply it before the first paint (no flash of the other theme), an app also sets the attribute
//! from its boot script (README, "aba-ui").
//!
//! Storage can be missing or refused (a private window, blocked site data): every read and write
//! goes through the `Result`s web-sys returns for a throwing call (the try/catch of JavaScript),
//! and a refusal changes nothing but the memory.
//!
//! Owner in the 0.4.0 wave: W5 (themes): palettes times schemes, the `aba_theme` cookie, the
//! [`ThemePicker`] (submodule `picker`, file `src/theme/picker.rs`) and the move from the 0.3
//! `localStorage` key. Further submodules go into `src/theme/` and are declared here.

use leptos::prelude::*;

mod picker;
pub use picker::ThemePicker;

use crate::choice::Segmented;
use crate::util::{in_browser, root_element};

/// A theme choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// Follow the system (`prefers-color-scheme`): no `data-theme` attribute.
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::System, Theme::Light, Theme::Dark];

    /// The stored word: `system`, `light` or `dark`.
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    /// The stored word back; anything else is `None`.
    pub fn parse(text: &str) -> Option<Theme> {
        Theme::ALL.into_iter().find(|t| t.as_str() == text)
    }

    /// The value of `data-theme` on `<html>`; `None` removes the attribute.
    pub fn attribute(self) -> Option<&'static str> {
        match self {
            Theme::System => None,
            Theme::Light => Some("light"),
            Theme::Dark => Some("dark"),
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    if !in_browser() {
        return None;
    }
    web_sys::window()?.local_storage().ok()?
}

/// The theme remembered under `key` on this device, if any.
pub fn stored_theme(key: &str) -> Option<Theme> {
    storage()?
        .get_item(key)
        .ok()?
        .as_deref()
        .and_then(Theme::parse)
}

/// Remembers `theme` under `key` (nothing when storage is refused).
pub fn store_theme(key: &str, theme: Theme) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, theme.as_str());
    }
}

/// Sets or removes `data-theme` on `<html>`.
pub fn apply_theme(theme: Theme) {
    if let Some(root) = root_element() {
        let _ = match theme.attribute() {
            Some(value) => root.set_attribute("data-theme", value),
            None => root.remove_attribute("data-theme"),
        };
    }
}

/// The remembered theme, else `fallback`, applied to the page; call it once when the app starts.
pub fn init_theme(key: &str, fallback: Theme) -> Theme {
    let theme = stored_theme(key).unwrap_or(fallback);
    apply_theme(theme);
    theme
}

/// The theme of this device as a [`Segmented`] control. A tap applies the choice and remembers
/// it under `storage_key`.
#[component]
pub fn ThemeSwitch(
    /// The `localStorage` key, one per app ("myapp.theme").
    #[prop(into)]
    storage_key: String,
    /// What applies while nothing is remembered.
    #[prop(optional)]
    fallback: Theme,
    /// The choices offered, in order: all three by default; an app that is dark unless asked
    /// otherwise offers `vec![Theme::Dark, Theme::Light]` with `fallback` Dark.
    #[prop(default = Theme::ALL.to_vec())]
    choices: Vec<Theme>,
    #[prop(into, default = "Theme".into())] label: Signal<String>,
    #[prop(into, default = "System".into())] system_label: Signal<String>,
    #[prop(into, default = "Light".into())] light_label: Signal<String>,
    #[prop(into, default = "Dark".into())] dark_label: Signal<String>,
    /// The legend is for screen readers only.
    #[prop(optional)]
    hide_label: bool,
) -> impl IntoView {
    let current = stored_theme(&storage_key).unwrap_or(fallback);
    let value = RwSignal::new(current);
    let options = choices
        .into_iter()
        .map(|theme| {
            let text = match theme {
                Theme::System => system_label,
                Theme::Light => light_label,
                Theme::Dark => dark_label,
            };
            (theme, text)
        })
        .collect();
    let on_change = Callback::new(move |theme: Theme| {
        apply_theme(theme);
        store_theme(&storage_key, theme);
    });
    view! { <Segmented label options value on_change hide_label /> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_theme_round_trips_through_its_word() {
        for theme in Theme::ALL {
            assert_eq!(Theme::parse(theme.as_str()), Some(theme));
        }
        assert_eq!(Theme::parse("Dark"), None);
        assert_eq!(Theme::parse(""), None);
        assert_eq!(Theme::System.attribute(), None);
        assert_eq!(Theme::Dark.attribute(), Some("dark"));
        assert_eq!(Theme::Light.attribute(), Some("light"));
    }

    #[test]
    fn on_the_host_nothing_is_stored_and_the_fallback_applies() {
        assert_eq!(stored_theme("planner.theme"), None);
        store_theme("planner.theme", Theme::Dark);
        assert_eq!(init_theme("planner.theme", Theme::Dark), Theme::Dark);
        assert_eq!(init_theme("planner.theme", Theme::System), Theme::System);
    }
}

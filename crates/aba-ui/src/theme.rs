//! The theme: a palette times a scheme, the person's choice for every app.
//!
//! aba-theme.css follows `prefers-color-scheme` until `<html>` carries `data-theme="light"` or
//! `data-theme="dark"`, and shows the palette `<html>` names in `data-palette` (aba without
//! one). The person's choice is the `aba_theme` cookie, shared by every app under
//! abaserver.net (docs/themes.md):
//!
//! - `aba-boot.js` (aba-kit's `/aba/aba-boot.js`, linked in the app's `index.html` before the
//!   stylesheet) puts it on `<html>` before the first paint, so nothing flashes;
//! - [`provide_theme`] (once, at the app's root; `AppFrame` does it) gives the app its
//!   [`ThemeState`]: the cookie's choice over the app's default look;
//! - [`ThemePicker`] shows and changes it: the scheme as a segmented control, the palettes as
//!   swatches, the same form as aba-kit's maud twin; its switch gives this app a theme of its own
//!   ([`ThemeState::set_own`]), a second cookie for this address alone;
//! - [`migrate_legacy_theme`] moves 0.3's `localStorage` word into the cookie once.
//!
//! A pick also rewrites the page's `theme-color` metas ([`apply_theme_color`], 0.9.0), so the
//! browser bar follows the picker; `aba-boot.js` does the same for its own `set`.
//!
//! The 0.3 pieces stay: [`Theme`] (now the name of `aba_core::theme::Scheme`), [`ThemeSwitch`],
//! [`init_theme`], [`apply_theme`], [`stored_theme`] and [`store_theme`]. They now read and
//! write the scheme in the cookie (their `localStorage` key is read once and moved, and is the
//! memory only when the browser refuses cookies).
//!
//! Cookies and storage can be missing or refused (a private window, blocked site data): every
//! read and write goes through the `Result`s web-sys returns for a throwing call, and a refusal
//! changes nothing but the memory. Off a browser (the markup tests) nothing is read or written.
//!
//! Submodules live in `src/theme/`.

use leptos::prelude::*;

mod cookie;
mod picker;
mod state;

pub use cookie::{migrate_legacy_theme, read_theme_cookie, write_theme_cookie};
pub use picker::ThemePicker;
pub use state::{
    ThemeState, apply_look, apply_theme_color, document_look, provide_theme, use_theme,
};

use crate::choice::Segmented;
use crate::lang::text_or;
use crate::util::root_element;
use aba_core::theme::ThemeChoice;

/// A scheme choice: system, light or dark. The 0.3 name of `aba_core::theme::Scheme` (the same
/// type: `ALL`, `as_str`, `parse`, `attribute`).
pub type Theme = aba_core::theme::Scheme;

/// The scheme this browser remembers: the cookie's, else the 0.3 word under `key`
/// (`localStorage`), if any.
pub fn stored_theme(key: &str) -> Option<Theme> {
    read_theme_cookie()
        .and_then(|choice| choice.scheme)
        .or_else(|| cookie::legacy_theme(key).and_then(|choice| choice.scheme))
}

/// Remembers `theme` as the person's scheme: in the cookie (for every app; the palette stays),
/// or under the 0.3 `key` when the browser refuses cookies. Nothing off a browser.
pub fn store_theme(key: &str, theme: Theme) {
    let choice = read_theme_cookie().unwrap_or_default().with_scheme(theme);
    if write_theme_cookie(choice) {
        cookie::forget_legacy_theme(key);
    } else {
        cookie::store_legacy_theme(key, theme.as_str());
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

/// The remembered scheme, else `fallback`, applied to the page (and a remembered palette with
/// it); call it once when the app starts. The 0.3 word under `key` moves into the cookie first.
pub fn init_theme(key: &str, fallback: Theme) -> Theme {
    migrate_legacy_theme(key);
    let theme = stored_theme(key).unwrap_or(fallback);
    apply_theme(theme);
    if let (Some(palette), Some(root)) = (
        read_theme_cookie().and_then(|choice: ThemeChoice| choice.palette),
        root_element(),
    ) {
        let _ = root.set_attribute("data-palette", palette.name());
    }
    theme
}

/// The scheme of this browser as a [`Segmented`] control (0.3). A tap applies the choice and
/// stores it ([`store_theme`]). New code uses [`ThemePicker`], which also offers the palettes.
#[component]
pub fn ThemeSwitch(
    /// The 0.3 `localStorage` key, one per app ("myapp.theme"): read once and moved into the
    /// cookie.
    #[prop(into)]
    storage_key: String,
    /// What applies while nothing is remembered.
    #[prop(optional)]
    fallback: Theme,
    /// The choices offered, in order: all three by default; an app that is dark unless asked
    /// otherwise offers `vec![Theme::Dark, Theme::Light]` with `fallback` Dark.
    #[prop(default = Theme::ALL.to_vec())]
    choices: Vec<Theme>,
    /// The legend; the built-in `themes.theme` by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// The built-in `themes.scheme_system` by default.
    #[prop(optional, into)]
    system_label: MaybeProp<String>,
    /// The built-in `themes.scheme_light` by default.
    #[prop(optional, into)]
    light_label: MaybeProp<String>,
    /// The built-in `themes.scheme_dark` by default.
    #[prop(optional, into)]
    dark_label: MaybeProp<String>,
    /// The legend is for screen readers only.
    #[prop(optional)]
    hide_label: bool,
) -> impl IntoView {
    let label = text_or(label, |t| t.themes.theme);
    let system_label = text_or(system_label, |t| t.themes.scheme_system);
    let light_label = text_or(light_label, |t| t.themes.scheme_light);
    let dark_label = text_or(dark_label, |t| t.themes.scheme_dark);
    migrate_legacy_theme(&storage_key);
    let current = stored_theme(&storage_key).unwrap_or(fallback);
    let value = RwSignal::new(current);
    let options: Vec<_> = choices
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
        apply_theme_color(document_look());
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

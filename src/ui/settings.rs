//! Owner: flows (the 0.5.0 wave; docs/conventions.md, section 13). The maud twins of aba-ui's
//! settings sections (T54, issue lines 68 and 77): a settings section
//! (`section.settings-section[aria-labelledby] > h2 + ...`, fixture `flows/settings-section`) and
//! the theme section around `theme_picker`, matching the fixture `flows/settings-theme` as
//! aba-ui's `ThemeSection` does. Neither needs a script: the picker's buttons post to
//! `/aba/theme`, which sets the cookie and comes back to `back`.
//!
//! The Leptos section's `class` and `hidden` have no twin here: a server-rendered page leaves out
//! a section it does not show, and lays its sections out with its own wrapper.

use aba_core::theme::Look;
use aba_core::{Lang, texts};
use maud::{Markup, Render, html};

use super::theme_picker::theme_picker;
use super::util::uid;

/// A settings section: `heading` as its `h2`, the region named by it, then `body`.
///
/// ```
/// use aba_kit::ui::settings_section;
/// use maud::html;
///
/// let html = settings_section("Sync", html! { p { "Every device keeps its own copy." } })
///     .into_string();
/// assert!(html.starts_with(r#"<section class="settings-section" aria-labelledby="s-"#));
/// assert!(html.contains(">Sync</h2><p>"));
/// ```
pub fn settings_section(heading: impl Render, body: Markup) -> Markup {
    let id = uid("s");
    html! {
        section class="settings-section" aria-labelledby=(id) {
            h2 id=(id) { (heading) }
            (body)
        }
    }
}

/// The theme section: "Theme" in the page's language over the [`theme_picker`] with the
/// person's `look` pressed; a choice posts to `/aba/theme` and comes back to `back` (usually the
/// settings page itself, a path on this site).
///
/// ```
/// use aba_kit::Lang;
/// use aba_kit::theme::Look;
/// use aba_kit::ui::{Palette, Scheme, theme_section};
///
/// let look = Look::new(Scheme::Dark, Palette::Ember);
/// let html = theme_section(Lang::English, "/settings", look).into_string();
/// assert!(html.contains(">Theme</h2><form class=\"theme-picker\""));
/// assert!(html.contains(r#"name="back" value="/settings""#));
/// ```
pub fn theme_section(lang: Lang, back: &str, look: Look) -> Markup {
    settings_section(
        texts(lang).themes.theme,
        theme_picker(lang, back, look.scheme, look.palette),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use aba_core::theme::{Palette, Scheme};

    #[test]
    fn the_heading_names_the_region() {
        let html = settings_section("Data", html! { p { "x" } }).into_string();
        let id = html
            .split("aria-labelledby=\"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .expect("an id");
        assert!(
            html.contains(&format!("<h2 id=\"{id}\">Data</h2>")),
            "{html}"
        );
    }

    #[test]
    fn the_theme_section_speaks_the_pages_language_and_presses_the_look() {
        let look = Look::new(Scheme::Light, Palette::Ocean);
        let de = theme_section(Lang::German, "/einstellungen", look).into_string();
        let heading = format!(">{}</h2>", texts(Lang::German).themes.theme);
        let picker = theme_picker(
            Lang::German,
            "/einstellungen",
            Scheme::Light,
            Palette::Ocean,
        )
        .into_string();
        assert!(
            de.contains(&format!("{heading}{picker}</section>")),
            "the section is exactly the picker under its heading: {de}"
        );
    }
}

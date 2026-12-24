//! The maud twins of aba-ui's
//! settings sections: a settings section
//! (`section.settings-section[aria-labelledby] > h2 + ...`, fixture `flows/settings-section`) and
//! the theme section around `theme_picker`, matching the fixture `flows/settings-theme` as
//! aba-ui's `ThemeSection` does. Neither needs a script: the picker's buttons post to
//! `/aba/theme`, which sets the cookie and comes back to `back`.
//!
//! The Leptos section's `class` and `hidden` have no twin here: a server-rendered page leaves out
//! a section it does not show, and lays its sections out with its own wrapper.

use aba_core::theme::Look;
use aba_core::uilog::LOG_PATH;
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

/// A part of a page that the usage log records nothing of (0.13.0): no press, no change, no typing
/// inside `content` (a number pad, say). It draws no box of its own, `div.ui-quiet` with
/// `display: contents`, the class of aba-ui's `Quiet`. Password fields are never recorded anyway.
///
/// ```
/// use aba_kit::ui::quiet;
/// use maud::html;
///
/// let html = quiet(html! { button type="button" { "7" } }).into_string();
/// assert!(html.starts_with(r#"<div class="ui-quiet"><button"#), "{html}");
/// ```
pub fn quiet(content: Markup) -> Markup {
    html! { div class="ui-quiet" { (content) } }
}

/// The usage log's section of a server page's settings (0.13.0, docs/ui-log.md): the maud twin of
/// aba-ui's `UiLogSection`, without its switch (a server page has none of its own). Put it last,
/// after About: with nothing below it nothing moves.
///
/// With `page` (the address has the receiver and its page) it is always drawn, with the link to
/// `/aba/log`, which has the switch, also after "off". Without `page` (an address where the
/// receiver only takes lines, for an app with one person) it is drawn only while the device
/// records ([`theme::current_log`](crate::theme::current_log), so it needs
/// [`theme::with_look`](crate::theme::with_look)) and says that the switch is in another app; else
/// it is nothing at all.
///
/// ```
/// use aba_kit::Lang;
/// use aba_kit::ui::ui_log_section;
///
/// let html = ui_log_section(Lang::English, true).into_string();
/// assert!(html.contains(r#"<a class="btn" href="/aba/log">Log and export</a>"#), "{html}");
/// assert_eq!(ui_log_section(Lang::English, false).into_string(), "");
/// ```
pub fn ui_log_section(lang: Lang, page: bool) -> Markup {
    if !page && crate::theme::current_log().is_none() {
        return html! {};
    }
    let t = texts(lang).flows;
    settings_section(
        t.log_title,
        html! {
            @if page {
                div class="btn-row" {
                    a class="btn" href=(LOG_PATH) { (t.log_page) }
                }
            } @else {
                p { (t.log_elsewhere) }
            }
        },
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

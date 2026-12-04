//! The ThemePicker form (markup contract, section 4): the person's scheme and palette as buttons
//! that post to aba-kit's `POST /aba/theme` (`aba_kit::theme::router`), which sets the `aba_theme`
//! cookie and sends the person back to `back`. No script: every button is a submit button, so it
//! works with the keyboard, with a screen reader and without JavaScript. The page that follows
//! carries the new look from its first byte, because a maud [`Shell`](crate::theme::Shell) writes
//! `data-theme` and `data-palette` from the cookie.
//!
//! The Leptos picker (`aba_ui::ThemePicker`) renders the same form and handles the submit in
//! place.

use aba_core::theme::{Palette, Scheme};
use aba_core::{Lang, texts};
use maud::{Markup, html};

/// The path the form posts to (aba-kit's theme router serves it; the same constant as
/// `aba_kit::theme::THEME_PATH`).
pub use aba_core::theme::THEME_PATH;

/// The picker: the scheme (system, light, dark) as a segmented control and the palettes as
/// swatches, the chosen ones `aria-pressed`. `back` is the page to return to after a choice
/// (usually the page the picker is on; a path on this site).
///
/// ```
/// use aba_kit::Lang;
/// use aba_kit::ui::{Palette, Scheme, theme_picker};
///
/// let html = theme_picker(Lang::English, "/settings", Scheme::Dark, Palette::Ember).into_string();
/// assert!(html.starts_with(r#"<form class="theme-picker" method="post" action="/aba/theme">"#));
/// assert!(html.contains(r#"name="scheme" value="dark" aria-pressed="true""#));
/// assert!(html.contains(r#"name="palette" value="ember" data-palette="ember" aria-pressed="true""#));
/// ```
pub fn theme_picker(lang: Lang, back: &str, scheme: Scheme, palette: Palette) -> Markup {
    let t = texts(lang).themes;
    let scheme_text = |s: Scheme| s.text(t);
    let palette_text = |p: Palette| p.text(t);
    let pressed = |on: bool| if on { "true" } else { "false" };
    html! {
        form class="theme-picker" method="post" action=(THEME_PATH) {
            input type="hidden" name="back" value=(back);
            fieldset class="segmented" {
                legend { (t.scheme) }
                div class="segmented-options" {
                    @for option in Scheme::ALL {
                        button type="submit" name="scheme" value=(option.as_str())
                            aria-pressed=(pressed(option == scheme)) { (scheme_text(option)) }
                    }
                }
            }
            fieldset class="swatches" {
                legend { (t.colours) }
                @for option in Palette::ALL {
                    button class="swatch" type="submit" name="palette" value=(option.name())
                        data-palette=(option.name()) aria-pressed=(pressed(option == palette)) {
                        span class="swatch-colors" aria-hidden="true" {}
                        span { (palette_text(option)) }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_one_scheme_and_one_palette_is_pressed() {
        for scheme in Scheme::ALL {
            for palette in Palette::ALL {
                let html = theme_picker(Lang::English, "/", scheme, palette).into_string();
                assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 2, "{html}");
                assert!(
                    html.contains(&format!(
                        r#"name="scheme" value="{}" aria-pressed="true""#,
                        scheme.as_str()
                    )),
                    "{html}"
                );
                assert!(
                    html.contains(&format!(
                        r#"value="{}" data-palette="{0}" aria-pressed="true""#,
                        palette.name()
                    )),
                    "{html}"
                );
            }
        }
    }

    #[test]
    fn the_names_follow_the_language() {
        let de = theme_picker(Lang::German, "/", Scheme::System, Palette::Aba).into_string();
        assert!(
            de.contains("Modus") && de.contains("Dunkel") && de.contains("Grün"),
            "{de}"
        );
        let en = theme_picker(Lang::English, "/", Scheme::System, Palette::Aba).into_string();
        assert!(
            en.contains("Scheme") && en.contains("Dark") && en.contains("Green"),
            "{en}"
        );
    }

    #[test]
    fn the_page_to_go_back_to_is_escaped() {
        let html =
            theme_picker(Lang::English, r#"/a?b="c""#, Scheme::System, Palette::Aba).into_string();
        assert!(
            html.contains(r#"name="back" value="/a?b=&quot;c&quot;""#),
            "{html}"
        );
    }
}

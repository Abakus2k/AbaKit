//! The ThemePicker form (markup contract, section 4): the person's scheme and palette as buttons
//! that post to aba-kit's `POST /aba/theme` (`aba_kit::theme::router`), which sets the
//! `aba_theme` cookie and sends the person back to `back`, and the switch that gives this app a
//! theme of its own. No script: every button is a submit button, so it works with the keyboard,
//! with a screen reader and without JavaScript. The page that follows carries the new look from
//! its first byte, because a maud [`Shell`](crate::theme::Shell) writes `data-theme` and
//! `data-palette` from the cookie.
//!
//! The Leptos picker (`aba_ui::ThemePicker`) renders the same form and handles the submit in
//! place.

use aba_core::theme::{Look, Palette, Scheme, ThemeChoice};
use aba_core::{Lang, texts};
use maud::{Markup, html};

/// The path the form posts to (aba-kit's theme router serves it; the same constant as
/// `aba_kit::theme::THEME_PATH`).
pub use aba_core::theme::THEME_PATH;

/// The picker: the scheme (system, light, dark) as a segmented control and the palettes as
/// swatches, the chosen ones `aria-pressed`. `back` is the page to return to after a choice
/// (usually the page the picker is on; a path on this site).
///
/// Below them is the switch "Override the Aba theme", which gives this app a theme of its own. It
/// needs to know whether the app has one ([`current_own`](crate::theme::current_own)), so it is
/// there inside [`reject_cross_site_writes`](crate::http::reject_cross_site_writes) or
/// [`with_look`](crate::theme::with_look), and not in a page built outside both.
/// [`theme_picker_with`] leaves it out.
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
    let own = crate::theme::current_own();
    theme_picker_with(lang, back, Look::new(scheme, palette), own)
}

/// The id of the switch, so that `POST /aba/theme` comes back to it with the focus on it.
pub(crate) const OWN_SWITCH_ID: &str = "theme-own";

/// [`theme_picker`] with the say about its switch "Override the Aba theme": `Some` whether this app
/// has a theme of its own now ([`StoredTheme::is_own`](aba_core::theme::StoredTheme::is_own)),
/// `None` for no switch. A page has one picker with the switch: its id is `theme-own`.
///
/// ```
/// use aba_kit::Lang;
/// use aba_kit::theme::Look;
/// use aba_kit::ui::{Palette, theme_picker_with};
///
/// let look = Look::palette(Palette::Plum);
/// let html = theme_picker_with(Lang::English, "/settings", look, Some(true)).into_string();
/// assert!(html.contains(r#"role="switch" aria-checked="true""#), "{html}");
/// assert!(html.contains("Only this app. The others keep the Aba theme."));
/// let html = theme_picker_with(Lang::English, "/settings", look, None).into_string();
/// assert!(!html.contains("switch"));
/// ```
pub fn theme_picker_with(lang: Lang, back: &str, look: Look, own: Option<bool>) -> Markup {
    let Look { scheme, palette } = look;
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
            @if let Some(own) = own {
                (own_switch(lang, look, own))
            }
        }
    }
}

/// The switch and the line that says what a pick changes now. The line keeps the room of the
/// longer of its two texts, so the page that comes back has everything where it was.
fn own_switch(lang: Lang, look: Look, own: bool) -> Markup {
    let t = texts(lang).themes;
    let (now, other) = if own {
        (t.own_on, t.own_off)
    } else {
        (t.own_off, t.own_on)
    };
    let note = format!("{OWN_SWITCH_ID}-note");
    html! {
        div class="theme-own" {
            input type="hidden" name="shown" value=(ThemeChoice::from(look).cookie_value());
            button class="theme-own-switch" id=(OWN_SWITCH_ID) type="submit" name="own"
                value=(if own { "off" } else { "on" }) role="switch"
                aria-checked=(if own { "true" } else { "false" }) aria-describedby=(note) {
                span class="toggle-track" aria-hidden="true" {}
                span { (t.own) }
            }
            p class="theme-own-note" {
                span id=(note) role="status" { (now) }
                span class="theme-own-room" aria-hidden="true" { (other) }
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
    fn the_switch_says_what_it_does_next_and_what_a_pick_changes_now() {
        let look = Look::new(Scheme::System, Palette::Plum);
        for (own, value, says, keeps) in [
            (
                false,
                "on",
                "Alle Aba-Apps teilen diese Darstellung.",
                "Nur diese App. Die anderen behalten die Aba-Darstellung.",
            ),
            (
                true,
                "off",
                "Nur diese App. Die anderen behalten die Aba-Darstellung.",
                "Alle Aba-Apps teilen diese Darstellung.",
            ),
        ] {
            let html = theme_picker_with(Lang::German, "/", look, Some(own)).into_string();
            for part in [
                format!(
                    r#"id="theme-own" type="submit" name="own" value="{value}" role="switch" aria-checked="{own}" aria-describedby="theme-own-note""#
                ),
                "Aba-Darstellung überschreiben".to_string(),
                format!(r#"<span id="theme-own-note" role="status">{says}</span>"#),
                format!(r#"<span class="theme-own-room" aria-hidden="true">{keeps}</span>"#),
                r#"name="shown" value="scheme=system&amp;palette=plum""#.to_string(),
            ] {
                assert!(html.contains(&part), "{part}: {html}");
            }
        }
        // Outside the kit's layers nobody knows, so there is no switch to say it wrongly.
        let html = theme_picker(Lang::German, "/", Scheme::System, Palette::Plum).into_string();
        assert!(!html.contains("switch"), "{html}");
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

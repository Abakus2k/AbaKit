//! Owner: W5. The theme picker: the scheme as a segmented control and the palettes as a group of
//! swatches, in the same form markup as its maud twin (a form that posts to `/aba/theme`; here
//! the submit is handled in place: the cookie, `<html>`, no reload).
//!
//! Markup: docs/markup-contract.md, section 4 (Themes); fixture `themes/theme-picker`.

use aba_core::theme::{Look, Palette, Scheme, THEME_PATH};
use leptos::prelude::*;

use super::state::{ThemeState, use_theme};
use crate::lang::{text_or, use_lang};
use crate::util::in_browser;

/// The page the browser shows (path and query): where a post without a script comes back to.
fn current_page() -> String {
    if !in_browser() {
        return "/".to_string();
    }
    web_sys::window()
        .map(|w| w.location())
        .and_then(|l| Some(format!("{}{}", l.pathname().ok()?, l.search().ok()?)))
        .unwrap_or_else(|| "/".to_string())
}

/// The person's theme: the scheme (system, light, dark) as a segmented control and the
/// palettes as swatches, each drawn in its own colours. A tap stores the choice in the
/// `aba_theme` cookie (for every app under abaserver.net), puts it on `<html>` at once and keeps
/// the focus where it is. Every prop is optional: `<ThemePicker/>` edits the app's theme
/// ([`provide_theme`](super::provide_theme)), or without one the cookie over what `<html>`
/// shows.
///
/// The markup is a form that posts to `/aba/theme` (aba-kit's endpoint sets the cookie and comes
/// back), so the server-rendered twin works without a script; here every button handles its tap
/// itself.
#[component]
pub fn ThemePicker(
    /// The page a post without a script comes back to (the form's `back`): the current page by
    /// default.
    #[prop(optional, into)]
    back: MaybeProp<String>,
    /// The legend of the schemes (built in: "Scheme").
    #[prop(optional, into)]
    scheme_label: MaybeProp<String>,
    /// The legend of the palettes (built in: "Colours").
    #[prop(optional, into)]
    palette_label: MaybeProp<String>,
    /// The schemes offered, in order: all three by default.
    #[prop(default = Scheme::ALL.to_vec())]
    schemes: Vec<Scheme>,
    /// The palettes offered, in order: all by default.
    #[prop(default = Palette::ALL.to_vec())]
    palettes: Vec<Palette>,
    /// The theme it edits: the provided one (or the cookie's) by default.
    #[prop(optional)]
    state: Option<ThemeState>,
    /// Runs after a tap changed the theme, with the new look.
    #[prop(optional)]
    on_change: Option<Callback<Look>>,
) -> impl IntoView {
    let state = state.unwrap_or_else(use_theme);
    let lang = use_lang();
    let scheme_label = text_or(scheme_label, |t| t.themes.scheme);
    let palette_label = text_or(palette_label, |t| t.themes.colours);
    let back = Signal::derive(move || back.get().unwrap_or_else(current_page));
    let changed = move || {
        if let Some(callback) = on_change {
            callback.run(state.look_untracked());
        }
    };
    let scheme_buttons = schemes
        .into_iter()
        .map(|scheme| {
            view! {
                <button
                    type="submit"
                    name="scheme"
                    value=scheme.as_str()
                    aria-pressed=move || (state.look().scheme == scheme).to_string()
                    on:click=move |ev| {
                        ev.prevent_default();
                        state.pick_scheme(scheme);
                        changed();
                    }
                >
                    {move || scheme.text(aba_core::texts(lang.get()).themes)}
                </button>
            }
        })
        .collect_view();
    let swatches = palettes
        .into_iter()
        .map(|palette| {
            view! {
                <button
                    class="swatch"
                    type="submit"
                    name="palette"
                    value=palette.name()
                    data-palette=palette.name()
                    aria-pressed=move || (state.look().palette == palette).to_string()
                    on:click=move |ev| {
                        ev.prevent_default();
                        state.pick_palette(palette);
                        changed();
                    }
                >
                    <span class="swatch-colors" aria-hidden="true"></span>
                    <span>{move || palette.text(aba_core::texts(lang.get()).themes)}</span>
                </button>
            }
        })
        .collect_view();
    view! {
        <form
            class="theme-picker"
            method="post"
            action=THEME_PATH
            on:submit=move |ev| ev.prevent_default()
        >
            <input type="hidden" name="back" value=move || back.get() />
            <fieldset class="segmented">
                <legend>{move || scheme_label.get()}</legend>
                <div class="segmented-options">{scheme_buttons}</div>
            </fieldset>
            <fieldset class="swatches">
                <legend>{move || palette_label.get()}</legend>
                {swatches}
            </fieldset>
        </form>
    }
}

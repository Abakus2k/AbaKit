//! The theme picker: the scheme as a segmented control and the palettes as a group of
//! swatches, in the same form markup as its maud twin (a form that posts to `/aba/theme`; here
//! the submit is handled in place: the cookie, `<html>`, no reload). Below them the switch that
//! gives this app a theme of its own.
//!
//! Markup: docs/markup-contract.md, section 4 (Themes); fixtures `themes/theme-picker` (with the
//! switch off), `themes/theme-picker-own` (on) and `themes/theme-picker-plain` (without it).

use aba_core::theme::{Look, Palette, Scheme, THEME_PATH, ThemeChoice};
use leptos::prelude::*;

use super::state::{ThemeState, use_theme};
use crate::choice::{focus_sibling, index_in_parent};
use crate::lang::{text_or, use_lang};
use crate::util::{in_browser, roving_target, uid};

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

/// The person's theme: the scheme (system, light, dark) as a segmented control and the palettes
/// as swatches, each drawn in its own colours. A tap stores the choice in the `aba_theme` cookie
/// (for every app under abaserver.net), puts it on `<html>` at once and keeps the focus where it
/// is. The switch "Override the Aba theme" below gives this app a theme of its own
/// ([`ThemeState::set_own`]): a pick then changes this app only. Every prop is optional:
/// `<ThemePicker/>` edits the app's theme ([`provide_theme`](super::provide_theme)), or without
/// one the cookie over what `<html>` shows.
///
/// The markup is a form that posts to `/aba/theme` (aba-kit's endpoint sets the cookie and comes
/// back), so the server-rendered twin works without a script; here every button handles its tap
/// itself, and the schemes are one Tab stop with the arrow keys (a roving `tabindex`, written in
/// the browser only, so the no-script markup stays the twin's).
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
    /// Whether the switch "Override the Aba theme" is there: `own_switch=false` leaves it out.
    #[prop(default = true)]
    own_switch: bool,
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
    // The schemes are one Tab stop where a script runs (the chosen one, else the first; the
    // arrow keys, Home and End choose, as in a segmented control); the form without a script
    // (the markup's fixture, and the maud twin) keeps a Tab stop per button.
    let offered = schemes.clone();
    let chosen_index = move || {
        let now = state.look().scheme;
        offered.iter().position(|s| *s == now).unwrap_or(0)
    };
    let keyed = schemes.clone();
    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let Some(current) = index_in_parent(&ev) else {
            return;
        };
        if let Some(next) = roving_target(&ev.key(), current, keyed.len(), true) {
            ev.prevent_default();
            if state.look_untracked().scheme != keyed[next] {
                state.pick_scheme(keyed[next]);
                changed();
            }
            focus_sibling(&ev, next);
        }
    };
    let scheme_buttons = schemes
        .into_iter()
        .enumerate()
        .map(|(index, scheme)| {
            let chosen_index = chosen_index.clone();
            let tab_stop =
                move || in_browser().then(|| if chosen_index() == index { "0" } else { "-1" });
            view! {
                <button
                    type="submit"
                    name="scheme"
                    value=scheme.as_str()
                    tabindex=tab_stop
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
                <div class="segmented-options" on:keydown=on_key>
                    {scheme_buttons}
                </div>
            </fieldset>
            <fieldset class="swatches">
                <legend>{move || palette_label.get()}</legend>
                {swatches}
            </fieldset>
            {own_switch.then(|| view! { <OwnSwitch state changed=Callback::new(move |()| changed()) /> })}
        </form>
    }
}

/// The switch "Override the Aba theme" and the line that says what a pick changes now. The line
/// keeps the room of the longer of its two texts, so pressing the switch moves nothing.
#[component]
fn OwnSwitch(state: ThemeState, changed: Callback<()>) -> impl IntoView {
    let lang = use_lang();
    let text = move |own: bool| {
        let t = aba_core::texts(lang.get()).themes;
        if own { t.own_on } else { t.own_off }
    };
    let id = uid("theme-own");
    let note = format!("{id}-note");
    view! {
        <div class="theme-own">
            <input
                type="hidden"
                name="shown"
                value=move || ThemeChoice::from(state.look()).cookie_value()
            />
            <button
                class="theme-own-switch"
                id=id
                type="submit"
                name="own"
                value=move || if state.is_own() { "off" } else { "on" }
                role="switch"
                aria-checked=move || state.is_own().to_string()
                aria-describedby=note.clone()
                on:click=move |ev| {
                    ev.prevent_default();
                    let before = state.look_untracked();
                    state.set_own(!state.own_untracked());
                    if state.look_untracked() != before {
                        changed.run(());
                    }
                }
            >
                <span class="toggle-track" aria-hidden="true"></span>
                <span>{move || aba_core::texts(lang.get()).themes.own}</span>
            </button>
            <p class="theme-own-note">
                <span id=note role="status">
                    {move || text(state.is_own())}
                </span>
                <span class="theme-own-room" aria-hidden="true">
                    {move || text(!state.is_own())}
                </span>
            </p>
        </div>
    }
}

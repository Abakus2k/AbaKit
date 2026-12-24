//! The gallery pages of the theme: every palette times scheme side by side,
//! the theme picker, an app's frame (the cookie, the 0.3 key, a reload), and the controls whose
//! state is a colour, for the forced-colors view.
//!
//! The gallery's switches put the query's scheme and palette on `<html>` after the page is in
//! the document; the pages that follow the person's theme (`picker`, `app`) then take what
//! `<html>` shows as the default look and put the person's choice over it, as an app does.

use aba_core::theme::{Look, Palette, Scheme, ThemeChoice};
use aba_ui::{
    ThemePicker, ThemeState, document_look, migrate_legacy_theme, provide_theme, read_theme_cookie,
    use_lang,
};
use leptos::prelude::*;

use super::{Frame, PageDef, state};

pub fn pages() -> Vec<PageDef> {
    vec![
        PageDef {
            slug: "palettes",
            title: "Palettes",
            about: "Every palette in light and dark, side by side, on the page's own blocks.",
            frame: Frame::Gallery,
            view: || palettes().into_any(),
        },
        PageDef {
            slug: "picker",
            title: "Theme picker",
            about: "The scheme and the palette a person picks, stored for every app.",
            frame: Frame::Gallery,
            view: || picker().into_any(),
        },
        PageDef {
            slug: "app",
            title: "Theme in an app",
            about: "An app's frame: the cookie over the app's default, the 0.3 key moved once.",
            frame: Frame::Bare,
            view: || app().into_any(),
        },
        PageDef {
            slug: "forced-colors",
            title: "Forced colours",
            about: "The controls whose state is a colour, for a look with forced colours.",
            frame: Frame::Gallery,
            view: || forced_colors().into_any(),
        },
    ]
}

/// Every palette times scheme: the state's name and what it shows.
const PREVIEWS: [(&str, Palette, Scheme); 10] = [
    ("aba-light", Palette::Aba, Scheme::Light),
    ("aba-dark", Palette::Aba, Scheme::Dark),
    ("ember-light", Palette::Ember, Scheme::Light),
    ("ember-dark", Palette::Ember, Scheme::Dark),
    ("ocean-light", Palette::Ocean, Scheme::Light),
    ("ocean-dark", Palette::Ocean, Scheme::Dark),
    ("plum-light", Palette::Plum, Scheme::Light),
    ("plum-dark", Palette::Plum, Scheme::Dark),
    ("contrast-light", Palette::Contrast, Scheme::Light),
    ("contrast-dark", Palette::Contrast, Scheme::Dark),
];

/// One palette in one scheme, on the blocks a page has. `data-sample` marks what the browser
/// tests measure.
fn preview(palette: Palette, scheme: Scheme) -> impl IntoView {
    let lang = use_lang();
    let name = move || {
        let t = aba_core::texts(lang.get()).themes;
        format!("{} · {}", palette.text(t), scheme.text(t))
    };
    view! {
        <div
            class="theme-preview"
            data-palette=palette.name()
            data-theme=scheme.attribute()
            data-sample="page"
        >
            <h3>{name}</h3>
            <p data-sample="text">"Body text on the page."</p>
            <p class="muted" data-sample="muted">
                "Muted text: a hint, a date."
            </p>
            <p>
                <a href="#top" data-sample="link">
                    "A link"
                </a>
            </p>
            <div class="btn-row">
                <button type="button" class="btn primary" data-sample="primary">
                    "Save"
                </button>
                <button type="button" class="btn">
                    "Cancel"
                </button>
                <button type="button" class="btn" aria-pressed="true" data-sample="pressed">
                    "Pressed"
                </button>
                <button type="button" class="btn danger" data-sample="danger">
                    "Delete"
                </button>
            </div>
            <div class="card" data-sample="card">
                <p data-sample="card-text">"Text on a card."</p>
                <p class="muted" data-sample="card-muted">
                    "Muted text on a card."
                </p>
                <label class="check-line toggle">
                    <input type="checkbox" role="switch" checked />
                    <span class="toggle-track" aria-hidden="true"></span>
                    <span>"A switch, on"</span>
                </label>
            </div>
            <p class="note" data-sample="note">
                "A warning note."
            </p>
            <div class="error-box" data-sample="error">
                <p class="error-title">"An error box."</p>
            </div>
            // 0.5.3: the status tokens an app's own rules use (--ok, --info and their tints).
            <p class="gallery-ok" data-sample="ok">
                "Good: 12 of 12 right."
            </p>
            <div class="gallery-ok-note" data-sample="ok-note">
                <p data-sample="ok-note-text">"A good note."</p>
                <p class="gallery-body" data-sample="ok-note-body">
                    "Body text in a good box."
                </p>
            </div>
            <p class="gallery-info" data-sample="info">
                "Information: 3 left."
            </p>
            <div class="gallery-info-note" data-sample="info-note">
                <p data-sample="info-note-text">"An information note."</p>
                <p class="gallery-body" data-sample="info-note-body">
                    "Body text in an information box."
                </p>
            </div>
        </div>
    }
}

fn palettes() -> impl IntoView {
    let previews = PREVIEWS
        .into_iter()
        .map(|(name, palette, scheme)| state(name, preview(palette, scheme)))
        .collect_view();
    view! {
        <p class="muted">
            "Each block carries data-palette and data-theme, so it shows that palette and scheme whatever the page's are. The token values come from one table (aba_core::tokens); every pair a person reads passes the contrast test."
        </p>
        <div class="theme-previews">{previews}</div>
    }
}

/// The person's theme on a gallery page: the cookie's choice over what `<html>` shows once the
/// gallery's switches have put the query's look there.
fn follow_the_person(state: ThemeState) {
    Effect::new(move |_| state.set_default(document_look()));
}

/// A line that says which look the page shows now.
fn now_line(state: ThemeState) -> impl IntoView {
    let lang = use_lang();
    let look = state.look_signal();
    view! {
        <p
            class="muted"
            data-look=move || {
                let look = look.get();
                format!("{}-{}", look.palette.name(), look.scheme.as_str())
            }
        >
            {move || {
                let look = look.get();
                let t = aba_core::texts(lang.get()).themes;
                format!("{}: {} · {}", t.theme, look.palette.text(t), look.scheme.text(t))
            }}
        </p>
    }
}

fn picker() -> impl IntoView {
    let live = ThemeState::from_cookie(Look::default());
    provide_context(live);
    follow_the_person(live);
    let chosen = ThemeState::new(
        Look::default(),
        ThemeChoice::new(Scheme::Dark, Palette::Ember),
    );
    let subset = ThemeState::new(
        Look::default(),
        ThemeChoice::NONE.with_palette(Palette::Contrast),
    );
    let own = ThemeState::new_own(Look::new(Scheme::Light, Palette::Plum));
    view! {
        {state(
            "live",
            view! {
                <ThemePicker />
                {now_line(live)}
            },
        )}
        {state(
            "chosen",
            view! {
                <p class="muted">"Ember and dark picked (the markup contract's fixture)."</p>
                <ThemePicker state=chosen back="/settings" />
            },
        )}
        {state(
            "own",
            view! {
                <p class="muted">
                    "The switch on: this app has a theme of its own, light and plum. In the states above it is off."
                </p>
                <ThemePicker state=own />
            },
        )}
        {state(
            "subset",
            view! {
                <p class="muted">
                    "Two schemes and two palettes, with legends of the app's own, and no switch."
                </p>
                <ThemePicker
                    state=subset
                    schemes=vec![Scheme::Light, Scheme::Dark]
                    palettes=vec![Palette::Aba, Palette::Contrast]
                    scheme_label="Light or dark"
                    palette_label="Look"
                    own_switch=false
                />
            },
        )}
    }
}

/// The 0.3 key of the gallery's "app" (a test puts a word there).
const LEGACY_KEY: &str = "gallery.theme";

fn app() -> impl IntoView {
    migrate_legacy_theme(LEGACY_KEY);
    let theme = provide_theme(Look::default());
    follow_the_person(theme);
    let lang = use_lang();
    let heading = move || aba_core::texts(lang.get()).themes.theme;
    let cookie = read_theme_cookie().map(ThemeChoice::cookie_value);
    let cookie_text = format!(
        "Cookie at start: {}",
        cookie.clone().unwrap_or_else(|| "none".into())
    );
    let cookie = cookie.unwrap_or_default();
    view! {
        <main id="main" class="main" tabindex="-1">
            <div class="page">
                <h1>{heading}</h1>
                <p class="muted">
                    "An app's frame: provide_theme puts the person's choice (the aba_theme cookie) over the app's default; aba-boot.js did the same before the first paint."
                </p>
                {state("picker", view! { <ThemePicker /> })}
                {state("now", now_line(theme))}
                {state(
                    "cookie",
                    view! {
                        <p class="muted" data-cookie=cookie>
                            {cookie_text}
                        </p>
                    },
                )}
                {state(
                    "blocks",
                    view! {
                        <div class="card">
                            <p>"Text on a card."</p>
                            <p class="muted">"Muted text on a card."</p>
                            <div class="btn-row">
                                <button type="button" class="btn primary">
                                    "Save"
                                </button>
                                <button type="button" class="btn">
                                    "Cancel"
                                </button>
                            </div>
                        </div>
                        <p class="note">"A warning note."</p>
                    },
                )}
            </div>
        </main>
    }
}

fn forced_colors() -> impl IntoView {
    let swatches = ThemeState::new(
        Look::default(),
        ThemeChoice::new(Scheme::Light, Palette::Ocean),
    );
    view! {
        <p class="muted">
            "Under forced colours (a contrast theme of the system) the browser replaces every colour; each state below stays visible through system colours."
        </p>
        {state(
            "switch",
            view! {
                <label class="check-line toggle" data-sample="switch-on">
                    <input type="checkbox" role="switch" checked />
                    <span class="toggle-track" aria-hidden="true"></span>
                    <span>"On"</span>
                </label>
                <label class="check-line toggle" data-sample="switch-off">
                    <input type="checkbox" role="switch" />
                    <span class="toggle-track" aria-hidden="true"></span>
                    <span>"Off"</span>
                </label>
            },
        )}
        {state(
            "segmented",
            view! {
                <fieldset class="segmented">
                    <legend>"A choice"</legend>
                    <div class="segmented-options">
                        <button type="button" aria-pressed="true" data-sample="pressed">
                            "Picked"
                        </button>
                        <button type="button" aria-pressed="false" data-sample="unpressed">
                            "Other"
                        </button>
                    </div>
                </fieldset>
            },
        )}
        {state(
            "tabs",
            view! {
                <div class="tabs" role="tablist" aria-label="Tabs">
                    <button type="button" role="tab" class="tab" aria-selected="true" data-sample="tab-on">
                        "Selected"
                        <span class="tab-dot on" aria-hidden="true"></span>
                    </button>
                    <button type="button" role="tab" class="tab" aria-selected="false" tabindex="-1">
                        "Other"
                        <span class="tab-dot" aria-hidden="true"></span>
                    </button>
                </div>
            },
        )}
        {state(
            "buttons",
            view! {
                <div class="btn-row">
                    <button type="button" class="btn" aria-pressed="true" data-sample="btn-pressed">
                        "Pressed"
                    </button>
                    <button type="button" class="btn" aria-pressed="false" data-sample="btn-unpressed">
                        "Not pressed"
                    </button>
                </div>
            },
        )}
        {state(
            "chips",
            view! {
                <fieldset class="chips">
                    <legend class="sr-only">"Filter"</legend>
                    <label class="chip" data-sample="chip-on">
                        <input class="chip-input" type="checkbox" name="filter" value="a" checked />
                        <span>"Checked"</span>
                    </label>
                    <label class="chip" data-sample="chip-off">
                        <input class="chip-input" type="checkbox" name="filter" value="b" />
                        <span>"Not checked"</span>
                    </label>
                </fieldset>
            },
        )}
        {state(
            "progress",
            view! {
                <div class="progress-row">
                    <span id="forced-progress" class="progress-label">
                        "Upload"
                    </span>
                    <progress class="progress" max="100" value="30" aria-labelledby="forced-progress"></progress>
                    <span class="progress-value" aria-hidden="true">
                        "30 %"
                    </span>
                </div>
            },
        )}
        {state("spinner", view! { <span class="spinner" data-sample="spinner"></span> })}
        {state("swatches", view! { <ThemePicker state=swatches back="/" /> })}
    }
}

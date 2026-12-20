//! The app's theme state: the person's choice (the `aba_theme` cookie) over the app's
//! default look, put on `<html>` (`data-theme`, `data-palette`). An app provides it once at its
//! root ([`provide_theme`]); the [`ThemePicker`](super::ThemePicker) and anything else that
//! shows or changes the theme reads it with [`use_theme`].

use aba_core::theme::{Look, Palette, Scheme, ThemeChoice};
use leptos::prelude::*;

use super::cookie::{read_theme_cookie, write_theme_cookie};
use crate::util::{in_browser, root_element};

/// Puts `look` on `<html>`: `data-theme` (removed for the system's scheme) and `data-palette`.
/// Nothing off a browser.
pub fn apply_look(look: Look) {
    if let Some(root) = root_element() {
        let _ = match look.scheme.attribute() {
            Some(value) => root.set_attribute("data-theme", value),
            None => root.remove_attribute("data-theme"),
        };
        let _ = root.set_attribute("data-palette", look.palette.name());
    }
}

/// Rewrites the page's `meta[name=theme-color]` entries to the bar colour of `look` (0.9.0), as
/// the server's pages write them: one entry without a media query for a picked scheme, a light
/// and a dark one for the system's; a missing one is added after the last, an extra one removed.
/// A page without such a meta keeps none (the app opted out). [`ThemeState`] calls it after
/// every pick, so the browser bar follows the picker without a reload; `aba-boot.js` does the
/// same for `window.abaTheme.set`. Nothing off a browser.
pub fn apply_theme_color(look: Look) {
    let Some(document) = crate::util::document_of_page() else {
        return;
    };
    let Some(head) = document.head() else {
        return;
    };
    let children = head.children();
    let mut metas = Vec::new();
    for i in 0..children.length() {
        if let Some(el) = children.item(i)
            && el.tag_name().eq_ignore_ascii_case("meta")
            && el.get_attribute("name").as_deref() == Some("theme-color")
        {
            metas.push(el);
        }
    }
    if metas.is_empty() {
        return;
    }
    let want = aba_core::tokens::theme_color_metas(look);
    for (i, (color, media)) in want.iter().enumerate() {
        if metas.len() <= i {
            let Ok(made) = document.create_element("meta") else {
                return;
            };
            let _ = made.set_attribute("name", "theme-color");
            let _ = metas[i - 1].insert_adjacent_element("afterend", &made);
            metas.push(made);
        }
        let meta = &metas[i];
        let _ = meta.set_attribute("content", color);
        let _ = match media {
            Some(media) => meta.set_attribute("media", media),
            None => meta.remove_attribute("media"),
        };
    }
    for extra in metas.iter().skip(want.len()) {
        extra.remove();
    }
}

/// The look `<html>` shows now (its `data-theme` and `data-palette`): the app's default where
/// the person picked nothing, because the boot script changes only what was picked. The default
/// look off a browser.
pub fn document_look() -> Look {
    let Some(root) = root_element() else {
        return Look::default();
    };
    Look {
        scheme: root
            .get_attribute("data-theme")
            .and_then(|s| Scheme::parse(&s))
            .unwrap_or_default(),
        palette: root
            .get_attribute("data-palette")
            .and_then(|p| Palette::parse(&p))
            .unwrap_or_default(),
    }
}

/// The theme of an app: what the person picked over the app's default. `Copy`; a context
/// ([`provide_theme`], [`use_theme`]).
#[derive(Debug, Clone, Copy)]
pub struct ThemeState {
    choice: RwSignal<ThemeChoice>,
    default: RwSignal<Look>,
    /// What the cookie held at the last read or write: a change by another app or tab is a
    /// cookie that differs from it.
    seen: StoredValue<Option<ThemeChoice>>,
}

impl ThemeState {
    /// `choice` over `default`; reads and writes nothing (a gallery or a test sets its state).
    pub fn new(default: impl Into<Look>, choice: ThemeChoice) -> ThemeState {
        ThemeState {
            choice: RwSignal::new(choice),
            default: RwSignal::new(default.into()),
            seen: StoredValue::new(None),
        }
    }

    /// The cookie's choice over `default`.
    pub fn from_cookie(default: impl Into<Look>) -> ThemeState {
        let cookie = read_theme_cookie();
        let state = ThemeState::new(default, cookie.unwrap_or_default());
        state.seen.set_value(cookie);
        state
    }

    /// What the person picked (tracked).
    pub fn choice(&self) -> ThemeChoice {
        self.choice.get()
    }

    /// The app's default look (tracked).
    pub fn default_look(&self) -> Look {
        self.default.get()
    }

    /// The look the page shows (tracked).
    pub fn look(&self) -> Look {
        self.choice.get().look(self.default.get())
    }

    /// The look the page shows, untracked.
    pub fn look_untracked(&self) -> Look {
        self.choice
            .get_untracked()
            .look(self.default.get_untracked())
    }

    /// The look as a signal.
    pub fn look_signal(&self) -> Signal<Look> {
        let state = *self;
        Signal::derive(move || state.look())
    }

    /// Changes the app's default look (what shows while the person picked nothing).
    pub fn set_default(&self, default: impl Into<Look>) {
        self.default.set(default.into());
        self.changed();
    }

    /// The person picks the parts `choice` picks: stored in the cookie (for every app), put on
    /// `<html>`, and the state follows.
    pub fn pick(&self, choice: ThemeChoice) {
        let next = self.choice.get_untracked().merged(choice);
        self.choice.set(next);
        if in_browser() {
            write_theme_cookie(next);
            self.seen.set_value(read_theme_cookie());
        }
        self.changed();
    }

    /// The person picks a scheme.
    pub fn pick_scheme(&self, scheme: Scheme) {
        self.pick(ThemeChoice::NONE.with_scheme(scheme));
    }

    /// The person picks a palette.
    pub fn pick_palette(&self, palette: Palette) {
        self.pick(ThemeChoice::NONE.with_palette(palette));
    }

    /// Puts the look on `<html>`.
    pub fn apply(&self) {
        apply_look(self.look_untracked());
    }

    /// A change at run time: the look on `<html>` and the bar colour of the page's
    /// `theme-color` metas ([`apply_theme_color`]).
    fn changed(&self) {
        self.apply();
        apply_theme_color(self.look_untracked());
    }

    /// Reads the cookie again: when another app or tab changed it, the state and `<html>`
    /// follow. A cookie the browser refused leaves the state as it is.
    pub fn refresh(&self) {
        let now = read_theme_cookie();
        if now != self.seen.get_value() {
            self.seen.set_value(now);
            if let Some(choice) = now {
                self.choice.set(choice);
                self.changed();
            }
        }
    }
}

/// The app's theme, provided once at its root (`AppFrame` does it): the cookie's choice over
/// `default` (the app's look while the person picked none: `Palette::Ember`, `Scheme::Dark` or
/// a [`Look`]), put on `<html>`. When the window gets the focus again the cookie is read again,
/// so a choice made meanwhile in another app shows here too.
pub fn provide_theme(default: impl Into<Look>) -> ThemeState {
    let state = ThemeState::from_cookie(default);
    state.apply();
    provide_context(state);
    if in_browser() {
        let focus = window_event_listener_untyped("focus", move |_| state.refresh());
        on_cleanup(move || focus.remove());
    }
    state
}

/// The provided theme; without a provider, one from the cookie over what `<html>` shows (its
/// attributes are the app's default where the person picked nothing).
pub fn use_theme() -> ThemeState {
    use_context::<ThemeState>().unwrap_or_else(|| ThemeState::from_cookie(document_look()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pick_changes_only_its_part_and_the_default_fills_the_rest() {
        let owner = Owner::new();
        owner.with(|| {
            let state = ThemeState::new(Palette::Ember, ThemeChoice::NONE);
            assert_eq!(state.look_untracked(), Look::palette(Palette::Ember));
            state.pick_scheme(Scheme::Dark);
            assert_eq!(
                state.look_untracked(),
                Look::new(Scheme::Dark, Palette::Ember)
            );
            assert_eq!(
                state.choice.get_untracked(),
                ThemeChoice::NONE.with_scheme(Scheme::Dark)
            );
            state.pick_palette(Palette::Ocean);
            assert_eq!(
                state.look_untracked(),
                Look::new(Scheme::Dark, Palette::Ocean)
            );
            state.set_default(Look::new(Scheme::Light, Palette::Plum));
            // Both parts are picked now: the default no longer shows.
            assert_eq!(
                state.look_untracked(),
                Look::new(Scheme::Dark, Palette::Ocean)
            );
            let look = state.look_signal();
            state.pick_scheme(Scheme::System);
            assert_eq!(
                look.get_untracked(),
                Look::new(Scheme::System, Palette::Ocean)
            );
        });
    }

    #[test]
    fn off_a_browser_the_theme_is_the_default_and_nothing_is_touched() {
        let owner = Owner::new();
        owner.with(|| {
            assert_eq!(document_look(), Look::default());
            let state = provide_theme(Scheme::Dark);
            assert_eq!(state.look_untracked(), Look::from(Scheme::Dark));
            let used = use_theme();
            assert_eq!(used.look_untracked(), Look::from(Scheme::Dark));
            used.refresh();
            assert_eq!(used.look_untracked(), Look::from(Scheme::Dark));
        });
        let owner = Owner::new();
        owner.with(|| assert_eq!(use_theme().look_untracked(), Look::default()));
    }
}

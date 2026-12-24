//! The app's theme state: the person's choice (this app's own theme, else the shared `aba_theme`
//! cookie) over the app's default look, put on `<html>` (`data-theme`, `data-palette`). An app
//! provides it once at its root ([`provide_theme`]); the [`ThemePicker`](super::ThemePicker) and
//! anything else that shows or changes the theme reads it with [`use_theme`].

use aba_core::theme::{Look, Palette, Scheme, StoredTheme, ThemeChoice};
use leptos::prelude::*;

use super::cookie::{read_stored_theme, write_own_theme, write_shared_theme};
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
    /// Whether this app has a theme of its own; `choice` is then that one, both parts picked.
    own: RwSignal<bool>,
    /// The choice every app shares, as this page knew it last: what shows again when the own
    /// theme goes, also in a browser that refuses cookies.
    shared: StoredValue<ThemeChoice>,
    /// What the cookies held at the last read or write (`None`: never read): a change by another
    /// app or tab is a cookie that differs from it.
    seen: StoredValue<Option<StoredTheme>>,
}

impl ThemeState {
    /// `choice` over `default`; reads and writes nothing (a gallery or a test sets its state).
    pub fn new(default: impl Into<Look>, choice: ThemeChoice) -> ThemeState {
        ThemeState {
            choice: RwSignal::new(choice),
            default: RwSignal::new(default.into()),
            own: RwSignal::new(false),
            shared: StoredValue::new(choice),
            seen: StoredValue::new(None),
        }
    }

    /// An app whose own theme is `look`, while the shared one is the kit's default; reads and
    /// writes nothing (a gallery or a test).
    pub fn new_own(look: Look) -> ThemeState {
        let state = ThemeState::new(Look::default(), look.into());
        state.own.set(true);
        state.shared.set_value(ThemeChoice::NONE);
        state
    }

    /// The choice in the cookies (this app's own theme, else the shared one) over `default`.
    pub fn from_cookie(default: impl Into<Look>) -> ThemeState {
        let stored = read_stored_theme();
        let state = ThemeState::new(default, stored.choice().unwrap_or_default());
        state.own.set(stored.is_own());
        state.shared.set_value(stored.shared.unwrap_or_default());
        state.seen.set_value(Some(stored));
        state
    }

    /// What the person picked: for this app when it has a theme of its own, else for every app
    /// (tracked).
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

    /// The person picks the parts `choice` picks: stored (for every app, or for this one alone
    /// while it has its own theme), put on `<html>`, and the state follows.
    pub fn pick(&self, choice: ThemeChoice) {
        if self.seen.get_value().is_some() {
            // Another tab of this app may have pressed the switch meanwhile.
            self.refresh();
        } else if read_stored_theme().is_own() {
            self.own.set(true);
        }
        let mut next = self.choice.get_untracked().merged(choice);
        let own = self.own.get_untracked();
        if own {
            next = next.look(self.default.get_untracked()).into();
        } else {
            self.shared.set_value(next);
        }
        self.choice.set(next);
        if in_browser() {
            if own {
                write_own_theme(Some(self.look_untracked()));
            } else {
                write_shared_theme(next);
            }
            self.seen.set_value(Some(read_stored_theme()));
        }
        self.changed();
    }

    /// Whether this app has a theme of its own (tracked).
    pub fn is_own(&self) -> bool {
        self.own.get()
    }

    /// [`ThemeState::is_own`], untracked.
    pub(crate) fn own_untracked(&self) -> bool {
        self.own.get_untracked()
    }

    /// Gives this app a theme of its own (`true`), or takes it away. On: nothing changes on the
    /// screen, the own theme starts as the look shown now, and from then on a pick changes this app
    /// only. Off: the shared theme shows at once.
    pub fn set_own(&self, own: bool) {
        if own == self.own.get_untracked() {
            return;
        }
        let look = self.look_untracked();
        self.own.set(own);
        if own {
            self.choice.set(look.into());
            write_own_theme(Some(look));
        } else {
            write_own_theme(None);
            let shared = read_stored_theme().shared;
            let shared = shared.unwrap_or_else(|| self.shared.get_value());
            self.shared.set_value(shared);
            self.choice.set(shared);
            self.changed();
        }
        if in_browser() {
            self.seen.set_value(Some(read_stored_theme()));
        }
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

    /// Reads the cookies again: when another app or tab changed them, the state and `<html>`
    /// follow. An app with its own theme follows only another tab of itself. Cookies the browser
    /// refused leave the state as it is.
    pub fn refresh(&self) {
        let now = read_stored_theme();
        let before = self.seen.get_value();
        if before == Some(now) || (before.is_none() && now == StoredTheme::default()) {
            return;
        }
        self.seen.set_value(Some(now));
        if let Some(shared) = now.shared {
            self.shared.set_value(shared);
        }
        let choice = now.choice().unwrap_or_else(|| self.shared.get_value());
        if self.own.get_untracked() != now.is_own() {
            self.own.set(now.is_own());
        }
        if self.choice.get_untracked() != choice {
            self.choice.set(choice);
            self.changed();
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
/// attributes are the app's default where the person picked nothing; an own theme names both, so
/// there the kit's default stands for the app's).
pub fn use_theme() -> ThemeState {
    use_context::<ThemeState>().unwrap_or_else(|| {
        let own = read_stored_theme().is_own();
        ThemeState::from_cookie(if own {
            Look::default()
        } else {
            document_look()
        })
    })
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
    fn an_own_theme_starts_as_the_look_shown_and_gives_the_shared_one_back() {
        let owner = Owner::new();
        owner.with(|| {
            let shared = ThemeChoice::NONE.with_scheme(Scheme::Dark);
            let state = ThemeState::new(Palette::Ember, shared);
            let shown = state.look_untracked();
            state.set_own(true);
            assert!(state.own_untracked());
            assert_eq!(state.look_untracked(), shown);
            // Both parts are its own now, also the one the person never picked.
            assert_eq!(state.choice.get_untracked(), shown.into());
            state.set_default(Palette::Aba);
            assert_eq!(state.look_untracked(), shown);
            state.pick_palette(Palette::Plum);
            assert_eq!(
                state.look_untracked(),
                Look::new(Scheme::Dark, Palette::Plum)
            );
            // Off: the shared choice, over the app's default.
            state.set_own(false);
            assert!(!state.own_untracked());
            assert_eq!(state.choice.get_untracked(), shared);
            assert_eq!(
                state.look_untracked(),
                Look::new(Scheme::Dark, Palette::Aba)
            );
            // Again to the state it has: nothing.
            state.set_own(false);
            assert_eq!(state.choice.get_untracked(), shared);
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

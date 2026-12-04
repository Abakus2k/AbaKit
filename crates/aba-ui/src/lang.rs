//! The app's language, provided once, and the widgets' built-in texts in it.
//!
//! An app calls [`provide_lang`] once, at its root, with a constant or a signal (a language
//! switch). Every widget reads its built-in texts through [`texts`] (German and English, in
//! `aba_core::texts`); a text prop the app passes overrides the built-in one. Without a provider
//! the language is [`Lang::default`]: German, as aba-kit's maud side.
//!
//! ```
//! use aba_ui::{Lang, lang, provide_lang, text_or, texts};
//! use leptos::prelude::*;
//!
//! let owner = Owner::new();
//! owner.with(|| {
//!     provide_lang(Lang::English);
//!     assert_eq!(lang(), Lang::English);
//!     assert_eq!(texts().existing.close, "Close");
//!     // A widget's label: the app's text when it passes one, else the built-in one.
//!     let label = text_or(MaybeProp::default(), |t| t.existing.close);
//!     assert_eq!(label.get_untracked(), "Close");
//!     let label = text_or("Zu".into(), |t| t.existing.close);
//!     assert_eq!(label.get_untracked(), "Zu");
//! });
//! ```
//!
//! An app's own texts use the same macro: `aba_ui::strings!` (docs/conventions.md, "Texts").

use leptos::prelude::*;

pub use aba_core::{Lang, Texts};

/// The language an app provides (context).
#[derive(Debug, Clone, Copy)]
pub struct LangContext(pub Signal<Lang>);

/// Provides the app's language to every widget below: a constant (`Lang::English`) or a signal
/// that a language switch changes. Call it once, at the app's root (`AppFrame` does it).
pub fn provide_lang(lang: impl Into<Signal<Lang>>) {
    provide_context(LangContext(lang.into()));
}

/// The provided language as a signal; a constant [`Lang::default`] (German) without a provider.
pub fn use_lang() -> Signal<Lang> {
    use_context::<LangContext>().map_or_else(|| Signal::stored(Lang::default()), |c| c.0)
}

/// The current language (tracked: read it inside a reactive closure).
pub fn lang() -> Lang {
    use_lang().get()
}

/// The built-in texts in the current language (tracked: read it inside a reactive closure).
pub fn texts() -> &'static Texts {
    aba_core::texts(lang())
}

/// A built-in text as a signal that follows the language: `text(|t| t.existing.close)`.
pub fn text(pick: fn(&'static Texts) -> &'static str) -> Signal<String> {
    let lang = use_lang();
    Signal::derive(move || pick(aba_core::texts(lang.get())).to_string())
}

/// A widget's text: the app's `own` when it passed one, else the built-in text `pick` in the
/// current language. The pattern of every text prop with a default (docs/conventions.md).
pub fn text_or(own: MaybeProp<String>, pick: fn(&'static Texts) -> &'static str) -> Signal<String> {
    let lang = use_lang();
    Signal::derive(move || {
        own.get()
            .unwrap_or_else(|| pick(aba_core::texts(lang.get())).to_string())
    })
}

/// Runs `f` in a fresh reactive owner with `lang` provided: for host tests that render a widget
/// in one language.
pub fn in_lang<T>(lang: Lang, f: impl FnOnce() -> T) -> T {
    let owner = Owner::new();
    owner.with(|| {
        provide_lang(lang);
        f()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_provider_the_language_is_german() {
        let owner = Owner::new();
        owner.with(|| {
            assert_eq!(lang(), Lang::German);
            assert_eq!(texts().existing.close, "Schließen");
            assert_eq!(
                text(|t| t.existing.retry).get_untracked(),
                "Erneut versuchen"
            );
        });
    }

    #[test]
    fn a_provided_language_and_an_own_text() {
        in_lang(Lang::English, || {
            assert_eq!(lang(), Lang::English);
            assert_eq!(text(|t| t.existing.retry).get_untracked(), "Try again");
            let own = text_or("Nochmal".into(), |t| t.existing.retry);
            assert_eq!(own.get_untracked(), "Nochmal");
        });
    }

    #[test]
    fn a_language_switch_changes_the_texts() {
        let owner = Owner::new();
        owner.with(|| {
            let switch = RwSignal::new(Lang::German);
            provide_lang(switch);
            let close = text(|t| t.existing.close);
            assert_eq!(close.get_untracked(), "Schließen");
            switch.set(Lang::English);
            assert_eq!(close.get_untracked(), "Close");
        });
    }
}

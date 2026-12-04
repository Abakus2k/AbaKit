//! The language of an app's interface and the way its texts are declared.
//!
//! - [`Lang`]: German (the default, as aba-kit has always been) or English. aba-kit re-exports it
//!   as `aba_kit::Lang` and, for the code of 0.3, as `aba_kit::Language`; aba-ui re-exports it as
//!   `aba_ui::Lang` and provides it to every widget through its language context.
//! - [`strings!`](crate::strings): one table of texts, English and German side by side. A key
//!   cannot exist in one language only (the macro makes that a compile error).
//! - [`check_entries`]: what the macro cannot check (no key twice, no empty text, the same
//!   `{placeholders}` in both languages); every table's test calls it.
//! - [`fill`] and [`plural`]: placeholders and counts.
//!
//! ```
//! mod greeting {
//!     aba_core::strings! {
//!         Greeting {
//!             hello: "Hello, {name}", "Hallo, {name}";
//!             items_one: "{n} item", "{n} Eintrag";
//!             items_other: "{n} items", "{n} Einträge";
//!         }
//!     }
//! }
//!
//! use aba_core::{Lang, fill, plural};
//!
//! let table = |lang| match lang {
//!     Lang::German => &greeting::DE,
//!     Lang::English => &greeting::EN,
//! };
//! assert_eq!(fill(table(Lang::German).hello, &[("name", "Kai")]), "Hallo, Kai");
//! let en = table(Lang::English);
//! assert_eq!(plural(2, en.items_one, en.items_other), "2 items");
//! aba_core::check_entries("greeting", greeting::ENTRIES);
//! ```

/// A language of the interface.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Lang {
    /// The default: what aba-kit has always written.
    #[default]
    German,
    English,
}

impl Lang {
    /// Both languages, German first.
    pub const ALL: [Lang; 2] = [Lang::German, Lang::English];

    /// The language tag for `<html lang>` and `lang` attributes: `de` or `en`.
    pub const fn code(self) -> &'static str {
        match self {
            Lang::German => "de",
            Lang::English => "en",
        }
    }

    /// The language's name in itself, for a language choice: `Deutsch` or `English`.
    pub const fn name(self) -> &'static str {
        match self {
            Lang::German => "Deutsch",
            Lang::English => "English",
        }
    }

    /// A language tag (`de`, `de-DE`, ` EN `, `en_GB`); `None` for any other language.
    pub fn parse(tag: &str) -> Option<Lang> {
        let primary = tag.trim().split(['-', '_']).next().unwrap_or("");
        match primary.to_ascii_lowercase().as_str() {
            "de" => Some(Lang::German),
            "en" => Some(Lang::English),
            _ => None,
        }
    }
}

/// Declares one table of texts: a struct with one `&'static str` per key, its English and German
/// constants (`EN`, `DE`) and, for the completeness test, `ENTRIES` (`(key, English, German)`).
/// One table per module: the constants are named `EN`, `DE` and `ENTRIES` in the module that
/// calls the macro.
///
/// ```
/// mod buttons {
///     aba_core::strings! {
///         /// The words of the buttons.
///         Buttons {
///             save: "Save", "Speichern";
///             cancel: "Cancel", "Abbrechen";
///         }
///     }
/// }
/// assert_eq!(buttons::DE.save, "Speichern");
/// assert_eq!(buttons::EN.cancel, "Cancel");
/// assert_eq!(buttons::ENTRIES.len(), 2);
/// ```
///
/// The pattern of two apps that had it byte-identical; they now take it from here
/// (`aba_ui::strings!`, `aba_kit::strings!` and `aba_core::strings!` are the same macro).
#[macro_export]
macro_rules! strings {
    ($(#[$meta:meta])* $name:ident { $( $(#[$kmeta:meta])* $key:ident : $en:expr , $de:expr ; )* }) => {
        $(#[$meta])*
        #[derive(Debug)]
        pub struct $name {
            $( $(#[$kmeta])* pub $key: &'static str, )*
        }

        pub const EN: $name = $name { $( $key: $en, )* };
        pub const DE: $name = $name { $( $key: $de, )* };

        /// `(key, English, German)` of every entry, for the completeness test.
        #[allow(dead_code)]
        pub const ENTRIES: &[(&str, &str, &str)] = &[ $( (stringify!($key), $en, $de), )* ];
    };
}

/// A table's entries as [`strings!`](crate::strings) writes them: `(key, English, German)`.
pub type Entries = &'static [(&'static str, &'static str, &'static str)];

/// Fills `{name}` placeholders: `fill("{n} new", &[("n", "3")])` is `"3 new"`. A placeholder
/// without a value stays as it is.
pub fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (key, value) in args {
        out = out.replace(&format!("{{{key}}}"), value);
    }
    out
}

/// The text for `n` things with `{n}` filled in: `one` for exactly 1, `other` for every other
/// count (0, 2, -1). English and German share this rule ("1 day", "0 days"; "1 Tag", "0 Tage"),
/// so the table's own pair carries the language. Fill further placeholders with [`fill`].
pub fn plural(n: i64, one: &str, other: &str) -> String {
    let template = if n == 1 { one } else { other };
    fill(template, &[("n", &n.to_string())])
}

/// The `{placeholder}` names of a text, sorted.
pub fn placeholders(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) => {
                out.push(after[..end].to_string());
                rest = &after[end + 1..];
            }
            None => break,
        }
    }
    out.sort();
    out
}

/// Panics unless the table `area` (a [`strings!`](crate::strings) table's `ENTRIES`) is
/// complete: no key twice, no empty text, the same placeholders in both languages. Every table
/// gets a test that calls it.
#[track_caller]
pub fn check_entries(area: &str, entries: &[(&str, &str, &str)]) {
    let mut keys: Vec<&str> = entries.iter().map(|entry| entry.0).collect();
    keys.sort_unstable();
    let before = keys.len();
    keys.dedup();
    assert_eq!(keys.len(), before, "{area}: a key twice");
    for (key, en, de) in entries {
        assert!(!en.trim().is_empty(), "{area}.{key}: English is empty");
        assert!(!de.trim().is_empty(), "{area}.{key}: German is empty");
        assert_eq!(
            placeholders(en),
            placeholders(de),
            "{area}.{key}: the languages use different placeholders"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod sample {
        crate::strings! {
            Sample {
                next: "Next", "Weiter";
                days_one: "{n} day to {date}", "Noch {n} Tag bis {date}";
                days_other: "{n} days to {date}", "Noch {n} Tage bis {date}";
            }
        }
    }

    #[test]
    fn german_is_the_default_and_tags_round_trip() {
        assert_eq!(Lang::default(), Lang::German);
        for lang in Lang::ALL {
            assert_eq!(Lang::parse(lang.code()), Some(lang));
        }
        assert_eq!(Lang::parse("de-DE"), Some(Lang::German));
        assert_eq!(Lang::parse(" EN "), Some(Lang::English));
        assert_eq!(Lang::parse("en_GB"), Some(Lang::English));
        assert_eq!(Lang::parse("fr"), None);
        assert_eq!(Lang::parse(""), None);
        assert_eq!(Lang::German.name(), "Deutsch");
    }

    #[test]
    fn the_macro_makes_both_tables_and_the_entries() {
        assert_eq!(sample::EN.next, "Next");
        assert_eq!(sample::DE.next, "Weiter");
        assert_eq!(sample::ENTRIES[0], ("next", "Next", "Weiter"));
        check_entries("sample", sample::ENTRIES);
    }

    #[test]
    fn fill_and_plural() {
        assert_eq!(fill("{n} of {m}", &[("n", "2"), ("m", "3")]), "2 of 3");
        assert_eq!(fill("no placeholder", &[("n", "2")]), "no placeholder");
        assert_eq!(placeholders("a {y} b {x}"), vec!["x", "y"]);
        let de = &sample::DE;
        assert_eq!(
            fill(
                &plural(1, de.days_one, de.days_other),
                &[("date", "Fr 18.12.")]
            ),
            "Noch 1 Tag bis Fr 18.12."
        );
        assert_eq!(plural(0, "{n} Tag", "{n} Tage"), "0 Tage");
        assert_eq!(plural(-1, "{n} day", "{n} days"), "-1 days");
    }

    #[test]
    #[should_panic(expected = "different placeholders")]
    fn a_placeholder_in_one_language_only_is_refused() {
        check_entries("bad", &[("k", "{n} items", "Einträge")]);
    }

    #[test]
    #[should_panic(expected = "a key twice")]
    fn a_key_twice_is_refused() {
        check_entries("bad", &[("k", "a", "b"), ("k", "c", "d")]);
    }
}

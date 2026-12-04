//! The built-in texts of every widget and flow, German and English, one table per area. A
//! widget shows its built-in text unless the app passes its own (an optional prop), so an app
//! sets its language once and passes no labels by hand.
//!
//! aba-ui reads them through its language context (`aba_ui::texts()`, reactive); aba-kit's maud
//! twins read them with the page's [`Lang`] (`aba_core::texts(lang)`), so both sides say the same.
//!
//! | File | Owner (0.4.0 wave) | Owner (0.5.0 wave, docs/conventions.md section 13) | Texts of |
//! |---|---|---|---|
//! | `existing.rs` | W1 existing widgets | fields | toasts, sheet, confirm sheet, spinner, error box, search, stepper, fields, shell |
//! | `widgets.rs` | W2 new widgets | choice | buttons, chips, progress, empty state, notice, rating, table, ... |
//! | `flows.rs` | W3 flows | flows | app frame, settings sections, confirm inline, editor, load view, message pages, ... |
//! | `maud.rs` | W4 maud twins | frozen | texts only a server-rendered page has |
//! | `themes.rs` | W5 themes | frozen | the theme picker: schemes, palettes |
//!
//! Declare a key in its area's table with [`strings!`](crate::strings):
//! `key: "English", "Deutsch";`. Placeholders are `{name}` ([`fill`](crate::fill)); counts are
//! two keys `*_one` and `*_other` ([`plural`](crate::plural)). The test below checks every table.

pub mod existing;
pub mod flows;
pub mod maud;
pub mod themes;
pub mod widgets;

use crate::Lang;

/// Every table of one language.
#[derive(Debug)]
pub struct Texts {
    pub existing: &'static existing::Existing,
    pub widgets: &'static widgets::Widgets,
    pub flows: &'static flows::Flows,
    pub maud: &'static maud::Maud,
    pub themes: &'static themes::Themes,
}

/// The English tables.
pub static EN: Texts = Texts {
    existing: &existing::EN,
    widgets: &widgets::EN,
    flows: &flows::EN,
    maud: &maud::EN,
    themes: &themes::EN,
};

/// The German tables.
pub static DE: Texts = Texts {
    existing: &existing::DE,
    widgets: &widgets::DE,
    flows: &flows::DE,
    maud: &maud::DE,
    themes: &themes::DE,
};

/// The tables of `lang`.
pub fn texts(lang: Lang) -> &'static Texts {
    match lang {
        Lang::German => &DE,
        Lang::English => &EN,
    }
}

/// Every area's entries, for the completeness test (and for an app's own test that wants to
/// list every built-in text).
pub const AREAS: [(&str, crate::lang::Entries); 5] = [
    ("existing", existing::ENTRIES),
    ("widgets", widgets::ENTRIES),
    ("flows", flows::ENTRIES),
    ("maud", maud::ENTRIES),
    ("themes", themes::ENTRIES),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_table_is_complete_in_both_languages() {
        for (area, entries) in AREAS {
            crate::check_entries(area, entries);
        }
    }

    #[test]
    fn the_language_picks_the_table() {
        assert!(std::ptr::eq(texts(Lang::German), &DE));
        assert!(std::ptr::eq(texts(Lang::English), &EN));
        assert!(std::ptr::eq(texts(Lang::default()), &DE));
    }
}

//! The built-in texts of every widget and flow, German and English, one table per area. A
//! widget shows its built-in text unless the app passes its own (an optional prop), so an app
//! sets its language once and passes no labels by hand.
//!
//! aba-ui reads them through its language context (`aba_ui::texts()`, reactive); aba-kit's maud
//! twins read them with the page's [`Lang`] (`aba_core::texts(lang)`), so both sides say the same.
//!
//! | File | Texts of |
//! |---|---|
//! | `existing.rs` | toasts, sheet, confirm sheet, spinner, error box, search, stepper, fields, shell |
//! | `widgets.rs` | buttons, chips, progress, empty state, notice, rating, table, ... |
//! | `flows.rs` | app frame, settings sections, confirm inline, editor, load view, message pages, ... |
//! | `maud.rs` | texts only a server-rendered page has |
//! | `themes.rs` | the theme picker: schemes, palettes |
//! | `charts.rs` | the charts: summary, "no values", day and month labels (0.6.0) |
//! | `data.rs` | the data widgets: Stat, FilterBar, MonthStepper, RangePresets, DayGroups (0.6.0) |
//! | `value.rs` | the value widgets: Delta, MoneyText (0.6.0) |
//! | `live.rs` | the live displays: states, trend, extremes (0.10.0) |
//! | `tools.rs` | the tools around them: scrubber, sensors, sound, screen, log, check list, QR code (0.10.0) |
//!
//! Declare a key in its area's table with [`strings!`](crate::strings):
//! `key: "English", "Deutsch";`. Placeholders are `{name}` ([`fill`](crate::fill)); counts are
//! two keys `*_one` and `*_other` ([`plural`](crate::plural)). The test below checks every table.

pub mod charts;
pub mod data;
pub mod existing;
pub mod flows;
pub mod live;
pub mod maud;
pub mod themes;
pub mod tools;
pub mod value;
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
    pub charts: &'static charts::Charts,
    pub data: &'static data::Data,
    pub value: &'static value::Value,
    pub live: &'static live::Live,
    pub tools: &'static tools::Tools,
}

/// The English tables.
pub static EN: Texts = Texts {
    existing: &existing::EN,
    widgets: &widgets::EN,
    flows: &flows::EN,
    maud: &maud::EN,
    themes: &themes::EN,
    charts: &charts::EN,
    data: &data::EN,
    value: &value::EN,
    live: &live::EN,
    tools: &tools::EN,
};

/// The German tables.
pub static DE: Texts = Texts {
    existing: &existing::DE,
    widgets: &widgets::DE,
    flows: &flows::DE,
    maud: &maud::DE,
    themes: &themes::DE,
    charts: &charts::DE,
    data: &data::DE,
    value: &value::DE,
    live: &live::DE,
    tools: &tools::DE,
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
pub const AREAS: [(&str, crate::lang::Entries); 10] = [
    ("existing", existing::ENTRIES),
    ("widgets", widgets::ENTRIES),
    ("flows", flows::ENTRIES),
    ("maud", maud::ENTRIES),
    ("themes", themes::ENTRIES),
    ("charts", charts::ENTRIES),
    ("data", data::ENTRIES),
    ("value", value::ENTRIES),
    ("live", live::ENTRIES),
    ("tools", tools::ENTRIES),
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

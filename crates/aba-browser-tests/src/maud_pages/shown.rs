//! The maud gallery's page of the 0.7.0 twins for values that show, served at `/maud/<slug>` next
//! to the pages of `maud_pages.rs`: plain chips with a highlighted set and a disclosure whose
//! count says what it counts. A page is a [`Page`](super::Page) whose body builds its states with
//! [`state`](super::state) from the [`Ctx`](super::Ctx).
//!
//! | Page | Twins (0.7.0) |
//! |---|---|
//! | `/maud/shown-values` | `Chips` with `highlighted_chip` and `highlight_label`, `Disclosure::count` with `count_label` |
//!
//! The progress bar's and the meter's maximum is a signal on the Leptos side only; a
//! server-rendered page takes its numbers once.

use aba_kit::Lang;
use aba_kit::ui::{Chips, Disclosure};
use maud::{Markup, Render, html};

use super::{Ctx, Page, state};

/// The pages, in the order the index lists them.
pub(super) const PAGES: &[Page] = &[Page {
    slug: "shown-values",
    title: "Shown values: highlighted chips, a count with words",
    about: "0.7.0: chips of two kinds in one list; a disclosure count a screen reader hears with its meaning.",
    body: shown_page,
}];

/// An app's own text for a count of active filters, in the page's language.
fn filters_text(lang: Lang, n: u32) -> &'static str {
    match (lang, n == 1) {
        (Lang::English, true) => "{n} active filter",
        (Lang::English, false) => "{n} active filters",
        (Lang::German, true) => "{n} aktiver Filter",
        (Lang::German, false) => "{n} aktive Filter",
    }
}

fn shown_page(ctx: &Ctx) -> Markup {
    let lang = ctx.lang;
    html! {
        (state("chips-highlighted", Chips::new(lang)
            .label("Muscles")
            .highlight_label("primary")
            .highlighted_chip("Chest")
            .chip("Triceps")
            .chip("Shoulders")
            .render()))
        (state("chips-highlighted-built-in", Chips::new(lang)
            .highlighted_chip("Back")
            .highlighted_chip("Biceps")
            .chip("Forearms")
            .render()))
        (state("disclosure-count-label", Disclosure::new("Filters", html! { p { "Per serving." } })
            .count(2)
            .count_label(filters_text(lang, 2))
            .render()))
        (state("disclosure-count-label-one", Disclosure::new("Filters", html! { p { "Per serving." } })
            .count(1)
            .count_label(filters_text(lang, 1))
            .render()))
    }
}

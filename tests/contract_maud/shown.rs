//! The maud twins of what 0.7.0 adds to the widgets that show values: plain chips with a
//! highlighted set and a disclosure whose count says what it counts, each against the fixture
//! its aba-ui twin matches (tests/contract/widgets/), the CSP and the stylesheet. The progress
//! bar and the meter take their numbers once on a server-rendered page, so their signal for the
//! maximum has no twin. Start with `use super::*;` to get `check`, `EN` and `maud::{Render, html}`.

use super::*;

use aba_kit::ui::{Chips, Disclosure};

/// Every fixture this file compares, as `<folder>/<name>`; `contract_maud.rs` joins it with the
/// others.
pub(super) const TESTED: &[&str] = &[
    "widgets/chips-highlighted",
    "widgets/disclosure-count-label",
];

#[test]
fn highlighted_chips_match_their_fixture() {
    check(
        "widgets/chips-highlighted",
        Chips::new(EN)
            .label("Muscles")
            .highlight_label("primary")
            .highlighted_chip("Chest")
            .chip("Triceps")
            .chip("Shoulders")
            .render(),
    );
}

#[test]
fn the_word_after_a_highlighted_chip_is_built_in_in_both_languages() {
    for (lang, word) in [
        (Lang::English, " highlighted"),
        (Lang::German, " hervorgehoben"),
    ] {
        let html = Chips::new(lang)
            .chip("Chest")
            .highlighted_chip("Triceps")
            .render()
            .into_string();
        assert!(
            html.contains(&format!(r#"Triceps<span class="sr-only">{word}</span>"#)),
            "{lang:?}: {html}"
        );
        assert_csp_clean(&html);
        assert_styled(&html, CSS, &[]);
    }
}

#[test]
fn chips_without_a_highlight_are_the_plain_chips() {
    assert_eq!(
        Chips::new(EN)
            .chip("Basil")
            .chip("Thyme")
            .render()
            .into_string(),
        chips(["Basil", "Thyme"]).into_string()
    );
}

#[test]
fn a_disclosure_with_a_count_label_matches_its_fixture() {
    check(
        "widgets/disclosure-count-label",
        Disclosure::new("Filters", html! { p { "Per serving." } })
            .count(2)
            .count_label("{n} active filters")
            .render(),
    );
}

#[test]
fn a_count_without_a_label_is_the_bare_number_and_a_label_without_a_count_is_nothing() {
    let bare = Disclosure::new("Sets", html! {})
        .count(3)
        .render()
        .into_string();
    assert!(
        bare.contains(r#"<summary>Sets<span class="badge">3</span></summary>"#),
        "{bare}"
    );
    let none = Disclosure::new("Sets", html! {})
        .count_label("{n} sets")
        .render()
        .into_string();
    assert!(
        !none.contains("badge") && !none.contains("sr-only"),
        "{none}"
    );
    let german = Disclosure::new("Filter", html! {})
        .heading(3)
        .count(1)
        .count_label("{n} aktiver Filter")
        .render()
        .into_string();
    assert!(
        german.contains(
            r#"<summary><h3>Filter</h3><span class="badge"><span aria-hidden="true">1</span><span class="sr-only">1 aktiver Filter</span></span></summary>"#
        ),
        "{german}"
    );
    // The text is escaped.
    let odd = Disclosure::new("F", html! {})
        .count(0)
        .count_label("<b>{n}</b>")
        .render()
        .into_string();
    assert!(odd.contains("&lt;b&gt;0&lt;/b&gt;"), "{odd}");
}

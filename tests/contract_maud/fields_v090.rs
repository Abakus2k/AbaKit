//! The maud twins of the fields and forms of 0.9.0 against the fixtures in tests/contract/fields/,
//! which aba-ui's own test (crates/aba-ui/tests/contract_fields.rs) compares its widgets with
//! too: `Field::color` is the twin of `ColorField`, `Field::text(..).hide_label()` that of
//! `TextField` with `hide_label`, `RadioOption::trailing` that of `RadioGroup`'s
//! `option_trailing`. The editor frame has no maud twin. Start with `use super::*;` to get
//! `check`.

use aba_kit::ui::{RadioGroup, RadioOption};
use maud::PreEscaped;

use super::*;

/// Every fixture this file compares, as `<folder>/<name>`; `contract_maud.rs` joins it with the
/// others.
pub(super) const TESTED: &[&str] = &[
    "fields/field-color",
    "fields/field-color-automatic",
    "fields/field-color-plain",
    "fields/field-text-hidden-label",
    "fields/radio-group-trailing",
];

#[test]
fn every_field_fixture_is_compared() {
    // The editor frame has no maud twin: its fixture is the Leptos twin's alone.
    let mut every: Vec<&str> = TESTED.to_vec();
    every.push("fields/editor-save-held");
    aba_contract::assert_every_fixture_tested("fields", &every);
}

#[test]
fn a_colour_field_shows_the_chosen_colour_and_offers_automatic() {
    check(
        "fields/field-color",
        Field::color("accent", "Accent colour")
            .automatic(EN)
            .value("#2F6B3A")
            .help("Used for the item's tag.")
            .render(),
    );
}

#[test]
fn without_a_colour_the_automatic_box_is_ticked_and_the_input_shows_the_fallback() {
    check(
        "fields/field-color-automatic",
        Field::color("accent", "Accent colour")
            .automatic(EN)
            .fallback("#2F6B3A")
            .render(),
    );
}

#[test]
fn a_colour_field_without_the_box_is_the_input_alone() {
    check(
        "fields/field-color-plain",
        Field::color("colour", "Colour")
            .error("Pick a colour.")
            .render(),
    );
}

#[test]
fn the_automatic_box_speaks_german_and_takes_the_apps_own_words() {
    let german = Field::color("c", "Farbe")
        .automatic(Lang::German)
        .render()
        .into_string();
    assert!(german.contains("Automatisch"), "{german}");
    let own = Field::color("c", "Colour")
        .automatic_label("From the name")
        .render()
        .into_string();
    assert!(own.contains("From the name"), "{own}");
    // A colour a colour input cannot take is the fallback, not a broken value.
    let odd = Field::color("c", "Colour")
        .value("green")
        .fallback("#ff8800")
        .render()
        .into_string();
    assert!(odd.contains(r##"value="#ff8800""##), "{odd}");
    // The builders of a colour field do nothing on another field.
    let text = Field::text("t", "T").automatic_label("x").fallback("#fff");
    assert!(!text.render().into_string().contains("color"));
}

#[test]
fn a_text_field_label_may_be_for_a_screen_reader_only() {
    check(
        "fields/field-text-hidden-label",
        Field::text("title", "Rename Tomato soup")
            .value("Tomato soup")
            .hide_label()
            .render(),
    );
}

fn play(label: &str) -> PreEscaped<String> {
    PreEscaped(format!(
        r#"<button class="icon-btn" type="button" aria-label="{label}" title="{label}">P</button>"#
    ))
}

#[test]
fn an_option_may_have_a_control_beside_its_card_outside_the_label() {
    let group = RadioGroup::new("Clip", "clip")
        .choice(RadioOption::new("a", "Bell").trailing(play("Play Bell")))
        .choice(
            RadioOption::new("b", "Chime")
                .hint("Soft")
                .trailing(play("Play Chime")),
        )
        .value("a");
    check("fields/radio-group-trailing", group.render());
    // The row form ignores it, as aba-ui's does.
    let row = RadioGroup::new("Clip", "clip")
        .row()
        .choice(RadioOption::new("a", "Bell").trailing(play("Play Bell")))
        .render()
        .into_string();
    assert!(!row.contains("radio-option"), "{row}");
    // An option without one is the card alone.
    let plain = RadioGroup::new("Clip", "clip")
        .option("a", "Bell", None)
        .render()
        .into_string();
    assert!(!plain.contains("radio-option"), "{plain}");
}

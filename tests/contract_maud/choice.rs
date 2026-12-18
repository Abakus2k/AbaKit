//! The maud twins that 0.5.0
//! adds or extends (buttons, chips, badge, star rating, radio group, progress and meter, the new icons), each against its fixture under
//! tests/contract/ (the one its aba-ui twin matches; a maud-only one in tests/contract/maud/), the
//! CSP and the stylesheet, as the tests in `contract_maud.rs` do. Start with `use super::*;` to get
//! `check`, `EN`, `aba_kit::ui::*` names imported there and `maud::{Markup, Render, html}`.

use aba_kit::ui::{Badge, ChipsLegend, ProgressTone, RadioOption};

use super::*;

/// Every fixture this file compares, as `<folder>/<name>`; `contract_maud.rs` joins it with the
/// others (the `maud/` folder must be covered completely).
pub(super) const TESTED: &[&str] = &[
    "maud/button-form-icon",
    "widgets/button-named",
    "widgets/link-button-named",
    "widgets/link-button-download",
    "widgets/chips-check-options",
    "widgets/chips-radio-options",
    "widgets/badge-title",
    "widgets/badge-breaks",
    "widgets/radio-group-row",
    "widgets/radio-group-quiet",
    "widgets/progress-warn",
    "widgets/progress-thin",
    "widgets/progress-decorative",
    "widgets/progress-announced",
    "widgets/meter-hidden-label",
];

// ---- buttons ---------------------------------------------------------------------------

#[test]
fn maud_button_form_takes_an_icon_button() {
    let up = IconButton::new(Icon::ArrowUp, "Move Mood up");
    check(
        "maud/button-form-icon",
        button_form("/fields/3/move", &[("to", "up")], up),
    );
}

#[test]
fn a_named_button_and_link_match_their_fixtures() {
    check(
        "widgets/button-named",
        Button::new("Replace")
            .aria_label("Replace Tomato soup")
            .title("Put another dish here")
            .render(),
    );
    check(
        "widgets/link-button-named",
        Button::new("Open")
            .ghost()
            .href("/goals/3")
            .aria_label("Open Run a 10k")
            .title("The goal's page")
            .render(),
    );
}

#[test]
fn a_link_button_may_save_a_file() {
    check(
        "widgets/link-button-download",
        Button::new("Save image")
            .href("/pictures/7.png")
            .download("portrait.png")
            .render(),
    );
    // a button that is no link has no download attribute
    let button = Button::new("Go").download("x.png").render().into_string();
    assert!(!button.contains("download"), "{button}");
}

// ---- chips -----------------------------------------------------------------------------

#[test]
fn chips_with_a_shown_legend_and_option_states_match_their_fixtures() {
    let html = check_chips(
        ChipsLegend::shown("Powders"),
        "powder",
        [
            ChoiceChip::new("whey", "Whey")
                .checked(true)
                .title("Milk protein"),
            ChoiceChip::new("pea", "Pea")
                .checked(true)
                .disabled(true)
                .title("Set by the variant"),
            ChoiceChip::new("oat", "Oat").class("struck"),
        ],
    )
    .into_string();
    // The app's own class has no rule in the theme.
    aba_contract::assert_fixture("widgets/chips-check-options", &html);
    assert_csp_clean(&html);
    assert_styled(&html, CSS, &["struck"]);
    check(
        "widgets/chips-radio-options",
        radio_chips(
            ChipsLegend::shown("Kind"),
            "kind",
            [
                ChoiceChip::new("note", "Note").checked(true),
                ChoiceChip::new("tip", "Tip")
                    .disabled(true)
                    .title("Only for your own recipes"),
                ChoiceChip::new("photo", "Photo"),
            ],
        ),
    );
}

// ---- badge -----------------------------------------------------------------------------

#[test]
fn a_badge_with_a_title_matches_its_fixture() {
    check(
        "widgets/badge-title",
        Badge::new("72")
            .kind(BadgeKind::Info)
            .title("Score from 0 to 100")
            .render(),
    );
}

#[test]
fn a_badge_that_may_hold_a_long_word_matches_its_fixture() {
    check(
        "widgets/badge-breaks",
        Badge::new("recipes.example.org/bread/long-name-of-a-page")
            .breaks()
            .render(),
    );
}

// ---- radio group -----------------------------------------------------------------------

#[test]
fn the_row_form_of_a_radio_group_matches_its_fixture() {
    let scale = RadioGroup::new("Mood", "mood")
        .row()
        .option("1", "1", Some("low"))
        .option("2", "2", None)
        .option("3", "3", None)
        .option("4", "4", None)
        .option("5", "5", Some("high"))
        .value("3");
    check("widgets/radio-group-row", scale.render());
}

#[test]
fn a_radio_option_with_its_own_words_a_quiet_state_and_a_class_matches_its_fixture() {
    // 0.5.2: the maud RadioOption, the same markup as aba-ui's option_spoken, option_quiet
    // and option_class.
    let sleep = RadioGroup::new("Sleep", "sleep")
        .row()
        .choice(RadioOption::new("", "–").spoken("no entry").quiet())
        .choice(RadioOption::new("1", "1").hint("low"))
        .option("2", "2", None)
        .choice(RadioOption::new("3", "3").class("marked"))
        .option("4", "4", None)
        .option("5", "5", Some("high"))
        .value("");
    let html = sleep.render().into_string();
    aba_contract::assert_fixture("widgets/radio-group-quiet", &html);
    assert_csp_clean(&html);
    // The app's own class has no rule in the theme.
    assert_styled(&html, CSS, &["marked"]);
}

// ---- progress and meter ----------------------------------------------------------------

#[test]
fn the_tones_and_the_thin_bar_match_their_fixtures() {
    check(
        "widgets/progress-warn",
        ProgressBar::new("Time")
            .value(30.0, 30.0)
            .text("Target passed")
            .tone(ProgressTone::Warn)
            .render(),
    );
    check(
        "widgets/progress-thin",
        ProgressBar::new("Time")
            .value(12.0, 30.0)
            .text("Day 12 of 30")
            .neutral()
            .thin()
            .render(),
    );
    // The shorthand and the tone are the same.
    assert_eq!(
        ProgressBar::new("x").warn().id("a").render().into_string(),
        ProgressBar::new("x")
            .tone(ProgressTone::Warn)
            .id("a")
            .render()
            .into_string()
    );
}

#[test]
fn a_decorative_an_announced_and_a_hidden_label_row_match_their_fixtures() {
    check(
        "widgets/progress-decorative",
        ProgressBar::new("Milestones")
            .value(2.0, 5.0)
            .text("2 of 5")
            .decorative()
            .render(),
    );
    check(
        "widgets/progress-announced",
        ProgressBar::new("3 of 11 done")
            .value(3.0, 11.0)
            .text("3 of 11")
            .announce()
            .render(),
    );
    check(
        "widgets/meter-hidden-label",
        Meter::new("Protein", 62.0, 0.0, 120.0)
            .text("62 g")
            .hide_label()
            .render(),
    );
}

// ---- icons ------------------------------------------------------------------------

#[test]
fn the_new_icons_are_drawn_by_the_maud_twin_as_by_aba_ui() {
    for which in [
        Icon::Camera,
        Icon::Spark,
        Icon::Microphone,
        Icon::SoundFile,
        Icon::ArrowRightToBar,
        Icon::Branch,
        Icon::Speaker,
        Icon::Pen,
        Icon::ChevronsRight,
        Icon::DotsHorizontal,
        Icon::DotsVertical,
        Icon::Bulb,
        Icon::ArrowDownToLines,
        Icon::Broom,
        Icon::RefreshCheck,
    ] {
        let html = aba_kit::ui::icon(which).into_string();
        assert_csp_clean(&html);
        assert_eq!(
            html.matches("<path d=").count(),
            which.paths().len(),
            "{which:?}: {html}"
        );
        assert!(
            html.starts_with(
                r#"<svg class="icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false">"#
            ),
            "{html}"
        );
    }
}

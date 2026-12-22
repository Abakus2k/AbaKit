//! The maud twins of the live displays of 0.10.0 against the fixtures in tests/contract/live/,
//! which aba-ui's own test (crates/aba-ui/tests/contract_live.rs) compares its widgets with too.

use aba_contract::{assert_csp_clean, assert_every_fixture_tested, assert_fixture, assert_styled};
use aba_kit::{
    Lang,
    theme::CSS,
    ui::{Direction, LiveState, Readout, ReadoutSize, readouts},
};
use maud::{Markup, Render};

const EN: Lang = Lang::English;

#[track_caller]
fn check(name: &str, markup: Markup) {
    let html = markup.into_string();
    assert_fixture(name, &html);
    assert_csp_clean(&html);
    assert_styled(&html, CSS, &[]);
}

#[test]
fn every_live_fixture_is_compared() {
    assert_every_fixture_tested(
        "live",
        &[
            "live/readout",
            "live/readout-full",
            "live/readout-stale",
            "live/readouts",
        ],
    );
}

#[test]
fn a_readout_is_a_named_group_with_a_number_and_its_unit() {
    check(
        "live/readout",
        Readout::new(EN, "Altitude", Some(123.45))
            .unit("m")
            .widest(-1000.0)
            .render(),
    );
}

#[test]
fn a_big_readout_with_everything() {
    check(
        "live/readout-full",
        Readout::new(EN, "Altitude", Some(1234.4))
            .unit("m")
            .digits(0)
            .state(LiveState::Caution)
            .trend(Direction::Up)
            .lowest(-5.0)
            .highest(1300.0)
            .size(ReadoutSize::Big)
            .render(),
    );
}

#[test]
fn a_stale_readout_says_the_pages_word() {
    check(
        "live/readout-stale",
        Readout::new(EN, "Speed", Some(12.0))
            .unit("m/s")
            .state(LiveState::Stale)
            .state_text("Stale, 12 s")
            .render(),
    );
}

#[test]
fn a_grid_of_readouts_with_a_warning_no_value_and_a_text() {
    check(
        "live/readouts",
        readouts([
            Readout::new(EN, "Battery", Some(3.1))
                .unit("V")
                .state(LiveState::Warning),
            Readout::new(EN, "Pressure", None),
            Readout::new(EN, "Mode", None).text("Standby"),
        ]),
    );
}

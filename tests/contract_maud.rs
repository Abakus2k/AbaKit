//! Owner: W4 (maud twins). Every maud twin in `aba_kit::ui` against its fixture of the markup
//! contract (tests/contract/, docs/markup-contract.md), normalised by `aba_contract`, so the maud
//! side and the Leptos side cannot drift.
//!
//! Foundation stub: the check below only proves the fixtures are readable from here.

#[test]
fn the_contract_fixtures_are_reachable() {
    assert!(aba_contract::fixture_path("maud/button-form").exists());
}

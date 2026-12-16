//! The maud value widgets (Delta, MoneyText) against their fixtures
//! `tests/contract/data/value-*.html`, as the tests in `contract_maud.rs` do. Start with
//! `use super::*;` to get `check` and `EN`.

use super::*;
use aba_kit::ui::{Better, DeltaValue, Money, Sign, delta, delta_digits, money, money_with};

/// Every fixture this file compares, as `data/value-<name>`.
pub(super) const TESTED: &[&str] = &[
    "data/value-delta-cost-down",
    "data/value-delta-down-pct",
    "data/value-delta-flat",
    "data/value-delta-german",
    "data/value-delta-money",
    "data/value-delta-up-pct",
    "data/value-money",
    "data/value-money-negative-german",
    "data/value-money-signed",
];

/// The classes of the value widgets, which the stylesheet (`57-data.css`, owner: the data
/// widgets) styles once its rules are written; until then they are a hook only. A class
/// with a rule is checked like any other.
const HOOKS: [&str; 6] = ["delta", "up", "down", "flat", "money", "neg"];

fn unstyled_hooks() -> Vec<&'static str> {
    HOOKS
        .into_iter()
        .filter(|class| !aba_contract::styled(CSS, class))
        .collect()
}

/// One rendering against its fixture, the CSP and the stylesheet.
#[track_caller]
fn check_value(name: &str, markup: maud::Markup) {
    let html = markup.into_string();
    assert_fixture(name, &html);
    assert_csp_clean(&html);
    assert_styled(&html, CSS, &unstyled_hooks());
}

#[test]
fn a_good_percent_change() {
    check_value(
        "data/value-delta-up-pct",
        delta(EN, DeltaValue::Pct(2.1), Better::Higher),
    );
}

#[test]
fn a_bad_percent_change() {
    check_value(
        "data/value-delta-down-pct",
        delta(EN, DeltaValue::Pct(-2.1), Better::Higher),
    );
}

#[test]
fn a_fall_where_lower_is_better_is_good() {
    check_value(
        "data/value-delta-cost-down",
        delta_digits(EN, DeltaValue::Abs(-3.0), Better::Lower, 0),
    );
}

#[test]
fn no_change_is_flat_and_neutral() {
    check_value(
        "data/value-delta-flat",
        delta(EN, DeltaValue::Pct(-0.04), Better::Lower),
    );
}

#[test]
fn a_change_in_money() {
    check_value(
        "data/value-delta-money",
        delta(EN, DeltaValue::Money(Money::eur(-1250)), Better::Lower),
    );
}

#[test]
fn a_change_in_german() {
    check_value(
        "data/value-delta-german",
        delta(Lang::German, DeltaValue::Pct(-2.1), Better::Higher),
    );
}

#[test]
fn an_amount_in_english() {
    check_value("data/value-money", money(EN, Money::eur(123_456)));
}

#[test]
fn a_negative_amount_in_german() {
    check_value(
        "data/value-money-negative-german",
        money(Lang::German, Money::eur(-5)),
    );
}

#[test]
fn an_amount_with_its_sign() {
    check_value(
        "data/value-money-signed",
        money_with(EN, Money::eur(250), Sign::Always),
    );
}

#[test]
fn a_missing_change_is_flat_with_a_dash() {
    let html = delta(EN, DeltaValue::Abs(f64::NAN), Better::Higher).into_string();
    assert!(html.contains(r#"class="delta flat""#), "{html}");
    assert!(
        html.contains("<span aria-hidden=\"true\">\u{2013}</span>"),
        "{html}"
    );
    assert!(html.contains(">unchanged<"), "{html}");
    assert_csp_clean(&html);
}

#[test]
fn money_never_writes_a_style_or_an_unescaped_value() {
    let html = money(EN, Money::eur(i64::MIN)).into_string();
    assert!(html.contains("neg"), "{html}");
    assert_csp_clean(&html);
    assert!(!html.contains("style="), "{html}");
}

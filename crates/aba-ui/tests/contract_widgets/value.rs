//! The markup contract of the value widgets (Delta, MoneyText): each state rendered on the host
//! and compared with its fixture `tests/contract/data/value-*.html`, as the tests in
//! `contract_widgets.rs` do. Start with `use super::*;`.

use super::*;

/// Every fixture this file compares (`data/value-<name>`).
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

/// `build` in `lang`: the HTML, which nothing inline may be in and every class of which has a
/// rule in the theme (apart from the hooks above).
fn html_in<V: IntoView + 'static>(lang: Lang, build: impl FnOnce() -> V) -> String {
    let html = in_lang(lang, || build().to_html());
    aba_contract::assert_csp_clean(&html);
    let hooks: Vec<&str> = HOOKS
        .into_iter()
        .filter(|class| !aba_contract::styled(aba_kit::theme::CSS, class))
        .collect();
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &hooks);
    html
}

/// `build` in English against the fixture `name`.
fn check_value<V: IntoView + 'static>(name: &str, build: impl FnOnce() -> V) {
    aba_contract::assert_fixture(name, &html_in(Lang::English, build));
}
#[test]
fn a_good_percent_change() {
    check_value("data/value-delta-up-pct", || {
        view! { <Delta value=DeltaValue::Pct(2.1) /> }
    });
}

#[test]
fn a_bad_percent_change() {
    check_value("data/value-delta-down-pct", || {
        view! { <Delta value=DeltaValue::Pct(-2.1) better=Better::Higher /> }
    });
}

#[test]
fn a_fall_where_lower_is_better_is_good() {
    check_value("data/value-delta-cost-down", || {
        view! { <Delta value=DeltaValue::Abs(-3.0) better=Better::Lower digits=0 /> }
    });
}

#[test]
fn no_change_is_flat_and_neutral() {
    check_value("data/value-delta-flat", || {
        view! { <Delta value=DeltaValue::Pct(-0.04) better=Better::Lower /> }
    });
}

#[test]
fn a_change_in_money() {
    check_value("data/value-delta-money", || {
        view! { <Delta value=DeltaValue::Money(Money::eur(-1250)) better=Better::Lower /> }
    });
}

#[test]
fn a_change_in_german() {
    let html = html_in(Lang::German, || {
        view! { <Delta value=DeltaValue::Pct(-2.1) /> }
    });
    aba_contract::assert_fixture("data/value-delta-german", &html);
}

#[test]
fn an_amount_in_english() {
    check_value("data/value-money", || {
        view! { <MoneyText money=Money::eur(123_456) /> }
    });
}

#[test]
fn a_negative_amount_in_german() {
    let html = html_in(Lang::German, || {
        view! { <MoneyText money=Money::eur(-5) /> }
    });
    aba_contract::assert_fixture("data/value-money-negative-german", &html);
}

#[test]
fn an_amount_with_its_sign() {
    check_value("data/value-money-signed", || {
        view! { <MoneyText money=Money::eur(250) sign=Sign::Always /> }
    });
}

#[test]
fn the_apps_class_goes_after_the_widgets_own() {
    let html = html_in(Lang::English, || {
        view! { <MoneyText money=Money::eur(-250) class="muted" /> }
    });
    assert!(html.contains(r#"class="money neg muted""#), "{html}");
}

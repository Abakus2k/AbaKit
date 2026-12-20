//! The maud twins that 0.5.0
//! adds or extends (form fields (aba-ui form.rs and the maud Field), the page class, the toasts' top offset, the theme middleware for maud pages), each against its fixture under
//! tests/contract/ (the one its aba-ui twin matches; a maud-only one in tests/contract/maud/), the
//! CSP and the stylesheet, as the tests in `contract_maud.rs` do. Start with `use super::*;` to get
//! `check`, `EN`, `aba_kit::ui::*` names imported there and `maud::{Markup, Render, html}`.

use super::*;
use aba_kit::ui::{NumberWidth, toasts_top};

#[test]
fn a_date_field_takes_its_earliest_and_latest_day() {
    let field = Field::text("pause", "Pause until")
        .input_type("date")
        .value("2026-03-14")
        .min("2026-03-01")
        .max("2026-12-31")
        .help("At most until the end of the year.");
    check("existing/field-date-range", field.render());
}

#[test]
fn a_text_field_takes_a_limit_a_keyboard_and_the_focus() {
    let field = Field::text("code", "Code")
        .value("12")
        .maxlength(6)
        .inputmode("numeric")
        .enterkeyhint("go")
        .autofocus();
    check("existing/field-text-keyboard", field.render());
}

#[test]
fn a_text_area_takes_a_keyboard_and_an_enter_key_label() {
    let field = Field::textarea("message", "Message")
        .value("Hello")
        .inputmode("text")
        .enterkeyhint("send");
    check("existing/field-textarea-keyboard", field.render());
}

#[test]
fn a_field_may_let_the_browser_check_a_required_value() {
    let field = Field::text("name", "Name").value("Ada").native_required();
    check("existing/field-text-native-required", field.render());
}

#[test]
fn a_select_takes_option_groups() {
    let field = Field::select("voice", "Voice", [("auto", "Automatic")])
        .group("Stock", [("alto", "Alto"), ("tenor", "Tenor")])
        .group("Own", [("mine", "Mine")])
        .value("tenor");
    check("existing/field-select-groups", field.render());
}

#[test]
fn a_select_label_may_be_for_a_screen_reader_only() {
    let field = Field::select("result", "Result", [("ok", "Worked"), ("no", "Failed")])
        .value("ok")
        .hide_label();
    check("existing/field-select-hidden-label", field.render());
}

#[test]
fn a_checkbox_label_may_hold_markup() {
    let field = Field::checkbox("point", "H2O boils at 100 °C")
        .label_markup(html! { "H" sub { "2" } "O boils at 100 °C" })
        .native_required()
        .error("Tick the point first.");
    check("existing/field-checkbox-label-view", field.render());
}

#[test]
fn a_label_takes_a_control_beside_it() {
    let remove = html! { button class="btn danger-text" type="button" { span { "Remove" } } };
    let field = Field::text("step", "Step 2")
        .value("Fry the onions")
        .label_aside(remove);
    check("existing/field-label-aside", field.render());
}

#[test]
fn a_number_field_takes_a_step_a_range_and_shows_the_range() {
    let field = Field::number("weight", "Weight")
        .unit("kg")
        .value("72,5")
        .step(0.25)
        .min("0")
        .max("500")
        .range_hint(aba_kit::Lang::English);
    check("existing/field-number-step", field.render());
}

#[test]
fn a_number_field_may_be_narrow_or_medium() {
    let field = Field::number("duration", "Duration")
        .unit("min")
        .value("20")
        .width(NumberWidth::Narrow);
    check("existing/field-number-width", field.render());
    let medium = Field::number("tokens", "Tokens")
        .width(NumberWidth::Medium)
        .render()
        .into_string();
    assert!(medium.contains(r#"class="input w-medium""#), "{medium}");
    let full = Field::number("tokens", "Tokens").render().into_string();
    assert!(
        full.contains(r#"class="input""#) && !full.contains("w-"),
        "{full}"
    );
}

#[test]
fn a_file_field_is_a_native_input_in_the_frame() {
    let field = Field::file("savefile", "Save file")
        .accept(".json,application/json")
        .native_required()
        .help("The file the app exported.");
    check("maud/field-file", field.render());
}

#[test]
fn the_toast_area_may_sit_at_the_top() {
    check("maud/toast-flash-top", toasts_top(&[Toast::info("Saved.")]));
}

/// Every fixture this file compares, as `<folder>/<name>`; `contract_maud.rs` joins it with the
/// others (the `maud/` folder must be covered completely).
pub(super) const TESTED: &[&str] = &[
    "existing/field-date-range",
    "existing/field-number-step",
    "existing/field-number-width",
    "existing/field-text-keyboard",
    "existing/field-textarea-keyboard",
    "existing/field-text-native-required",
    "existing/field-select-groups",
    "existing/field-select-hidden-label",
    "existing/field-checkbox-label-view",
    "existing/field-label-aside",
    "maud/field-file",
    "maud/toast-flash-top",
];

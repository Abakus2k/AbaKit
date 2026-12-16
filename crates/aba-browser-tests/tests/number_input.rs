//! 0.7.0: a number field with a step or a range steps with the arrow keys, and a stepper snaps to
//! a grid. Both twins are driven: the Leptos `NumberField` on the gallery's fields page, and the
//! maud `Field::number(..).step(..)` on `/maud/number-steps`, whose keys come from
//! `/aba/aba-number.js`. ArrowUp and ArrowDown change the number by one step, Shift by ten, the
//! result is kept within the range and written in the separator the person typed (the page's
//! language when none was typed). Each test fails without its feature.

use aba_browser_tests::{Session, View, js_string};

/// The value of an input.
fn value(s: &Session, selector: &str) -> String {
    s.eval(&format!(
        "document.querySelector({}).value",
        js_string(selector)
    ))
}

/// Waits until the input's value is `want` (a key writes through a signal or an event).
fn expect_value(s: &Session, selector: &str, want: &str) {
    s.wait_until(
        &format!(
            "document.querySelector({}).value === {}",
            js_string(selector),
            js_string(want)
        ),
        3_000,
    );
    assert_eq!(value(s, selector), want, "{selector}");
}

/// Types `text` over whatever the field holds.
fn type_over(s: &Session, selector: &str, text: &str) {
    s.focus(selector);
    s.press("Control+a");
    if text.is_empty() {
        s.press("Backspace");
    } else {
        s.type_text(text);
    }
}

/// The checks both twins share, on the field `plates` (step 2.5, range 0 to 300, unit kg), a
/// comma field `ratio` (step 0.25, from 0) and a whole-number field `rounds` (range 1 to 12).
/// `en` says the page is English (a point for a field with nothing typed), else German.
fn drive(s: &Session, plates: &str, ratio: &str, rounds: &str, en: bool) {
    // One step, ten steps with Shift, and back; the number is as the person typed it.
    s.focus(plates);
    s.press("ArrowUp");
    expect_value(s, plates, if en { "22.5" } else { "22,5" });
    s.press("Shift+ArrowUp");
    expect_value(s, plates, if en { "47.5" } else { "47,5" });
    s.press("ArrowDown");
    expect_value(s, plates, "45");
    s.press("Shift+ArrowDown");
    expect_value(s, plates, "20");
    // The range keeps it: the top, and the bottom (a step cannot go past).
    type_over(s, plates, "299");
    s.press("ArrowUp");
    expect_value(s, plates, "300");
    s.press("ArrowUp");
    s.press("Shift+ArrowUp");
    expect_value(s, plates, "300");
    type_over(s, plates, "1");
    s.press("ArrowDown");
    expect_value(s, plates, "0");
    s.press("Shift+ArrowDown");
    expect_value(s, plates, "0");
    // A number outside the range comes back into it.
    type_over(s, plates, "900");
    s.press("ArrowDown");
    expect_value(s, plates, "300");

    // The comma that was typed stays a comma, and the typed decimals stay.
    s.focus(ratio);
    expect_value(s, ratio, "2,5");
    s.press("ArrowUp");
    expect_value(s, ratio, "2,75");
    s.press("ArrowDown");
    s.press("ArrowDown");
    expect_value(s, ratio, "2,25");
    type_over(s, ratio, "3.5");
    s.press("ArrowUp");
    expect_value(s, ratio, "3.75");
    type_over(s, ratio, "0,1");
    s.press("ArrowDown");
    expect_value(s, ratio, "0");

    // A range alone steps by one; an empty field starts from the lowest value it may have.
    type_over(s, rounds, "3");
    s.press("ArrowUp");
    expect_value(s, rounds, "4");
    s.press("Shift+ArrowUp");
    expect_value(s, rounds, "12");
    type_over(s, rounds, "");
    s.press("ArrowUp");
    expect_value(s, rounds, "1");
    s.press("ArrowDown");
    expect_value(s, rounds, "1");

    // The field says it is a number that steps, and what the range is.
    assert_eq!(s.attr(plates, "role").as_deref(), Some("spinbutton"));
    assert_eq!(s.attr(plates, "aria-valuemin").as_deref(), Some("0"));
    assert_eq!(s.attr(plates, "aria-valuemax").as_deref(), Some("300"));
    s.assert_clean();
}

#[test]
fn the_leptos_number_field_steps_with_the_arrow_keys() {
    let mut s = Session::new();
    s.open("/existing/fields", View::phone().lang("en"));
    drive(&s, "#plates-field", "#ratio-field", "#rounds-field", true);
    // The app's bind got every value, and on_change ran for each key that changed the number.
    expect_value(&s, "#plates-field", "300");
    assert_eq!(s.text("#plates-value"), "300");
    assert_eq!(s.text("#ratio-value"), "0");
    assert_eq!(s.text("#rounds-changes"), "3");
    // The range shows in the help line, the app's own help stays.
    assert_eq!(
        s.text("[data-state='number-step'] .hint"),
        "Between 0 and 300."
    );
    assert_eq!(
        s.text("[data-state='number-step-whole'] .hint"),
        "Between 1 and 12."
    );
    assert_eq!(
        s.text("[data-state='number-step-comma'] .hint"),
        "Steps of a quarter."
    );
    s.screenshot("number-step");
}

#[test]
fn the_leptos_number_field_writes_the_pages_separator_when_none_was_typed() {
    let mut s = Session::new();
    s.open("/existing/fields", View::phone().lang("de"));
    s.focus("#plates-field");
    s.press("ArrowUp");
    expect_value(&s, "#plates-field", "22,5");
    assert_eq!(
        s.text("[data-state='number-step'] .hint"),
        "Zwischen 0 und 300."
    );
    s.assert_clean();
}

#[test]
fn a_number_field_without_a_step_or_a_range_keeps_its_arrow_keys() {
    let mut s = Session::new();
    s.open("/existing/fields", View::phone().lang("en"));
    s.focus("#servings-field");
    s.type_text("5");
    s.press("ArrowUp");
    s.sleep_ms(200);
    assert_eq!(value(&s, "#servings-field"), "5");
    assert_eq!(s.attr("#servings-field", "role"), None);
    s.assert_clean();
}

#[test]
fn a_stepper_with_a_grid_lands_on_it() {
    let mut s = Session::new();
    s.open("/existing/stepper", View::phone().lang("en"));
    let state = "[data-state='stepper-grid']";
    let output = format!("{state} output");
    assert_eq!(s.text(&output), "21.3 kg");
    // 21.3 + 2.5 is 23.8: the nearest quarter is 23.75.
    s.click(&format!("{state} .icon-btn[aria-label='Increase']"));
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.trim() === '23.75 kg'",
            js_string(&output)
        ),
        3_000,
    );
    // 23.75 - 2.5 is 21.25, on the grid already.
    s.click(&format!("{state} .icon-btn[aria-label='Decrease']"));
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.trim() === '21.25 kg'",
            js_string(&output)
        ),
        3_000,
    );
    s.assert_clean();
}

#[test]
fn the_maud_number_field_steps_with_the_arrow_keys() {
    let mut s = Session::new();
    s.open_page("/maud/number-steps", View::phone().lang("en"));
    drive(&s, "#m-plates", "#m-ratio", "#m-rounds", true);
    assert_eq!(
        s.text("[data-state='number-step'] .hint"),
        "Between 0 and 300."
    );
    assert_eq!(
        s.text("[data-state='number-step-whole'] .hint"),
        "Between 1 and 12."
    );
    s.screenshot("maud-number-step");
}

#[test]
fn the_maud_number_field_writes_the_pages_separator_when_none_was_typed() {
    let mut s = Session::new();
    s.open_page("/maud/number-steps", View::phone().lang("de"));
    s.focus("#m-plates");
    s.press("ArrowUp");
    expect_value(&s, "#m-plates", "22,5");
    assert_eq!(
        s.text("[data-state='number-step'] .hint"),
        "Zwischen 0 und 300."
    );
    s.assert_clean();
}

#[test]
fn the_maud_number_field_fires_input_and_change_and_ignores_other_keys() {
    let mut s = Session::new();
    s.open_page("/maud/number-steps", View::phone().lang("en"));
    s.eval::<serde_json::Value>(
        "(() => { window.__events = []; const f = document.querySelector('#m-plates'); \
         ['input', 'change'].forEach(n => f.addEventListener(n, () => window.__events.push(n))); })()",
    );
    s.focus("#m-plates");
    s.press("ArrowUp");
    expect_value(&s, "#m-plates", "22.5");
    let events: String = s.eval("window.__events.join(',')");
    assert_eq!(events, "input,change");
    // Control and the other letters are the field's own.
    s.press("Control+ArrowUp");
    s.sleep_ms(150);
    assert_eq!(value(&s, "#m-plates"), "22.5");
    // A field without a step or a range is a plain text field.
    s.focus("#m-plain");
    s.press("ArrowUp");
    s.sleep_ms(150);
    assert_eq!(value(&s, "#m-plain"), "7");
    assert_eq!(s.attr("#m-plain", "role"), None);
    s.assert_clean();
}

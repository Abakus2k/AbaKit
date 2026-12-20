//! 0.9.0: fields and forms in headless Chrome under the production CSP. The colour field (the
//! Leptos twin at `/existing/color-field`, the maud twin at `/maud/fields-v090`), the text field
//! whose label only a screen reader reads and that cancels on Escape without closing a sheet
//! around it (`/existing/text-escape`), the radio group with a control beside each option
//! (`/widgets/radio-trailing`), the editor whose Save is held with a reason and whose leave guard
//! a Cancel of the app's own asks (`/flows/editor-save-held`), and the paged sheet's opening
//! focus (`/flows/sheet-pager`).

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const COLOR: &str = "/existing/color-field";
const ESCAPE: &str = "/existing/text-escape";
const RADIO: &str = "/widgets/radio-trailing";
const EDITOR: &str = "/flows/editor-save-held";
const PAGER: &str = "/flows/sheet-pager";
const MAUD: &str = "/maud/fields-v090";

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// `(width, height)` of the first element at `selector`.
fn size_of(s: &Session, selector: &str) -> (f64, f64) {
    let r: Vec<f64> = s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); return [r.width, r.height]; }})()",
        js_string(selector)
    ));
    (r[0], r[1])
}

/// Sets the colour input at `selector` to `value` as a picker does (`input` and `change`).
fn pick(s: &Session, selector: &str, value: &str) {
    assert!(s.eval::<bool>(&format!(
        "(() => {{ const i = document.querySelector({}); i.value = {}; \
         i.dispatchEvent(new Event('input', {{ bubbles: true }})); \
         i.dispatchEvent(new Event('change', {{ bubbles: true }})); return true; }})()",
        js_string(selector),
        js_string(value)
    )));
}

fn value_of(s: &Session, selector: &str) -> String {
    s.eval(&format!(
        "document.querySelector({}).value",
        js_string(selector)
    ))
}

fn checked(s: &Session, selector: &str) -> bool {
    s.eval(&format!(
        "document.querySelector({}).checked",
        js_string(selector)
    ))
}

fn active_id(s: &Session) -> String {
    s.eval("document.activeElement ? document.activeElement.id : ''")
}

// ---- the pages are clean ---------------------------------------------------------------------

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for path in [COLOR, RADIO, EDITOR] {
        s.check_page(path);
    }
    s.check_page(ESCAPE);
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("fields-v090-{}", view.slug()));
    }
}

// ---- the colour field ------------------------------------------------------------------------

#[test]
fn a_colour_field_is_a_named_44_px_input_with_an_automatic_box() {
    for twin in [COLOR, MAUD] {
        let mut s = Session::new();
        if twin == COLOR {
            s.open(twin, EN);
        } else {
            s.open_page(twin, EN);
        }
        let input = at("color-chosen", "input[type=color]");
        let name = s.ax_of(&input);
        assert_eq!(name.name, "Accent colour", "{twin}");
        let (w, h) = size_of(&s, &input);
        assert!(w >= 44.0 && h >= 44.0, "{twin}: the input is {w} x {h}");
        // The browser's own picker is the control: its value is the chosen colour.
        assert_eq!(value_of(&s, &input), "#2f6b3a", "{twin}");
        let auto = at("color-chosen", "input[type=checkbox]");
        let box_ = s.ax_of(&auto);
        assert_eq!(
            (box_.role.as_str(), box_.name.as_str()),
            ("checkbox", "Automatic")
        );
        assert!(!checked(&s, &auto), "{twin}: a colour is chosen");
        let (_, h) = size_of(&s, &at("color-chosen", ".color-auto"));
        assert!(h >= 44.0, "{twin}: the box's line is {h} px high");
        // Help line names the colour input.
        assert_eq!(
            s.ax_of(&input).description,
            "Used for the item's tag.",
            "{twin}"
        );
        // The unchosen one shows the fallback with the box ticked.
        let tag = at("color-automatic", "input[type=color]");
        assert_eq!(value_of(&s, &tag), "#b4532a", "{twin}");
        assert!(checked(&s, &at("color-automatic", "input[type=checkbox]")));
        // A field with an error is marked invalid.
        let plain = at("color-plain-error", "input[type=color]");
        assert_eq!(s.ax_of(&plain).prop("invalid"), "true", "{twin}");
        s.assert_no_overflow();
        s.assert_clean();
    }
}

#[test]
fn picking_a_colour_unticks_automatic_and_ticking_it_goes_back() {
    let mut s = Session::new();
    s.open(COLOR, EN);
    let input = "#color-auto";
    let auto = "#color-auto-auto";
    let readout = at("color-automatic", "[data-value]");
    assert_eq!(s.attr(&readout, "data-value").as_deref(), Some("automatic"));
    assert!(checked(&s, auto));
    // Picking sets the colour (lower case, six digits) and unticks the box.
    pick(&s, input, "#00AAFF");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.value === '#00aaff'",
            js_string(&readout)
        ),
        2000,
    );
    assert!(!checked(&s, auto));
    // Ticking hands the colour back to the app; the input shows the fallback again.
    s.click(auto);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.value === 'automatic'",
            js_string(&readout)
        ),
        2000,
    );
    assert!(checked(&s, auto));
    assert_eq!(value_of(&s, input), "#b4532a");
    // Unticking gives back the colour picked last, not the fallback.
    s.click(auto);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.value === '#00aaff'",
            js_string(&readout)
        ),
        2000,
    );
    assert_eq!(value_of(&s, input), "#00aaff");
    // By keyboard: the box takes Space.
    s.focus(auto);
    s.press(" ");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.value === 'automatic'",
            js_string(&readout)
        ),
        2000,
    );
    s.assert_clean();
}

#[test]
fn a_colour_the_app_sets_after_the_mount_is_given_back_when_automatic_is_unticked() {
    let mut s = Session::new();
    s.open(COLOR, EN);
    let auto = "#color-late-auto";
    let readout = at("color-loaded-late", "[data-value]");
    assert_eq!(value_of(&s, "#color-late"), "#111111");
    // The app loads the stored colour after the field is on the page.
    s.click("#color-late-load");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.value === '#aa5500'",
            js_string(&readout)
        ),
        2000,
    );
    // Tick and untick: the loaded colour comes back, not the first one and not the fallback.
    s.click(auto);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.value === 'automatic'",
            js_string(&readout)
        ),
        2000,
    );
    s.click(auto);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.value === '#aa5500'",
            js_string(&readout)
        ),
        2000,
    );
    assert_eq!(value_of(&s, "#color-late"), "#aa5500");
}

#[test]
fn the_automatic_box_speaks_german_and_a_long_label_wraps_inside_the_phone() {
    let mut s = Session::new();
    s.open(COLOR, View::small_phone().lang("de"));
    assert_eq!(
        s.ax_of(&at("color-chosen", "input[type=checkbox]")).name,
        "Automatisch"
    );
    // The app's own words, long, and a long label: nothing sticks out at 320 px.
    assert_eq!(
        s.ax_of(&at("color-own-words", "input[type=checkbox]")).name,
        "Derive it from the name of the label"
    );
    s.assert_no_overflow();
    s.assert_clean();
    s.screenshot("color-field-320-de");
}

#[test]
fn the_maud_colour_field_posts_the_colour_and_the_automatic_box_under_two_names() {
    let mut s = Session::new();
    s.open_page(MAUD, EN);
    assert_eq!(
        s.attr(&at("color-chosen", "input[type=color]"), "name")
            .as_deref(),
        Some("accent")
    );
    assert_eq!(
        s.attr(&at("color-chosen", "input[type=checkbox]"), "name")
            .as_deref(),
        Some("accent_auto")
    );
    // No script: the page loads none for the field, and the colour input keeps its colour.
    let html = s.outer_html(&at("color-chosen", ".color-row"));
    assert!(!html.contains("<script"), "{html}");
    s.assert_clean();
}

// ---- the text field: a hidden label and Escape -----------------------------------------------

#[test]
fn a_hidden_label_still_names_the_field_and_takes_no_room() {
    for twin in [ESCAPE, MAUD] {
        let mut s = Session::new();
        if twin == ESCAPE {
            s.open(twin, EN);
        } else {
            s.open_page(twin, EN);
        }
        let state = if twin == ESCAPE {
            "rename-row"
        } else {
            "text-hidden-label"
        };
        let input = at(state, "input[type=text]");
        assert_eq!(s.ax_of(&input).name, "Rename Tomato soup", "{twin}");
        // The label is for a screen reader only: 1 px, clipped, not a line of its own.
        let (w, h) = size_of(&s, &at(state, "label.field.sr-only"));
        assert!(w <= 1.0 && h <= 1.0, "{twin}: the label is {w} x {h}");
        let (_, field) = size_of(&s, &input);
        assert!(field >= 44.0, "{twin}: the field is {field} px high");
        s.assert_clean();
    }
}

#[test]
fn escape_in_a_field_with_on_escape_is_the_fields_and_closes_no_sheet() {
    let mut s = Session::new();
    s.open(ESCAPE, EN);
    // In a row: Escape cancels (the app resets the text), Enter saves.
    let row = at("rename-row", "input[type=text]");
    let readout = at("rename-row", "[data-escapes]");
    s.focus(&row);
    s.press("End");
    s.type_text(" with basil");
    assert_eq!(value_of(&s, &row), "Tomato soup with basil");
    s.press("Escape");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.escapes === '1'",
            js_string(&readout)
        ),
        2000,
    );
    assert_eq!(value_of(&s, &row), "Tomato soup");
    s.press("Enter");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.saves === '1'",
            js_string(&readout)
        ),
        2000,
    );
    // Inside a sheet: the sheet stays open, the field keeps the focus.
    s.click("[data-open=rename]");
    s.wait_for("dialog.sheet[open]", 2000);
    s.wait_until("document.activeElement.id === 'sheet-rename'", 2000);
    s.type_text(" and salt");
    s.press("Escape");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.escapes === '2'",
            js_string(&readout)
        ),
        2000,
    );
    s.sleep_ms(200);
    assert!(
        s.exists("dialog.sheet[open]"),
        "Escape in the field closed the sheet"
    );
    assert_eq!(active_id(&s), "sheet-rename");
    assert_eq!(value_of(&s, "#sheet-rename"), "Tomato soup");
    // The sheet's own close button, and Escape outside any field, still close it.
    s.focus("dialog.sheet[open] .sheet-head .icon-btn");
    s.press("Escape");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    s.assert_clean();
}

#[test]
fn escape_in_a_field_without_on_escape_closes_the_sheet_as_before() {
    let mut s = Session::new();
    s.open(ESCAPE, EN);
    s.click("[data-open=plain]");
    s.wait_for("dialog.sheet[open]", 2000);
    s.wait_until("document.activeElement.id === 'sheet-plain'", 2000);
    s.press("Escape");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    s.assert_clean();
}

// ---- the radio group with a control beside each option ---------------------------------------

#[test]
fn a_control_beside_an_option_is_its_own_tap_and_the_card_still_chooses() {
    let mut s = Session::new();
    s.open(RADIO, EN);
    let state = "radio-trailing";
    let readout = at(state, "[data-chosen]");
    let chosen = |s: &Session| s.attr(&readout, "data-chosen").unwrap_or_default();
    let played = |s: &Session| s.attr(&readout, "data-played").unwrap_or_default();
    assert_eq!((chosen(&s), played(&s)), ("bell".into(), "".into()));
    // The play button of the second option plays it and does not choose it.
    let play_chime = at(state, "button[aria-label='Play chime']");
    assert_eq!(s.ax_of(&play_chime).role, "button");
    s.click(&play_chime);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.played === 'chime'",
            js_string(&readout)
        ),
        2000,
    );
    assert_eq!(chosen(&s), "bell", "the control pressed the option");
    // A tap on the card's text chooses it and plays nothing more.
    s.click(&at(state, ".radio-option:nth-of-type(2) .radio-card-title"));
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.chosen === 'chime'",
            js_string(&readout)
        ),
        2000,
    );
    s.click(&at(state, "button[aria-label='Play bell']"));
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.played === 'bell'",
            js_string(&readout)
        ),
        2000,
    );
    assert_eq!(chosen(&s), "chime");
    // The control sits outside the label, at least 44 px, and beside the card.
    assert!(
        !s.exists(&at(state, ".radio-card button")),
        "a control inside the label would press the option too"
    );
    let (w, h) = size_of(&s, &play_chime);
    assert!(w >= 44.0 && h >= 44.0, "the control is {w} x {h}");
    assert!(s.eval::<bool>(&format!(
        "(() => {{ const c = document.querySelector({}).getBoundingClientRect(); \
         const b = document.querySelector({}).getBoundingClientRect(); \
         return b.left >= c.right - 1 && Math.abs((b.top + b.bottom) / 2 - (c.top + c.bottom) / 2) < 30; }})()",
        js_string(&at(state, ".radio-option:nth-of-type(2) .radio-card")),
        js_string(&play_chime)
    )));
    // Keys: the group's arrow keys choose, Tab leaves the radio for the control beside it.
    s.focus(&at(state, "input[type=radio][value=chime]"));
    s.press("ArrowUp");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.chosen === 'bell'",
            js_string(&readout)
        ),
        2000,
    );
    s.press("Tab");
    assert_eq!(s.focused().label, "Play bell");
    // The long option wraps inside 320 px with its control beside it.
    s.open(RADIO, View::small_phone().lang("en"));
    s.assert_no_overflow();
    s.screenshot("radio-trailing-320-en");
    s.assert_clean();
}

#[test]
fn a_group_without_the_control_is_the_cards_as_before() {
    let mut s = Session::new();
    s.open(RADIO, EN);
    assert!(!s.exists(&at("radio-without", ".radio-option")));
    assert_eq!(s.count(&at("radio-without", ".radio-card")), 3);
    let mut m = Session::new();
    m.open_page(MAUD, EN);
    assert_eq!(m.count(&at("radio-trailing", ".radio-option")), 3);
    assert_eq!(
        m.count(&at("radio-trailing", ".radio-option .radio-card")),
        3
    );
    assert_eq!(
        m.count(&at("radio-trailing", ".radio-card button")),
        0,
        "the control is outside the label"
    );
    m.assert_no_overflow();
}

// ---- the editor whose Save is held -----------------------------------------------------------

#[test]
fn save_is_held_with_a_reason_and_goes_through_when_the_check_passes() {
    let mut s = Session::new();
    s.open(EDITOR, EN);
    let state = "editor-save-held";
    let readout = at(state, "[data-saves]");
    let saves = |s: &Session| s.attr(&readout, "data-saves").unwrap_or_default();
    // Clean: no bar. A change shows it.
    assert!(!s.exists(".discard-bar"));
    s.focus("#held-name");
    s.type_text(" with basil");
    s.wait_for(".discard-bar", 2000);
    let save = ".discard-bar button[type=submit]";
    assert_eq!(s.attr(save, "aria-disabled"), None, "the check passes");
    assert!(!s.exists(".discard-bar .discard-hold"));
    // The check fails: Save is held, with the reason as a status line that names the button.
    s.click("#held-check");
    s.wait_until(
        "document.querySelector('.discard-bar button[type=submit]').getAttribute('aria-disabled') === 'true'",
        2000,
    );
    assert_eq!(
        s.text(".discard-bar .discard-hold"),
        "Checking the text ..."
    );
    assert_eq!(
        s.attr(".discard-bar .discard-hold", "role").as_deref(),
        Some("status")
    );
    let node = s.ax_of(save);
    assert_eq!(node.name, "Save");
    assert_eq!(node.description, "Checking the text ...");
    // The button stays reachable with the keyboard (it is not `disabled`) and does nothing.
    assert_eq!(s.attr(save, "disabled"), None);
    s.focus(save);
    assert_eq!(s.focused().text, "Save");
    s.press("Enter");
    s.click(save);
    // Enter in the field is an implicit submit of the same form: held too.
    s.focus("#held-name");
    s.press("Enter");
    s.sleep_ms(200);
    assert_eq!(saves(&s), "0", "a held Save saved");
    s.screenshot("editor-save-held-390-en");
    // The check passes: Save works, the bar goes.
    s.click("#held-check");
    s.wait_until(
        "!document.querySelector('.discard-bar button[type=submit]').hasAttribute('aria-disabled')",
        2000,
    );
    assert!(!s.exists(".discard-bar .discard-hold"));
    s.click(save);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.saves === '1'",
            js_string(&readout)
        ),
        2000,
    );
    s.wait_until("!document.querySelector('.discard-bar')", 2000);
    s.assert_no_overflow();
    s.assert_clean();
}

#[test]
fn a_cancel_of_the_apps_own_asks_the_same_question_as_the_bar() {
    let mut s = Session::new();
    s.open(EDITOR, EN);
    let state = "editor-save-held";
    let readout = at(state, "[data-left]");
    let left = |s: &Session| s.attr(&readout, "data-left").unwrap_or_default();
    let cancel = "[data-cancel=own]";
    // Clean: the Cancel leaves at once.
    s.click(cancel);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.left === '1'",
            js_string(&readout)
        ),
        2000,
    );
    // With unsaved changes it asks first.
    s.focus("#held-name");
    s.type_text(" and pepper");
    s.wait_for(".discard-bar", 2000);
    s.click(cancel);
    s.wait_for(".discard-bar .discard-ask", 2000);
    assert_eq!(
        s.text(".discard-bar .discard-ask"),
        "Leave without saving? Discard the changes or save them first."
    );
    assert_eq!(
        s.attr(".discard-bar .discard-ask", "role").as_deref(),
        Some("alert")
    );
    assert_eq!(left(&s), "1", "it left before the question was answered");
    // Discard throws the changes away and then goes the way that was asked for.
    s.click(".discard-bar .btn-row .btn:not(.primary)");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.left === '2'",
            js_string(&readout)
        ),
        2000,
    );
    assert_eq!(value_of(&s, "#held-name"), "Tomato soup");
    s.wait_until("!document.querySelector('.discard-bar')", 2000);
    // A question that was saved over is forgotten: the next way out asks afresh and the old
    // callback does not run a second time.
    s.focus("#held-name");
    s.type_text("!");
    s.wait_for(".discard-bar", 2000);
    s.click(cancel);
    s.wait_for(".discard-bar .discard-ask", 2000);
    s.click(".discard-bar button[type=submit]");
    s.wait_until("!document.querySelector('.discard-bar')", 2000);
    s.sleep_ms(200);
    assert_eq!(left(&s), "2", "saving does not leave");
    s.assert_clean();
}

// ---- the paged sheet's opening focus ---------------------------------------------------------

#[test]
fn a_paged_sheet_opens_with_the_focus_on_itself_not_on_the_previous_arrow() {
    let mut s = Session::new();
    s.open(PAGER, EN);
    s.click("[data-open=pager]");
    s.wait_for("dialog.sheet[open]", 2000);
    s.wait_until(
        "document.activeElement && document.activeElement.tagName === 'DIALOG'",
        2000,
    );
    let dialog = s.ax_of("dialog.sheet[open]");
    assert_eq!(dialog.role, "dialog");
    assert_eq!(dialog.name, "Leek");
    assert_eq!(s.focused().tag, "dialog");
    // No ring on the dialog (it is no control) and none on the arrow that does nothing.
    assert_eq!(
        s.eval::<String>(
            "getComputedStyle(document.querySelector('dialog.sheet[open]')).outlineStyle"
        ),
        "none"
    );
    // The arrows stay in the Tab order: Tab goes to the first of them, then on.
    s.press("Tab");
    assert_eq!(s.focused().label, "Previous");
    s.press("Tab");
    assert_eq!(s.focused().label, "Next");
    s.press("Tab");
    assert_eq!(s.focused().label, "Close");
    // The keys step from the dialog itself, as before.
    s.focus("dialog.sheet[open]");
    s.press("ArrowRight");
    s.wait_until(
        "document.querySelector('[data-index]').dataset.index === '1'",
        2000,
    );
    assert_eq!(s.ax_of("dialog.sheet[open]").name, "Carrot");
    // Closing gives the focus back to the button that opened it.
    s.press("Escape");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    s.wait_until(
        "document.activeElement && document.activeElement.dataset.open === 'pager'",
        2000,
    );
    s.assert_clean();
}

#[test]
fn a_sheet_without_a_pager_opens_as_it_did() {
    let mut s = Session::new();
    s.open("/existing/sheets", EN);
    s.focus("[data-open=choice]");
    s.press("Enter");
    s.wait_for("dialog.sheet[open]", 2000);
    // No tabindex on a plain sheet; the safe choice has the focus.
    assert_eq!(s.attr("dialog.sheet[open]", "tabindex"), None);
    s.wait_until(
        "document.activeElement && document.activeElement.textContent.trim() === 'Keep going'",
        3000,
    );
    s.assert_clean();
}

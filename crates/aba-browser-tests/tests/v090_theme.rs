//! 0.9.0: the theme and the small sizes, in headless Chrome under the production CSP. The pill
//! radius token (a chip or a badge that wraps is a rounded box, one line is still a pill), the
//! 44 px action button of a toast, the toast stack's side anchors, the scrim tokens behind a
//! sheet, both `theme-color` metas following a change at run time (the boot script and aba-ui's
//! picker), a number field that is not the whole line, and the delete flow's own copy.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const SMALL: View = View::small_phone().lang("en");
const WIDE: View = View::desktop().lang("en");

/// The section of a state on the open page.
fn st(name: &str) -> String {
    format!("[data-state='{name}']")
}

/// The `[x, y, width, height]` of the first element matching `selector`.
fn rect(s: &Session, selector: &str) -> [f64; 4] {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.x, r.y, r.width, r.height]; }})()",
        js_string(selector)
    ))
}

/// A computed style property of the first element matching `selector`.
fn style(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property)
    ))
}

// ---- the pages are clean ----------------------------------------------------------------------

#[test]
fn the_pages_of_this_version_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in [
        "/widgets/pill-radius",
        "/existing/number-width",
        "/flows/delete-everything-copy",
    ] {
        s.check_page(page);
    }
}

// ---- the pill radius --------------------------------------------------------------------------

#[test]
fn a_wrapped_chip_is_a_rounded_box_and_one_line_is_still_a_pill() {
    let mut s = Session::new();
    s.open("/widgets/pill-radius", SMALL);
    assert_eq!(
        style(&s, "html", "--pill-radius"),
        "16px",
        "the token is on every page"
    );
    // The two sentence chips wrap at 320 px; the short one stays on a line.
    let chips = format!("{} .chip", st("chips-sentences"));
    let rows: Vec<(f64, f64)> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(c => [c.getBoundingClientRect().height, \
         parseFloat(getComputedStyle(c).borderTopLeftRadius)])",
        js_string(&chips)
    ));
    assert_eq!(rows.len(), 3, "{rows:?}");
    for (height, radius) in &rows[..2] {
        assert!(*height > 40.0, "the sentence wraps: {height}");
        assert!(
            *radius <= 16.0,
            "a wrapped chip keeps no half-circle ends: {radius}"
        );
    }
    let (height, radius) = rows[2];
    assert!(height <= 40.0, "one line: {height}");
    assert!(
        radius * 2.0 >= height,
        "one line is a pill: {radius} {height}"
    );
    // A badge with a sentence in it: the same.
    let badge = format!("{} .badge", st("badges-sentences"));
    let (height, radius): (f64, f64) = s.eval(&format!(
        "(() => {{ const b = document.querySelector({}); return [b.getBoundingClientRect().height, \
         parseFloat(getComputedStyle(b).borderTopLeftRadius)]; }})()",
        js_string(&badge)
    ));
    assert!(height > 30.0, "the badge wraps: {height}");
    assert!(radius <= 16.0, "{radius}");
    s.screenshot("pill-radius-320");
    s.assert_clean();
    // No rule that holds text keeps the full pill on this page: every chip and badge.
    let big: usize = s.eval(
        "[...document.querySelectorAll('.chip, .badge')].filter(e => \
         parseFloat(getComputedStyle(e).borderTopLeftRadius) > 100).length",
    );
    assert_eq!(big, 0);
}

#[test]
fn the_pieces_that_never_hold_text_keep_their_round_ends() {
    let mut s = Session::new();
    s.open("/existing/fields", EN);
    // The switch track is a full pill (the gallery's switch).
    let radius = style(&s, ".toggle-track", "border-top-left-radius");
    assert!(
        radius.trim_end_matches("px").parse::<f64>().unwrap() > 100.0,
        "{radius}"
    );
}

// ---- the toast ------------------------------------------------------------------------------

#[test]
fn the_action_button_of_a_toast_is_44_px_high() {
    let mut s = Session::new();
    s.open("/existing/toasts", EN);
    s.click("[data-show=undo]");
    s.wait_for(".toasts .toast .toast-action", 3_000);
    // A size read while the toast still slides in is rounded on its way: 43.99994 px.
    s.wait_until(
        "document.querySelector('.toasts .toast').getAnimations().length === 0",
        3_000,
    );
    let [_, _, _, height] = rect(&s, ".toast-action");
    assert!(height >= 44.0, "the action is {height} px high");
    s.screenshot("toast-action-44");
    s.assert_clean();
}

#[test]
fn the_toast_stack_keeps_inside_the_side_anchors_the_app_sets() {
    let mut s = Session::new();
    for (view, edge, label) in [(EN, 12.0, "phone"), (WIDE, 24.0, "wide")] {
        s.open("/existing/toasts", view);
        s.click("[data-show=sticky]");
        s.wait_for(".toasts .toast", 3_000);
        let width: f64 = s.eval("window.innerWidth");
        // Without the tokens: the full width on a phone, the right corner on a wide screen.
        let [x, _, w, _] = rect(&s, ".toasts");
        assert!(
            (x + w - (width - edge)).abs() < 1.0,
            "{label}: the right edge is {edge} px in, got {}",
            width - (x + w)
        );
        if label == "phone" {
            assert!((x - edge).abs() < 1.0, "{label}: {x}");
        }
        // An app with a side rail and a narrow column sets both tokens on :root (CSSOM).
        let _: bool = s.eval(
            "(() => { const r = document.documentElement.style; \
             r.setProperty('--toasts-left', '240px'); r.setProperty('--toasts-right', '80px'); \
             return true; })()",
        );
        let [x, _, w, _] = rect(&s, ".toasts");
        assert!(
            (x + w - (width - edge - 80.0)).abs() < 1.0,
            "{label}: right anchor, got {}",
            width - (x + w)
        );
        assert!(x >= 240.0 + edge - 1.0, "{label}: left anchor, got {x}");
        let toast = rect(&s, ".toasts .toast");
        assert!(
            toast[0] >= 240.0 + edge - 1.0 && toast[0] + toast[2] <= width - edge - 80.0 + 1.0,
            "{label}: the toast lies over the content column: {toast:?}"
        );
        s.screenshot(&format!("toast-anchors-{label}"));
        s.assert_clean();
    }
}

// ---- the scrim --------------------------------------------------------------------------------

#[test]
fn the_scrim_tokens_follow_the_scheme_and_the_sheets_backdrop_uses_one() {
    let mut s = Session::new();
    for (view, scrim, strong, backdrop) in [
        (
            EN.light(),
            "rgb(0 0 0 / 0.5)",
            "rgb(0 0 0 / 0.8)",
            "rgba(0, 0, 0, 0.5)",
        ),
        (
            EN.dark(),
            "rgb(0 0 0 / 0.6)",
            "rgb(0 0 0 / 0.85)",
            "rgba(0, 0, 0, 0.6)",
        ),
    ] {
        s.open("/existing/sheets", view);
        assert_eq!(style(&s, "html", "--scrim").trim(), scrim);
        assert_eq!(style(&s, "html", "--scrim-strong").trim(), strong);
        s.click("[data-open=sheet]");
        s.wait_for("dialog.sheet[open]", 3_000);
        let drawn: String = s.eval(
            "getComputedStyle(document.querySelector('dialog.sheet[open]'), '::backdrop').backgroundColor",
        );
        assert_eq!(drawn, backdrop, "{view:?}");
        s.assert_clean();
    }
    // The contrast palette dims harder than the others.
    s.open("/existing/sheets", EN.light().palette("contrast"));
    assert_eq!(style(&s, "html", "--scrim").trim(), "rgb(0 0 0 / 0.7)");
}

// ---- the browser bar ---------------------------------------------------------------------------

/// The page's theme-color metas as `(content, media)`.
fn bar(s: &Session) -> Vec<(String, String)> {
    s.eval(
        "[...document.querySelectorAll('meta[name=theme-color]')].map(m => \
         [m.getAttribute('content'), m.getAttribute('media') || ''])",
    )
}

#[test]
fn the_boot_script_rewrites_both_theme_color_metas_after_a_change() {
    let mut s = Session::new();
    s.open("/existing/feedback", EN.light().palette("aba"));
    // The page's own two metas stay as they are until a change.
    assert_eq!(
        bar(&s),
        [
            (
                "#2f6b3a".to_string(),
                "(prefers-color-scheme: light)".to_string()
            ),
            (
                "#141713".to_string(),
                "(prefers-color-scheme: dark)".to_string()
            ),
        ]
    );
    let set = |s: &Session, choice: &str| {
        let _: bool = s.eval(&format!(
            "(() => {{ window.abaTheme.set({choice}); return true; }})()"
        ));
    };
    // A picked dark scheme in another palette: one entry, no media query, the page's colour.
    set(&s, "{ scheme: 'dark', palette: 'ocean' }");
    assert_eq!(bar(&s), [("#0d1520".to_string(), String::new())]);
    // Light: the accent.
    set(&s, "{ scheme: 'light' }");
    assert_eq!(bar(&s), [("#1d5fa8".to_string(), String::new())]);
    // The system's scheme: a light and a dark entry again, the new palette's colours.
    set(&s, "{ scheme: 'system', palette: 'ember' }");
    assert_eq!(
        bar(&s),
        [
            (
                "#c64816".to_string(),
                "(prefers-color-scheme: light)".to_string()
            ),
            (
                "#0b0f14".to_string(),
                "(prefers-color-scheme: dark)".to_string()
            ),
        ]
    );
    // The apply of a page's own script does the same.
    let _: bool = s.eval(
        "(() => { window.abaTheme.apply({ scheme: 'dark', palette: 'plum' }); return true; })()",
    );
    assert_eq!(bar(&s), [("#151019".to_string(), String::new())]);
    // A page without such a meta keeps none.
    let _: bool = s.eval(
        "(() => { document.querySelectorAll('meta[name=theme-color]').forEach(m => m.remove()); \
         window.abaTheme.set({ scheme: 'light' }); return true; })()",
    );
    assert!(bar(&s).is_empty());
    s.assert_clean();
}

#[test]
fn aba_uis_picker_rewrites_both_theme_color_metas_after_a_pick() {
    let mut s = Session::new();
    s.open("/themes/picker", EN.light().palette("aba"));
    let live = st("live");
    s.wait_for(&format!("{live} button.swatch[value='ocean']"), 5_000);
    // (The gallery's picker page follows the query's look through `set_default`, which is a
    // change too: the metas are already the light look's single entry.)
    assert_eq!(bar(&s), [("#2f6b3a".to_string(), String::new())]);
    s.click(&format!("{live} button.swatch[value='ocean']"));
    s.wait_until(
        "document.querySelectorAll('meta[name=theme-color]').length === 1",
        3_000,
    );
    assert_eq!(bar(&s), [("#1d5fa8".to_string(), String::new())]);
    s.click(&format!("{live} button[value='dark']"));
    s.wait_until(
        "document.querySelector('meta[name=theme-color]').getAttribute('content') === '#0d1520'",
        3_000,
    );
    assert_eq!(bar(&s), [("#0d1520".to_string(), String::new())]);
    s.click(&format!("{live} button[value='system']"));
    s.wait_until(
        "document.querySelectorAll('meta[name=theme-color]').length === 2",
        3_000,
    );
    assert_eq!(
        bar(&s),
        [
            (
                "#1d5fa8".to_string(),
                "(prefers-color-scheme: light)".to_string()
            ),
            (
                "#0d1520".to_string(),
                "(prefers-color-scheme: dark)".to_string()
            ),
        ]
    );
    s.assert_clean();
}

// ---- the number field's width -------------------------------------------------------------------

#[test]
fn a_number_field_can_be_narrow_or_medium_and_never_wider_than_its_row() {
    let mut s = Session::new();
    s.open("/existing/number-width", WIDE);
    let input = |name: &str, id: &str| format!("{} #{id}", st(name));
    let narrow = rect(&s, &input("number-narrow", "players"))[2];
    let medium = rect(&s, &input("number-medium", "tokens"))[2];
    let full = rect(&s, &input("number-full", "servings"))[2];
    assert!(narrow > 80.0 && narrow < 140.0, "narrow: {narrow}");
    assert!(medium > 150.0 && medium < 260.0, "medium: {medium}");
    assert!(full > 400.0, "full: {full}");
    // A unit stays right beside the narrow box.
    let box_ = rect(&s, &input("number-narrow-unit", "duration"));
    let unit = rect(&s, &format!("{} .unit", st("number-narrow-unit")));
    assert!(box_[2] < 140.0, "{box_:?}");
    assert!(unit[0] - (box_[0] + box_[2]) < 16.0, "{box_:?} {unit:?}");
    s.screenshot("number-width-1280");
    // On a small phone nothing sticks out (a 16-character box is less than the row).
    s.open("/existing/number-width", SMALL);
    s.assert_no_overflow();
    let row = rect(&s, &format!("{} .field-group", st("number-medium")))[2];
    assert!(rect(&s, &input("number-medium", "tokens"))[2] <= row + 0.5);
    // The field still works: typing a number and the arrow keys are the field's own.
    s.click(&input("number-narrow", "players"));
    s.press("End");
    s.type_text("5");
    assert_eq!(
        s.eval::<String>(&format!(
            "document.querySelector({}).value",
            js_string(&input("number-narrow", "players"))
        )),
        "25"
    );
    s.assert_clean();
}

// ---- delete everything with the app's own copy ----------------------------------------------------

#[test]
fn delete_everything_shows_the_apps_checkbox_label_and_second_text() {
    let mut s = Session::new();
    s.open("/flows/delete-everything-copy", EN);
    let own = st("delete-everything-own-copy");
    let default = st("delete-everything-default-copy");
    assert_eq!(
        s.text(&format!("{own} .check-line")).trim(),
        "Save a backup of my plans first"
    );
    assert_eq!(
        s.text(&format!("{default} .check-line")).trim(),
        "Download a safety copy first"
    );
    // The app's second text in the sheet, with the word's field under it.
    s.click(&format!("{own} .danger-zone > .btn-row .btn.danger"));
    s.wait_for(&format!("{own} .notice[role='alert']"), 3_000);
    s.click(&format!("{own} .notice[role='alert'] .btn.danger"));
    s.wait_for(&format!("{own} dialog.sheet[open]"), 3_000);
    let sheet = s.text(&format!("{own} dialog.sheet[open]"));
    assert!(
        sheet
            .contains("Every plan and every note goes for good. Type the word below to wipe them."),
        "{sheet}"
    );
    assert!(!sheet.contains("There is no way back."), "{sheet}");
    s.screenshot("delete-own-copy");
    // The word and the wipe work as before.
    s.type_text("delete");
    s.click(&format!("{own} dialog.sheet[open] button[type='submit']"));
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.entries === '0'",
            js_string(&format!("{own} [data-entries]"))
        ),
        3_000,
    );
    // The default copy keeps the built-in explanation.
    s.click(&format!("{default} .danger-zone > .btn-row .btn.danger"));
    s.wait_for(&format!("{default} .notice[role='alert']"), 3_000);
    s.click(&format!("{default} .notice[role='alert'] .btn.danger"));
    s.wait_for(&format!("{default} dialog.sheet[open]"), 3_000);
    assert!(
        s.text(&format!("{default} dialog.sheet[open]"))
            .contains("Type DELETE to delete every entry. There is no way back.")
    );
    s.assert_clean();
}

//! The browser tests of
//! the 0.5.0 additions (form fields (aba-ui form.rs and the maud Field), the page class, the toasts' top offset, the theme middleware for maud pages): the gallery pages and the maud pages
//! in headless Chrome under the production CSP, with `Session::new()` and `check_page` (320, 390
//! and 1280 px, light and dark), then the behaviour (keyboard, focus, names in the accessibility
//! tree), as tests/w2_widgets.rs does. Each test fails without the change it covers.
//!
//! Run: see docs/conventions.md, "Browser tests" (one Chrome per `Session`, at most
//! `ABA_BROWSERS` at once).

use aba_browser_tests::{Session, View, js_string};

/// The Leptos gallery's new pages.
const GALLERY_PAGES: [&str; 2] = ["/existing/fields-more", "/existing/toasts-top"];

/// The maud gallery's new pages.
const MAUD_PAGES: [&str; 4] = [
    "/maud/fields-more",
    "/maud/fields-answer",
    "/maud/fields-toast-top",
    "/maud/fields-look",
];

/// The value of a JavaScript expression about the first element matching `selector` (`e`).
fn about<T: serde::de::DeserializeOwned>(s: &Session, selector: &str, expression: &str) -> T {
    s.eval(&format!(
        "(() => {{ const e = document.querySelector({}); return {expression}; }})()",
        js_string(selector)
    ))
}

/// The bounding box of the first element matching `selector`: `[top, bottom, left, right]`.
fn rect(s: &Session, selector: &str) -> [f64; 4] {
    about(
        s,
        selector,
        "(r => [r.top, r.bottom, r.left, r.right])(e.getBoundingClientRect())",
    )
}

/// The value of an input, select or text area.
fn value(s: &Session, selector: &str) -> String {
    about(s, selector, "e.value")
}

/// Waits until the element with `id` has the focus.
fn wait_focus(s: &Session, id: &str) {
    s.wait_until(
        &format!(
            "document.activeElement && document.activeElement.id === {}",
            js_string(id)
        ),
        3000,
    );
}

/// Scrolls the first element matching `selector` to the middle of the window (a phone's fixed
/// navigation covers the bottom) and clicks it.
fn click_centered(s: &Session, selector: &str) {
    let _: bool = about(s, selector, "(e.scrollIntoView({ block: 'center' }), true)");
    s.click(selector);
}

// ---- every page in every view ---------------------------------------------------------------

#[test]
fn the_new_gallery_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in GALLERY_PAGES {
        s.check_page(page);
    }
    s.open("/existing/fields-more", View::phone().lang("en"));
    s.assert_clean();
    s.assert_no_overflow();
    s.screenshot("existing-fields-more-390-en");
}

#[test]
fn the_new_maud_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for path in MAUD_PAGES {
        let mut views = View::all();
        views.push(View::phone().lang("en"));
        for view in views {
            s.open_page(path, view);
            s.assert_clean();
            s.assert_no_overflow();
            assert!(s.exists("main#main h1"), "{path} has no h1");
            let slug = path.trim_start_matches('/').replace('/', "-");
            s.screenshot(&format!("{slug}-{}", view.slug()));
        }
    }
}

// ---- the form fields -------------------------------------------------------------------

#[test]
fn a_date_or_time_field_keeps_to_its_earliest_and_latest_value() {
    let mut s = Session::new();
    for (page, day, time) in [
        ("/existing/fields-more", "#pause-field", "#alarm-field"),
        ("/maud/fields-more", "#m-pause", "#m-alarm"),
    ] {
        if page.starts_with("/maud") {
            s.open_page(page, View::phone().lang("en"));
        } else {
            s.open(page, View::phone().lang("en"));
        }
        let limits: [String; 2] = about(&s, day, "[e.min, e.max]");
        assert_eq!(limits, ["2026-03-01", "2026-12-31"], "{page}");
        let limits: [String; 2] = about(&s, time, "[e.min, e.max]");
        assert_eq!(limits, ["06:00", "10:00"], "{page}");
        // The browser holds a day outside them for invalid (its picker offers none of them).
        let early: bool = about(
            &s,
            day,
            "(e.value = '2026-02-01', e.validity.rangeUnderflow)",
        );
        let late: bool = about(&s, time, "(e.value = '11:00', e.validity.rangeOverflow)");
        assert!(early && late, "{page}");
        assert_eq!(s.ax_of(day).name, "Pause until", "{page}");
    }
}

#[test]
fn a_text_field_takes_its_limit_and_a_phone_keyboard() {
    let mut s = Session::new();
    for (page, code) in [
        ("/existing/fields-more", "#code-field"),
        ("/maud/fields-more", "#m-code"),
    ] {
        if page.starts_with("/maud") {
            s.open_page(page, View::phone().lang("en"));
        } else {
            s.open(page, View::phone().lang("en"));
        }
        let keyboard: [String; 2] = about(&s, code, "[e.inputMode, e.enterKeyHint]");
        assert_eq!(keyboard, ["numeric", "go"], "{page}");
        // The browser stops at the limit while the person types.
        s.focus(code);
        s.press("Control+a");
        s.type_text("12345678");
        assert_eq!(value(&s, code), "123456", "{page}");
    }
    // The maud text area keeps its limit too.
    let limit: i64 = about(&s, "#m-note", "e.maxLength");
    assert_eq!(limit, 80);
}

#[test]
fn autofocus_puts_the_focus_on_the_field() {
    let mut s = Session::new();
    // Leptos: a field that a client-side app adds later takes the focus as well.
    s.open("/existing/fields-more", View::phone().lang("en"));
    click_centered(&s, "#show-answer");
    s.wait_for("#answer-field", 3000);
    wait_focus(&s, "answer-field");
    assert_eq!(s.attr("#answer-field", "autofocus").as_deref(), Some(""));
    // A Button that a client-side app adds later takes the focus too (T92).
    click_centered(&s, "#show-next");
    s.wait_for("#next-action", 3000);
    wait_focus(&s, "next-action");
    assert_eq!(s.attr("#next-action", "autofocus").as_deref(), Some(""));
    // maud: the answer form's text area has the focus when the page loads.
    s.open_page("/maud/fields-answer", View::phone().lang("en"));
    wait_focus(&s, "a-answer");
    assert_eq!(s.focused().id, "a-answer");
    s.assert_clean();
}

#[test]
fn native_required_lets_the_browser_refuse_an_empty_form() {
    let mut s = Session::new();
    // Leptos: the browser refuses the empty form, so the app's submit never runs.
    s.open("/existing/fields-more", View::phone().lang("en"));
    for id in ["#native-name", "#native-size", "#native-agree"] {
        assert_eq!(s.attr(id, "required").as_deref(), Some(""), "{id}");
        let missing: bool = about(&s, id, "e.required && e.validity.valueMissing");
        assert!(missing, "{id}");
    }
    assert_eq!(s.ax_of("#native-name").prop("required"), "true");
    click_centered(&s, "#native-send");
    s.sleep_ms(300);
    assert_eq!(s.text("#native-sent"), "Not sent yet.");
    let valid: bool = about(&s, "#native-form", "e.checkValidity()");
    assert!(!valid);
    s.focus("#native-name");
    s.type_text("Ada");
    let _: bool = about(
        &s,
        "#native-size",
        "(e.value = 's', e.dispatchEvent(new Event('change', { bubbles: true })), true)",
    );
    click_centered(&s, "#native-agree");
    click_centered(&s, "#native-send");
    s.wait_until(
        "document.querySelector('#native-sent').textContent === 'Sent.'",
        3000,
    );
    // maud: the answer form posts only with an answer and a choice.
    s.open_page("/maud/fields-answer", View::phone().lang("en"));
    click_centered(&s, "main button[type='submit']");
    s.sleep_ms(500);
    assert!(
        !s.exists("[data-state='posted']"),
        "an empty answer was posted"
    );
    s.focus("#a-answer");
    s.type_text("Forty-two");
    let _: bool = about(&s, "#a-sure", "(e.value = '2', true)");
    click_centered(&s, "main button[type='submit']");
    s.wait_for("[data-state='posted']", 5000);
    let posted = s.text("[data-state='posted']");
    assert!(
        posted.contains("Forty-two") && posted.contains("sure"),
        "{posted}"
    );
}

#[test]
fn a_select_lists_its_option_groups_and_chooses_in_them() {
    let mut s = Session::new();
    s.open("/existing/fields-more", View::phone().lang("en"));
    let groups: Vec<String> = about(
        &s,
        "#voice-field",
        "[...e.querySelectorAll('optgroup')].map(g => g.label + ':' + g.querySelectorAll('option').length)",
    );
    assert_eq!(groups, ["Stock:2", "Own:1"]);
    assert_eq!(value(&s, "#voice-field"), "tenor");
    // The keyboard moves from the last option of one group into the next group.
    s.focus("#voice-field");
    s.press("ArrowDown");
    s.wait_until(
        "document.querySelector('#voice-value').textContent === 'mine'",
        3000,
    );
    // maud: the same groups, the chosen option in its group.
    s.open_page("/maud/fields-more", View::phone().lang("en"));
    let groups: Vec<String> = about(
        &s,
        "#m-voice",
        "[...e.querySelectorAll('optgroup')].map(g => g.label + ':' + g.querySelectorAll('option').length)",
    );
    assert_eq!(groups, ["Stock:2", "Own:1"]);
    assert_eq!(value(&s, "#m-voice"), "tenor");
}

#[test]
fn a_hidden_label_still_names_its_select() {
    let mut s = Session::new();
    for (page, ids) in [
        ("/existing/fields-more", ["#first-try", "#second-try"]),
        ("/maud/fields-more", ["#m-first", "#m-second"]),
    ] {
        if page.starts_with("/maud") {
            s.open_page(page, View::phone().lang("en"));
        } else {
            s.open(page, View::phone().lang("en"));
        }
        for (id, name) in ids.iter().zip(["First try", "Second try"]) {
            assert_eq!(s.ax_of(id).name, name, "{page}");
            let label = format!("label[for='{}']", id.trim_start_matches('#'));
            let [top, bottom, left, right] = rect(&s, &label);
            assert!(
                bottom - top <= 1.0 && right - left <= 1.0,
                "{page}: the label {name} shows ({top} {bottom} {left} {right})"
            );
        }
    }
}

#[test]
fn a_checkbox_label_holds_markup_and_still_names_the_box() {
    let mut s = Session::new();
    for (page, id) in [
        ("/existing/fields-more", "#point-field"),
        ("/maud/fields-more", "#m-point"),
    ] {
        if page.starts_with("/maud") {
            s.open_page(page, View::phone().lang("en"));
        } else {
            s.open(page, View::phone().lang("en"));
        }
        let label = format!("label:has({id})");
        assert!(s.exists(&format!("{label} sub")), "{page}: no subscript");
        assert_eq!(s.ax_of(id).name, "H2O boils at 100 °C", "{page}");
        // A click on the formula ticks the box.
        click_centered(&s, &format!("{label} sub"));
        let checked: bool = about(&s, id, "e.checked");
        assert!(checked, "{page}");
    }
}

#[test]
fn a_control_beside_the_label_shares_its_row() {
    let mut s = Session::new();
    s.open("/existing/fields-more", View::small_phone().lang("en"));
    // The label and its remove button on one row, the button at the end.
    let label = rect(&s, "label[for='step-2']");
    let button = rect(&s, "#steps .field-group:nth-child(2) .field-aside button");
    let field = rect(&s, "#step-2");
    assert!(
        button[0] < label[1] && label[0] < button[1],
        "not on one row: {label:?} {button:?}"
    );
    assert!((button[3] - field[3]).abs() <= 1.0, "{button:?} {field:?}");
    assert!(button[1] <= field[0] + 0.5, "the aside overlaps the field");
    s.assert_ax("button", "Remove step 2");
    // The button removes its row; the rows after it move up and are counted again.
    click_centered(&s, "#steps .field-group:nth-child(2) .field-aside button");
    s.wait_until(
        "document.querySelectorAll('#steps .field-group').length === 2",
        3000,
    );
    assert_eq!(s.ax_of("#step-3").name, "Step 2");
    s.assert_no_overflow();
    // maud: a long label wraps beside its button, nothing sticks out.
    s.open_page("/maud/fields-more", View::small_phone().lang("en"));
    let label = rect(&s, "label[for='m-step-2']");
    let button = rect(&s, "label[for='m-step-2'] + .field-aside button");
    let field = rect(&s, "#m-step-2");
    assert!(
        button[3] <= field[3] + 0.5 && label[3] <= button[2],
        "{label:?} {button:?}"
    );
    s.assert_ax("button", "Remove step 2");
    s.assert_no_overflow();
}

#[test]
fn the_commit_hook_runs_when_the_text_is_committed() {
    let mut s = Session::new();
    s.open("/existing/fields-more", View::desktop().lang("en"));
    let commits = |s: &Session| s.text("#commits");
    // Typing alone commits nothing; leaving the field commits it, trimmed by the app.
    s.focus("#commit-text");
    s.type_text("  Corner shop  ");
    assert_eq!(commits(&s), "");
    s.press("Tab");
    s.wait_until(
        "document.querySelector('#commits').textContent === 'text: Corner shop'",
        3000,
    );
    assert_eq!(value(&s, "#commit-text"), "Corner shop");
    // Enter commits as well.
    s.focus("#commit-text");
    s.press("Control+a");
    s.type_text("Market");
    s.press("Enter");
    s.wait_until(
        "document.querySelector('#commits').textContent.endsWith('text: Market')",
        3000,
    );
    // The number field commits its cleaned text, the text area when it is left.
    s.focus("#commit-number");
    s.type_text("2,5kg");
    s.press("Tab");
    s.focus("#commit-area");
    s.type_text("Bring a bag");
    s.press("Tab");
    s.wait_until(
        "document.querySelector('#commits').textContent.endsWith('number: 2,5 | area: Bring a bag')",
        3000,
    );
    // Leaving a field without a change commits nothing.
    let before = commits(&s);
    s.focus("#commit-area");
    s.press("Tab");
    s.sleep_ms(200);
    assert_eq!(commits(&s), before);
}

#[test]
fn in_a_stack_the_next_field_starts_12_px_below_a_help_line() {
    let mut s = Session::new();
    for (page, pairs) in [
        (
            "/existing/fields-more",
            [
                ("#stack-title-help", "label[for='stack-place']"),
                ("#stack-remind-help", "label[for='stack-after']"),
            ],
        ),
        (
            "/maud/fields-more",
            [
                ("#m-title-help", "label[for='m-place']"),
                ("#m-remind-help", "label[for='m-after']"),
            ],
        ),
    ] {
        for view in [View::small_phone().lang("en"), View::desktop().lang("en")] {
            if page.starts_with("/maud") {
                s.open_page(page, view);
            } else {
                s.open(page, view);
            }
            for (help, next) in pairs {
                let gap = rect(&s, next)[0] - rect(&s, help)[1];
                assert!(
                    (gap - 12.0).abs() <= 0.5,
                    "{page} at {}: {gap} px from {help} to {next}",
                    view.width
                );
            }
            // Below a field without lines it is the same 12 px (the stack's own margin).
            let (above, next) = if page.starts_with("/maud") {
                ("#m-place", "label.check-line:has(#m-remind)")
            } else {
                ("#stack-place", "label.check-line:has(#stack-remind)")
            };
            let gap = rect(&s, next)[0] - rect(&s, above)[1];
            assert!(
                (gap - 12.0).abs() <= 0.5,
                "{page} at {}: {gap} px below a field without lines",
                view.width
            );
        }
    }
}

#[test]
fn a_file_field_is_a_labelled_native_input() {
    let mut s = Session::new();
    s.open_page("/maud/fields-more", View::phone().lang("en"));
    let file: [String; 2] = about(&s, "#m-file", "[e.type, e.accept]");
    assert_eq!(file, ["file", ".json,application/json"]);
    assert_eq!(s.ax_of("#m-file").name, "Save file");
    assert!(
        s.ax_of("#m-file")
            .description
            .contains("The file the app exported.")
    );
    let multiple: bool = about(&s, "#m-photos", "e.multiple && e.type === 'file'");
    assert!(multiple);
    // The whole field is a 44 px target.
    let [top, bottom, ..] = rect(&s, "#m-file");
    assert!(bottom - top >= 44.0, "{}", bottom - top);
}

// ---- the page class --------------------------------------------------------------------

#[test]
fn a_page_takes_the_apps_class() {
    let mut s = Session::new();
    s.open("/existing/fields-more", View::phone().lang("en"));
    assert!(s.exists("[data-state='page-class'] div.page.gallery-own-screen"));
}

// ---- the toasts' top offset ------------------------------------------------------------

#[test]
fn the_toasts_at_the_top_start_below_an_apps_own_header() {
    let mut s = Session::new();
    // Leptos: the gallery sets 56 px on a wrapper of the area.
    for (view, edge) in [
        (View::phone().lang("en"), 8.0),
        (View::desktop().lang("en"), 24.0),
    ] {
        s.open("/existing/toasts-top", view);
        s.click("[data-show='top']");
        s.wait_for(".toasts.top .toast", 3000);
        let top = rect(&s, ".toasts.top")[0];
        assert!(
            (top - (edge + 56.0)).abs() <= 0.5,
            "at {}: {top}",
            view.width
        );
        s.screenshot(&format!("toasts-top-{}", view.slug()));
    }
    // maud: the app's own token on :root moves the flash toast's top area.
    s.open_page("/maud/fields-toast-top", View::phone().lang("en"));
    assert!((rect(&s, ".toasts.top")[0] - 8.0).abs() <= 0.5);
    let _: bool =
        s.eval("(document.documentElement.style.setProperty('--toasts-top', '56px'), true)");
    let top = rect(&s, ".toasts.top")[0];
    assert!((top - 64.0).abs() <= 0.5, "{top}");
    s.assert_clean();
}

// ---- the person's look on every maud page ----------------------------------------------

#[test]
fn a_refusal_built_without_a_request_shows_the_persons_look() {
    let mut s = Session::new();
    let refused = |s: &mut Session| {
        s.open_raw("/look/refused");
        let problems = s.problems();
        assert!(
            problems.iter().all(|p| p.contains("403")),
            "other problems: {problems:?}"
        );
        s.assert_ax("heading", "No access");
    };
    // No choice yet: the app's default, written by the server (no boot script).
    refused(&mut s);
    let html: [Option<String>; 2] = about(
        &s,
        "html",
        "[e.getAttribute('data-palette'), e.getAttribute('data-theme')]",
    );
    assert_eq!(html, [Some("aba".to_string()), None]);
    // The person picks plum and dark: the refusal shows it from the server.
    let _: bool = s.eval("(document.cookie = 'aba_theme=scheme=dark&palette=plum; path=/', true)");
    refused(&mut s);
    let html: [Option<String>; 2] = about(
        &s,
        "html",
        "[e.getAttribute('data-palette'), e.getAttribute('data-theme')]",
    );
    assert_eq!(html, [Some("plum".to_string()), Some("dark".to_string())]);
    let scheme: String = about(&s, "meta[name='color-scheme']", "e.content");
    assert_eq!(scheme, "dark", "the server wrote the look");
    assert!(
        !s.exists("script"),
        "a boot script: the look came from the browser"
    );
    let refusal_bg: String = s.eval("getComputedStyle(document.body).backgroundColor");
    // The gallery page in plum and dark has the same background; it says what the layer knew.
    s.open_page(
        "/maud/fields-look",
        View::phone().dark().palette("plum").lang("en"),
    );
    let gallery_bg: String = s.eval("getComputedStyle(document.body).backgroundColor");
    assert_eq!(refusal_bg, gallery_bg);
    let rows: Vec<String> = about(
        &s,
        "#m-look",
        "[...e.querySelectorAll('.row')].map(r => r.querySelector('.row-title').textContent + '=' + r.querySelector('.row-value').textContent)",
    );
    assert_eq!(rows, ["Palette=plum", "Scheme=dark"]);
    s.assert_clean();
}

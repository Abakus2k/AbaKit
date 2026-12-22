//! Browser tests of the new widgets (gallery area `/widgets/...`): every
//! page in every view (`check_page`: 320, 390 and 1280 px, light and dark; no console error, no
//! CSP violation, no horizontal overflow, a screenshot each), keyboard use and the focus after
//! each step, names and roles in the accessibility tree, the language switch, forced colours and
//! reduced motion, and the live markup against the contract's fixtures (`assert_fixture` on
//! `outer_html`, in English).
//!
//! Run: see docs/conventions.md, "Browser tests" (one Chrome per `Session`, at most
//! `ABA_BROWSERS` at once). One test per page keeps a failure to one page.

use aba_browser_tests::{Session, View};

/// A phone in English: the texts of the fixtures.
const EN: View = View::phone().lang("en");

/// What the browser holds at `selector`, against the contract's fixture `name`.
fn same_as_fixture(s: &Session, selector: &str, name: &str) {
    aba_contract::assert_fixture(name, &s.outer_html(selector));
}

/// The state `name` of the page and `rest` inside it: `[data-state='name'] rest`.
fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// A computed style property of the first element at `selector`.
fn style(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({sel})).getPropertyValue({prop})",
        sel = aba_browser_tests::js_string(selector),
        prop = aba_browser_tests::js_string(property),
    ))
}

/// The size of the first element at `selector`: (width, height) in px.
fn size(s: &Session, selector: &str) -> (f64, f64) {
    let rect: Vec<f64> = s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); return [r.width, r.height]; }})()",
        aba_browser_tests::js_string(selector)
    ));
    (rect[0], rect[1])
}

/// Nothing in the live document carries an inline `style` attribute: the CSP would block it.
fn assert_no_inline_style(s: &Session) {
    assert_eq!(s.count("[style]"), 0, "an element has an inline style");
}

/// The control at `selector` is at least 44 by 44 px.
fn assert_tap_size(s: &Session, selector: &str) {
    let (w, h) = size(s, selector);
    assert!(
        w >= 43.5 && h >= 43.5,
        "{selector} is {w} x {h} px, smaller than 44 x 44"
    );
}

/// Presses the key chord with the keyboard modality (so `:focus-visible` shows) on `selector`:
/// focus it, leave and come back.
fn focus_with_keyboard(s: &Session, selector: &str) {
    s.focus(selector);
    s.press("Tab");
    s.press("Shift+Tab");
}

/// Switches the gallery's language select (the third switch) to `code`.
fn switch_language(s: &Session, code: &str) {
    let done: bool = s.eval(&format!(
        "(() => {{ const sel = document.querySelectorAll('.gallery-switches select')[2]; sel.value = {}; sel.dispatchEvent(new Event('change', {{ bubbles: true }})); return true; }})()",
        aba_browser_tests::js_string(code)
    ));
    assert!(done);
}

// ---- buttons ---------------------------------------------------------------------------------

#[test]
fn buttons() {
    let mut s = Session::new();
    s.check_page("/widgets/buttons");
    s.open("/widgets/buttons", EN);
    assert_no_inline_style(&s);

    // The live markup is the contract's.
    same_as_fixture(&s, &at("button", "> button"), "widgets/button");
    same_as_fixture(
        &s,
        &at("button-primary-icon", "> button"),
        "widgets/button-primary-icon",
    );
    same_as_fixture(&s, &at("button-busy", "> button"), "widgets/button-busy");
    same_as_fixture(
        &s,
        &at("button-submit-danger", "button"),
        "widgets/button-submit-danger",
    );
    same_as_fixture(
        &s,
        &at("button-pressed", "> button"),
        "widgets/button-pressed",
    );
    same_as_fixture(&s, &at("icon-button", ".icon-btn"), "widgets/icon-button");
    same_as_fixture(&s, &at("link-button", "a.btn"), "widgets/link-button");

    // Names and roles.
    s.assert_ax("button", "Cancel");
    s.assert_ax("button", "Edit");
    s.assert_ax("link", "All recipes");
    let edit = s.ax_of(&at("icon-button", ".icon-btn"));
    assert_eq!((edit.role.as_str(), edit.name.as_str()), ("button", "Edit"));
    assert_eq!(
        s.attr(&at("icon-button", ".icon-btn"), "title").as_deref(),
        Some("Edit")
    );
    let trash = s.ax_of(&at("icon-button", ".icon-btn:nth-child(2)"));
    assert_eq!(trash.prop("disabled"), "true");

    // A click, Enter and Space each count once.
    let button = at("button", "> button");
    assert_eq!(s.text("#clicks"), "0");
    s.click(&button);
    assert_eq!(s.text("#clicks"), "1");
    s.focus(&button);
    s.press("Enter");
    assert_eq!(s.text("#clicks"), "2");
    s.press(" ");
    assert_eq!(s.text("#clicks"), "3");

    // A busy button says it is off and busy (aria-disabled, so it keeps the focus), and comes back
    // when the work is done.
    let live = "#save-live";
    assert_eq!(s.attr(live, "aria-busy"), None);
    s.click(live);
    s.wait_until(
        "document.querySelector('#save-live').getAttribute('aria-busy') === 'true'",
        2_000,
    );
    assert!(s.exists("#save-live[aria-disabled='true'] .spinner.small"));
    assert_eq!(s.ax_of(live).prop("disabled"), "true");
    s.wait_until(
        "!document.querySelector('#save-live').hasAttribute('aria-disabled') \
         && document.querySelector('#save-live').getAttribute('aria-busy') === null",
        6_000,
    );
    assert!(!s.exists("#save-live .spinner"));

    // A submit button sends its form, by a click and by Enter.
    let delete = at("button-submit-danger", "button");
    s.click(&delete);
    assert_eq!(s.text("#submitted"), "1");
    s.focus(&delete);
    s.press("Enter");
    assert_eq!(s.text("#submitted"), "2");

    // A toggle says whether it is pressed; the pressed one has its own look.
    let bold = at("button-pressed", "> button");
    assert_eq!(s.ax_of(&bold).prop("pressed"), "true");
    let on = style(&s, &bold, "background-color");
    s.click(&bold);
    assert_eq!(s.attr(&bold, "aria-pressed").as_deref(), Some("false"));
    assert_eq!(s.ax_of(&bold).prop("pressed"), "false");
    assert_ne!(on, style(&s, &bold, "background-color"));

    // Sizes: every control is 44 px or more, a big button fills its row.
    assert_tap_size(&s, &button);
    assert_tap_size(&s, &at("icon-button", ".icon-btn"));
    let big = size(&s, &at("big", "button"));
    assert!(big.1 >= 51.5, "a big button is 52 px high: {big:?}");

    // The focus ring shows for a keyboard (3 px, the --focus colour).
    focus_with_keyboard(&s, &button);
    assert_eq!(style(&s, &button, "outline-width"), "3px");
    assert_eq!(style(&s, &button, "outline-style"), "solid");

    // Windows high contrast: the main button keeps its emphasis (the selection colours), and the
    // page stays clean.
    s.forced_colors(true);
    let primary = style(&s, &at("kinds", ".btn.primary"), "background-color");
    let plain = style(
        &s,
        &at("kinds", ".btn:not(.primary):not(.danger):not(.ghost)"),
        "background-color",
    );
    assert_ne!(
        primary, plain,
        "a primary button is told apart in forced colours"
    );
    s.screenshot("buttons-forced-colors");
    s.assert_clean();
    s.forced_colors(false);
    s.assert_no_overflow();
}

// ---- progress and meter ----------------------------------------------------------------------

#[test]
fn progress() {
    let mut s = Session::new();
    s.check_page("/widgets/progress");
    s.open("/widgets/progress", EN);
    assert_no_inline_style(&s);

    same_as_fixture(&s, &at("progress", "> .progress-row"), "widgets/progress");
    same_as_fixture(
        &s,
        &at("progress-indeterminate", "> .progress-row"),
        "widgets/progress-indeterminate",
    );
    same_as_fixture(&s, &at("meter", "> .progress-row"), "widgets/meter");

    // The native elements: the role and the name come from the label.
    let bar = s.ax_of(&at("progress", "progress"));
    assert_eq!(
        (bar.role.as_str(), bar.name.as_str()),
        ("progressbar", "Upload")
    );
    let meter = s.ax_of(&at("meter", "meter"));
    assert_eq!(
        (meter.role.as_str(), meter.name.as_str()),
        ("meter", "Protein")
    );
    // The value text beside the bar is for the eye; the element says the same words (the unit,
    // the app's wording) as its aria-valuetext.
    assert_eq!(
        s.attr(&at("progress", ".progress-value"), "aria-hidden")
            .as_deref(),
        Some("true")
    );
    // (Chrome's DevTools tree does not show aria-valuetext on a native range element, the
    // slider's neither, so the attribute is what is checked.)
    let valuetext = |sel: &str| s.attr(sel, "aria-valuetext");
    assert_eq!(
        valuetext(&at("progress", "progress")).as_deref(),
        Some("30\u{a0}%")
    );
    assert_eq!(valuetext(&at("meter", "meter")).as_deref(), Some("62 g"));
    assert_eq!(
        valuetext(&at("progress-own-text", "progress")).as_deref(),
        Some("120 of 500")
    );
    assert_eq!(
        valuetext(&at("progress-indeterminate", "progress")),
        None,
        "no value, no value text"
    );
    assert_eq!(s.text(&at("progress", ".progress-value")), "30 %");
    assert_eq!(
        s.eval::<f64>(&format!(
            "document.querySelector({}).position",
            aba_browser_tests::js_string(&at("progress", "progress"))
        )),
        0.3
    );
    assert_eq!(
        s.text(&at("progress-own-text", ".progress-value")),
        "120 of 500"
    );
    assert!(!s.exists(&at("progress-bar-only", ".progress-value")));
    assert!(!s.exists(&at("progress-indeterminate", ".progress-value")));

    // Without a value it runs; with reduced motion it stands still.
    let running = at("progress-indeterminate", "progress");
    assert!(s.eval::<bool>(&format!(
        "document.querySelector({}).matches(':indeterminate')",
        aba_browser_tests::js_string(&running)
    )));
    assert_ne!(style(&s, &running, "animation-name"), "none");
    s.reduced_motion(true);
    assert_eq!(style(&s, &running, "animation-name"), "none");
    s.reduced_motion(false);

    // A bar that grows: the value text follows.
    s.click("#more");
    assert_eq!(s.text(&at("progress-live", ".progress-value")), "55 %");
    s.click("#more");
    s.click("#more");
    s.click("#more");
    assert_eq!(s.text(&at("progress-live", ".progress-value")), "100 %");

    // The bar is as wide as its row and 10 px high; a long label wraps above it.
    let (w, h) = size(&s, &at("progress", "progress"));
    let (row_w, _) = size(&s, &at("progress", ".progress-row"));
    assert!(
        (w - row_w).abs() < 1.0 && (h - 10.0).abs() < 0.5,
        "{w} x {h} in {row_w}"
    );

    // The number follows the language.
    switch_language(&s, "de");
    assert_eq!(s.text(&at("progress", ".progress-value")), "30 %");

    // Windows high contrast: the bars are drawn with the system colours and stay visible.
    s.forced_colors(true);
    s.screenshot("progress-forced-colors");
    s.assert_clean();
}

// ---- chips -----------------------------------------------------------------------------------

#[test]
fn chips() {
    let mut s = Session::new();
    s.check_page("/widgets/chips");
    s.open("/widgets/chips", EN);
    assert_no_inline_style(&s);

    same_as_fixture(&s, &at("chips-static", "> ul"), "widgets/chips-static");
    same_as_fixture(&s, &at("chips-check", "> fieldset"), "widgets/chips-check");
    same_as_fixture(&s, &at("chips-radio", "> fieldset"), "widgets/chips-radio");
    same_as_fixture(&s, &at("chips-link", "> nav"), "widgets/chips-link");
    same_as_fixture(
        &s,
        &at("chips-removable", "> ul"),
        "widgets/chips-removable",
    );

    // Names and roles.
    s.assert_ax("group", "Diet");
    s.assert_ax("checkbox", "Vegetarian");
    s.assert_ax("checkbox", "Quick");
    s.assert_ax("radio", "Newest");
    s.assert_ax("navigation", "Categories");
    s.assert_ax("link", "Soup");
    s.assert_ax("button", "Remove Basil");
    assert_eq!(
        s.attr(&at("chips-link", "a.chip[aria-current]"), "href")
            .as_deref(),
        Some("/c/soup")
    );
    assert_eq!(s.count(&at("chips-link", "a[aria-current='page']")), 1);

    // Checkbox chips: a tap on the chip, and Space on the focused one.
    let veg = at("chips-check", "input[value=veg]");
    let quick = at("chips-check", "input[value=quick]");
    assert_eq!(s.text("#diet-chosen"), "veg");
    s.click(&at("chips-check", "label.chip:nth-of-type(1)"));
    assert_eq!(s.text("#diet-chosen"), "");
    s.click(&at("chips-check", "label.chip:nth-of-type(2)"));
    assert_eq!(s.text("#diet-chosen"), "quick");
    s.focus(&veg);
    s.press(" ");
    assert_eq!(s.text("#diet-chosen"), "quick,veg");
    assert!(s.eval::<bool>(&format!(
        "document.querySelector({}).checked",
        aba_browser_tests::js_string(&quick)
    )));
    // A chip that is on has its own look, and a check mark that is not a colour.
    let on = style(
        &s,
        &at("chips-check", "label.chip:nth-of-type(1)"),
        "background-color",
    );
    s.click(&at("chips-check", "label.chip:nth-of-type(1)"));
    let off = style(
        &s,
        &at("chips-check", "label.chip:nth-of-type(1)"),
        "background-color",
    );
    assert_ne!(on, off, "a chip that is on looks different");

    // Radio chips: the arrow keys move the choice, the browser's own group.
    assert_eq!(s.text("#sort-chosen"), "new");
    s.focus(&at("chips-radio", "input:checked"));
    s.press("ArrowRight");
    assert_eq!(s.text("#sort-chosen"), "az");
    assert_eq!(s.focused().tag, "input");
    s.press("ArrowLeft");
    assert_eq!(s.text("#sort-chosen"), "new");

    // The focus ring is on the chip (the input is invisible).
    focus_with_keyboard(&s, &at("chips-check", "input[value=quick]"));
    assert_eq!(
        style(
            &s,
            &at("chips-check", "label.chip:nth-of-type(2)"),
            "outline-width"
        ),
        "3px"
    );

    // Taps: a chip is 44 px high, the x of a removable chip 44 x 44.
    assert_tap_size(&s, &at("chips-removable", ".chip-remove"));
    assert!(size(&s, &at("chips-check", "label.chip")).1 >= 43.5);

    // A disabled group cannot be changed.
    assert!(s.eval::<bool>(&format!(
        "document.querySelector({}).matches(':disabled')",
        aba_browser_tests::js_string(&at("chips-check-disabled", "input"))
    )));

    // Removable chips: after a removal the focus goes to the next chip's x ...
    let three = "chips-removable-focus";
    s.focus(&at(three, "button[aria-label='Remove Thyme']"));
    s.press("Enter");
    s.wait_until(
        "document.activeElement && document.activeElement.getAttribute('aria-label') === 'Remove Sage'",
        2_000,
    );
    assert_eq!(s.count(&at(three, "li")), 2);
    // ... else to the previous one's ...
    s.press("Enter");
    s.wait_until(
        "document.activeElement && document.activeElement.getAttribute('aria-label') === 'Remove Basil'",
        2_000,
    );
    // ... and with a click as well; the last one hands the focus to the element the app names.
    s.click(&at("chips-removable-last", ".chip-remove"));
    s.wait_until(
        "document.activeElement && document.activeElement.id === 'add-herb'",
        2_000,
    );
    assert_eq!(s.count(&at("chips-removable-last", "li")), 0);

    // The x's name follows the language.
    switch_language(&s, "de");
    s.assert_ax("button", "Basil entfernen");

    // Windows high contrast: a chip that is on keeps its look (the selection colours).
    s.forced_colors(true);
    s.open("/widgets/chips", EN);
    let on_forced = style(
        &s,
        &at("chips-check", "label.chip:nth-of-type(1)"),
        "background-color",
    );
    let off_forced = style(
        &s,
        &at("chips-check", "label.chip:nth-of-type(2)"),
        "background-color",
    );
    assert_ne!(
        on_forced, off_forced,
        "a chip that is on is told apart in forced colours"
    );
    s.screenshot("chips-forced-colors");
}

// ---- disclosure ------------------------------------------------------------------------------

#[test]
fn disclosure() {
    let mut s = Session::new();
    s.check_page("/widgets/disclosure");
    s.open("/widgets/disclosure", EN);
    assert_no_inline_style(&s);

    same_as_fixture(&s, &at("disclosure", "> details"), "widgets/disclosure");
    same_as_fixture(
        &s,
        &at("disclosure-open", "> details"),
        "widgets/disclosure-open",
    );

    // Closed: the body is in the document and hidden. A tap opens it, the screen reader hears it.
    let details = at("disclosure", "details");
    let summary = at("disclosure", "summary");
    let body = at("disclosure", ".disclosure-body");
    assert!(s.exists(&body));
    let visible = |selector: &str| -> bool {
        s.eval(&format!(
            "document.querySelector({}).checkVisibility()",
            aba_browser_tests::js_string(selector)
        ))
    };
    assert!(!visible(&body));
    assert_eq!(s.ax_of(&summary).prop("expanded"), "false");
    s.click(&summary);
    assert_eq!(s.attr(&details, "open").as_deref(), Some(""));
    assert!(visible(&body));
    assert_eq!(s.ax_of(&summary).prop("expanded"), "true");

    // Enter and Space on the summary toggle it.
    s.focus(&summary);
    s.press("Enter");
    assert_eq!(s.attr(&details, "open"), None);
    s.press(" ");
    assert_eq!(s.attr(&details, "open").as_deref(), Some(""));

    // The app hears about each change.
    let counted = at("disclosure-count", "summary");
    assert_eq!(s.text("#toggles"), "0");
    s.click(&counted);
    // The browser queues a details element's toggle event and folds two that are still queued
    // into one (the HTML spec's toggle task tracker): a second click before the first event ran
    // can leave a single event with no change in it. Wait for the first (0.5.2: the run on the
    // shell's scroll padding clicked fast enough to fold them).
    s.wait_until(
        "document.querySelector('#toggles').textContent === '1'",
        2_000,
    );
    s.click(&counted);
    s.wait_until(
        "document.querySelector('#toggles').textContent === '2'",
        2_000,
    );
    assert_eq!(s.text(&at("disclosure-count", "summary .badge")), "3");

    // The summary is a 44 px target with the focus ring for a keyboard.
    assert!(size(&s, &summary).1 >= 43.5);
    focus_with_keyboard(&s, &summary);
    assert_eq!(style(&s, &summary, "outline-width"), "3px");

    // One that starts open does not report its start as a change, only what the person does.
    assert_eq!(s.text("#opened-toggles"), "0");
    s.sleep_ms(300);
    assert_eq!(s.text("#opened-toggles"), "0");
    s.click(&at("disclosure-open-count", "summary"));
    s.wait_until(
        "document.querySelector('#opened-toggles').textContent === '1'",
        2_000,
    );

    // The one that starts open shows its body; the one the person opened shows its list, which
    // a screen reader finds.
    assert!(visible(&at("disclosure-open", ".disclosure-body")));
    s.click(&counted);
    s.wait_until(
        "document.querySelector('#toggles').textContent === '3'",
        2_000,
    );
    s.assert_ax("list", "Sets");
}

// ---- empty state and notice ------------------------------------------------------------------

#[test]
fn empty_state_and_notice() {
    let mut s = Session::new();
    s.check_page("/widgets/empty-notice");
    s.open("/widgets/empty-notice", EN);
    assert_no_inline_style(&s);

    same_as_fixture(&s, &at("empty-state", "> .empty"), "widgets/empty-state");
    same_as_fixture(&s, &at("notice-warn", "> .notice"), "widgets/notice-warn");
    same_as_fixture(
        &s,
        &at("notice-error-announced", "> .notice"),
        "widgets/notice-error-announced",
    );

    // The empty state: the action is a link with its name.
    s.assert_ax("link", "Add a recipe");
    // A notice that is in the page from the start is no live region; an announced one is.
    assert_eq!(s.attr(&at("notice-warn", ".notice"), "role"), None);
    assert_eq!(
        s.attr(&at("notice-error-announced", ".notice"), "role")
            .as_deref(),
        Some("alert")
    );
    assert_eq!(
        s.attr(&at("notice-ok-announced", ".notice"), "role")
            .as_deref(),
        Some("status")
    );
    s.assert_ax("alert", "");
    s.assert_ax("status", "");
    s.assert_ax("button", "Reload");

    // The kind is in the icon as well as the colour: four kinds, four notices with an icon each.
    assert_eq!(s.count(&at("notice-kinds", ".notice > .icon")), 4);

    // A notice that appears is announced: it comes into a page that is already there.
    assert!(s.exists("#notice-slot [role=alert]"));
    s.click(&at("notice-live", "#notice-slot button"));
    assert!(!s.exists("#notice-slot [role=alert]"));
    s.click("#show-notice");
    s.wait_for("#notice-slot [role=alert]", 2_000);
    assert!(s.ax_tree().iter().any(|n| n.role == "alert"));

    // The actions wrap under the text on a phone and stay inside the notice.
    let notice = size(&s, &at("notice-long", ".notice"));
    let action = size(&s, &at("notice-long", ".notice-actions"));
    assert!(action.0 <= notice.0, "{action:?} in {notice:?}");

    // A button in a notice is still a 44 px target.
    assert_tap_size(&s, &at("notice-warn", ".notice-actions .btn"));
}

// ---- card head, rows, tiles ------------------------------------------------------------------

#[test]
fn card_head_rows_and_tiles() {
    let mut s = Session::new();
    s.check_page("/widgets/card-rows-tiles");
    s.open("/widgets/card-rows-tiles", EN);
    assert_no_inline_style(&s);

    same_as_fixture(&s, &at("card-head", ".card-head"), "widgets/card-head");
    same_as_fixture(&s, &at("row-list", "> ul"), "widgets/row-list");
    same_as_fixture(&s, &at("tiles", "> ul"), "widgets/tiles");

    // The heading is a heading, level 2 or 3; the list has its name.
    let h2 = s.ax_of(&at("card-head", ".card-head h2"));
    assert_eq!((h2.role.as_str(), h2.name.as_str()), ("heading", "Today"));
    assert_eq!(h2.prop("level"), "2");
    let h3 = s.ax_of(&at("card-head-variants", ".card-head h3"));
    assert_eq!(h3.name, "Third level");
    assert_eq!(h3.prop("level"), "3");
    s.assert_ax("list", "More rows");
    s.assert_ax("list", "Many apps");

    // The number sits at the right edge of its row.
    let edge: f64 = s.eval(&format!(
        "(() => {{ const row = document.querySelector({r}); const v = row.querySelector('.row-value'); return row.getBoundingClientRect().right - v.getBoundingClientRect().right; }})()",
        r = aba_browser_tests::js_string(&at("row-list", ".row"))
    ));
    assert!(
        edge.abs() < 1.0,
        "the value is {edge} px from the right edge"
    );
    assert_eq!(
        style(&s, &at("row-list", ".row-value"), "text-align"),
        "right"
    );
    assert!(
        style(&s, &at("row-list", ".row-value"), "font-variant-numeric").contains("tabular-nums")
    );

    // A row is 44 px high; a planned tile is no link, the others are.
    assert!(size(&s, &at("row-list", ".row")).1 >= 43.5);
    assert_eq!(s.count(&at("tiles", "a.tile")), 1);
    assert_eq!(s.count(&at("tiles", "span.tile.planned")), 1);
    s.assert_ax("link", "Day Tasks and goals");

    // The heading wraps beside its link; the link keeps its width (at 320 px).
    s.open("/widgets/card-rows-tiles", View::small_phone().lang("en"));
    let long = at("card-head-variants", ".card-head:nth-of-type(3)");
    let heading = size(&s, &format!("{long} h2"));
    let aside = size(&s, &format!("{long} a"));
    assert!(
        heading.1 > 40.0,
        "the heading wraps onto several lines: {heading:?}"
    );
    assert!(aside.0 > 60.0, "the link is not squeezed: {aside:?}");
    s.assert_no_overflow();
}

// ---- avatar and image ------------------------------------------------------------------------

#[test]
fn avatar_and_image() {
    let mut s = Session::new();
    s.check_page("/widgets/avatar-image");
    s.open("/widgets/avatar-image", EN);
    assert_no_inline_style(&s);

    same_as_fixture(
        &s,
        &at("avatar-initials", "> .avatar"),
        "widgets/avatar-initials",
    );
    same_as_fixture(&s, &at("avatar-image", "> img"), "widgets/avatar-image");
    same_as_fixture(&s, &at("image", "img"), "widgets/image");
    same_as_fixture(
        &s,
        &at("image-fallback", ".img-fallback"),
        "widgets/image-fallback",
    );

    // Names: initials and the frame are images with the person's or the picture's name.
    s.assert_ax("image", "Kai Muster");
    s.assert_ax("image", "Tomato soup");
    assert_eq!(s.text(&at("avatar-initials", ".avatar")), "KM");
    let decorative = at("avatar-sizes", ".avatar[aria-hidden]");
    assert!(s.exists(&decorative));
    assert_eq!(s.attr(&decorative, "role"), None);

    // The sizes.
    assert_eq!(size(&s, &at("avatar-sizes", ".avatar.small")), (28.0, 28.0));
    assert_eq!(size(&s, &at("avatar-initials", ".avatar")), (40.0, 40.0));
    assert_eq!(size(&s, &at("avatar-sizes", ".avatar.large")), (64.0, 64.0));

    // A picture that cannot be decoded: the avatar shows the initials, the image its frame, and
    // the app is told.
    s.wait_for(&at("avatar-broken-picture", "span.avatar"), 5_000);
    assert_eq!(s.text(&at("avatar-broken-picture", ".avatar")), "LB");
    assert!(!s.exists(&at("avatar-broken-picture", "img")));
    s.wait_for(&at("image-broken", ".img-fallback"), 5_000);
    let frame = s.ax_of(&at("image-broken", ".img-fallback"));
    assert_eq!(
        (frame.role.as_str(), frame.name.as_str()),
        ("image", "Lemon cake")
    );
    assert_eq!(s.text("#image-failed"), "true");
    assert!(!s.exists(&at("image-broken", "img")));
    s.assert_clean();

    // A picture stays inside its container.
    let (w, _) = size(&s, &at("image", "img"));
    let (frame_w, _) = size(&s, &at("image", ".gallery-frame"));
    assert!(w <= frame_w + 0.5, "{w} in {frame_w}");
}

// ---- slider and radio group ------------------------------------------------------------------

#[test]
fn slider_and_radio_group() {
    let mut s = Session::new();
    s.check_page("/widgets/slider-radio");
    s.open("/widgets/slider-radio", EN);
    assert_no_inline_style(&s);

    same_as_fixture(&s, &at("slider", "> .field-group"), "widgets/slider");
    same_as_fixture(&s, &at("radio-group", "> fieldset"), "widgets/radio-group");

    // The slider: a name, a value text, the keys.
    let input = at("slider", "input");
    let value = at("slider", ".slider-value");
    let slider = s.ax_of(&input);
    assert_eq!(
        (slider.role.as_str(), slider.name.as_str()),
        ("slider", "Weight")
    );
    assert_eq!(s.attr(&input, "aria-valuetext").as_deref(), Some("40 kg"));
    s.focus(&input);
    s.press("ArrowRight");
    assert_eq!(s.text(&value), "42.5 kg");
    assert_eq!(s.attr(&input, "aria-valuetext").as_deref(), Some("42.5 kg"));
    s.press("End");
    assert_eq!(s.text(&value), "100 kg");
    s.press("Home");
    assert_eq!(s.text(&value), "0 kg");
    // A drag with the pointer moves it too.
    s.drag(&input, 80.0, 0.0);
    let after: String = s.text(&value);
    assert_ne!(after, "0 kg", "a drag moved the slider");
    assert_eq!(
        s.attr(&input, "aria-valuetext").as_deref(),
        Some(after.as_str())
    );
    assert!(size(&s, &input).1 >= 43.5, "a slider is 44 px high");

    // Another format, a help line the slider is described by, a disabled slider.
    assert_eq!(s.text(&at("slider-format", ".slider-value")), "5 min");
    let help = s.ax_of(&at("slider-format", "input"));
    assert_eq!(help.description, "Between two sets.");
    assert!(
        s.ax_of(&at(
            "slider-plain-and-disabled",
            ".field-group:nth-of-type(2) input"
        ))
        .prop("disabled")
            == "true"
    );

    // The radio group: a group with a name, cards that are radios.
    s.assert_ax("group", "Plan");
    let light = s.ax_of(&at("radio-group", "input[value=light]"));
    assert_eq!(light.role, "radio");
    assert!(light.name.starts_with("Light"), "{}", light.name);
    assert_eq!(light.prop("checked"), "true");
    assert_eq!(s.text("#plan-chosen"), "light");
    s.click(&at("radio-group", ".radio-card:nth-of-type(2)"));
    assert_eq!(s.text("#plan-chosen"), "full");
    // The arrow keys move the choice back.
    s.focus(&at("radio-group", "input:checked"));
    s.press("ArrowUp");
    assert_eq!(s.text("#plan-chosen"), "light");
    // A card that is on has its own look and the focus ring shows on the card.
    let on = style(
        &s,
        &at("radio-group", ".radio-card:nth-of-type(1)"),
        "background-color",
    );
    let off = style(
        &s,
        &at("radio-group", ".radio-card:nth-of-type(2)"),
        "background-color",
    );
    assert_ne!(on, off);
    focus_with_keyboard(&s, &at("radio-group", "input:checked"));
    assert_eq!(
        style(
            &s,
            &at("radio-group", ".radio-card:nth-of-type(1)"),
            "outline-width"
        ),
        "3px"
    );
    assert!(size(&s, &at("radio-group", ".radio-card")).1 >= 43.5);
    // The hidden legend is still the group's name.
    s.assert_ax("group", "Size");
    assert!(s.exists(&at("radio-group-hidden-label", "legend.sr-only")));
    assert!(s.eval::<bool>(&format!(
        "document.querySelector({}).matches(':disabled')",
        aba_browser_tests::js_string(&at("radio-group-disabled", "input"))
    )));
}

// ---- rating and heart ------------------------------------------------------------------------

#[test]
fn rating_and_heart() {
    let mut s = Session::new();
    s.check_page("/widgets/rating");
    s.open("/widgets/rating", EN);
    assert_no_inline_style(&s);

    same_as_fixture(&s, &at("star-rating", "> fieldset"), "widgets/star-rating");
    same_as_fixture(
        &s,
        &at("star-rating-readonly", "> .stars"),
        "widgets/star-rating-readonly",
    );
    same_as_fixture(&s, &at("heart", "> button"), "widgets/heart");

    // Names: a group, a radio per star ("3 stars"), a shown rating as one image.
    s.assert_ax("group", "Rating");
    s.assert_ax("radio", "3 stars");
    s.assert_ax("radio", "1 star");
    s.assert_ax("image", "4 of 5 stars");
    s.assert_ax("image", "0 of 5 stars");
    s.assert_ax("image", "2 of 3 stars");

    // A tap on a star sets the rating; the keys move it; the stars up to it are filled.
    assert_eq!(s.text("#stars-chosen"), "3");
    assert_eq!(s.count(&at("star-rating", ".star.on")), 3);
    s.click(&at("star-rating", ".star:nth-of-type(5)"));
    assert_eq!(s.text("#stars-chosen"), "5");
    assert_eq!(s.count(&at("star-rating", ".star.on")), 5);
    s.focus(&at("star-rating", "input:checked"));
    s.press("ArrowLeft");
    assert_eq!(s.text("#stars-chosen"), "4");
    assert_eq!(s.count(&at("star-rating", ".star.on")), 4);
    assert_eq!(s.ax_of(&at("star-rating", "input:checked")).name, "4 stars");
    // A filled star has a fill, an empty one only its outline: not colour alone.
    assert_ne!(
        style(&s, &at("star-rating", ".star.on .icon"), "fill"),
        "none"
    );
    assert_eq!(
        style(&s, &at("star-rating", ".star:not(.on) .icon"), "fill"),
        "none"
    );
    assert_tap_size(&s, &at("star-rating", ".star"));
    focus_with_keyboard(&s, &at("star-rating", "input:checked"));
    assert_eq!(
        style(
            &s,
            &at("star-rating", ".star.on:nth-of-type(4)"),
            "outline-width"
        ),
        "3px"
    );

    // The heart: pressed fills it.
    let heart = at("heart", "button");
    assert_eq!(s.ax_of(&heart).prop("pressed"), "true");
    assert_ne!(style(&s, &format!("{heart} .icon"), "fill"), "none");
    s.click(&heart);
    assert_eq!(s.attr(&heart, "aria-pressed").as_deref(), Some("false"));
    assert_eq!(style(&s, &format!("{heart} .icon"), "fill"), "none");
    s.focus(&heart);
    s.press("Enter");
    assert_eq!(s.attr(&heart, "aria-pressed").as_deref(), Some("true"));
    assert_eq!(s.attr(&heart, "title").as_deref(), Some("Favourite"));
    assert_tap_size(&s, &heart);

    // The texts follow the language.
    switch_language(&s, "de");
    s.assert_ax("group", "Bewertung");
    s.assert_ax("image", "4 von 5 Sternen");
    s.assert_ax("radio", "1 Stern");
    s.assert_ax("button", "Favorit");

    // Windows high contrast: a filled star stays filled (a shape, not a colour).
    s.forced_colors(true);
    s.screenshot("rating-forced-colors");
    s.assert_clean();
}

// ---- badges ----------------------------------------------------------------------------------

#[test]
fn badges() {
    let mut s = Session::new();
    s.check_page("/widgets/badge");
    s.open("/widgets/badge", EN);
    assert_no_inline_style(&s);

    same_as_fixture(&s, &at("badge", "> .badge"), "widgets/badge");
    same_as_fixture(
        &s,
        &at("badge-ok-icon", "> .badge"),
        "widgets/badge-ok-icon",
    );

    // The kinds look different and each says its word.
    let kinds = at("badge-kinds", ".badge");
    let colours: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => getComputedStyle(e).backgroundColor + '|' + getComputedStyle(e).color + '|' + getComputedStyle(e).boxShadow)",
        aba_browser_tests::js_string(&kinds)
    ));
    assert_eq!(colours.len(), 5);
    let mut distinct = colours.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), 5, "five kinds, five looks: {colours:?}");
    assert_eq!(s.count(&at("badge-kinds", ".badge .icon")), 1);
    // Twelve badges wrap in their row; the page does not grow wider (check_page covers the rest).
    assert_eq!(s.count(&at("badge-many", ".badge")), 12);
    s.assert_no_overflow();
    s.forced_colors(true);
    assert_eq!(
        style(&s, &at("badge", ".badge"), "border-top-style"),
        "solid",
        "a badge has a border where fills are gone"
    );
}

// ---- table -----------------------------------------------------------------------------------

#[test]
fn data_table() {
    let mut s = Session::new();
    s.check_page("/widgets/table");
    s.open("/widgets/table", EN);
    assert_no_inline_style(&s);

    same_as_fixture(&s, &at("table", "> .table-wrap"), "widgets/table");
    same_as_fixture(
        &s,
        &at("table-sorted", "> .table-wrap"),
        "widgets/table-sorted",
    );

    // The frame is a region named by the caption and can take the focus.
    s.assert_ax("region", "Nutrition");
    s.focus(&at("table", ".table-wrap"));
    assert_eq!(s.focused().role, "region");
    assert_eq!(
        s.ax_of(&at("table", "th:nth-child(1)")).role,
        "columnheader"
    );

    // Numbers are on the right, in tabular figures.
    assert!(matches!(
        style(&s, &at("table", "td.num"), "text-align").as_str(),
        "right" | "end"
    ));
    assert!(style(&s, &at("table", ".table"), "font-variant-numeric").contains("tabular-nums"));

    // Sorting: a click sorts ascending, a second click turns it round, another column starts
    // again, and the focus stays on the button.
    let names = |s: &Session| -> Vec<String> {
        s.eval(&format!(
            "[...document.querySelectorAll({})].map(e => e.textContent.trim())",
            aba_browser_tests::js_string(&at("table-sortable", "tbody tr td:first-child"))
        ))
    };
    let header = |n: u8| at("table-sortable", &format!("th:nth-child({n})"));
    let button = |n: u8| at("table-sortable", &format!("th:nth-child({n}) .th-sort"));
    assert_eq!(names(&s), ["Protein", "Fat", "Carbohydrates"]);
    assert_eq!(s.attr(&header(1), "aria-sort"), None);
    s.click(&button(1));
    assert_eq!(names(&s), ["Carbohydrates", "Fat", "Protein"]);
    assert_eq!(
        s.attr(&header(1), "aria-sort").as_deref(),
        Some("ascending")
    );
    assert_eq!(
        s.focused().text,
        "Name",
        "the focus stays on the header's button"
    );
    s.click(&button(1));
    assert_eq!(names(&s), ["Protein", "Fat", "Carbohydrates"]);
    assert_eq!(
        s.attr(&header(1), "aria-sort").as_deref(),
        Some("descending")
    );
    s.click(&button(2));
    assert_eq!(names(&s), ["Fat", "Protein", "Carbohydrates"]);
    assert_eq!(s.attr(&header(1), "aria-sort"), None);
    assert_eq!(
        s.attr(&header(2), "aria-sort").as_deref(),
        Some("ascending")
    );
    // The keyboard sorts too.
    s.focus(&button(1));
    s.press("Enter");
    assert_eq!(names(&s), ["Carbohydrates", "Fat", "Protein"]);
    s.press(" ");
    assert_eq!(names(&s), ["Protein", "Fat", "Carbohydrates"]);
    assert_tap_size(&s, &button(1));
    focus_with_keyboard(&s, &button(1));
    assert_eq!(style(&s, &button(1), "outline-width"), "3px");

    // A table that is wider than the screen scrolls inside its frame; the page does not.
    s.open("/widgets/table", View::small_phone().lang("en"));
    let (client, scroll): (f64, f64) = {
        let pair: Vec<f64> = s.eval(&format!(
            "(() => {{ const e = document.querySelector({}); return [e.clientWidth, e.scrollWidth]; }})()",
            aba_browser_tests::js_string(&at("table-wide", ".table-wrap"))
        ));
        (pair[0], pair[1])
    };
    assert!(scroll > client, "the frame scrolls: {scroll} in {client}");
    s.assert_no_overflow();

    // No rows: a line that spans every column, in the language of the page.
    assert_eq!(
        s.text(&at("table-empty", "td.table-empty")),
        "Nothing to show"
    );
    assert_eq!(
        s.attr(&at("table-empty", "td.table-empty"), "colspan")
            .as_deref(),
        Some("2")
    );
    switch_language(&s, "de");
    assert_eq!(
        s.text(&at("table-empty", "td.table-empty")),
        "Nichts zu zeigen"
    );
    // A caption for a screen reader only.
    assert!(s.exists(&at("table-hidden-caption", "caption.sr-only")));
    s.assert_ax("region", "Described by the heading above");
}

// ---- every palette ---------------------------------------------------------------------------

/// The pages of the area, as the gallery lists them.
const PAGES: [&str; 17] = [
    "/widgets/buttons",
    "/widgets/progress",
    "/widgets/chips",
    "/widgets/disclosure",
    "/widgets/empty-notice",
    "/widgets/card-rows-tiles",
    "/widgets/avatar-image",
    "/widgets/slider-radio",
    "/widgets/rating",
    "/widgets/badge",
    "/widgets/table",
    // 0.5.0: the chosen card of the radio row, the progress tones, the current and quiet rows,
    // the flash notice, the chips' option states, the stacked table.
    "/widgets/choice-rating-radio",
    "/widgets/choice-progress",
    "/widgets/rows-more",
    "/widgets/notice-more",
    "/widgets/choice-chips",
    "/widgets/table-more",
];

/// Every page in every palette, light and dark: clean and not wider than the screen. The
/// palettes are the theme's; the widgets use tokens only, so each one must look right in
/// all of them. A screenshot of the pages with the most colour in each palette is there to be
/// looked at.
#[test]
fn every_page_in_every_palette_and_scheme() {
    for palette in ["aba", "ember", "ocean", "plum", "contrast"] {
        for dark in [false, true] {
            // One browser per look: a tab stays under 50 loads.
            let mut s = Session::new();
            let view = {
                let view = View::phone().palette(palette);
                if dark { view.dark() } else { view.light() }
            };
            for page in PAGES {
                s.open(page, view);
                assert_eq!(s.attr("html", "data-palette").as_deref(), Some(palette));
                s.assert_clean();
                s.assert_no_overflow();
                if matches!(
                    page,
                    "/widgets/chips"
                        | "/widgets/empty-notice"
                        | "/widgets/table"
                        | "/widgets/choice-rating-radio"
                        | "/widgets/choice-progress"
                        | "/widgets/rows-more"
                        | "/widgets/notice-more"
                ) {
                    let name = page.trim_start_matches("/widgets/");
                    s.screenshot(&format!("{name}-{}", view.slug()));
                }
            }
        }
    }
}

// ---- 0.4.1 fixes -----------------------------------------------------------------------------

/// The box of the first element at `selector`: `[left, top, width, height]` in px.
fn rect(s: &Session, selector: &str) -> [f64; 4] {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; }})()",
        aba_browser_tests::js_string(selector)
    ))
}

/// How many lines the text of every element at `selector` takes (one number per element).
fn lines(s: &Session, selector: &str) -> Vec<usize> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {{ const r = document.createRange(); r.selectNodeContents(e); return new Set([...r.getClientRects()].filter(x => x.width > 0).map(x => Math.round(x.top))).size; }})",
        aba_browser_tests::js_string(selector)
    ))
}

#[test]
fn a_meter_and_a_progress_bar_keep_their_width_in_a_table_cell() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), EN.dark()] {
        s.open("/widgets/progress", view);
        s.assert_no_overflow();
        let table = at("progress-in-table", "table");
        let labels = lines(&s, &format!("{table} .progress-label"));
        assert_eq!(labels.len(), 4);
        assert!(
            labels.iter().all(|n| *n == 1),
            "a label broke apart in its cell at {}: {labels:?}",
            view.slug()
        );
        for bar in ["meter", "progress"] {
            let widths: Vec<f64> = s.eval(&format!(
                "[...document.querySelectorAll({})].map(e => e.getBoundingClientRect().width)",
                aba_browser_tests::js_string(&format!("{table} .{bar}"))
            ));
            assert!(
                widths.iter().all(|w| *w >= 90.0),
                "the {bar} collapsed at {}: {widths:?}",
                view.slug()
            );
        }
        s.screenshot(&format!("progress-in-table-{}", view.slug()));
    }
    s.assert_clean();
}

#[test]
fn a_long_row_value_goes_under_the_title_instead_of_squeezing_it() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), EN.dark()] {
        s.open("/widgets/card-rows-tiles", view);
        s.assert_no_overflow();
        let titles = lines(&s, &at("row-long-value", ".row-title"));
        assert_eq!(
            titles,
            vec![1, 1],
            "a title was squeezed at {}",
            view.slug()
        );
        let title = rect(&s, &at("row-long-value", ".row-title"));
        let value = rect(&s, &at("row-long-value", ".row-value"));
        assert!(title[2] >= 50.0, "the title is {title:?}");
        assert!(
            value[1] >= title[1] + title[3] - 1.0,
            "the long value stands beside the title: {value:?} {title:?}"
        );
        // A short value still stands beside its title, at the right edge.
        let short = rect(&s, &at("row-list", ".row-value"));
        let first = rect(&s, &at("row-list", ".row-title"));
        assert!((short[1] - first[1]).abs() < 16.0, "{short:?} {first:?}");
        s.screenshot(&format!("rows-long-value-{}", view.slug()));
    }
    s.assert_clean();
}

#[test]
fn a_heading_after_rows_or_pairs_keeps_its_distance() {
    let mut s = Session::new();
    for view in [
        View::small_phone().lang("en"),
        View::desktop().lang("en").dark(),
    ] {
        s.open("/widgets/card-rows-tiles", view);
        let card = at("card-rows-heading", ".card");
        let rows = rect(&s, &format!("{card} .rows"));
        let pairs = rect(&s, &format!("{card} .kv"));
        let headings: Vec<[f64; 4]> = s.eval(&format!(
            "[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; }})",
            aba_browser_tests::js_string(&format!("{card} > h3"))
        ));
        assert_eq!(headings.len(), 2);
        let after_rows = headings[0][1] - (rows[1] + rows[3]);
        let after_pairs = headings[1][1] - (pairs[1] + pairs[3]);
        assert!(
            after_rows >= 16.0 && after_pairs >= 16.0,
            "the headings sit {after_rows} and {after_pairs} px under the lists at {}",
            view.slug()
        );
        s.screenshot(&format!("card-rows-heading-{}", view.slug()));
    }
    s.assert_clean();
}

#[test]
fn a_card_head_link_is_a_44_px_target_on_the_heading_line() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), View::desktop().lang("en")] {
        s.open("/widgets/card-rows-tiles", view);
        assert_tap_size(&s, &at("card-head", ".card-head > a"));
        let head = rect(&s, &at("card-head", ".card-head"));
        let heading = rect(&s, &at("card-head", ".card-head h2"));
        let link = rect(&s, &at("card-head", ".card-head > a"));
        assert!(
            head[3] < 30.0,
            "the line grew to {} px at {}",
            head[3],
            view.slug()
        );
        // The link's text ends where the head ends, give or take its padding.
        assert!(
            link[0] + link[2] <= head[0] + head[2] + 8.5,
            "{link:?} {head:?}"
        );
        assert!((heading[1] + heading[3] / 2.0 - (link[1] + link[3] / 2.0)).abs() < 3.0);
        // A LinkButton in a card head keeps the button's own frame: no text-link padding and
        // no negative margins that would push its border into the card's padding.
        let button = at("card-head-variants", ".card-head:nth-of-type(4) > a.btn");
        assert_eq!(style(&s, &button, "padding-left"), "16px");
        assert_eq!(style(&s, &button, "margin-top"), "0px");
        assert_eq!(style(&s, &button, "margin-right"), "0px");
    }
    s.assert_clean();
}

#[test]
fn a_wrapped_label_of_a_big_link_button_stays_centred() {
    let mut s = Session::new();
    s.open("/widgets/buttons", View::small_phone().lang("en"));
    let label = at("big-link-long-label", "a.btn.big > span");
    assert!(
        lines(&s, &label)[0] >= 2,
        "the label must wrap for this check"
    );
    assert_eq!(style(&s, &label, "text-align"), "center");
    assert_eq!(
        style(&s, &at("big-link-long-label", "a.btn.big"), "text-align"),
        "center"
    );
    s.screenshot("big-link-long-label-320");
    s.assert_clean();
}

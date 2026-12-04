//! Owner: W1 (existing widgets). Browser tests of the widgets of 0.3 (gallery area `/existing/...`):
//! every page in every view (`check_page`), the ARIA tabs pattern with arrow, Home and End keys,
//! the segmented control as one Tab stop, announced field errors and the fields' keyboard rules,
//! toasts that pause on hover and focus, hand the focus on and go by a swipe, errors as alerts,
//! ConfirmSheet's focus on the safe button and back to its opener, the backdrop, the Shell's
//! title, lang and focus after a navigation and its sections, the stepper's focus at the end of
//! its range, the search field, the back-gesture layers, forced colours and reduced motion.
//!
//! Run: see docs/conventions.md, "Browser tests" (one Chrome per `Session`, at most
//! `ABA_BROWSERS` at once).

use aba_browser_tests::{Session, View, js_string};
use chromiumoxide::layout::Point;

/// The mouse over the middle of `selector` (no button pressed).
fn hover(s: &Session, selector: &str) {
    let element = s
        .block_on(s.page().find_element(selector))
        .unwrap_or_else(|e| panic!("no element {selector}: {e}"));
    s.block_on(element.hover())
        .unwrap_or_else(|e| panic!("hover {selector}: {e}"));
}

/// The mouse to a point of the viewport.
fn mouse_to(s: &Session, x: f64, y: f64) {
    s.block_on(s.page().move_mouse(Point::new(x, y)))
        .unwrap_or_else(|e| panic!("move the mouse to {x},{y}: {e}"));
}

/// A click at a point of the viewport.
fn click_at(s: &Session, x: f64, y: f64) {
    s.block_on(s.page().click(Point::new(x, y)))
        .unwrap_or_else(|e| panic!("click at {x},{y}: {e}"));
}

/// The value of an input.
fn value(s: &Session, selector: &str) -> String {
    s.eval(&format!(
        "document.querySelector({}).value",
        js_string(selector)
    ))
}

/// Whether `selector` matches an element that takes room on the page (not `display: none`).
fn shown(s: &Session, selector: &str) -> bool {
    s.eval(&format!(
        "(() => {{ const e = document.querySelector({}); return !!e && e.getClientRects().length > 0; }})()",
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

/// Waits until the page stops scrolling (a key's smooth scroll runs on after the key).
fn settle_scroll(s: &Session) {
    let mut last: f64 = s.eval("scrollY");
    for _ in 0..40 {
        s.sleep_ms(100);
        let now: f64 = s.eval("scrollY");
        if now == last {
            return;
        }
        last = now;
    }
    panic!("the page kept scrolling");
}

/// Waits until the focused element's text is `text`.
fn wait_focus_text(s: &Session, text: &str) {
    s.wait_until(
        &format!(
            "(document.activeElement && document.activeElement.textContent.trim() === {})",
            js_string(text)
        ),
        3000,
    );
}

const PAGES: [&str; 10] = [
    "/existing/feedback",
    "/existing/toasts",
    "/existing/sheets",
    "/existing/choice",
    "/existing/stepper",
    "/existing/search",
    "/existing/fields",
    "/existing/shell",
    "/existing/icons",
    "/existing/layers",
];

#[test]
fn the_first_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in &PAGES[..5] {
        s.check_page(page);
    }
}

#[test]
fn the_other_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in &PAGES[5..] {
        s.check_page(page);
    }
    // English too: the built-in texts switch with the language.
    for page in ["/existing/fields", "/existing/shell"] {
        s.open(page, View::phone().lang("en"));
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!(
            "{}-390-en",
            page.trim_start_matches('/').replace('/', "-")
        ));
    }
}

#[test]
fn spinner_and_error_box_announce_and_retry() {
    let mut s = Session::new();
    s.open("/existing/feedback", View::phone().lang("en"));
    assert_eq!(s.ax_of("[data-state='spinner'] .loading").role, "status");
    assert_eq!(s.text("[data-state='spinner'] .loading"), "Loading …");
    assert_eq!(s.ax_of("[data-state='error-box'] .error-box").role, "alert");
    s.assert_ax("button", "Try again");
    s.click("[data-state='error-box-details-retry'] button");
    assert_eq!(
        s.text("[data-state='error-box-details-retry'] p.muted"),
        "Retried 1 times."
    );
    // German: the built-in texts.
    s.open("/existing/feedback", View::phone());
    assert_eq!(s.text("[data-state='spinner'] .loading"), "Lädt …");
    s.assert_ax("button", "Erneut versuchen");
    s.assert_clean();
}

#[test]
fn tabs_follow_the_aria_tabs_pattern() {
    let mut s = Session::new();
    s.open("/existing/choice", View::phone().lang("en"));
    let tabs = "[data-state='tabs'] [role=tab]";
    let panel = "[data-state='tabs'] [role=tabpanel]";
    s.assert_ax("tablist", "Recipe parts");
    let ids: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(t => t.id)",
        js_string(tabs)
    ));
    assert_eq!(ids.len(), 3);
    let panel_id = s.attr(panel, "id").expect("the panel's id");
    for id in &ids {
        let sel = format!("#{id}");
        assert_eq!(
            s.attr(&sel, "aria-controls").as_deref(),
            Some(panel_id.as_str())
        );
    }
    let check = |s: &Session, chosen: usize, text: &str| {
        for (i, id) in ids.iter().enumerate() {
            let sel = format!("#{id}");
            let selected = if i == chosen { "true" } else { "false" };
            let stop = if i == chosen { "0" } else { "-1" };
            assert_eq!(
                s.attr(&sel, "aria-selected").as_deref(),
                Some(selected),
                "{id}"
            );
            assert_eq!(s.attr(&sel, "tabindex").as_deref(), Some(stop), "{id}");
        }
        assert_eq!(s.focused().id, ids[chosen], "the focus follows the choice");
        assert_eq!(
            s.attr(panel, "aria-labelledby").as_deref(),
            Some(ids[chosen].as_str())
        );
        assert_eq!(s.text(panel), text);
    };
    s.focus(&format!("#{}", ids[0]));
    s.press("ArrowRight");
    check(&s, 1, "Mix, rest, bake.");
    s.press("ArrowRight");
    check(&s, 2, "A note about the oven.");
    s.press("ArrowRight");
    check(&s, 0, "Flour, water, salt.");
    s.press("ArrowLeft");
    check(&s, 2, "A note about the oven.");
    s.press("Home");
    check(&s, 0, "Flour, water, salt.");
    s.press("End");
    check(&s, 2, "A note about the oven.");
    // Up and down are left to the page (a horizontal tablist).
    s.press("ArrowDown");
    check(&s, 2, "A note about the oven.");
    // Tab goes on into the panel, Shift+Tab back to the chosen tab.
    s.press("Tab");
    assert_eq!(s.focused().role, "tabpanel");
    s.press("Shift+Tab");
    assert_eq!(s.focused().id, ids[2]);
    // The marked tab says so in words, not by its dot alone.
    let marked = s.ax_of(&format!("#{}", ids[2]));
    assert_eq!(marked.role, "tab");
    assert!(
        marked.name.contains("Notes") && marked.name.contains("(marked)"),
        "{marked:?}"
    );
    assert_eq!(s.ax_of(&format!("#{}", ids[0])).name, "Ingredients");
    // The panel is named by the chosen tab.
    let named = s.ax_of(panel);
    assert_eq!(named.role, "tabpanel");
    assert_eq!(named.name, marked.name);
    // A click chooses too (once the page's own smooth scroll from ArrowDown above has ended,
    // or the click lands where the tab was).
    settle_scroll(&s);
    s.click(&format!("#{}", ids[1]));
    s.wait_until(
        &format!(
            "document.getElementById({}).getAttribute('aria-selected') === 'true'",
            js_string(&ids[1])
        ),
        2000,
    );
    assert_eq!(s.text(panel), "Mix, rest, bake.");
    s.screenshot("tabs-390-en");
    s.assert_clean();
}

#[test]
fn a_segmented_control_is_one_tab_stop_that_moves_with_the_arrows() {
    let mut s = Session::new();
    s.open("/existing/choice", View::phone().lang("en"));
    let group = "[data-state='segmented'] .segmented-options";
    let pressed = format!("{group} [aria-pressed=true]");
    assert_eq!(s.text(&pressed), "Medium");
    assert_eq!(s.count(&format!("{group} [tabindex='0']")), 1);
    s.focus(&pressed);
    s.press("ArrowRight");
    assert_eq!(s.text(&pressed), "Large");
    assert_eq!(s.focused().text, "Large");
    assert_eq!(
        s.text("[data-state='segmented'] p.muted"),
        "Size 3 (changed 1 times)."
    );
    s.press("ArrowRight");
    assert_eq!(s.focused().text, "Small", "wraps");
    s.press("End");
    assert_eq!(s.focused().text, "Large");
    s.press("Home");
    assert_eq!(s.focused().text, "Small");
    s.press("ArrowUp");
    assert_eq!(s.focused().text, "Large", "up and down move too");
    assert_eq!(s.text(&pressed), "Large");
    // Tab leaves the group: the next stop is the next control's chosen button.
    s.press("Tab");
    assert_eq!(s.focused().text, "List");
    // A class per option, a disabled control.
    assert!(s.exists("[data-state='segmented-classes'] button.level-3[aria-pressed=true]"));
    assert_eq!(
        s.count("[data-state='segmented-disabled'] button:disabled"),
        2
    );
    // The legend names the group; the hidden one too.
    s.assert_ax("group", "Size");
    s.assert_ax("group", "View");
    s.assert_clean();
}

#[test]
fn field_errors_are_announced_and_the_fields_keep_their_rules() {
    let mut s = Session::new();
    s.open("/existing/fields", View::phone().lang("en"));
    // An error that appears is an alert and describes its field.
    assert!(!s.exists("#shop-field-error"));
    s.click("[data-state='text-check'] button");
    s.wait_for("#shop-field-error", 2000);
    assert_eq!(
        s.attr("#shop-field-error", "role").as_deref(),
        Some("alert")
    );
    assert_eq!(s.ax_of("#shop-field-error").role, "alert");
    assert_eq!(
        s.attr("#shop-field", "aria-invalid").as_deref(),
        Some("true")
    );
    let field = s.ax_of("#shop-field");
    assert_eq!(field.name, "Shop");
    assert!(field.description.contains("Name the shop."), "{field:?}");
    // Fixed: the line goes and the field is valid again.
    s.focus("#shop-field");
    s.type_text("Corner shop");
    s.click("[data-state='text-check'] button");
    s.wait_until("!document.querySelector('#shop-field-error')", 2000);
    assert_eq!(s.attr("#shop-field", "aria-invalid"), None);

    // A number field: a minus in front, one separator, no letters; the unit describes it.
    s.focus("#change-field");
    s.press("Control+a");
    s.type_text("x-3,5,1kg");
    assert_eq!(value(&s, "#change-field"), "-3,51");
    let change = s.ax_of("#change-field");
    assert_eq!(change.name, "Change");
    assert!(change.description.contains("kg"), "{change:?}");
    assert!(
        change.description.contains("A loss is negative."),
        "{change:?}"
    );
    // A number field without `negative` drops the minus.
    s.focus("[data-state='number'] input");
    s.press("Control+a");
    s.type_text("-12.5");
    assert_eq!(value(&s, "[data-state='number'] input"), "12.5");

    // At most 12 characters; Enter adds.
    s.focus("#quick-add");
    s.type_text("Eggs");
    s.press("Enter");
    assert_eq!(
        s.text("[data-state='text-limit-enter'] p.muted"),
        "Added: Eggs"
    );
    assert_eq!(value(&s, "#quick-add"), "");
    assert_eq!(s.attr("#quick-add", "maxlength").as_deref(), Some("12"));

    // Disabled and read-only.
    let locked = "[data-state='text-disabled-readonly'] div.field-group:first-of-type input";
    assert!(s.eval::<bool>(&format!(
        "document.querySelector({}).disabled",
        js_string(locked)
    )));
    let filled = "[data-state='text-disabled-readonly'] div.field-group:last-of-type input";
    s.focus(filled);
    s.type_text("more");
    assert_eq!(value(&s, filled), "Set by the app");

    // The kinds: type and what the browser may fill in.
    let kinds: Vec<(String, String)> = s.eval(
        "[...document.querySelectorAll(\"[data-state='text-kinds'] input\")].map(i => [i.type, i.getAttribute('autocomplete') || ''])",
    );
    let kinds: Vec<(&str, &str)> = kinds
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    assert_eq!(
        kinds,
        [
            ("email", "email"),
            ("password", "current-password"),
            ("url", "url"),
            ("tel", "tel"),
            ("date", ""),
            ("time", "")
        ]
    );

    // A switch: a checkbox underneath, named by its label; a click on the label flips it.
    let switch = "[data-state='switch'] input";
    let node = s.ax_of(switch);
    assert_eq!(node.role, "switch");
    assert_eq!(node.name, "Dark mode on this device");
    assert!(node.description.contains("Only here."), "{node:?}");
    s.click("[data-state='switch'] label");
    assert!(s.eval::<bool>(&format!(
        "document.querySelector({}).checked",
        js_string(switch)
    )));
    s.focus(switch);
    s.press(" ");
    assert!(!s.eval::<bool>(&format!(
        "document.querySelector({}).checked",
        js_string(switch)
    )));
    // A box that must be ticked: the error is announced and marks the box.
    s.click("[data-state='checkbox-required'] button");
    s.wait_for(
        "[data-state='checkbox-required'] .field-error[role=alert]",
        2000,
    );
    assert_eq!(
        s.attr("[data-state='checkbox-required'] input", "aria-invalid")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        s.attr("[data-state='checkbox-required'] input", "aria-required")
            .as_deref(),
        Some("true")
    );
    // A select: the value and a disabled one.
    assert_eq!(value(&s, "[data-state='select'] select"), "1");
    assert!(s.eval::<bool>(
        "document.querySelector(\"[data-state='select-disabled'] select\").disabled"
    ));
    // The app's own control in the frame: named by the label, described by the help line.
    let own = s.ax_of("#colour-field");
    assert_eq!(own.name, "Colour");
    assert!(own.description.contains("own"), "{own:?}");
    s.screenshot("fields-error-390-en");
    s.assert_clean();
}

#[test]
fn toasts_hold_while_hovered_or_focused_and_go_on_after() {
    let mut s = Session::new();
    s.open("/existing/toasts", View::phone().lang("en"));
    let toast = ".toasts .toast";
    // Hover: a 1.5 s toast stays while the pointer is over it.
    s.click("[data-show=short]");
    s.wait_for(toast, 2000);
    hover(&s, toast);
    s.sleep_ms(2600);
    assert_eq!(s.count(toast), 1, "held while hovered");
    mouse_to(&s, 2.0, 2.0);
    s.sleep_ms(800);
    assert_eq!(s.count(toast), 1, "runs on with at least 1.5 s");
    s.wait_until(
        "document.querySelectorAll('.toasts .toast').length === 0",
        3000,
    );
    // Focus: the same while the focus is in it.
    s.click("[data-show=short]");
    s.wait_for(toast, 2000);
    mouse_to(&s, 2.0, 2.0);
    s.focus(".toasts .toast .icon-btn");
    s.sleep_ms(2600);
    assert_eq!(s.count(toast), 1, "held while focused");
    s.focus("[data-show=info]");
    s.wait_until(
        "document.querySelectorAll('.toasts .toast').length === 0",
        3500,
    );
    // Without a hold it goes after its time (3 s for a confirmation).
    s.click("[data-show=info]");
    s.wait_for(toast, 2000);
    mouse_to(&s, 2.0, 2.0);
    s.sleep_ms(2000);
    assert_eq!(s.count(toast), 1);
    s.wait_until(
        "document.querySelectorAll('.toasts .toast').length === 0",
        3000,
    );
    s.assert_clean();
}

#[test]
fn toasts_are_alerts_for_errors_take_keys_undo_and_a_swipe() {
    let mut s = Session::new();
    s.open("/existing/toasts", View::phone().lang("en"));
    // An error is an alert inside the polite area; a confirmation is not.
    s.click("[data-show=error]");
    s.wait_for(".toasts .toast.error", 2000);
    assert_eq!(
        s.attr(".toasts .toast.error", "role").as_deref(),
        Some("alert")
    );
    assert_eq!(s.ax_of(".toasts .toast.error").role, "alert");
    assert_eq!(s.attr(".toasts", "role").as_deref(), Some("status"));
    assert_eq!(s.attr(".toasts", "aria-live").as_deref(), Some("polite"));
    s.assert_ax("button", "Dismiss");
    s.screenshot("toast-error-390-en");
    s.click(".toasts .toast.error .icon-btn");
    s.wait_until("!document.querySelector('.toasts .toast.error')", 2000);

    // The x by key hands the focus to the next toast's x.
    s.click("[data-show=sticky]");
    s.click("[data-show=sticky]");
    s.wait_until(
        "document.querySelectorAll('.toasts .toast').length === 2",
        2000,
    );
    s.focus(".toasts .toast:first-child .icon-btn");
    s.press("Enter");
    s.wait_until(
        "document.querySelectorAll('.toasts .toast').length === 1",
        2000,
    );
    let focused = s.focused();
    assert_eq!(focused.label, "Dismiss");
    assert!(focused.class.contains("icon-btn"), "{focused:?}");
    s.press("Enter");
    s.wait_until(
        "document.querySelectorAll('.toasts .toast').length === 0",
        2000,
    );

    // Undo: the action runs once and the toast goes.
    s.click("[data-show=undo]");
    s.wait_for(".toasts .toast-action", 2000);
    s.click(".toasts .toast-action");
    assert_eq!(s.text("[data-state='trigger'] p.muted"), "Restored.");
    s.wait_until("!document.querySelector('.toasts .toast')", 2000);

    // A short drag sideways stays a tap, a long one dismisses.
    s.click("[data-show=sticky]");
    s.wait_for(".toasts .toast", 2000);
    s.drag(".toasts .toast .toast-text", 20.0, 0.0);
    s.sleep_ms(200);
    assert_eq!(s.count(".toasts .toast"), 1, "a short drag keeps it");
    s.drag(".toasts .toast .toast-text", 140.0, 4.0);
    s.wait_until("!document.querySelector('.toasts .toast')", 2000);
    // A drag up and down is not a swipe.
    s.click("[data-show=sticky]");
    s.wait_for(".toasts .toast", 2000);
    s.drag(".toasts .toast .toast-text", 10.0, -80.0);
    s.sleep_ms(200);
    assert_eq!(s.count(".toasts .toast"), 1);
    // German: the x's built-in name.
    s.open("/existing/toasts", View::phone());
    s.click("[data-show=sticky]");
    s.wait_for(".toasts .toast", 2000);
    s.assert_ax("button", "Ausblenden");
    s.assert_clean();
}

#[test]
fn a_confirm_sheet_opens_on_cancel_and_gives_the_focus_back() {
    let mut s = Session::new();
    s.open("/existing/sheets", View::phone().lang("en"));
    let opener = "[data-open=confirm]";
    s.focus(opener);
    s.press("Enter");
    s.wait_for("dialog.sheet[open]", 2000);
    wait_focus_text(&s, "Cancel");
    let dialog = s.ax_of("dialog.sheet[open]");
    assert_eq!(dialog.role, "dialog");
    assert_eq!(dialog.name, "Delete the list?");
    assert_eq!(
        dialog.description,
        "Its entries go too. This cannot be undone."
    );
    s.screenshot("confirm-open-390-en");
    // Escape cancels and the focus goes back to the button that opened it.
    s.press("Escape");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    s.wait_until(
        &format!(
            "document.activeElement === document.querySelector({})",
            js_string(opener)
        ),
        2000,
    );
    assert_eq!(
        s.text("[data-state='confirm-sheet'] p.muted"),
        "The list is there."
    );
    // Confirm.
    s.click(opener);
    s.wait_for("dialog.sheet[open]", 2000);
    s.click("dialog.sheet[open] .btn.danger");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    assert_eq!(
        s.text("[data-state='confirm-sheet'] p.muted"),
        "The list was deleted."
    );
    // Busy: the confirm button is disabled and says so; the sheet stays.
    s.click("[data-open=busy]");
    s.wait_for("dialog.sheet[open]", 2000);
    wait_focus_text(&s, "Cancel");
    s.click("dialog.sheet[open] .btn.primary");
    s.wait_until(
        "document.querySelector('dialog.sheet[open] .btn.primary').disabled",
        2000,
    );
    assert_eq!(
        s.attr("dialog.sheet[open] .btn.primary", "aria-busy")
            .as_deref(),
        Some("true")
    );
    s.press("Escape");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    // German: the safe button's built-in text.
    s.open("/existing/sheets", View::phone());
    s.click(opener);
    s.wait_for("dialog.sheet[open]", 2000);
    wait_focus_text(&s, "Abbrechen");
    s.assert_ax("button", "Schließen");
    s.assert_clean();
}

#[test]
fn a_sheet_closes_by_its_backdrop_but_not_by_a_drag_out_of_it() {
    let mut s = Session::new();
    s.open("/existing/sheets", View::phone().lang("en"));
    s.click("[data-open=sheet]");
    s.wait_for("dialog.sheet[open]", 2000);
    // The focus starts on the close button (no element asks for it); a toast shows inside.
    assert_eq!(s.focused().label, "Close");
    s.click("dialog.sheet[open] .sheet-body .btn");
    s.wait_for("dialog.sheet[open] .toasts.in-sheet .toast", 2000);
    assert_eq!(
        s.count(".toasts:not(.in-sheet) .toast"),
        0,
        "the page's area is empty while a sheet is open"
    );
    s.screenshot("sheet-toast-390-en");
    // A click on the backdrop (above the bottom sheet) closes it, and the page's toast area
    // shows the toast again (it lives 4 s).
    click_at(&s, 195.0, 20.0);
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    assert_eq!(s.count(".toasts:not(.in-sheet) .toast"), 1);
    // A press that starts in the sheet and ends on the backdrop keeps it open.
    s.click("[data-open=sheet]");
    s.wait_for("dialog.sheet[open]", 2000);
    s.drag("dialog.sheet[open] .sheet-body p", 0.0, -420.0);
    s.sleep_ms(200);
    assert!(
        s.exists("dialog.sheet[open]"),
        "a drag out of the sheet keeps it"
    );
    click_at(&s, 195.0, 20.0);
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    // The close button closes too, on a desktop where the sheet is a centred panel.
    s.open("/existing/sheets", View::desktop().dark().lang("en"));
    s.click("[data-open=long]");
    s.wait_for("dialog.sheet[open]", 2000);
    s.assert_no_overflow();
    s.screenshot("long-sheet-1280-dark");
    s.click("dialog.sheet[open] .sheet-head .icon-btn");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    s.assert_clean();
}

#[test]
fn the_shell_sets_title_and_lang_and_moves_the_focus_to_main() {
    let mut s = Session::new();
    s.open("/existing/shell", View::desktop().lang("en"));
    assert_eq!(s.eval::<String>("document.title"), "Today · Planner");
    assert_eq!(s.attr("html", "lang").as_deref(), Some("en"));
    s.assert_ax("navigation", "Main navigation");
    assert_eq!(s.text(".nav-link[aria-current=page]"), "Today");
    // The side navigation shows its section heading and its line.
    assert!(shown(&s, ".nav-section .nav-heading"));
    assert_eq!(s.text(".nav-heading"), "Planning");
    assert!(shown(&s, ".nav-sep"));
    assert_eq!(s.attr(".nav-sep", "aria-hidden").as_deref(), Some("true"));
    s.screenshot("shell-1280-en");
    // A navigation: the title follows, the focus goes to main, the current tab moves.
    s.click(".nav-link[href*='p=lists']");
    s.wait_until("document.title === 'Lists · Planner'", 3000);
    s.wait_until(
        "document.activeElement && document.activeElement.id === 'main'",
        3000,
    );
    assert_eq!(s.text(".nav-link[aria-current=page]"), "Lists");
    assert_eq!(s.text("main h1"), "Lists");
    // A link in the content does the same.
    s.click("[data-go=notes]");
    s.wait_until("document.title === 'Notes · Planner'", 3000);
    s.wait_until(
        "document.activeElement && document.activeElement.id === 'main'",
        3000,
    );
    // The skip link: the first Tab stop, and it leads to main.
    s.open("/existing/shell", View::desktop().lang("en"));
    s.press("Tab");
    let skip = s.focused();
    assert_eq!(skip.class, "skip-link");
    assert_eq!(skip.text, "Skip to content");
    s.press("Enter");
    s.wait_until(
        "document.activeElement && document.activeElement.id === 'main'",
        3000,
    );
    // On a phone: a tab bar without headings and lines; German built-in texts and lang.
    s.open("/existing/shell", View::phone());
    assert!(!shown(&s, ".nav-section"));
    assert!(!shown(&s, ".nav-sep"));
    assert_eq!(s.attr("html", "lang").as_deref(), Some("de"));
    s.assert_ax("navigation", "Hauptnavigation");
    assert_eq!(s.text(".skip-link"), "Zum Inhalt springen");
    assert_eq!(s.count(".nav-link"), 5);
    s.assert_no_overflow();
    s.assert_clean();
}

#[test]
fn the_stepper_keeps_its_focus_at_the_end_of_its_range() {
    let mut s = Session::new();
    s.open("/existing/stepper", View::phone().lang("en"));
    let state = "[data-state='stepper-half-unit']";
    let plus = format!("{state} .icon-btn[aria-label='Increase']");
    s.assert_ax("group", "Weight");
    assert_eq!(s.text(&format!("{state} output")), "2.5 kg");
    s.focus(&plus);
    for _ in 0..6 {
        s.press("Enter");
    }
    assert_eq!(s.text(&format!("{state} output")), "5 kg");
    assert_eq!(s.attr(&plus, "aria-disabled").as_deref(), Some("true"));
    assert_eq!(s.focused().label, "Increase", "the focus stays on +");
    let node = s.ax_of(&plus);
    assert_eq!(node.prop("disabled"), "true", "{node:?}");
    // Down again: + is available again, − counts.
    s.press("Shift+Tab");
    assert_eq!(s.focused().label, "Decrease");
    s.press("Enter");
    assert_eq!(s.text(&format!("{state} output")), "4.5 kg");
    assert_eq!(s.attr(&plus, "aria-disabled"), None);
    // The app's own format; the end already reached.
    assert_eq!(s.text("[data-state='stepper-comma'] output"), "1,50 kg");
    assert_eq!(
        s.attr(
            "[data-state='stepper-at-max'] .icon-btn[aria-label='Increase']",
            "aria-disabled"
        )
        .as_deref(),
        Some("true")
    );
    s.assert_clean();
}

#[test]
fn the_search_field_clears_by_its_button_and_escape() {
    let mut s = Session::new();
    s.open("/existing/search", View::phone().lang("en"));
    let field = "[data-state='empty'] input";
    s.focus(field);
    s.type_text("eggs");
    s.wait_for("[data-state='empty'] .search-clear", 2000);
    s.assert_ax("button", "Clear search");
    s.click("[data-state='empty'] .search-clear");
    assert_eq!(value(&s, field), "");
    assert_eq!(s.focused().tag, "input", "the focus stays in the field");
    assert!(!s.exists("[data-state='empty'] .search-clear"));
    s.type_text("x");
    s.press("Escape");
    assert_eq!(value(&s, field), "");
    // Enter runs the app's search.
    s.focus("[data-state='on-enter'] input");
    s.type_text("bread");
    s.press("Enter");
    assert_eq!(
        s.text("[data-state='on-enter'] p.muted"),
        "Searched for: bread"
    );
    s.assert_ax("searchbox", "Find a recipe");
    s.assert_clean();
}

#[test]
fn the_back_gesture_closes_the_top_layer_first() {
    let mut s = Session::new();
    s.open("/existing/layers", View::phone().lang("en"));
    let length = |s: &Session| -> u32 { s.eval("history.length") };
    let start = length(&s);
    s.click("[data-open=panel]");
    s.wait_for("[data-layer=panel]", 2000);
    assert_eq!(length(&s), start + 1);
    s.click("[data-open=picker]");
    s.wait_for("[data-layer=picker]", 2000);
    assert_eq!(length(&s), start + 2);
    s.eval_json("history.back()");
    s.wait_until("!document.querySelector('[data-layer=picker]')", 2000);
    assert!(s.exists("[data-layer=panel]"), "only the top layer closes");
    s.eval_json("history.back()");
    s.wait_until("!document.querySelector('[data-layer=panel]')", 2000);
    // Closed from the page: the entry goes too (the state is a page's again).
    s.click("[data-open=panel]");
    s.wait_for("[data-layer=panel]", 2000);
    s.click("[data-close=panel]");
    s.wait_until("!document.querySelector('[data-layer=panel]')", 2000);
    s.wait_until(
        "!(typeof history.state === 'string' && history.state.startsWith('aba-layer:'))",
        2000,
    );
    // A guard holds a sheet with unsaved changes against back and Escape.
    s.click("[data-open=form]");
    s.wait_for("dialog.sheet[open]", 2000);
    s.click("dialog.sheet[open] .check-line");
    s.eval_json("history.back()");
    s.wait_for("dialog.sheet[open] p.note", 2000);
    assert!(s.exists("dialog.sheet[open]"), "held by its guard");
    s.press("Escape");
    s.sleep_ms(300);
    assert!(s.exists("dialog.sheet[open]"), "Escape is held too");
    s.click("dialog.sheet[open] .check-line");
    s.eval_json("history.back()");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    // close_then runs after the step back.
    s.click("[data-open=then]");
    s.wait_for("[data-layer=then]", 2000);
    s.click("[data-close=then]");
    s.wait_until(
        "document.querySelector(\"[data-state='close-then'] p.muted\").textContent === 'Ran after the step back.'",
        2000,
    );
    assert!(!s.exists("[data-layer=then]"));
    // A sheet with back_closes on the sheets page.
    s.open("/existing/sheets", View::phone().lang("en"));
    s.click("[data-open=back]");
    s.wait_for("dialog.sheet[open]", 2000);
    s.eval_json("history.back()");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    assert!(s.exists("[data-state='back-closes']"), "the page stays");
    s.assert_clean();
}

#[test]
fn forced_colours_keep_every_state_visible_and_motion_can_stop() {
    let mut s = Session::new();
    s.forced_colors(true);
    s.open("/existing/choice", View::phone().lang("en"));
    s.assert_clean();
    let pressed = style(
        &s,
        "[data-state='segmented'] [aria-pressed=true]",
        "background-color",
    );
    let other = style(
        &s,
        "[data-state='segmented'] [aria-pressed=false]",
        "background-color",
    );
    assert_ne!(pressed, other, "the chosen segment has its own colour");
    let marked = style(&s, "[data-state='tabs'] .tab-dot.on", "background-color");
    let unmarked = style(
        &s,
        "[data-state='tabs'] .tab-dot:not(.on)",
        "background-color",
    );
    assert_ne!(marked, unmarked, "the marked dot is filled");
    s.screenshot("choice-forced-colors");
    s.open("/existing/fields", View::phone().lang("en"));
    s.assert_clean();
    let on = style(
        &s,
        "[data-state='switch-disabled'] .toggle-track",
        "background-color",
    );
    let off = style(
        &s,
        "[data-state='switch'] .toggle-track",
        "background-color",
    );
    assert_ne!(on, off, "a switch that is on looks on");
    s.screenshot("fields-forced-colors");
    s.forced_colors(false);
    s.reduced_motion(true);
    s.open("/existing/feedback", View::phone());
    assert_eq!(style(&s, ".spinner", "animation-name"), "none");
    s.assert_clean();
}

// ---- 0.4.1 fixes -----------------------------------------------------------------------------

/// The box of the first element matching `selector`: `[left, top, width, height]` in px.
fn rect(s: &Session, selector: &str) -> [f64; 4] {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; }})()",
        js_string(selector)
    ))
}

/// The boxes of every element matching `selector`.
fn rects(s: &Session, selector: &str) -> Vec<[f64; 4]> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; }})",
        js_string(selector)
    ))
}

#[test]
fn a_whole_number_field_keeps_a_typed_separator_and_says_it_is_wrong() {
    let mut s = Session::new();
    s.open("/existing/fields", View::phone().lang("en"));
    let field = "#servings-field";
    let error = "[data-state='number-whole'] .field-error";
    assert!(!s.exists(error));
    s.focus(field);
    s.type_text("7,5");
    // The text stays as typed (never "75"), the app's value too, and the field says why.
    assert_eq!(value(&s, field), "7,5");
    assert_eq!(s.text("#servings-value"), "7,5");
    s.wait_for(error, 2_000);
    assert_eq!(s.attr(field, "aria-invalid").as_deref(), Some("true"));
    assert_eq!(
        s.text(error),
        "Enter a whole number, without a comma or point."
    );
    let described = s.attr(field, "aria-describedby").unwrap_or_default();
    assert!(described.contains("servings-field-error"), "{described}");
    s.screenshot("number-whole-invalid");
    // A whole number: fine again.
    s.press("Control+a");
    s.type_text("8");
    assert_eq!(value(&s, field), "8");
    s.wait_until(
        "!document.querySelector(\"[data-state='number-whole'] .field-error\")",
        2_000,
    );
    assert_eq!(s.attr(field, "aria-invalid"), None);
    // A letter is still dropped.
    s.type_text("x");
    assert_eq!(value(&s, field), "8");
    s.assert_clean();
}

#[test]
fn enter_in_a_search_field_never_submits_its_form() {
    let mut s = Session::new();
    s.open("/existing/search", View::phone().lang("en"));
    let count = "#search-form-submits";
    assert_eq!(s.text(count), "0");
    s.focus("#search-form input.search");
    s.type_text("milk");
    s.press("Enter");
    s.sleep_ms(300);
    assert_eq!(
        s.text(count),
        "0",
        "Enter in the search field submitted the form"
    );
    assert_eq!(value(&s, "#search-form input.search"), "milk");
    // The form itself still submits from its other field: the count does see a submit.
    s.focus("#search-form input.input:not(.search)");
    s.press("Enter");
    s.wait_until(
        "document.querySelector('#search-form-submits').textContent.trim() === '1'",
        2_000,
    );
    s.assert_clean();
}

#[test]
fn fields_one_under_the_other_keep_their_distance() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), View::desktop().lang("en")] {
        s.open("/existing/fields", view);
        let groups = rects(&s, "[data-state='text-kinds'] .fields > .field-group");
        assert!(groups.len() >= 2);
        for pair in groups.windows(2) {
            let gap = pair[1][1] - (pair[0][1] + pair[0][3]);
            assert!(
                gap >= 11.5,
                "the next field's label sits {gap} px under the control above ({})",
                view.slug()
            );
        }
    }
    s.assert_clean();
}

#[test]
fn fields_side_by_side_in_an_apps_grid_stay_on_one_line() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), View::desktop().lang("en")] {
        s.open("/existing/fields", view);
        // Two columns with a 16 px gap (an app's own grid): the kit adds no margin of its own.
        let groups = rects(&s, "[data-state='fields-side-by-side'] .field-group");
        let labels = rects(&s, "[data-state='fields-side-by-side'] label.field");
        assert_eq!(groups.len(), 3);
        assert!(
            (labels[0][1] - labels[1][1]).abs() < 0.5,
            "the second label of the row sits lower at {}: {labels:?}",
            view.slug()
        );
        let row_gap = groups[2][1] - (groups[0][1] + groups[0][3]);
        assert!(
            (row_gap - 16.0).abs() < 0.5,
            "the next row is {row_gap} px under the first, not the grid's 16 at {}",
            view.slug()
        );
        assert_eq!(
            style(
                &s,
                "[data-state='fields-side-by-side'] .field-group:nth-child(2)",
                "margin-top"
            ),
            "0px"
        );
    }
    s.assert_clean();
}

#[test]
fn a_segmented_bar_keeps_its_width_whichever_option_is_chosen() {
    let mut s = Session::new();
    for view in [View::desktop().lang("en"), View::phone().lang("en")] {
        s.open("/existing/choice", view);
        for name in ["segmented", "segmented-many"] {
            let bar = format!("[data-state='{name}'] .segmented-options");
            let count = s.count(&format!("{bar} button"));
            assert!(count >= 3);
            let mut widths = Vec::new();
            for i in 1..=count {
                let button = format!("{bar} button:nth-child({i})");
                s.click(&button);
                s.wait_until(
                    &format!(
                        "document.querySelector({}).getAttribute('aria-pressed') === 'true'",
                        js_string(&button)
                    ),
                    2_000,
                );
                widths.push(rect(&s, &bar)[2]);
            }
            for w in &widths {
                assert!(
                    (w - widths[0]).abs() < 0.5,
                    "{name} changes its width with the choice at {}: {widths:?}",
                    view.slug()
                );
            }
            // The mark takes no room in the line, except in a phone's bar of four or more, which
            // fills its place (its first line holds the mark, the next lines the whole column).
            let pressed = format!("{bar} button[aria-pressed=true]");
            let place: String = s.eval(&format!(
                "getComputedStyle(document.querySelector({}), '::before').position",
                js_string(&pressed)
            ));
            let in_line = view.width < 700 && count >= 4;
            assert_eq!(place, if in_line { "static" } else { "absolute" });
        }
        s.assert_no_overflow();
        s.screenshot(&format!("segmented-chosen-last-{}", view.slug()));
    }
    s.assert_clean();
}

#[test]
fn a_whole_number_field_says_it_is_wrong_when_the_app_ignores_the_text() {
    let mut s = Session::new();
    s.open("/existing/fields", View::phone().lang("en"));
    let field = "#portions-field";
    let error = "[data-state='number-whole-parsed'] .field-error";
    assert_eq!(value(&s, field), "4");
    assert!(!s.exists(error));
    s.focus(field);
    s.press("Control+a");
    // Two input events: "7" (the app takes it), then "7,5" (its setter ignores it).
    s.type_text("7");
    s.type_text(",5");
    // The field keeps what was typed; the app took only the "7" its setter could parse.
    assert_eq!(value(&s, field), "7,5");
    assert_eq!(s.text("#portions-value"), "7");
    s.wait_for(error, 2_000);
    assert_eq!(s.attr(field, "aria-invalid").as_deref(), Some("true"));
    // Back to a whole number: fine again.
    s.press("Backspace");
    s.press("Backspace");
    assert_eq!(value(&s, field), "7");
    s.wait_until(
        "!document.querySelector(\"[data-state='number-whole-parsed'] .field-error\")",
        2_000,
    );
    assert_eq!(s.attr(field, "aria-invalid"), None);
    s.assert_clean();
}

#[test]
fn a_segmented_control_with_many_choices_stays_one_row_with_a_marked_choice() {
    let mut s = Session::new();
    let bar = "[data-state='segmented-many'] .segmented-options";
    let buttons = format!("{bar} button");
    for view in [
        View::small_phone().lang("en"),
        View::phone().lang("en").dark(),
        View::desktop().lang("en"),
    ] {
        s.open("/existing/choice", view);
        s.assert_no_overflow();
        let boxes = rects(&s, &buttons);
        assert_eq!(boxes.len(), 5);
        let (top, width) = (boxes[0][1], boxes[0][2]);
        for b in &boxes {
            assert!(
                (b[1] - top).abs() < 0.5,
                "a second row at {}: {boxes:?}",
                view.slug()
            );
            assert!(
                (b[2] - width).abs() < 1.0,
                "columns of other widths at {}: {boxes:?}",
                view.slug()
            );
        }
        let place = rect(&s, "[data-state='segmented-many'] .segmented");
        let whole = rect(&s, bar);
        assert!(
            whole[2] <= place[2] + 0.5,
            "wider than its place: {whole:?} in {place:?}"
        );
        if view.width == 1280 {
            assert!(
                whole[2] < place[2] - 20.0,
                "stretched over the page: {whole:?} in {place:?}"
            );
        }
        s.screenshot(&format!("segmented-many-{}", view.slug()));
    }
    // The chosen one carries a check mark that is drawn, not read.
    let pressed = format!("{bar} button[aria-pressed=true]");
    let mark: String = s.eval(&format!(
        "getComputedStyle(document.querySelector({}), '::before').content",
        js_string(&pressed)
    ));
    assert!(mark.contains('\u{2713}'), "no check mark: {mark}");
    let other: String = s.eval(&format!(
        "getComputedStyle(document.querySelector({}), '::before').content",
        js_string(&format!("{bar} button[aria-pressed=false]"))
    ));
    assert_eq!(other, "none");
    assert_eq!(s.ax_of(&pressed).name, "Very gladly");
    s.assert_clean();
}

#[test]
fn a_long_tab_label_never_widens_the_tab_bar() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), View::phone().lang("en")] {
        s.open("/existing/shell?long=1", view);
        s.assert_no_overflow();
        let tabs = rects(&s, ".nav-list .nav-link");
        assert_eq!(tabs.len(), 5);
        // Since 0.5.1 a tab is at least as wide as its longest word, so "Notifications" and
        // "Achievements" stay whole and their tabs are wider than the others; the bar still ends
        // at the screen's edge.
        let broken = s.broken_words(".nav");
        assert!(broken.is_empty(), "at {}: {broken:?}", view.slug());
        for t in &tabs {
            assert!(t[0] >= -0.5, "{tabs:?}");
            assert!(t[0] + t[2] <= f64::from(view.width) + 0.5, "{tabs:?}");
        }
        // The long label stays inside its tab.
        let label = rect(&s, ".nav-link[href*='p=people'] .nav-label");
        let tab = rect(&s, ".nav-link[href*='p=people']");
        assert!(
            label[0] >= tab[0] - 0.5 && label[0] + label[2] <= tab[0] + tab[2] + 0.5,
            "{label:?} out of {tab:?}"
        );
        s.screenshot(&format!("shell-long-labels-{}", view.slug()));
    }
    s.assert_clean();
}

#[test]
fn screen_reader_words_are_not_copied_with_the_text() {
    let mut s = Session::new();
    s.open("/existing/choice", View::phone().lang("en"));
    let hidden = "[data-state='segmented-hidden-label'] legend.sr-only";
    assert_eq!(style(&s, hidden, "user-select"), "none");
    let copied: String = s.eval(
        "(() => { const section = document.querySelector(\"[data-state='segmented-hidden-label']\"); const sel = getSelection(); sel.selectAllChildren(section); const text = sel.toString(); sel.removeAllRanges(); return text; })()",
    );
    assert!(
        copied.contains("List"),
        "the visible words are copied: {copied:?}"
    );
    assert!(
        !copied.contains("View"),
        "the legend for screen readers is copied: {copied:?}"
    );
    s.assert_clean();
}

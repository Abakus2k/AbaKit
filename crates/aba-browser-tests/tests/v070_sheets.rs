//! 0.7.0: the sheet's footer and the three-way question (ChoiceSheet), in the gallery page
//! `/existing/sheets`. The footer stays in view while a long body scrolls; the choice sheet opens
//! on its safe choice, the Tab order runs close button, then the choices in order; Escape and the back
//! gesture close it without an answer; a choice answers; busy disables all but the safe choice.

use aba_browser_tests::{Session, View, js_string};

/// The text of the focused element is `text`.
fn wait_focus_text(s: &Session, text: &str) {
    s.wait_until(
        &format!(
            "(document.activeElement && document.activeElement.textContent.trim() === {})",
            js_string(text)
        ),
        3000,
    );
}

#[test]
fn a_sheet_footer_stays_in_view_while_the_body_scrolls() {
    let mut s = Session::new();
    s.open("/existing/sheets", View::phone().lang("en"));
    s.click("[data-open=footer]");
    s.wait_for("dialog.sheet[open] .sheet-foot", 2000);
    // The footer is not inside the scrolling body, and the body is the one that scrolls.
    assert!(!s.exists("dialog.sheet[open] .sheet-body .sheet-foot"));
    assert!(s.eval::<bool>(
        "(() => { const b = document.querySelector('dialog.sheet[open] .sheet-body'); return b.scrollHeight > b.clientHeight; })()"
    ));
    // Scroll the body to its end: the footer's button is still inside the window.
    s.eval_json("document.querySelector('dialog.sheet[open] .sheet-body').scrollTop = 100000");
    assert!(s.eval::<bool>(
        "(() => { const r = document.querySelector('dialog.sheet[open] .sheet-foot .btn').getBoundingClientRect(); return r.top >= 0 && r.bottom <= window.innerHeight && r.height >= 44; })()"
    ));
    // The footer's autofocus element took the opening focus.
    wait_focus_text(&s, "Save the list");
    s.screenshot("sheet-footer-390-en");
    s.assert_no_overflow();
    s.click("dialog.sheet[open] .sheet-foot .btn");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    assert_eq!(
        s.text("[data-state='sheet-footer'] p.muted"),
        "The long list was saved."
    );
    s.assert_clean();
}

#[test]
fn a_choice_sheet_opens_on_the_safe_choice_and_tabs_in_order() {
    let mut s = Session::new();
    s.open("/existing/sheets", View::phone().lang("en"));
    let opener = "[data-open=choice]";
    s.focus(opener);
    s.press("Enter");
    s.wait_for("dialog.sheet[open]", 2000);
    wait_focus_text(&s, "Keep going");
    let dialog = s.ax_of("dialog.sheet[open]");
    assert_eq!(dialog.role, "dialog");
    assert_eq!(dialog.name, "Leave the session?");
    assert_eq!(
        dialog.description,
        "The sets so far are kept unless you discard them."
    );
    s.screenshot("choice-open-390-en");
    // Tab goes on through the choices in the order given, then wraps to the close button.
    s.press("Tab");
    wait_focus_text(&s, "Finish now");
    s.press("Tab");
    wait_focus_text(&s, "Discard the session");
    // Backwards, the close button comes before the first choice.
    s.press("Shift+Tab");
    wait_focus_text(&s, "Finish now");
    s.press("Shift+Tab");
    wait_focus_text(&s, "Keep going");
    s.press("Shift+Tab");
    assert_eq!(s.focused().label, "Close");
    // Three choices stack one per line on a phone, and each is at least 44 px high.
    assert!(s.eval::<bool>(
        "(() => { const b = [...document.querySelectorAll('dialog.sheet[open] .sheet-foot .btn')].map(e => e.getBoundingClientRect()); return b.length === 3 && b[0].bottom <= b[1].top + 1 && b[1].bottom <= b[2].top + 1 && b.every(r => r.height >= 44); })()"
    ));
    s.assert_no_overflow();
    // Escape closes without an answer and the focus goes back to the opener.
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
        s.text("[data-state='choice-sheet'] p.muted"),
        "No answer yet."
    );
    s.assert_clean();
}

#[test]
fn a_choice_sheet_answers_and_the_back_gesture_closes_it() {
    let mut s = Session::new();
    s.open("/existing/sheets", View::phone().lang("en"));
    let opener = "[data-open=choice]";
    s.click(opener);
    s.wait_for("dialog.sheet[open]", 2000);
    s.click("dialog.sheet[open] .sheet-foot .btn.primary");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    assert_eq!(s.text("[data-state='choice-sheet'] p.muted"), "Finished.");
    s.click(opener);
    s.wait_for("dialog.sheet[open]", 2000);
    s.click("dialog.sheet[open] .sheet-foot .btn.danger");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    assert_eq!(s.text("[data-state='choice-sheet'] p.muted"), "Discarded.");
    // The back gesture closes it without an answer.
    s.click(opener);
    s.wait_for("dialog.sheet[open]", 2000);
    s.eval_json("history.back()");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    assert_eq!(s.text("[data-state='choice-sheet'] p.muted"), "Discarded.");
    s.assert_clean();
}

#[test]
fn a_busy_choice_sheet_keeps_only_the_safe_choice_enabled() {
    let mut s = Session::new();
    s.open("/existing/sheets", View::desktop().lang("en"));
    s.click("[data-open=choice-busy]");
    s.wait_for("dialog.sheet[open]", 2000);
    // The safe choice is the second one ("Stay") and has the focus.
    wait_focus_text(&s, "Stay");
    s.click("dialog.sheet[open] .sheet-foot .btn.primary");
    s.wait_until(
        "document.querySelector('dialog.sheet[open] .sheet-foot .btn.primary').disabled",
        2000,
    );
    assert_eq!(
        s.attr("dialog.sheet[open] .sheet-foot .btn.primary", "aria-busy")
            .as_deref(),
        Some("true")
    );
    assert!(s.eval::<bool>(
        "!document.querySelector('dialog.sheet[open] .sheet-foot .btn:not(.primary)').disabled"
    ));
    s.screenshot("choice-busy-1280-en");
    s.click("dialog.sheet[open] .sheet-foot .btn:not(.primary)");
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 2000);
    // German: the close button's built-in text.
    s.open("/existing/sheets", View::phone());
    s.click("[data-open=choice]");
    s.wait_for("dialog.sheet[open]", 2000);
    s.assert_ax("button", "Schließen");
    s.assert_clean();
}

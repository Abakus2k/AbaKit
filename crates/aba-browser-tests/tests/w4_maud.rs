//! Owner: W4 (maud twins). Browser tests of the maud twins' pages (`/maud/...`, served by
//! `src/maud_pages.rs`) with `open_page`: no console error, no CSP violation, no overflow in every
//! view, and the behaviour a server-rendered page has without a script: the native controls, the
//! form round trip, the CSS-only toast, keyboard paths and the names a screen reader reads.
//!
//! Run: see docs/conventions.md, "Browser tests" (one Chrome per `Session`, at most
//! `ABA_BROWSERS` at once).

use std::time::{Duration, Instant};

use aba_browser_tests::{Session, View};
use chromiumoxide::layout::Point;

/// Every page of the maud gallery.
const PAGES: [&str; 9] = [
    "toast", "feedback", "messages", "progress", "blocks", "forms", "choices", "table", "theme",
];

/// A page in the six views of `View::all` (320, 390 and 1280 px, light and dark; German), and in
/// English on a phone and on a desktop: clean, no overflow, a screenshot of each.
fn check_maud_page(s: &mut Session, slug: &str) {
    let path = format!("/maud/{slug}");
    let mut views = View::all();
    views.push(View::phone().lang("en"));
    views.push(View::desktop().dark().lang("en"));
    for view in views {
        s.open_page(&path, view);
        s.assert_clean();
        s.assert_no_overflow();
        assert!(s.exists("main#main h1"), "{path} has no h1");
        s.screenshot(&format!("{slug}-{}", view.slug()));
    }
}

/// The `name=value` pairs of the "posted" state a form page answers with.
fn posted(s: &Session) -> Vec<String> {
    s.eval(
        "[...document.querySelectorAll(\"[data-state='posted'] .row\")]\
         .map(r => r.querySelector('.row-title').textContent + '=' + r.querySelector('.row-value').textContent)",
    )
}

/// Waits until the page is the answer to a post that sent exactly `rows` (`name=value`): the page
/// before it may be an answer too, so this waits for the new one.
fn wait_posted(s: &Session, rows: &[&str]) {
    let want = serde_json::to_string(rows).expect("rows as JSON");
    s.wait_until(
        &format!(
            "document.querySelector(\"[data-state='posted']\") !== null && JSON.stringify(\
             [...document.querySelectorAll(\"[data-state='posted'] .row\")].map(r => \
             r.querySelector('.row-title').textContent + '=' + r.querySelector('.row-value').textContent)) === {want:?}"
        ),
        5_000,
    );
}

/// Moves the mouse to the middle of the first element matching `selector`.
fn hover(s: &Session, selector: &str) {
    let rect = s.eval_json(&format!(
        "(() => {{ const r = document.querySelector({selector:?}).getBoundingClientRect(); \
         return [r.x + r.width / 2, r.y + r.height / 2]; }})()"
    ));
    let at = |i: usize| rect[i].as_f64().expect("a coordinate");
    s.block_on(s.page().move_mouse(Point::new(at(0), at(1))))
        .expect("the mouse moves");
}

/// Scrolls the first element matching `selector` to the middle of the window and clicks it: on a
/// phone the navigation is fixed over the bottom of the page, and a click on an element that
/// sits under it would land on a tab.
fn click_centered(s: &Session, selector: &str) {
    let _: bool = s.eval(&format!(
        "(document.querySelector({selector:?}).scrollIntoView({{ block: 'center' }}), true)"
    ));
    s.click(selector);
}

/// The state and the progress (ms) of the hide animation of the toast matching `selector`.
fn hide_animation(s: &Session, selector: &str) -> (String, f64) {
    let found = s.eval_json(&format!(
        "(() => {{ const a = document.querySelector({selector:?}).getAnimations()\
         .find(a => a.animationName === 'aba-flash-out'); \
         return a ? [a.playState, a.currentTime] : null; }})()"
    ));
    let list = found.as_array().expect("the hide animation exists");
    (
        list[0].as_str().unwrap_or_default().to_string(),
        list[1].as_f64().unwrap_or_default(),
    )
}

/// The tab order inside `scope`, from the first control: the `name` (or id, or text) of each stop.
fn tab_stops(s: &Session, first: &str, presses: usize) -> Vec<String> {
    s.focus(first);
    let mut stops = Vec::new();
    for _ in 0..presses {
        stops.push(s.eval::<String>(
            "(() => { const e = document.activeElement; return e.name || e.id || e.textContent.trim(); })()",
        ));
        s.press("Tab");
    }
    stops
}

// ---- every page is clean --------------------------------------------------------------------

#[test]
fn the_toast_page_is_clean() {
    check_maud_page(&mut Session::new(), "toast");
}

#[test]
fn the_feedback_page_is_clean() {
    check_maud_page(&mut Session::new(), "feedback");
}

#[test]
fn the_messages_page_is_clean() {
    check_maud_page(&mut Session::new(), "messages");
}

#[test]
fn the_progress_page_is_clean() {
    check_maud_page(&mut Session::new(), "progress");
}

#[test]
fn the_blocks_page_is_clean() {
    check_maud_page(&mut Session::new(), "blocks");
}

#[test]
fn the_forms_page_is_clean() {
    check_maud_page(&mut Session::new(), "forms");
}

#[test]
fn the_choices_page_is_clean() {
    check_maud_page(&mut Session::new(), "choices");
}

#[test]
fn the_table_page_is_clean() {
    check_maud_page(&mut Session::new(), "table");
}

/// A table far wider than the window scrolls inside its frame: the shell's page column does not
/// grow to the table's width (Linux fonts made the wide state 1292 px in a 1280 px window
/// before the column became `minmax(0, 1fr)`).
#[test]
fn a_very_wide_table_scrolls_inside_its_frame_on_a_desktop() {
    let mut s = Session::new();
    s.open_page("/maud/table", View::desktop().light().lang("en"));
    let _ = s.eval_json(
        "(() => { const td = document.querySelector('table.table td'); \
         td.textContent = 'x' + '\\u00a0'.repeat(400) + 'y'; td.style.whiteSpace = 'nowrap'; \
         return 1; })()",
    );
    s.assert_no_overflow();
    s.assert_clean();
}

#[test]
fn the_theme_page_is_clean() {
    check_maud_page(&mut Session::new(), "theme");
}

#[test]
fn the_index_lists_every_page() {
    let mut s = Session::new();
    s.open_page("/maud", View::phone().lang("en"));
    s.assert_clean();
    for slug in PAGES {
        assert!(
            s.exists(&format!("a[href^='/maud/{slug}']")),
            "the index has no link to {slug}"
        );
    }
}

#[test]
fn the_pages_carry_the_production_csp_and_no_script() {
    let mut s = Session::new();
    for slug in PAGES {
        s.open_page(&format!("/maud/{slug}"), View::phone().lang("en"));
        let csp: String = s.eval(
            "(async () => (await fetch(location.pathname)).headers.get('content-security-policy'))()",
        );
        assert_eq!(csp, aba_kit::http::CONTENT_SECURITY_POLICY, "{slug}");
        assert_eq!(s.count("script"), 0, "{slug} has a script element");
        assert_eq!(s.count("[style]"), 0, "{slug} has an inline style");
        s.assert_clean();
    }
}

// ---- the flash toast ------------------------------------------------------------------------

#[test]
fn the_flash_toast_waits_while_it_is_hovered_or_focused() {
    let mut s = Session::new();
    s.open_page("/maud/toast", View::desktop().lang("en"));
    let info = ".toast.flash:not(.error)";
    let error = ".toast.flash.error";
    // The area is a polite live region, the error toast an alert.
    assert_eq!(s.attr(".toasts", "role").as_deref(), Some("status"));
    assert_eq!(s.attr(".toasts", "aria-live").as_deref(), Some("polite"));
    assert_eq!(s.ax_of(error).role, "alert");
    assert_eq!(s.count(".toasts .toast.flash"), 2);
    // Two animations each: the slide in and the hide, which starts after 6 s (12 s for an error).
    let style = |sel: &str, property: &str| -> String {
        s.eval(&format!(
            "getComputedStyle(document.querySelector({sel:?})).{property}"
        ))
    };
    assert_eq!(style(info, "animationName"), "aba-flash-in, aba-flash-out");
    assert_eq!(style(info, "animationDelay"), "0s, 6s");
    assert_eq!(style(error, "animationDelay"), "0s, 12s");
    assert_eq!(style(info, "animationFillMode"), "none, forwards");
    assert_eq!(hide_animation(&s, info).0, "running");

    // The pointer over the toast stops its timer, and only its own.
    hover(&s, info);
    s.sleep_ms(300);
    let (state, held) = hide_animation(&s, info);
    assert_eq!(state, "paused", "the hovered toast keeps running");
    let (_, error_before) = hide_animation(&s, error);
    s.sleep_ms(800);
    let (_, still) = hide_animation(&s, info);
    assert!(
        (still - held).abs() < 1.0,
        "held at {held}, moved to {still}"
    );
    let (_, error_after) = hide_animation(&s, error);
    assert!(
        error_after > error_before + 500.0,
        "the other toast must run on"
    );

    // Off the toast, it runs on from where it was.
    s.block_on(s.page().move_mouse(Point::new(2.0, 2.0)))
        .expect("the mouse moves");
    s.sleep_ms(300);
    let (state, later) = hide_animation(&s, info);
    assert_eq!(state, "running");
    assert!(later > still, "{later} after {still}");

    // The focus inside it (the link is the toast's only control) holds it in full: the hide is
    // dropped, and starts anew with its whole delay when the focus leaves.
    let hiding = format!(
        "document.querySelector({info:?}).getAnimations()\
         .some(a => a.animationName === 'aba-flash-out')"
    );
    s.focus(".toast.flash a");
    s.sleep_ms(200);
    assert!(!s.eval::<bool>(&hiding), "the focused toast still hides");
    assert_eq!(style(info, "opacity"), "1");
    let _: bool = s.eval("(document.activeElement.blur(), true)");
    s.sleep_ms(200);
    let (state, again) = hide_animation(&s, info);
    assert_eq!(state, "running");
    assert!(again < later, "the hide starts anew: {again} after {later}");
    s.assert_clean();
}

#[test]
fn the_flash_toast_hides_itself_in_time() {
    let mut s = Session::new();
    s.open_page("/maud/toast", View::phone().lang("en"));
    let start = Instant::now();
    // Gone from sight: faded and clipped to nothing (never visibility: hidden, which would take
    // it out of the accessibility tree).
    let hidden = |sel: &str| {
        format!(
            "(() => {{ const c = getComputedStyle(document.querySelector('{sel}')); \
             return c.opacity === '0' && c.clipPath === 'inset(50%)' \
             && c.visibility === 'visible'; }})()"
        )
    };
    s.wait_until(&hidden(".toast.flash:not(.error)"), 16_000);
    let first = start.elapsed();
    assert!(
        first > Duration::from_millis(5_500) && first < Duration::from_millis(14_000),
        "the info toast went after {first:?}"
    );
    // The error stays longer.
    assert!(
        !s.eval::<bool>(&hidden(".toast.flash.error")),
        "the error toast went with the first"
    );
    s.wait_until(&hidden(".toast.flash.error"), 22_000);
    let second = start.elapsed();
    assert!(
        second > Duration::from_millis(11_500) && second < Duration::from_millis(22_000),
        "the error toast went after {second:?}"
    );
    // Out of sight, not out of the accessibility tree: a screen reader that reaches it in page
    // order still reads it (the info toast is a plain div, which Chrome leaves out as a node
    // even when it shows: its words and its link are what count).
    let error = s.ax_of(".toast.flash.error");
    assert!(!error.ignored);
    assert_eq!(error.role, "alert");
    let tree = s.ax_tree();
    for words in ["Moved to the end.", "Not saved.", "Name is empty."] {
        assert!(
            tree.iter().any(|n| !n.ignored && n.name.contains(words)),
            "{words:?} left the accessibility tree"
        );
    }
    assert!(
        tree.iter()
            .any(|n| !n.ignored && n.role == "link" && n.name == "Undo"),
        "the toast's link left the accessibility tree"
    );
    // It takes no tap: a click at its place lands on what is under it.
    let hit: bool = s.eval(
        "(() => { const r = document.querySelector('.toast.flash.error').getBoundingClientRect(); \
         const e = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2); \
         return !!(e && e.closest('.toast')); })()",
    );
    assert!(!hit, "a toast that went still takes taps");
    // The keyboard reaching its link shows it again.
    s.focus(".toast.flash a");
    s.wait_until(
        "getComputedStyle(document.querySelector('.toast.flash:not(.error)')).opacity === '1'",
        2_000,
    );
    assert_eq!(
        s.eval::<String>(
            "getComputedStyle(document.querySelector('.toast.flash:not(.error)')).clipPath"
        ),
        "none"
    );
    s.screenshot("toast-gone-link-focused");
    s.assert_clean();
}

#[test]
fn under_reduced_motion_the_toast_does_not_move_and_in_forced_colors_it_has_an_edge() {
    let mut s = Session::new();
    s.reduced_motion(true);
    s.open_page("/maud/toast", View::phone().lang("en"));
    let style = |property: &str| -> String {
        s.eval(&format!(
            "[...document.querySelectorAll('.toast.flash')].map(t => getComputedStyle(t).{property}).join(' | ')"
        ))
    };
    // No slide, no fade: it is simply gone at the same time (1 ms).
    assert_eq!(style("animationName"), "aba-flash-out | aba-flash-out");
    assert_eq!(style("animationDelay"), "6s | 12s");
    assert_eq!(style("animationDuration"), "0.001s | 0.001s");
    s.reduced_motion(false);
    s.open_page("/maud/toast", View::phone().lang("en"));
    let edge = "getComputedStyle(document.querySelector('.toast.flash')).borderTopWidth";
    s.forced_colors(true);
    s.open_page("/maud/toast", View::phone().lang("en"));
    assert_eq!(s.eval::<String>(edge), "1px", "no edge in forced colours");
    s.assert_clean();
    s.assert_no_overflow();
    s.screenshot("toast-forced-colors");
}

// ---- feedback and message pages -------------------------------------------------------------

#[test]
fn feedback_has_the_roles_and_names_a_screen_reader_needs() {
    let mut s = Session::new();
    s.open_page("/maud/feedback", View::phone().lang("en"));
    s.assert_clean();
    assert_eq!(s.ax_of("[data-state='spinner'] .loading").role, "status");
    assert_eq!(s.ax_of("[data-state='error-box'] .error-box").role, "alert");
    s.assert_ax("link", "Try again");
    s.assert_ax("link", "Back to the gallery");
    s.assert_ax("link", "Add a recipe");
    // A static notice is not a live region, an announced one is.
    assert_eq!(s.count("[data-state='notice-kinds'] [role]"), 0);
    assert_eq!(
        s.ax_of("[data-state='notice-announced'] .notice.error")
            .role,
        "alert"
    );
    assert_eq!(
        s.ax_of("[data-state='notice-announced'] .notice.ok").role,
        "status"
    );
    s.assert_ax("link", "Reload");
    // The icons are decoration: nothing in the tree is named by one.
    let tree = s.ax_tree();
    assert!(
        !tree
            .iter()
            .any(|n| n.role == "image" || n.role.starts_with("graphics")),
        "an icon is in the accessibility tree"
    );
    // The retry is a link to the same page; the empty state's action leads on.
    click_centered(&s, "[data-state='error-box-details-retry'] a.btn");
    s.wait_until("location.pathname === '/maud/feedback'", 5_000);
    s.assert_clean();
    click_centered(&s, "[data-state='empty-state'] a.btn");
    s.wait_until("location.pathname === '/maud/forms'", 5_000);
    s.assert_clean();
}

#[test]
fn the_message_pages_name_themselves_in_both_languages() {
    let mut s = Session::new();
    s.open_page("/maud/messages", View::phone().lang("en"));
    for (state, heading) in [
        ("message-not-found", "Not found"),
        ("message-fault", "Something went wrong"),
        ("message-no-access", "No access"),
        ("message-own-words", "Members only"),
    ] {
        let h1 = format!("[data-state='{state}'] h1");
        assert_eq!(s.text(&h1), heading);
        assert_eq!(s.ax_of(&h1).prop("level"), "1");
    }
    s.assert_ax("link", "To the start page");
    s.assert_ax("link", "To the sign-in page");
    s.open_page("/maud/messages", View::phone().lang("de"));
    s.assert_clean();
    assert_eq!(
        s.text("[data-state='message-not-found'] h1"),
        "Nicht gefunden"
    );
    assert_eq!(
        s.text("[data-state='message-fault'] h1"),
        "Etwas ist schiefgegangen"
    );
    assert_eq!(
        s.text("[data-state='message-no-access'] h1"),
        "Kein Zugriff"
    );
    s.assert_ax("link", "Zur Startseite");
    assert_eq!(s.attr("html", "lang").as_deref(), Some("de"));
}

#[test]
fn an_unknown_page_answers_the_not_found_message_with_a_404() {
    let mut s = Session::new();
    s.open_raw("/maud/nope?lang=en");
    // The browser reports the 404 of the page itself; nothing else may be wrong.
    let problems = s.problems();
    assert!(
        problems.iter().all(|p| p.contains("404")),
        "other problems: {problems:?}"
    );
    let status: u32 = s.eval("(async () => (await fetch('/maud/nope?lang=en')).status)()");
    assert_eq!(status, 404);
    s.assert_ax("heading", "Not found");
    s.assert_ax("link", "To the gallery");
}

// ---- progress, meter, table -----------------------------------------------------------------

#[test]
fn progress_and_meter_are_named_by_their_labels() {
    let mut s = Session::new();
    s.open_page("/maud/progress", View::phone().lang("en"));
    s.assert_clean();
    s.assert_ax("progressbar", "Upload");
    s.assert_ax("progressbar", "Syncing");
    s.assert_ax("meter", "Protein");
    let upload = s.ax_of("[data-state='progress'] progress");
    assert_eq!(upload.prop("valuemax"), "100");
    assert_eq!(upload.prop("valuemin"), "0");
    assert_eq!(upload.value, "30", "{upload:?}");
    // No value: the bar runs, a screen reader says nothing about a number.
    let running = s.ax_of("[data-state='progress-indeterminate'] progress");
    assert_eq!(running.value, "", "{running:?}");
    // The value text beside the bar is for the eye: it is hidden from the tree, and the element
    // says the same words as its aria-valuetext (the unit, the app's wording).
    // (Chrome's DevTools tree does not show aria-valuetext on a native range element, so the
    // attribute is what is checked.)
    assert!(s.exists("[data-state='progress'] .progress-value[aria-hidden='true']"));
    let valuetext = |sel: &str| s.attr(sel, "aria-valuetext");
    assert_eq!(
        valuetext("[data-state='progress'] progress").as_deref(),
        Some("30 %")
    );
    assert_eq!(
        valuetext("[data-state='progress'] div.progress-row:nth-of-type(2) progress").as_deref(),
        Some("2 of 5")
    );
    assert_eq!(
        valuetext("[data-state='meter'] meter").as_deref(),
        Some("62 g")
    );
    assert_eq!(
        valuetext("[data-state='progress-indeterminate'] progress"),
        None
    );
    // Several bars on one page never share a label id.
    let ids: Vec<String> =
        s.eval("[...document.querySelectorAll('.progress-label')].map(e => e.id)");
    let unique: std::collections::BTreeSet<_> = ids.iter().collect();
    assert_eq!(ids.len(), unique.len(), "{ids:?}");
}

#[test]
fn the_table_is_a_named_focusable_region() {
    let mut s = Session::new();
    s.open_page("/maud/table", View::phone().lang("en"));
    s.assert_clean();
    s.assert_ax("region", "Nutrition");
    s.assert_ax("region", "A table wider than a phone");
    s.assert_ax("table", "Nutrition");
    s.assert_ax("columnheader", "Per serving");
    // A keyboard reaches the frame (it may need to scroll it).
    s.focus("[data-state='table-wide'] .table-wrap");
    assert!(
        s.focused().class.contains("table-wrap"),
        "{:?}",
        s.focused()
    );
    assert_eq!(s.count("[data-state='table'] th[scope='col']"), 2);
    assert_eq!(s.count("[data-state='table'] td.num"), 2);
    // An empty table is still a table.
    assert_eq!(s.count("[data-state='table-empty'] tbody tr"), 0);
}

// ---- blocks ---------------------------------------------------------------------------------

#[test]
fn a_disclosure_opens_with_a_click_enter_and_space() {
    let mut s = Session::new();
    s.open_page("/maud/blocks", View::phone().lang("en"));
    let first = "[data-state='disclosure'] details:first-of-type";
    let opened = format!("document.querySelector(\"{first}\").open");
    let summary = format!("{first} summary");
    assert!(!s.eval::<bool>(&opened));
    assert_eq!(s.ax_of(&summary).prop("expanded"), "false");
    click_centered(&s, &summary);
    assert!(s.eval::<bool>(&opened));
    assert_eq!(s.ax_of(&summary).prop("expanded"), "true");
    s.press("Enter");
    assert!(
        !s.eval::<bool>(&opened),
        "Enter on the focused summary closes it"
    );
    s.press(" ");
    assert!(s.eval::<bool>(&opened), "Space opens it");
    // The second one is open from the start, with its body in the page.
    assert!(s.eval::<bool>("document.querySelectorAll('details.disclosure')[1].open"));
    s.assert_clean();
}

#[test]
fn blocks_have_the_headings_links_and_buttons_they_say() {
    let mut s = Session::new();
    s.open_page("/maud/blocks", View::phone().lang("en"));
    s.assert_clean();
    assert_eq!(s.ax_of("[data-state='card-head'] h2").prop("level"), "2");
    assert_eq!(s.ax_of("[data-state='card-head'] h3").prop("level"), "3");
    // A planned tile is not a link and not a tab stop; the others are links.
    assert_eq!(s.count("[data-state='tiles'] a.tile"), 2);
    let planned = s.ax_of("[data-state='tiles'] .tile.planned");
    assert_ne!(planned.role, "link", "{planned:?}");
    // (Named by the name and the line; a space between them only with the widget's own CSS.)
    let tree = s.ax_tree();
    assert!(
        tree.iter().any(|n| n.role == "link"
            && n.name.starts_with("Day")
            && n.name.contains("Tasks and goals")),
        "no tile link named by its name and its line"
    );
    s.assert_ax("button", "Edit");
    assert_eq!(
        s.attr("button[aria-label='Edit']", "title").as_deref(),
        Some("Edit")
    );
    assert_eq!(
        s.ax_of("[data-state='buttons'] button:disabled")
            .prop("disabled"),
        "true"
    );
    // A badge says its word, whatever its colour.
    assert_eq!(s.text("[data-state='badges'] .badge.ok"), "Done");
}

#[test]
fn a_button_form_posts_its_hidden_fields_from_the_mouse_and_the_keyboard() {
    let mut s = Session::new();
    s.open_page("/maud/blocks", View::phone().lang("en"));
    assert_eq!(s.count("[data-state='button-forms'] form.btn-form"), 3);
    // Inline: the forms sit side by side in one row, and take no margin of their own.
    let tops: Vec<f64> = s.eval(
        "[...document.querySelectorAll('form.btn-form')].map(f => f.getBoundingClientRect().top)",
    );
    assert!(
        tops.windows(2).all(|w| (w[0] - w[1]).abs() < 1.0),
        "{tops:?}"
    );
    let margin: String =
        s.eval("getComputedStyle(document.querySelector('form.btn-form')).marginBottom");
    assert_eq!(margin, "0px");
    click_centered(&s, "[data-state='button-forms'] form:nth-child(1) button");
    wait_posted(&s, &["back=/maud/blocks"]);
    s.assert_clean();
    // The keyboard: Space on the second button.
    s.focus("[data-state='button-forms'] form:nth-child(2) button");
    s.press(" ");
    wait_posted(&s, &["id=7"]);
    s.assert_clean();
    // The third has no fields: the form posts nothing, and the page still answers.
    s.focus("[data-state='button-forms'] form:nth-child(3) button");
    s.press("Enter");
    wait_posted(&s, &[]);
    s.assert_clean();
}

// ---- forms ----------------------------------------------------------------------------------

#[test]
fn field_rows_have_names_descriptions_and_states_a_screen_reader_reads() {
    let mut s = Session::new();
    s.open_page("/maud/forms", View::phone().lang("en"));
    s.assert_clean();
    let title = s.ax_of("input[name='title']");
    assert_eq!(title.role, "textbox");
    // The star is decoration: the name is the label's text.
    assert_eq!(title.name, "Title");
    assert_eq!(title.prop("required"), "true");
    assert_eq!(title.description, "As it shows in the list.");
    // Number with a unit: the unit describes it.
    let amount = s.ax_of("input[name='amount']");
    assert_eq!(
        (amount.name.as_str(), amount.description.as_str()),
        ("Amount", "kg")
    );
    let value: String = s.eval("document.querySelector(\"input[name='amount']\").value");
    assert_eq!(value, "-2,5", "a comma and a minus sign survive");
    s.assert_ax("combobox", "Place");
    let notes = s.ax_of("textarea[name='notes']");
    assert_eq!(
        (notes.role.as_str(), notes.name.as_str()),
        ("textbox", "Notes")
    );
    let value: String = s.eval("document.querySelector(\"textarea[name='notes']\").value");
    assert_eq!(value, "First line");
    // The switch is a checkbox with the switch role, on, described by its help line.
    let remind = s.ax_of("input[name='remind']");
    assert_eq!(remind.role, "switch");
    assert_eq!(remind.name, "Remind me");
    assert_eq!(remind.prop("checked"), "true");
    assert_eq!(remind.description, "On this device.");
    s.assert_ax("checkbox", "I agree");
    // Every field has a label that points at its own control.
    let broken: Vec<String> = s.eval(
        "[...document.querySelectorAll('label.field')].filter(l => !document.getElementById(l.htmlFor)).map(l => l.textContent)",
    );
    assert!(broken.is_empty(), "{broken:?}");
    // The states page: disabled, the error line is announced, the control is invalid.
    assert_eq!(s.ax_of("input[name='a']").prop("disabled"), "true");
    let weight = s.ax_of("input[name='e']");
    assert_eq!(weight.prop("invalid"), "true");
    assert_eq!(weight.description, "kg Enter a number.");
    assert_eq!(
        s.ax_of("[data-state='field-states'] .field-error").role,
        "alert"
    );
    assert_eq!(s.attr("input[name='c']", "type").as_deref(), Some("email"));
}

#[test]
fn a_form_round_trip_shows_the_servers_error_and_then_what_was_sent() {
    let mut s = Session::new();
    s.open_page("/maud/forms", View::phone().lang("en"));
    // Nothing typed: the server answers with the error at the field. The answer is read once
    // it is parsed to the end: the "posted" rows come after the form in the page, so the error
    // can be there while they are not yet (a failure on the Linux CI, 2026-12-04).
    click_centered(&s, "[data-state='form'] button[type='submit']");
    s.wait_until(
        "document.querySelector(\"[data-state='form'] .field-error\") !== null \
         && document.readyState === 'complete'",
        5_000,
    );
    s.assert_clean();
    let error = s.ax_of("[data-state='form'] .field-error");
    assert_eq!(error.role, "alert");
    let title = s.ax_of("input[name='title']");
    assert_eq!(title.prop("invalid"), "true");
    assert_eq!(
        title.description,
        "As it shows in the list. The title is required."
    );
    // What the form sent stays in the fields.
    assert!(
        posted(&s).contains(&"title=".to_string()),
        "{:?}",
        posted(&s)
    );
    assert!(posted(&s).contains(&"amount=-2,5".to_string()));
    // Type a title and press Enter in the field: the form submits.
    s.focus("input[name='title']");
    s.type_text("Soup");
    let typed: String = s.eval("document.querySelector(\"input[name='title']\").value");
    assert_eq!(typed, "Soup", "the text reached the field");
    s.press("Enter");
    s.wait_until(
        "document.querySelector(\"[data-state='form'] .field-error\") === null \
         && document.readyState === 'complete'",
        5_000,
    );
    s.assert_clean();
    let sent = posted(&s);
    for want in [
        "title=Soup",
        "amount=-2,5",
        "place=2",
        "notes=First line",
        "remind=on",
    ] {
        assert!(sent.contains(&want.to_string()), "{want} not in {sent:?}");
    }
    assert!(
        !sent.iter().any(|p| p.starts_with("agree=")),
        "an unchecked box sends nothing: {sent:?}"
    );
    assert_eq!(s.ax_of("input[name='title']").prop("invalid"), "false");
}

#[test]
fn a_form_is_filled_in_with_the_keyboard() {
    let mut s = Session::new();
    s.open_page("/maud/forms", View::phone().lang("en"));
    let stops = tab_stops(&s, "input[name='title']", 7);
    assert_eq!(
        stops,
        [
            "title", "amount", "place", "notes", "remind", "agree", "Send"
        ],
        "the Tab order follows the page"
    );
    // Space on the switch and on the checkbox.
    let checked = |name: &str| {
        s.eval::<bool>(&format!(
            "document.querySelector(\"input[name='{name}']\").checked"
        ))
    };
    s.focus("input[name='remind']");
    s.press(" ");
    assert!(!checked("remind"));
    s.press("Tab");
    s.press(" ");
    assert!(checked("agree"));
    s.assert_clean();
}

// ---- choices --------------------------------------------------------------------------------

#[test]
fn chips_and_radio_cards_work_without_a_script() {
    let mut s = Session::new();
    s.open_page("/maud/choices", View::phone().lang("en"));
    s.assert_clean();
    s.assert_ax("navigation", "Categories");
    assert_eq!(
        s.attr("a[aria-current]", "aria-current").as_deref(),
        Some("page")
    );
    s.assert_ax("group", "Diet");
    s.assert_ax("group", "Sort");
    s.assert_ax("group", "Plan");
    s.assert_ax("radio", "Newest");
    s.assert_ax("checkbox", "Quick");
    // A radio card is named by its title and its hint (no space between the two spans: the
    // widget's own CSS lays them out as lines, which a name computation reads as separate).
    let full = s.ax_of("input[name='plan'][value='full']");
    assert!(
        full.name.starts_with("Full") && full.name.contains("Every day"),
        "{full:?}"
    );
    let value =
        |sel: &str| -> String { s.eval(&format!("document.querySelector(\"{sel}\").value")) };
    // A check chip: Space.
    s.focus("input[name='diet'][value='quick']");
    s.press(" ");
    assert!(s.eval::<bool>("document.querySelector(\"input[value='quick']\").checked"));
    // A radio chip: the arrow key moves the choice inside the group.
    s.focus("input[name='sort']:checked");
    s.press("ArrowRight");
    assert_eq!(value("input[name='sort']:checked"), "az");
    // A radio group is one Tab stop: Tab leaves it.
    s.focus("input[name='plan']:checked");
    s.press("ArrowDown");
    assert_eq!(value("input[name='plan']:checked"), "full");
    s.press("Tab");
    let name: String =
        s.eval("document.activeElement.name || document.activeElement.textContent.trim()");
    assert_ne!(name, "plan", "Tab stays inside the radio group");
    // The round trip: the server re-renders with the choice kept.
    click_centered(&s, "[data-state='form'] button[type='submit']");
    s.wait_until(
        "document.querySelector(\"[data-state='posted']\") !== null",
        5_000,
    );
    s.assert_clean();
    let sent = posted(&s);
    for want in ["diet=veg", "diet=quick", "sort=az", "plan=full"] {
        assert!(sent.contains(&want.to_string()), "{want} not in {sent:?}");
    }
    assert_eq!(value("input[name='plan']:checked"), "full");
    assert_eq!(value("input[name='sort']:checked"), "az");
    // The shown rating is one image named by its value.
    let rating = s.ax_of("[data-state='stars-shown'] .stars");
    assert_eq!(
        (rating.role.as_str(), rating.name.as_str()),
        ("image", "4 of 5 stars")
    );
}

// ---- the theme picker -----------------------------------------------------------------------

#[test]
fn the_theme_picker_names_its_buttons_and_says_which_is_chosen() {
    let mut s = Session::new();
    s.open_page(
        "/maud/theme",
        View::phone().dark().palette("ember").lang("en"),
    );
    s.assert_clean();
    s.assert_ax("group", "Scheme");
    s.assert_ax("group", "Colours");
    for name in [
        "System",
        "Light",
        "Dark",
        "Green",
        "Ember",
        "Ocean",
        "Plum",
        "High contrast",
    ] {
        s.assert_ax("button", name);
    }
    let pressed = |sel: &str| s.ax_of(sel).prop("pressed");
    assert_eq!(pressed("button[name='scheme'][value='dark']"), "true");
    assert_eq!(pressed("button[name='scheme'][value='light']"), "false");
    assert_eq!(pressed("button[name='palette'][value='ember']"), "true");
    assert_eq!(pressed("button[name='palette'][value='aba']"), "false");
    // Each button posts to aba-kit's endpoint and says where to come back to.
    assert_eq!(
        s.attr("form.theme-picker", "action").as_deref(),
        Some("/aba/theme")
    );
    assert_eq!(
        s.attr("form.theme-picker", "method").as_deref(),
        Some("post")
    );
    assert_eq!(
        s.attr("form.theme-picker input[name='back']", "value")
            .as_deref(),
        Some("/maud/theme")
    );
    // Keyboard: eight buttons, eight Tab stops, in the order of the page.
    let stops = tab_stops(&s, "form.theme-picker button", 8);
    assert_eq!(
        stops,
        [
            "scheme", "scheme", "scheme", "palette", "palette", "palette", "palette", "palette"
        ]
    );
    // In German the legends and the names follow the page.
    s.open_page("/maud/theme", View::phone().lang("de"));
    s.assert_ax("group", "Modus");
    s.assert_ax("group", "Farben");
    s.assert_ax("button", "Dunkel");
    s.assert_ax("button", "Hoher Kontrast");
}

/// A choice posts to `/aba/theme` (`aba_kit::theme::router`), which sets the cookie and sends the
/// person back; the page it comes back to is rendered in the stored look.
#[test]
fn a_theme_choice_posts_to_the_endpoint_and_comes_back() {
    let mut s = Session::new();
    s.open_page("/maud/theme", View::phone().lang("en"));
    let redirects: bool = s.eval(
        "(async () => { const r = await fetch('/aba/theme', { method: 'POST', \
         headers: { 'content-type': 'application/x-www-form-urlencoded' }, \
         body: 'scheme=system&back=%2Fmaud%2Ftheme', redirect: 'manual' }); \
         return r.type === 'opaqueredirect'; })()",
    );
    assert!(redirects, "POST /aba/theme does not answer with a redirect");
    click_centered(&s, "form.theme-picker button[name='scheme'][value='dark']");
    let start = Instant::now();
    loop {
        // (The probe above left a cookie with the system scheme: wait for the dark one.)
        let cookie = s
            .cookies()
            .into_iter()
            .find(|(name, _)| name == "aba_theme");
        if cookie.is_some_and(|(_, value)| value.contains("dark")) {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "no dark cookie after the choice"
        );
        s.sleep_ms(100);
    }
    s.wait_until("location.pathname === '/maud/theme'", 5_000);
    // The page it comes back to is rendered in the stored look: `data-theme` on `<html>` and the
    // dark button pressed, from the first byte (no script).
    s.wait_until(
        "document.documentElement.getAttribute('data-theme') === 'dark'",
        5_000,
    );
    assert_eq!(
        s.attr(
            "[data-state='theme-picker'] button[name='scheme'][value='dark']",
            "aria-pressed"
        )
        .as_deref(),
        Some("true")
    );
    click_centered(
        &s,
        "[data-state='theme-picker'] button[name='palette'][value='plum']",
    );
    s.wait_until(
        "document.documentElement.getAttribute('data-palette') === 'plum'",
        5_000,
    );
    assert_eq!(
        s.attr(
            "[data-state='theme-picker'] button[name='palette'][value='plum']",
            "aria-pressed"
        )
        .as_deref(),
        Some("true")
    );
    // The scheme picked before stays: the form posts only the part that was pressed.
    assert_eq!(s.attr("html", "data-theme").as_deref(), Some("dark"));
    s.assert_clean();
}

// ---- 0.4.1 fixes -----------------------------------------------------------------------------

/// A maud page names an empty icon, so the browser asks for no `/favicon.ico` (no route of a
/// maud app; Chrome logs the 404 as a console error). The theme page too.
#[test]
fn a_maud_page_and_the_theme_page_name_an_empty_icon() {
    let mut s = Session::new();
    s.open_page("/maud/blocks", View::phone().lang("en"));
    assert_eq!(s.count("link[rel~='icon']"), 1);
    assert_eq!(
        s.attr("link[rel~='icon']", "href").as_deref(),
        Some("data:,")
    );
    s.assert_clean();
    s.open_raw("/aba/theme?lang=en&back=/maud");
    assert_eq!(s.count("link[rel~='icon']"), 1);
    assert_eq!(
        s.attr("link[rel~='icon']", "href").as_deref(),
        Some("data:,")
    );
    s.assert_clean();
}

/// The maud picker has no script: each scheme stays a submit button and a Tab stop of its own.
#[test]
fn the_maud_scheme_buttons_stay_submit_buttons_and_tab_stops() {
    let mut s = Session::new();
    s.open_page("/maud/theme", View::phone().lang("en"));
    let schemes = "[data-state='theme-picker'] button[name='scheme']";
    assert_eq!(s.count(schemes), 3);
    assert_eq!(s.count(&format!("{schemes}[type='submit']")), 3);
    assert_eq!(s.count(&format!("{schemes}[tabindex]")), 0);
    let stops = tab_stops(
        &s,
        "[data-state='theme-picker'] button[name='scheme'][value='system']",
        3,
    );
    assert_eq!(stops, vec!["scheme", "scheme", "scheme"]);
    s.assert_clean();
}

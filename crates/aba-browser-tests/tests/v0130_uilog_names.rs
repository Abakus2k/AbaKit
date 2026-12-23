//! 0.13.0: names on buttons (`ui`) and what the widgets tell the usage log, in headless Chrome under the
//! production CSP. The pages are `pages/v0130_uilog_names.rs` of the gallery (which lists what its probe
//! heard) and the maud gallery's `/maud/v0130-uilog-names`.

use aba_browser_tests::{Session, View, js_string};
use aba_core::uilog::Word;

const PAGE: &str = "/flows/uilog-tellers";
const MAUD: &str = "/maud/v0130-uilog-names";

/// The page at a width where everything on it is in reach of a press.
fn open() -> Session {
    let mut s = Session::new();
    s.open(PAGE, View::all().remove(0));
    s
}

/// What the probe heard so far, one line each: `what number word element`.
fn heard(s: &Session) -> Vec<String> {
    s.eval("[...document.querySelectorAll('[data-heard] li')].map(li => li.textContent)")
}

/// What was heard since the first `from` lines, once it has `count` lines (and never more).
fn since(s: &Session, from: usize, count: usize) -> Vec<String> {
    s.wait_until(
        &format!(
            "document.querySelectorAll('[data-heard] li').length >= {}",
            from + count
        ),
        5_000,
    );
    s.sleep_ms(150);
    let new = heard(s).split_off(from);
    assert_eq!(new.len(), count, "{new:?}");
    new
}

/// Clicks from a script: nothing scrolls, and a button that takes no press is asked all the same.
fn press(s: &Session, id: &str) {
    let _: bool = s.eval(&format!("(document.getElementById('{id}').click(), true)"));
}

/// The number of the wait that begins with `line`, which must say `word` and `element`.
fn begins(line: &str, word: &str, element: &str) -> String {
    let parts: Vec<&str> = line.split(' ').collect();
    assert_eq!(
        (parts[0], parts[2], parts[3]),
        ("waits", word, element),
        "{line}"
    );
    parts[1].to_string()
}

/// The line that ends the wait `number`.
fn ended(number: &str) -> String {
    format!("waited {number}  page")
}

fn named(s: &Session) {
    for (selector, name) in [
        ("#named", "save-week"),
        ("#named-icon", "edit-dish"),
        ("#named-link", "open-recipes"),
        ("#named-icon-link", "back-list"),
    ] {
        check_mark(s, selector, name);
    }
}

/// `data-ui` of `selector` is a mark the log takes, and says `name`.
fn check_mark(s: &Session, selector: &str, name: &str) {
    let mark = s.attr(selector, "data-ui").expect(selector);
    let word = Word::from_mark(&mark).unwrap_or_else(|| panic!("{selector}: {mark}"));
    assert_eq!(word.as_str(), name, "{selector}: {mark}");
}

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(PAGE);
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
    }
}

#[test]
fn a_name_stands_on_the_control_and_changes_no_accessible_name() {
    let s = open();
    named(&s);
    assert_eq!(s.count("[data-ui]"), 4);
    assert_eq!(s.attr("#unnamed", "data-ui"), None);
    let with = s.ax_of("#named");
    let without = s.ax_of("#unnamed");
    assert_eq!((with.role, with.name), (without.role, without.name));
    for (selector, role, name) in [
        ("#named-icon", "button", "Edit"),
        ("#named-link", "link", "Recipes"),
        ("#named-icon-link", "link", "Back"),
    ] {
        let node = s.ax_of(selector);
        assert_eq!((node.role.as_str(), node.name.as_str()), (role, name));
    }
}

#[test]
fn the_maud_controls_carry_the_same_names() {
    let mut s = Session::new();
    s.open_page(MAUD, View::all().remove(0));
    assert_eq!(s.count("[data-ui]"), 4);
    for name in ["save-week", "edit-dish", "open-recipes", "back-list"] {
        check_mark(
            &s,
            &format!("[data-ui^={}]", js_string(&format!("{name}."))),
            name,
        );
    }
    s.assert_ax("button", "Save");
    s.assert_ax("link", "Recipes");
}

#[test]
fn nothing_is_told_until_something_happens() {
    let s = open();
    s.sleep_ms(400);
    assert_eq!(heard(&s), Vec::<String>::new());
}

#[test]
fn a_busy_button_is_a_wait_from_busy_to_done() {
    let s = open();
    for (id, element) in [
        ("busy-button", "button.btn"),
        ("busy-icon", "button.icon-btn"),
    ] {
        let from = heard(&s).len();
        press(&s, id);
        // A busy button takes no press: still one wait.
        s.sleep_ms(50);
        press(&s, id);
        let lines = since(&s, from, 2);
        let number = begins(&lines[0], "button", element);
        assert_eq!(lines[1], ended(&number), "{id}");
    }
}

#[test]
fn a_wait_ends_when_its_view_goes() {
    let s = open();
    press(&s, "busy-row");
    let number = begins(&since(&s, 0, 1)[0], "button", "button.btn");
    press(&s, "drop-row");
    assert_eq!(since(&s, 1, 1), [ended(&number)]);
}

#[test]
fn a_spinner_is_a_wait_of_the_page_while_it_is_there() {
    let s = open();
    press(&s, "spinner-toggle");
    let number = begins(&since(&s, 0, 1)[0], "page", "div.loading");
    press(&s, "spinner-toggle");
    assert_eq!(since(&s, 1, 1), [ended(&number)]);
}

#[test]
fn a_spinner_of_a_suspense_waits_only_while_it_is_in_the_page() {
    let s = open();
    // Shown until the data came; the page and the `<Suspense>` stay.
    press(&s, "suspense-slow");
    let number = begins(&since(&s, 0, 1)[0], "page", "div.loading");
    s.wait_for("#suspense-slow-done", 5_000);
    assert_eq!(since(&s, 1, 1), [ended(&number)]);
    // The same fallback shown again is a wait of its own.
    press(&s, "suspense-again");
    let number = begins(&since(&s, 2, 1)[0], "page", "div.loading");
    assert_eq!(since(&s, 3, 1), [ended(&number)]);
    // Built and never shown: nothing.
    press(&s, "suspense-ready");
    s.wait_for("#suspense-ready-done", 5_000);
    s.sleep_ms(500);
    assert_eq!(heard(&s).len(), 4, "{:?}", heard(&s));
    s.assert_clean();
}

#[test]
fn an_error_box_and_each_message_page_are_noted() {
    let s = open();
    press(&s, "error-toggle");
    assert_eq!(since(&s, 0, 1), ["note 0 error div.error-box"]);
    for (i, (id, word)) in [
        ("message-not-found", "error"),
        ("message-fault", "error"),
        ("message-no-access", "refusal"),
    ]
    .into_iter()
    .enumerate()
    {
        press(&s, id);
        assert_eq!(
            since(&s, 1 + i, 1),
            [format!("note 0 {word} div.message-page")]
        );
    }
}

#[test]
fn announced_notices_are_noted_and_again_when_a_flash_starts_again() {
    let s = open();
    press(&s, "notices-toggle");
    let mut lines = since(&s, 0, 4);
    lines.sort();
    assert_eq!(
        lines,
        [
            "note 0 error div.notice",
            "note 0 info div.notice",
            "note 0 info div.notice",
            "note 0 warning div.notice",
        ]
    );
    press(&s, "flash");
    assert_eq!(since(&s, 4, 1), ["note 0 info div.notice"]);
    // The same flash with new words starts again.
    press(&s, "flash");
    assert_eq!(since(&s, 5, 1), ["note 0 info div.notice"]);
}

#[test]
fn a_toast_is_noted_without_a_place() {
    let s = open();
    press(&s, "toast-info");
    press(&s, "toast-error");
    assert_eq!(since(&s, 0, 2), ["note 0 info page", "note 0 error page"]);
}

#[test]
fn the_offline_line_is_noted_each_time_it_comes() {
    let s = open();
    let both = ["note 0 offline div.offline-note"; 2];
    press(&s, "offline-toggle");
    assert_eq!(since(&s, 0, 2), both);
    // Going is nothing.
    press(&s, "offline-toggle");
    s.sleep_ms(200);
    assert_eq!(heard(&s).len(), 2);
    press(&s, "offline-toggle");
    assert_eq!(since(&s, 2, 2), both);
}

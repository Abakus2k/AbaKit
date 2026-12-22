//! 0.11.0: the held button, in headless Chrome under the production CSP (`/data/hold`): every way a
//! hold ends, what it tells the page (each `on_start` is followed by one `on_hold` or one
//! `on_release`), the key that holds it from anywhere, the gap, the large size and the rehearsal.

use aba_browser_tests::{Session, View, js_string};
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchKeyEventParams, DispatchKeyEventType, DispatchMouseEventParams, DispatchMouseEventType,
    MouseButton,
};

const EN: View = View::phone().lang("en");
const PAGE: &str = "/data/hold";
/// Longer than any hold of the page.
const PAST: u64 = 1900;

fn open() -> Session {
    let mut s = Session::new();
    s.open(PAGE, EN);
    s
}

// ---- hands ------------------------------------------------------------------------------------

/// One event of a key: down, its repeat, or up.
fn key(s: &Session, name: &str, kind: DispatchKeyEventType, repeat: bool, modifiers: i64) {
    let d = chromiumoxide::keys::get_key_definition(name).expect("a key");
    let text = d.text.unwrap_or(d.key);
    let mut event = DispatchKeyEventParams::builder()
        .r#type(kind.clone())
        .key(d.key)
        .code(d.code)
        .windows_virtual_key_code(d.key_code)
        .auto_repeat(repeat)
        .modifiers(modifiers);
    if kind == DispatchKeyEventType::KeyDown && modifiers == 0 && text.chars().count() == 1 {
        event = event.text(text);
    }
    let event = event.build().expect("a key event");
    s.block_on(s.page().execute(event)).expect("a key");
}

fn down(s: &Session, name: &str) {
    key(s, name, DispatchKeyEventType::KeyDown, false, 0);
}

fn up(s: &Session, name: &str) {
    key(s, name, DispatchKeyEventType::KeyUp, false, 0);
}

fn mouse(
    s: &Session,
    kind: DispatchMouseEventType,
    (x, y): (f64, f64),
    buttons: i64,
    of: MouseButton,
) {
    let event = DispatchMouseEventParams::builder()
        .r#type(kind)
        .x(x)
        .y(y)
        .buttons(buttons)
        .button(of)
        .click_count(1)
        .build()
        .expect("a mouse event");
    s.block_on(s.page().execute(event)).expect("the mouse");
}

/// Presses the mouse in the middle of `selector` and leaves it down.
fn press(s: &Session, selector: &str) -> (f64, f64) {
    let at = s.middle(selector);
    mouse(
        s,
        DispatchMouseEventType::MousePressed,
        at,
        1,
        MouseButton::Left,
    );
    at
}

fn lift(s: &Session, at: (f64, f64)) {
    mouse(
        s,
        DispatchMouseEventType::MouseReleased,
        at,
        0,
        MouseButton::Left,
    );
}

/// A click as a screen reader sends it: without a press, and here also without the focus.
fn plain_click(s: &Session, id: &str) {
    let _: bool = s.eval(&format!(
        "(document.getElementById({}).click(), true)",
        js_string(id)
    ));
}

// ---- what the page saw ------------------------------------------------------------------------

fn log(s: &Session, of: &str) -> String {
    s.text(&format!("#{of}-log")).trim().to_string()
}

fn wait_log(s: &Session, of: &str, said: &str) {
    s.wait_until(
        &format!(
            "document.getElementById('{of}-log').textContent.trim() === {}",
            js_string(said)
        ),
        5000,
    );
}

fn lasted(s: &Session, of: &str) -> u32 {
    s.attr(&format!("#{of}-log"), "data-lasted")
        .and_then(|ms| ms.parse().ok())
        .expect("a time")
}

fn holding(s: &Session, id: &str) -> bool {
    s.attr(&format!("#{id}"), "class")
        .unwrap_or_default()
        .split(' ')
        .any(|c| c == "holding")
}

fn sheet_is_open(s: &Session) -> bool {
    s.eval("!!document.querySelector('dialog[open]')")
}

fn number(s: &Session, id: &str) -> u32 {
    s.text(&format!("#{id}")).trim().parse().expect("a number")
}

/// The hold of `#ev` that `end` is to end: it acts never, and lets go once.
fn mouse_hold_ends(s: &Session, end: impl FnOnce(&Session, (f64, f64))) {
    let at = press(s, "#ev");
    assert!(holding(s, "ev"), "it began");
    assert_eq!(log(s, "ev"), "start");
    s.sleep_ms(150);
    end(s, at);
    wait_log(s, "ev", "start release");
    s.sleep_ms(PAST);
    assert_eq!(log(s, "ev"), "start release", "nothing later");
    assert!(s.count("#ev") == 0 || !holding(s, "ev"));
    let held = lasted(s, "ev");
    assert!((100..1500).contains(&held), "held for {held} ms");
    lift(s, at);
    s.sleep_ms(100);
    assert_eq!(
        log(s, "ev"),
        "start release",
        "the late letting go says nothing"
    );
    assert!(!sheet_is_open(s));
    s.assert_clean();
}

// ---- the page ---------------------------------------------------------------------------------

#[test]
fn the_page_is_clean_in_every_view_and_palette() {
    let mut s = Session::new();
    s.check_page(PAGE);
    for palette in ["ember", "ocean", "plum", "contrast"] {
        for view in [
            View::small_phone().palette(palette).light(),
            View::small_phone().palette(palette).dark(),
        ] {
            s.open(PAGE, view);
            s.assert_no_overflow();
            s.screenshot(&format!("hold-{}", view.slug()));
            s.assert_clean();
        }
    }
}

// ---- the ways a hold ends ---------------------------------------------------------------------

#[test]
fn a_full_hold_starts_and_acts_once() {
    let s = open();
    let at = press(&s, "#ev");
    wait_log(&s, "ev", "start hold");
    s.sleep_ms(PAST);
    lift(&s, at);
    s.sleep_ms(200);
    assert_eq!(log(&s, "ev"), "start hold");
    assert!(!holding(&s, "ev") && !sheet_is_open(&s));
    s.assert_clean();
}

#[test]
fn letting_go_early_ends_it() {
    mouse_hold_ends(&open(), lift);
}

#[test]
fn leaving_the_button_ends_it() {
    mouse_hold_ends(&open(), |s, (x, y)| {
        mouse(
            s,
            DispatchMouseEventType::MouseMoved,
            (x, y + 90.0),
            1,
            MouseButton::Left,
        );
    });
}

#[test]
fn letting_go_of_the_first_mouse_button_ends_it_while_the_second_is_down() {
    mouse_hold_ends(&open(), |s, at| {
        mouse(
            s,
            DispatchMouseEventType::MousePressed,
            at,
            3,
            MouseButton::Right,
        );
        assert_eq!(log(s, "ev"), "start");
        mouse(
            s,
            DispatchMouseEventType::MouseReleased,
            at,
            2,
            MouseButton::Left,
        );
    });
}

#[test]
fn escape_ends_it_and_nothing_else() {
    let s = open();
    mouse_hold_ends(&s, |s, _| s.press("Escape"));
    assert_eq!(number(&s, "escaped"), 0, "the page's own Escape");
    s.press("Escape");
    assert_eq!(number(&s, "escaped"), 1, "the next one is the page's");
}

#[test]
fn a_scroll_that_moves_the_button_ends_it() {
    mouse_hold_ends(&open(), |s, _| {
        let _: bool = s.eval("(window.scrollBy(0, 40), true)");
    });
}

#[test]
fn a_scroll_somewhere_else_does_not_end_it() {
    let s = open();
    let _: bool = s.eval(
        "(() => { const box = document.createElement('div'); box.id = 'box'; \
         box.style.cssText = 'height:40px;overflow:auto'; \
         box.innerHTML = '<div style=\"height:400px\"></div>'; \
         document.querySelector('main').append(box); return true; })()",
    );
    let at = press(&s, "#ev");
    let _: bool = s.eval("(document.getElementById('box').scrollTop = 200, true)");
    wait_log(&s, "ev", "start hold");
    lift(&s, at);
}

/// Nothing scrolls and the pointer does not move: only the place of the button changes.
#[test]
fn a_button_that_moved_away_does_not_act() {
    let s = open();
    let at = press(&s, "#ev");
    let _: bool = s.eval(
        "(document.querySelector('[data-state=events]').style.transform = 'translateX(2000px)', true)",
    );
    wait_log(&s, "ev", "start release");
    s.sleep_ms(300);
    assert_eq!(log(&s, "ev"), "start release");
    lift(&s, at);
}

#[test]
fn a_tab_in_the_background_ends_it() {
    mouse_hold_ends(&open(), |s, _| {
        let _: bool = s.eval(
            "(Object.defineProperty(document, 'hidden', { value: true, configurable: true }), \
             document.dispatchEvent(new Event('visibilitychange', { bubbles: true })), true)",
        );
    });
}

#[test]
fn a_window_without_the_focus_ends_it() {
    mouse_hold_ends(&open(), |s, _| {
        let _: bool = s.eval("(window.dispatchEvent(new FocusEvent('blur')), true)");
    });
}

#[test]
fn a_button_that_loses_the_focus_ends_it() {
    mouse_hold_ends(&open(), |s, _| s.focus("#key-text"));
}

#[test]
fn switching_it_off_ends_it() {
    mouse_hold_ends(&open(), |s, _| plain_click(s, "ev-disabled"));
}

#[test]
fn an_action_that_runs_ends_it() {
    mouse_hold_ends(&open(), |s, _| plain_click(s, "ev-busy"));
}

#[test]
fn another_label_ends_it() {
    mouse_hold_ends(&open(), |s, _| plain_click(s, "ev-label"));
}

#[test]
fn taking_the_button_out_of_the_page_ends_it() {
    mouse_hold_ends(&open(), |s, _| plain_click(s, "ev-shown"));
}

#[test]
fn a_fieldset_that_is_switched_off_lets_nothing_begin_and_nothing_act() {
    let s = open();
    // During the hold: asked when the time is up.
    let at = press(&s, "#ev");
    plain_click(&s, "ev-fieldset");
    wait_log(&s, "ev", "start release");
    lift(&s, at);
    // Before it: nothing begins.
    let at = press(&s, "#ev");
    s.sleep_ms(PAST);
    lift(&s, at);
    let (x, y) = at;
    s.touch(0, &[(x, y)]);
    s.sleep_ms(PAST);
    s.touch(1, &[]);
    assert_eq!(log(&s, "ev"), "start release");
    assert!(!holding(&s, "ev"));
    s.assert_clean();
}

#[test]
fn a_second_finger_ends_it_and_starts_none() {
    let s = open();
    let (x, y) = s.middle("#ev");
    for (n, second) in [(x + 20.0, y), (x, y + 120.0)].into_iter().enumerate() {
        let before = "start release ".repeat(n);
        s.touch(0, &[(x, y)]);
        wait_log(&s, "ev", &format!("{before}start"));
        s.touch(1, &[(x, y), second]);
        wait_log(&s, "ev", &format!("{before}start release"));
        s.sleep_ms(PAST);
        s.touch(2, &[]);
        s.sleep_ms(100);
        assert_eq!(log(&s, "ev"), format!("{before}start release"));
    }
    s.assert_clean();
}

#[test]
fn a_finger_that_scrolls_ends_it() {
    let s = open();
    let (x, y) = s.middle("#ev");
    s.touch(0, &[(x, y)]);
    for step in 1..=8 {
        s.touch(1, &[(x, y - 12.0 * f64::from(step))]);
    }
    wait_log(&s, "ev", "start release");
    s.sleep_ms(PAST);
    s.touch(1, &[]);
    assert_eq!(log(&s, "ev"), "start release");
}

/// The page hangs while the finger goes up: the time is up first, but the letting go counts.
#[test]
fn a_page_that_hangs_does_not_turn_a_short_press_into_a_hold() {
    let s = open();
    let at = press(&s, "#ev");
    let _: bool = s.eval(
        "(setTimeout(() => { const end = performance.now() + 2500; \
         while (performance.now() < end); }, 0), true)",
    );
    s.sleep_ms(300);
    lift(&s, at);
    s.wait_until(
        "/release|hold/.test(document.getElementById('ev-log').textContent)",
        6000,
    );
    s.sleep_ms(200);
    assert_eq!(log(&s, "ev"), "start release");
}

#[test]
fn space_and_enter_on_the_button_end_the_same_ways() {
    let s = open();
    s.focus("#ev");
    for (n, name) in [" ", "Enter"].into_iter().enumerate() {
        let before = "start release start release start hold ".repeat(n);
        down(&s, name);
        s.sleep_ms(150);
        up(&s, name);
        wait_log(&s, "ev", &format!("{before}start release"));
        down(&s, name);
        s.press("Escape");
        wait_log(&s, "ev", &format!("{before}start release start release"));
        // It is still down: its repeats begin nothing.
        key(&s, name, DispatchKeyEventType::KeyDown, true, 0);
        s.sleep_ms(PAST);
        up(&s, name);
        assert_eq!(
            log(&s, "ev"),
            format!("{before}start release start release")
        );
        down(&s, name);
        wait_log(
            &s,
            "ev",
            &format!("{before}start release start release start hold"),
        );
        up(&s, name);
    }
    assert_eq!(number(&s, "escaped"), 0);
    assert!(!sheet_is_open(&s));
    s.assert_clean();
}

#[test]
fn a_hold_by_enter_ends_when_the_focus_goes_or_the_button_moves() {
    let s = open();
    s.focus("#ev");
    down(&s, "Enter");
    wait_log(&s, "ev", "start");
    s.focus("#ev-busy");
    wait_log(&s, "ev", "start release");
    up(&s, "Enter");
    s.focus("#ev");
    down(&s, "Enter");
    wait_log(&s, "ev", "start release start");
    let _: bool = s.eval("(window.scrollBy(0, 40), true)");
    wait_log(&s, "ev", "start release start release");
    s.sleep_ms(PAST);
    up(&s, "Enter");
    assert_eq!(log(&s, "ev"), "start release start release");
    s.assert_clean();
}

#[test]
fn one_escape_ends_every_button_that_is_held() {
    let s = open();
    down(&s, "e");
    wait_log(&s, "key", "start");
    let at = press(&s, "#gap-hold");
    wait_log(&s, "gap", "start");
    s.press("Escape");
    wait_log(&s, "key", "start release");
    wait_log(&s, "gap", "start release");
    s.sleep_ms(PAST);
    up(&s, "e");
    lift(&s, at);
    assert_eq!(log(&s, "key"), "start release");
    assert_eq!(log(&s, "gap"), "start release");
    assert_eq!(number(&s, "escaped"), 0, "the page's Escape did not run");
    s.assert_clean();
}

#[test]
fn a_sheet_that_opens_over_a_held_button_ends_it_without_acting() {
    let s = open();
    down(&s, "e");
    wait_log(&s, "key", "start");
    plain_click(&s, "key-sheet");
    s.wait_until("!!document.querySelector('dialog[open]')", 3000);
    wait_log(&s, "key", "start release");
    up(&s, "e");
    assert_eq!(log(&s, "key"), "start release");
    s.assert_clean();
}

#[test]
fn a_button_that_is_hidden_by_visibility_is_out_of_the_key_s_reach() {
    let s = open();
    let show = |visibility: &str| {
        let _: bool = s.eval(&format!(
            "(document.getElementById('key-hold').style.visibility = '{visibility}', true)"
        ));
    };
    show("hidden");
    down(&s, "e");
    s.sleep_ms(300);
    up(&s, "e");
    assert_eq!(log(&s, "key"), "");
    show("visible");
    down(&s, "e");
    wait_log(&s, "key", "start");
    up(&s, "e");
    wait_log(&s, "key", "start release");
    s.assert_clean();
}

#[test]
fn a_button_that_is_busy_keeps_the_focus_and_takes_no_press() {
    let s = open();
    s.focus("#ev");
    plain_click(&s, "ev-busy");
    s.wait_for("#ev[aria-disabled='true'][aria-busy='true']", 5000);
    assert_eq!(s.focused().id, "ev");
    s.hold_key("Enter", PAST);
    let at = press(&s, "#ev");
    s.sleep_ms(PAST);
    lift(&s, at);
    plain_click(&s, "ev");
    s.sleep_ms(200);
    assert_eq!(log(&s, "ev"), "");
    assert!(!sheet_is_open(&s));
    s.assert_clean();
}

/// The hold acts, its button goes, and the key that held it is still down on what has the focus now.
#[test]
fn a_held_key_does_not_press_what_comes_after_the_button() {
    let s = open();
    s.focus("#gone");
    s.hold_key("Enter", 2000);
    assert_eq!(s.count("#gone"), 0, "it acted");
    assert_eq!(s.focused().id, "next");
    assert_eq!(number(&s, "next-clicks"), 0);
    s.press("Enter");
    assert_eq!(number(&s, "next-clicks"), 1, "a new press is its own");
}

// ---- the sheet --------------------------------------------------------------------------------

#[test]
fn the_sheet_of_a_click_without_a_press_is_the_hold() {
    let s = open();
    plain_click(&s, "ev");
    s.wait_for("dialog[open]", 5000);
    assert_eq!(log(&s, "ev"), "start");
    assert!(
        s.text("dialog[open]")
            .contains("Do you want to do this now?")
    );
    s.sleep_ms(300);
    s.press("Escape");
    wait_log(&s, "ev", "start release");
    assert!(lasted(&s, "ev") >= 250, "the time it was open");
    s.sleep_ms(300);
    plain_click(&s, "ev");
    s.wait_for("dialog[open]", 5000);
    s.sleep_ms(100);
    s.click("dialog[open] .btn.primary");
    wait_log(&s, "ev", "start release start hold");
    s.sleep_ms(300);
    assert_eq!(log(&s, "ev"), "start release start hold");
    assert!(!sheet_is_open(&s));
    // Switched off while it asks: closed, and no yes counts any more.
    for switch in ["ev-disabled", "ev-label", "ev-shown"] {
        let before = log(&s, "ev");
        plain_click(&s, "ev");
        s.wait_for("dialog[open]", 5000);
        plain_click(&s, switch);
        wait_log(&s, "ev", &format!("{before} start release"));
        s.sleep_ms(300);
        assert!(!sheet_is_open(&s), "{switch}");
        plain_click(&s, switch);
        s.sleep_ms(100);
    }
    s.assert_clean();
}

#[test]
fn with_a_second_step_the_hold_is_over_when_the_sheet_is() {
    let s = open();
    let at = press(&s, "#ask");
    s.wait_for("dialog[open]", 5000);
    lift(&s, at);
    s.sleep_ms(300);
    assert_eq!(log(&s, "ask"), "start", "the sheet still asks");
    s.click("dialog[open] .btn-row .btn:not(.danger)");
    wait_log(&s, "ask", "start release");
    let held = lasted(&s, "ask");
    assert!(
        (1450..1900).contains(&held),
        "the hold, not the sheet: {held}"
    );
    s.sleep_ms(300);
    let at = press(&s, "#ask");
    s.wait_for("dialog[open]", 5000);
    lift(&s, at);
    s.sleep_ms(100);
    s.click("dialog[open] .btn.danger");
    wait_log(&s, "ask", "start release start hold");
    s.sleep_ms(300);
    // Off and yes in one moment, before the sheet could close: the yes does not count.
    let at = press(&s, "#ask");
    s.wait_for("dialog[open]", 5000);
    lift(&s, at);
    let _: bool = s.eval(
        "(document.getElementById('ask-disabled').click(), \
         document.querySelector('dialog[open] .btn.danger').click(), true)",
    );
    wait_log(&s, "ask", "start release start hold start release");
    s.sleep_ms(300);
    assert_eq!(log(&s, "ask"), "start release start hold start release");
    assert!(!sheet_is_open(&s));
    s.assert_clean();
}

#[test]
fn escape_ends_a_hold_in_a_sheet_and_leaves_the_sheet_open() {
    let s = open();
    s.click("#open-sheet");
    s.wait_for("#sheet-hold", 5000);
    s.sleep_ms(200);
    let at = press(&s, "#sheet-hold");
    s.sleep_ms(150);
    down(&s, "Escape");
    key(&s, "Escape", DispatchKeyEventType::KeyDown, true, 0);
    up(&s, "Escape");
    wait_log(&s, "sheet", "start release");
    s.sleep_ms(300);
    assert!(sheet_is_open(&s), "the Escape was the hold's");
    lift(&s, at);
    // Its own sheet, over the first one, says what happens.
    plain_click(&s, "sheet-hold");
    s.wait_until(
        "document.querySelectorAll('dialog[open]').length === 2",
        2000,
    );
    assert!(
        s.text("dialog dialog[open]")
            .contains("The water runs into the lower basin.")
    );
    s.sleep_ms(100);
    s.press("Escape");
    wait_log(&s, "sheet", "start release start release");
    assert!(sheet_is_open(&s), "the first one stays");
    s.assert_clean();
}

// ---- the key from anywhere --------------------------------------------------------------------

#[test]
fn the_key_holds_the_button_wherever_the_focus_is() {
    let s = open();
    let mut said = String::new();
    for focus in [
        "",
        "#key-box",
        "#key-radio",
        "#key-slider",
        "#ev-label",
        "#key-hold",
    ] {
        if !focus.is_empty() {
            s.focus(focus);
        }
        down(&s, "e");
        key(&s, "e", DispatchKeyEventType::KeyDown, true, 0);
        assert!(holding(&s, "key-hold"), "{focus}");
        up(&s, "e");
        said.push_str(" start release");
        wait_log(&s, "key", said.trim());
    }
    // Held to the end, far beyond it: once. A new press is the next one.
    down(&s, "e");
    for _ in 0..20 {
        s.sleep_ms(100);
        key(&s, "e", DispatchKeyEventType::KeyDown, true, 0);
    }
    said.push_str(" start hold");
    wait_log(&s, "key", said.trim());
    s.sleep_ms(PAST);
    up(&s, "e");
    assert_eq!(log(&s, "key"), said.trim(), "one press is one hold");
    let ax = s.ax_of("#key-hold");
    assert_eq!(
        (ax.role.as_str(), ax.name.as_str()),
        ("button", "Open the gate")
    );
    assert_eq!(
        s.attr("#key-hold", "aria-keyshortcuts").as_deref(),
        Some("E")
    );
    let hint = s.text("[data-state='key'] .hold-hint");
    assert!(hint.contains("the key E"), "{hint}");
    s.assert_clean();
}

#[test]
fn the_key_is_typing_in_a_text_entry() {
    let s = open();
    for focus in ["#key-text", "#key-number", "#key-select", "#key-edit"] {
        s.focus(focus);
        down(&s, "e");
        assert!(!holding(&s, "key-hold"), "{focus}");
        up(&s, "e");
    }
    assert_eq!(log(&s, "key"), "");
    assert_eq!(
        s.eval::<String>("document.getElementById('key-text').value"),
        "e"
    );
}

#[test]
fn the_key_starts_nothing_with_a_modifier_or_a_sheet_or_as_a_repeat() {
    let s = open();
    for modifier in [1, 2, 4] {
        key(&s, "e", DispatchKeyEventType::RawKeyDown, false, modifier);
        assert!(!holding(&s, "key-hold"), "modifier {modifier}");
        key(&s, "e", DispatchKeyEventType::KeyUp, false, modifier);
    }
    key(&s, "e", DispatchKeyEventType::KeyDown, true, 0);
    assert!(!holding(&s, "key-hold"), "a repeat");
    up(&s, "e");
    assert_eq!(s.text("#reach"), "true");
    s.click("#key-sheet");
    s.wait_for("dialog[open]", 5000);
    s.wait_until(
        "document.getElementById('reach').textContent === 'false'",
        2000,
    );
    down(&s, "e");
    assert!(!holding(&s, "key-hold"), "a sheet is open");
    up(&s, "e");
    s.press("Escape");
    s.wait_until(
        "document.getElementById('reach').textContent === 'true'",
        2000,
    );
    // Not shown, and in a part of the page that takes no input.
    for (set, back) in [
        ("e.style.display = 'none'", "e.style.display = ''"),
        ("e.inert = true", "e.inert = false"),
    ] {
        let state = "const e = document.querySelector('[data-state=key]')";
        let _: bool = s.eval(&format!("(() => {{ {state}; {set}; return true; }})()"));
        down(&s, "e");
        assert!(!holding(&s, "key-hold"), "{set}");
        up(&s, "e");
        let _: bool = s.eval(&format!("(() => {{ {state}; {back}; return true; }})()"));
    }
    assert_eq!(log(&s, "key"), "");
    s.assert_clean();
}

#[test]
fn only_the_key_escape_and_the_window_end_a_hold_by_the_key() {
    let s = open();
    s.focus("#key-hold");
    down(&s, "e");
    // The focus goes, the page scrolls, a finger elsewhere, another key: it holds.
    s.focus("#key-box");
    let _: bool = s.eval("(window.scrollBy(0, 60), true)");
    let elsewhere = s.middle("#ev-log");
    s.move_mouse(elsewhere.0, elsewhere.1);
    mouse(
        &s,
        DispatchMouseEventType::MousePressed,
        elsewhere,
        1,
        MouseButton::Left,
    );
    lift(&s, elsewhere);
    down(&s, "r");
    up(&s, "r");
    assert_eq!(log(&s, "key"), "start");
    wait_log(&s, "key", "start hold");
    up(&s, "e");
    // Escape is used up.
    down(&s, "e");
    s.press("Escape");
    wait_log(&s, "key", "start hold start release");
    up(&s, "e");
    assert_eq!(number(&s, "escaped"), 0, "the page's own Escape");
    // The window and the tab.
    let mut said = String::from("start hold start release");
    for event in [
        "window.dispatchEvent(new FocusEvent('blur'))",
        "(Object.defineProperty(document, 'hidden', { value: true, configurable: true }), \
         document.dispatchEvent(new Event('visibilitychange', { bubbles: true })))",
    ] {
        down(&s, "e");
        let _: bool = s.eval(&format!("({event}, true)"));
        said.push_str(" start release");
        wait_log(&s, "key", &said);
        up(&s, "e");
    }
    s.sleep_ms(PAST);
    assert_eq!(log(&s, "key"), said);
    s.assert_clean();
}

#[test]
fn a_page_can_say_that_its_keys_do_not_work() {
    let s = open();
    assert_eq!(s.text("#reach"), "true");
    let _: bool = s.eval("(window.dispatchEvent(new FocusEvent('blur')), true)");
    s.wait_until(
        "document.getElementById('reach').textContent === 'false'",
        2000,
    );
    let _: bool = s.eval("(window.dispatchEvent(new FocusEvent('focus')), true)");
    s.wait_until(
        "document.getElementById('reach').textContent === 'true'",
        2000,
    );
}

/// The page's shortcuts after a click on a control that takes no text.
#[test]
fn shortcuts_work_after_a_click_on_a_box_a_choice_or_a_slider() {
    let s = open();
    for (n, control) in ["#key-box", "#key-radio", "#key-slider"]
        .into_iter()
        .enumerate()
    {
        s.click(control);
        s.press("x");
        assert_eq!(number(&s, "crossed"), n as u32 + 1, "{control}");
    }
    // The slider keeps its arrows, a box the keyboard reached its Space.
    s.focus("#key-slider");
    let before: f64 = s.eval("+document.getElementById('key-slider').value");
    s.press("ArrowRight");
    let after: f64 = s.eval("+document.getElementById('key-slider').value");
    assert!(after > before, "{before} {after}");
    let ticked = "document.getElementById('key-box').checked";
    assert!(s.eval::<bool>(ticked), "the click");
    s.focus("#key-text");
    s.press("Tab");
    s.press("x");
    s.focus("#key-radio");
    s.press("Shift+Tab");
    assert_eq!(s.focused().id, "key-box");
    let went = number(&s, "went");
    s.press(" ");
    assert!(!s.eval::<bool>(ticked), "the Space ticks the box");
    assert_eq!(number(&s, "went"), went);
    // In a text field they are letters.
    let crossed = number(&s, "crossed");
    s.focus("#key-text");
    s.press("x");
    assert_eq!(number(&s, "crossed"), crossed);
    s.assert_clean();
}

// ---- the gap ----------------------------------------------------------------------------------

/// How far the bar is, 0 to 1.
fn bar(s: &Session) -> f64 {
    s.eval(
        "new DOMMatrix(getComputedStyle(document.querySelector('#gap-hold .hold-bar')).transform).a",
    )
}

#[test]
fn a_short_gap_pauses_the_hold() {
    for by_key in [false, true] {
        let s = open();
        // The page's own clock says when the button was held.
        let _: bool = s.eval(
            "(() => { const t = window.__t = { held: 0, since: null, acted: null }; \
             const go = () => { t.since = performance.now(); }; \
             const stand = () => { if (t.since !== null) t.held += performance.now() - t.since; t.since = null; }; \
             addEventListener('pointerdown', go, true); addEventListener('pointerup', stand, true); \
             addEventListener('keydown', e => { if (!e.repeat) go(); }, true); addEventListener('keyup', stand, true); \
             new MutationObserver(() => { if (/hold/.test(document.getElementById('gap-log').textContent)) { \
             t.acted ??= t.held + (t.since === null ? NaN : performance.now() - t.since); } }) \
             .observe(document.getElementById('gap-log'), { childList: true, characterData: true, subtree: true }); \
             return true; })()",
        );
        let at = s.middle("#gap-hold");
        let take = || {
            if by_key {
                down(&s, "g");
            } else {
                mouse(
                    &s,
                    DispatchMouseEventType::MousePressed,
                    at,
                    1,
                    MouseButton::Left,
                );
            }
        };
        let let_go = || {
            if by_key {
                up(&s, "g");
            } else {
                lift(&s, at);
            }
        };
        take();
        for _ in 0..3 {
            s.sleep_ms(200);
            let_go();
            assert!(holding(&s, "gap-hold"), "still the same hold");
            let first = bar(&s);
            s.sleep_ms(250);
            assert_eq!(log(&s, "gap"), "start");
            let second = bar(&s);
            assert!(
                (first - second).abs() < 0.001,
                "it stands: {first} {second}"
            );
            assert!((0.05..0.95).contains(&first), "{first}");
            take();
        }
        wait_log(&s, "gap", "start hold");
        let_go();
        let held: f64 = s.eval("window.__t.acted");
        assert!(
            (1490.0..1800.0).contains(&held),
            "acted after {held} ms held"
        );
        s.sleep_ms(900);
        assert_eq!(log(&s, "gap"), "start hold");
        s.assert_clean();
    }
}

#[test]
fn a_gap_that_runs_out_is_one_release() {
    let s = open();
    let at = press(&s, "#gap-hold");
    s.sleep_ms(300);
    lift(&s, at);
    assert_eq!(log(&s, "gap"), "start", "not yet");
    wait_log(&s, "gap", "start release");
    let held = lasted(&s, "gap");
    assert!((280..650).contains(&held), "without the gap: {held} ms");
    s.sleep_ms(PAST);
    assert_eq!(log(&s, "gap"), "start release");
    assert!(!holding(&s, "gap-hold"));
    s.assert_clean();
}

/// The gap with a finger (gloves): a lifted finger also leaves the button, and may come back.
#[test]
fn a_finger_that_is_lifted_may_come_back_within_the_gap() {
    let s = open();
    let (x, y) = s.middle("#gap-hold");
    s.touch(0, &[(x, y)]);
    wait_log(&s, "gap", "start");
    s.sleep_ms(300);
    s.touch(1, &[]);
    s.sleep_ms(250);
    assert_eq!(log(&s, "gap"), "start", "within the gap");
    s.touch(0, &[(x, y)]);
    wait_log(&s, "gap", "start hold");
    s.touch(1, &[]);
    // A tap elsewhere during the gap ends it at once.
    let elsewhere: (f64, f64) = s.eval(
        "(() => { const r = document.getElementById('gap-log').getBoundingClientRect(); \
         return [r.left + r.width / 2, r.top + r.height / 2]; })()",
    );
    let (x, y) = s.middle("#gap-hold");
    s.touch(0, &[(x, y)]);
    wait_log(&s, "gap", "start hold start");
    s.sleep_ms(200);
    s.touch(1, &[]);
    assert_eq!(log(&s, "gap"), "start hold start");
    let before = std::time::Instant::now();
    s.touch(0, &[elsewhere]);
    wait_log(&s, "gap", "start hold start release");
    assert!(
        before.elapsed().as_millis() < 500,
        "before the gap ran out: {:?}",
        before.elapsed()
    );
    s.touch(1, &[]);
    s.assert_clean();
}

#[test]
fn leaving_escape_and_the_focus_end_it_at_once_gap_or_not() {
    let s = open();
    let mut said = String::new();
    let quick = |said: &str| {
        // Well before the gap of 700 ms could run out.
        s.wait_until(
            &format!(
                "document.getElementById('gap-log').textContent.trim() === {}",
                js_string(said)
            ),
            450,
        );
    };
    type End = fn(&Session, (f64, f64));
    let in_the_gap: [End; 4] = [
        |s, (x, y)| s.move_mouse(x, y + 90.0),
        |s, _| s.press("Escape"),
        |s, _| s.focus("#key-box"),
        |s, _| {
            let _: bool = s.eval("(window.dispatchEvent(new FocusEvent('blur')), true)");
        },
    ];
    for end in in_the_gap {
        let at = press(&s, "#gap-hold");
        s.sleep_ms(100);
        lift(&s, at);
        end(&s, at);
        said.push_str(" start release");
        quick(said.trim());
    }
    let at = press(&s, "#gap-hold");
    mouse(
        &s,
        DispatchMouseEventType::MouseMoved,
        (at.0, at.1 + 90.0),
        1,
        MouseButton::Left,
    );
    said.push_str(" start release");
    quick(said.trim());
    lift(&s, at);
    s.assert_clean();
}

// ---- the invariant ----------------------------------------------------------------------------

/// Three hundred things in any order (a fixed one per seed), each a few milliseconds after the one
/// before: whatever happens, a start is followed by one end, and an end by a start.
#[test]
fn every_start_has_exactly_one_end() {
    let mut s = Session::new();
    let mut acted = 0;
    for seed in [7_u32, 1234, 99_991] {
        s.open(PAGE, EN);
        let script = r#"(() => {
            let n = SEED;
            const pick = k => { n = (n * 1103515245 + 12345) & 0x7fffffff; return (n >> 8) % k; };
            const at = id => document.getElementById(id);
            const pointer = (type, id, dx) => {
                const b = at('any');
                if (!b) return;
                const r = b.getBoundingClientRect();
                b.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, isPrimary: id === 1,
                    pointerId: id, pointerType: 'touch', button: 0, buttons: type === 'pointerup' ? 0 : 1,
                    clientX: r.left + r.width / 2 + dx, clientY: r.top + r.height / 2 }));
            };
            const key = (type, key, code) => (document.activeElement || document.body).dispatchEvent(
                new KeyboardEvent(type, { bubbles: true, cancelable: true, key, code }));
            const deeds = [
                () => pointer('pointerdown', 1, 0), () => pointer('pointerdown', 1, 0),
                () => pointer('pointerdown', 1, 0), () => pointer('pointerup', 1, 0),
                () => pointer('pointerup', 1, 0), () => pointer('pointercancel', 1, 0),
                () => pointer('pointermove', 1, 900), () => pointer('pointerdown', 2, 0),
                () => key('keydown', 'q', 'KeyQ'), () => key('keydown', 'q', 'KeyQ'),
                () => key('keyup', 'q', 'KeyQ'), () => key('keydown', 'Escape', 'Escape'),
                () => at('any')?.focus(), () => key('keydown', 'Enter', 'Enter'), () => key('keyup', 'Enter', 'Enter'),
                () => at('any')?.blur(), () => dispatchEvent(new FocusEvent('blur')),
                () => at('any')?.click(),
                () => document.querySelector('dialog[open] .btn.primary')?.click(),
                () => document.querySelector('dialog[open]')?.close(),
                () => at('any-disabled').click(), () => at('any-shown').click(), () => at('any-asks').click(),
                () => scrollBy(0, pick(2) ? 30 : -30),
                () => at('any')?.disabled && at('any-disabled').click(), () => at('any')?.disabled && at('any-disabled').click(),
                () => at('any') || at('any-shown').click(), () => at('any') || at('any-shown').click(),
                () => at('any') || at('any-shown').click(),
                () => pointer('pointerdown', 1, 0), () => key('keydown', 'q', 'KeyQ'),
            ];
            let left = 300;
            const step = () => {
                if (left-- === 0) { window.__done = true; return; }
                deeds[pick(deeds.length)]();
                setTimeout(step, pick(4) === 0 ? 230 : pick(30));
            };
            step();
            return true;
        })()"#;
        let _: bool = s.eval(&script.replace("SEED", &seed.to_string()));
        s.wait_until("window.__done === true", 90_000);
        // What is still open ends with the button.
        let _: bool = s.eval(
            "(document.getElementById('any') && document.getElementById('any-shown').click(), true)",
        );
        s.sleep_ms(400);
        let all = log(&s, "any");
        let said: Vec<&str> = all.split_whitespace().collect();
        assert!(said.len() >= 20, "enough happened with {seed}: {all}");
        assert_eq!(said.len() % 2, 0, "seed {seed}: {all}");
        for pair in said.chunks(2) {
            assert_eq!(pair[0], "start", "seed {seed}: {all}");
            assert!(matches!(pair[1], "hold" | "release"), "seed {seed}: {all}");
        }
        acted += said.iter().filter(|what| **what == "hold").count();
        s.assert_clean();
    }
    assert!(acted > 0, "some of them acted");
}

// ---- looks ------------------------------------------------------------------------------------

#[test]
fn the_largest_size_is_72_px_high_and_fills_its_wrapper() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), View::desktop().lang("en")] {
        s.open(PAGE, view);
        for wrapper in ["#huge-wide", "#huge-third"] {
            let size: Vec<f64> = s.eval(&format!(
                "(() => {{ const b = document.querySelector('{wrapper} .btn').getBoundingClientRect(); \
                 const w = document.querySelector('{wrapper}').getBoundingClientRect(); \
                 return [b.height, b.width, w.width]; }})()"
            ));
            assert!(size[0] >= 72.0, "{wrapper} {size:?}");
            assert!((size[1] - size[2]).abs() < 1.0, "{wrapper} {size:?}");
        }
        s.assert_no_overflow();
    }
}

/// The text changes during the hold; the name, the size and the second line stay.
#[test]
fn the_maud_buttons_are_as_large_and_look_the_same() {
    let mut s = Session::new();
    for width in [320, 1280] {
        s.open_page("/maud/v0110-hold", View::new(width).lang("en"));
        let high: f64 = s.eval(
            "document.querySelector(\"[data-state='maud-huge'] .btn.huge\").getBoundingClientRect().height",
        );
        assert!(high >= 72.0, "{width}: {high}");
        let edge: String = s.eval(
            "getComputedStyle(document.querySelector(\"[data-state='maud-practice'] .btn.practice\")).borderTopStyle",
        );
        assert_eq!(edge, "dashed");
        s.assert_no_overflow();
        s.assert_clean();
    }
}

#[test]
fn another_text_stands_on_the_button_while_it_is_held() {
    let s = open();
    let shown = |part: &str| {
        s.eval::<String>(&format!(
            "getComputedStyle(document.querySelector('#huge {part}')).visibility"
        ))
    };
    let size = || {
        s.eval::<Vec<f64>>(
            "(() => { const r = document.getElementById('huge').getBoundingClientRect(); return [r.width, r.height]; })()",
        )
    };
    assert_eq!(
        (shown(".hold-label").as_str(), shown(".hold-keep").as_str()),
        ("visible", "hidden")
    );
    let before = size();
    let at = press(&s, "#huge");
    s.wait_for("#huge.holding", 5000);
    assert_eq!(
        (shown(".hold-label").as_str(), shown(".hold-keep").as_str()),
        ("hidden", "visible")
    );
    assert_eq!(size(), before);
    let ax = s.ax_of("#huge");
    assert_eq!(
        (ax.role.as_str(), ax.name.as_str()),
        ("button", "Open the gate")
    );
    let described: String = s.eval(
        "document.getElementById('huge').getAttribute('aria-describedby').split(' ') \
         .map(id => document.getElementById(id).textContent).join(' | ')",
    );
    assert_eq!(
        described,
        "The water runs into the lower basin | Hold for 1 s"
    );
    // The label changes once it acted: that is after the hold, so it ends nothing.
    s.wait_until(
        "document.querySelector('#huge .hold-label').textContent === 'Open the gate again'",
        4000,
    );
    lift(&s, at);
    s.assert_clean();
}

#[test]
fn a_rehearsal_looks_neither_dangerous_nor_off_without_colour_too() {
    let mut s = open();
    let look = |s: &Session, what: &str| {
        s.eval::<Vec<String>>(&format!(
            "(() => {{ const c = getComputedStyle(document.querySelector({})); \
             return [c.borderTopStyle, c.backgroundImage === 'none' ? 'plain' : 'pattern', c.opacity]; }})()",
            js_string(what)
        ))
    };
    for forced in [false, true] {
        s.forced_colors(forced);
        assert_eq!(look(&s, "#as-practice"), ["dashed", "pattern", "1"]);
        assert_eq!(look(&s, "#practice-area"), ["dashed", "pattern", "1"]);
        assert_eq!(look(&s, "#as-danger"), ["solid", "plain", "1"]);
        assert_eq!(look(&s, "#as-off"), ["solid", "plain", "0.55"]);
        s.screenshot(&format!("practice-forced-{forced}"));
    }
    s.forced_colors(false);
    let _: bool = s.eval("(document.documentElement.classList.add('legible'), true)");
    assert_eq!(look(&s, "#as-practice"), ["dashed", "pattern", "1"]);
    let edge: String =
        s.eval("getComputedStyle(document.getElementById('as-practice')).borderTopWidth");
    assert_eq!(edge, "4px");
    s.screenshot("practice-legible");
}
